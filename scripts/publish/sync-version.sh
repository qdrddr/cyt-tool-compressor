#!/usr/bin/env bash
# Propagate one semver across cyt-tool-compressor manifests and refresh lockfiles.
#
# Usage: ./scripts/publish/sync-version.sh [VERSION]
# VERSION defaults to cyt-tool-compressor/Cargo.toml package version.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"

CRATE_TOML="${ROOT}/cyt-tool-compressor/Cargo.toml"
SDK_PY="${ROOT}/sdk/python/pyproject.toml"
TS_PKG="${ROOT}/sdk/typescript/package.json"
C_CMAKE="${ROOT}/sdk/c/CMakeLists.txt"
ROOT_PY="${ROOT}/pyproject.toml"

usage() {
	cat <<EOF
Usage: $(basename "$0") [VERSION]

Updates:
  ${CRATE_TOML}
  ${SDK_PY}
  ${TS_PKG}
  ${C_CMAKE} (project VERSION)
  ${ROOT_PY} (dev meta version)
  Cargo.lock (via cargo check)
  uv.lock (when uv is installed)
EOF
}

validate_version() {
	local version="$1"
	if [[ ! "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
		echo "error: invalid semver: ${version}" >&2
		exit 1
	fi
}

sed_inplace() {
	if [[ "$(uname -s)" == Darwin ]]; then
		sed -i '' "$@"
	else
		sed -i "$@"
	fi
}

set_toml_version() {
	local file="$1"
	local version="$2"
	if [[ ! -f "${file}" ]]; then
		return 0
	fi
	sed_inplace -E "s/^version[[:space:]]*=.*/version = \"${version}\"/" "${file}"
}

set_json_version() {
	local file="$1"
	local version="$2"
	python3 - "${file}" "${version}" <<'PY'
import json
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
version = sys.argv[2]
data = json.loads(path.read_text(encoding="utf-8"))
data["version"] = version
path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
PY
}

set_cmake_version() {
	local version="$1"
	sed_inplace -E \
		"s/^project\\(cyt-tool-compressor-c VERSION [^ ]+ /project(cyt-tool-compressor-c VERSION ${version} /" \
		"${C_CMAKE}"
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
	usage
	exit 0
fi

version="${1:-$(read_crate_version "${ROOT}")}"
validate_version "${version}"

set_toml_version "${CRATE_TOML}" "${version}"
set_toml_version "${SDK_PY}" "${version}"
set_toml_version "${ROOT_PY}" "${version}"
set_json_version "${TS_PKG}" "${version}"
set_cmake_version "${version}"

if command -v cargo >/dev/null 2>&1; then
	(cd "${ROOT}" && cargo check -p cyt-tool-compressor --all-features)
fi

if command -v uv >/dev/null 2>&1; then
	(cd "${ROOT}" && uv lock)
fi

if command -v npm >/dev/null 2>&1 && [[ -f "${ROOT}/sdk/typescript/package-lock.json" ]]; then
	(cd "${ROOT}/sdk/typescript" && npm install --package-lock-only --ignore-scripts)
fi

echo "synced version ${version}"
