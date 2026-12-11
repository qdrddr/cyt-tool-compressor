#!/usr/bin/env bash
# Manual bootstrap or emergency publish of cyt-tool-compressor-sdk to PyPI.
#
# Normal releases: publish-git.sh -> publish-pypi-sdk.yml (cibuildwheel on CI).
#
# Usage: ./scripts/publish/publish-pypi.sh
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"
ROOT="$(publish_root "${SCRIPT_DIR}")"
SDK_DIR="${ROOT}/sdk/python"
DIST_DIR="$(mktemp -d "${TMPDIR:-/tmp}/cyt-tc-sdk-dist.XXXXXX")"
trap 'rm -rf "${DIST_DIR}"' EXIT

# shellcheck source=scripts/lib/shorten-paths.sh
source "${SCRIPT_DIR}/../lib/shorten-paths.sh"

export SHORTEN_ROOT="${ROOT}"

usage() {
	cat <<EOF
Usage: $(basename "$0")

Build and publish cyt-tool-compressor-sdk to PyPI from ${SDK_DIR}.
Version must be aligned across manifests (run sync-version.sh first).

CI builds all platforms; this script builds the current platform only.
EOF
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
	usage
	exit 0
fi
if [[ $# -ne 0 ]]; then
	usage >&2
	exit 1
fi

require_command uv
version="$(assert_versions_aligned "${ROOT}")"

echo "publishing cyt-tool-compressor-sdk==${version} to PyPI"

cd "${SDK_DIR}"
uv run maturin build --release --manifest-path ../../cyt-tool-compressor/Cargo.toml --features python --out "${DIST_DIR}"
uv build --sdist --out-dir "${DIST_DIR}"

shopt -s nullglob
artifacts=("${DIST_DIR}"/cyt_tool_compressor_sdk-"${version}"-*.whl "${DIST_DIR}"/cyt_tool_compressor_sdk-"${version}".tar.gz)
shopt -u nullglob
if ((${#artifacts[@]} == 0)); then
	echo "error: no cyt_tool_compressor_sdk-${version} artifacts were built" >&2
	exit 1
fi

uv publish --publish-url https://upload.pypi.org/legacy/ "${artifacts[@]}"

cat <<EOF | shorten_paths
published cyt-tool-compressor-sdk==${version} to PyPI
  https://pypi.org/project/cyt-tool-compressor-sdk/${version}/
EOF
