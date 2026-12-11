#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${CYT_RELEASE_VERSION:-}"

if [[ -z "$VERSION" ]]; then
	echo "CYT_RELEASE_VERSION must be set" >&2
	exit 1
fi

render() {
	local src="$1"
	local dst="$2"
	sed "s/@CYT_RELEASE_VERSION@/${VERSION}/g" "$src" >"$dst"
	echo "rendered ${dst}"
}

render "${ROOT}/rust/Cargo.toml.in" "${ROOT}/rust/Cargo.toml"
render "${ROOT}/python/pyproject.toml.in" "${ROOT}/python/pyproject.toml"

staging="${CYT_E2E_STAGING:-${TMPDIR:-/tmp}/cyt-tool-compressor-e2e-${VERSION}}"
sed -e "s/@CYT_RELEASE_VERSION@/${VERSION}/g" \
	-e "s|@CYT_E2E_STAGING@|${staging}|g" \
	"${ROOT}/go/go.mod.in" >"${ROOT}/go/go.mod"
echo "rendered ${ROOT}/go/go.mod"

render "${ROOT}/typescript/package.json.in" "${ROOT}/typescript/package.json"
