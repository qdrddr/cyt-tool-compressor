#!/usr/bin/env bash
# Wait until a published package version is available.
# Usage: CYT_RELEASE_VERSION=0.1.0 ./wait-registry.sh <crate|pypi|npm|tag|release-assets>
set -euo pipefail

TARGET="${1:-}"
VERSION="${CYT_RELEASE_VERSION:-}"
if [[ -z "$TARGET" || -z "$VERSION" ]]; then
	echo "usage: CYT_RELEASE_VERSION=x.y.z $0 <crate|pypi|npm|tag|release-assets>" >&2
	exit 1
fi

MAX_ATTEMPTS="${WAIT_REGISTRY_MAX_ATTEMPTS:-60}"
SLEEP_SECS="${WAIT_REGISTRY_SLEEP_SECS:-30}"

pypi_has_version() {
	local package="$1"
	local ver="$2"
	PYPI_PACKAGE="$package" PYPI_VERSION="$ver" python3 -c "
import json, os, urllib.request
pkg = os.environ['PYPI_PACKAGE']
ver = os.environ['PYPI_VERSION']
with urllib.request.urlopen(f'https://pypi.org/pypi/{pkg}/json', timeout=30) as resp:
    data = json.load(resp)
releases = data.get('releases', {})
if ver not in releases or not releases[ver]:
    raise SystemExit(1)
"
	# E2E calls this before `uv sync`; prove uv can resolve the version (index propagation).
	if ! command -v uv >/dev/null 2>&1; then
		return 0
	fi
	local dir
	dir="$(mktemp -d)"
	# Use UV_PYTHON from astral-sh/setup-uv in CI when set.
	if ! uv venv "${dir}/.venv" -q 2>/dev/null; then
		rm -rf "$dir"
		return 1
	fi
	if ! UV_PROJECT_ENVIRONMENT="${dir}/.venv" uv pip install "${package}==${ver}" --dry-run -q >/dev/null 2>&1; then
		rm -rf "$dir"
		return 1
	fi
	rm -rf "$dir"
}

crate_has_version() {
	local ver="$1"
	local url="https://crates.io/api/v1/crates/cyt-tool-compressor/${ver}"
	local ua="${CRATES_IO_USER_AGENT:-cyt-tool-compressor-e2e (https://github.com/qdrddr/cyt-tool-compressor)}"
	local code
	code="$(curl -sSL -o /dev/null -w "%{http_code}" -H "User-Agent: ${ua}" "$url")"
	[[ "$code" == "200" ]]
}

npm_has_version() {
	local ver="$1"
	npm view "cyt-tool-compressor@${ver}" version 2>/dev/null | grep -qxF "$ver" || return 1
	local tarball
	tarball="$(npm view "cyt-tool-compressor@${ver}" dist.tarball 2>/dev/null)" || return 1
	[[ -n "$tarball" ]] || return 1
	local code
	code="$(curl -fsSL -o /dev/null -w "%{http_code}" "$tarball" 2>/dev/null || echo "000")"
	[[ "$code" == "200" ]]
}

tag_has_version() {
	local ver="$1"
	local tag="v${ver}"
	local repo="${CYT_E2E_GIT_REPO:-https://github.com/qdrddr/cyt-tool-compressor.git}"
	git ls-remote --tags "$repo" "refs/tags/${tag}" | grep -q .
}

go_module_tag_has_version() {
	local ver="$1"
	local tag="sdk/go/v${ver}"
	local repo="${CYT_E2E_GIT_REPO:-https://github.com/qdrddr/cyt-tool-compressor.git}"
	git ls-remote --tags "$repo" "refs/tags/${tag}" | grep -q .
}

release_has_ffi_assets() {
	local ver="$1"
	local tag="v${ver}"
	local slug="${CYT_E2E_GITHUB_REPO:-qdrddr/cyt-tool-compressor}"
	local url="https://api.github.com/repos/${slug}/releases/tags/${tag}"
	local json
	json="$(curl -fsSL "$url")"
	local expected=(
		cyt-tool-compressor-ffi-x86_64-unknown-linux-gnu.tar.gz
		cyt-tool-compressor-ffi-aarch64-unknown-linux-gnu.tar.gz
		cyt-tool-compressor-ffi-aarch64-apple-darwin.tar.gz
		cyt-tool-compressor-ffi-x86_64-pc-windows-msvc.tar.gz
		cyt-tool-compressor-ffi-aarch64-pc-windows-msvc.tar.gz
		SHA256SUMS
		cyt_tool_compressor.h
	)
	local name
	for name in "${expected[@]}"; do
		if ! printf '%s' "$json" | grep -q "\"name\": \"${name}\""; then
			return 1
		fi
	done
}

wait_loop() {
	local label="$1"
	shift
	local attempt=1
	while [[ "$attempt" -le "$MAX_ATTEMPTS" ]]; do
		if "$@"; then
			echo "${label} ${VERSION} is available (attempt ${attempt})"
			return 0
		fi
		echo "Waiting for ${label} ${VERSION}... (${attempt}/${MAX_ATTEMPTS})"
		sleep "$SLEEP_SECS"
		attempt=$((attempt + 1))
	done
	echo "::error::Timed out waiting for ${label} ${VERSION}" >&2
	return 1
}

case "$TARGET" in
crate)
	wait_loop "crates.io/cyt-tool-compressor" crate_has_version "$VERSION"
	;;
pypi)
	wait_loop "PyPI/cyt-tool-compressor" pypi_has_version "cyt-tool-compressor" "$VERSION"
	;;
npm)
	wait_loop "npm/cyt-tool-compressor" npm_has_version "$VERSION"
	;;
tag)
	wait_loop "GitHub/v${VERSION}" tag_has_version "$VERSION"
	wait_loop "GitHub/sdk/go/v${VERSION}" go_module_tag_has_version "$VERSION"
	;;
release-assets)
	wait_loop "GitHub Release C FFI v${VERSION}" release_has_ffi_assets "$VERSION"
	;;
*)
	echo "unknown target: ${TARGET}" >&2
	exit 1
	;;
esac
