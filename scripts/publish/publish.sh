#!/usr/bin/env bash
# Tag and push a release (bump version with publish-git.sh first).
#
# Pushing tag vX.Y.Z starts publish-crates.yml, then PyPI and npm SDK workflows.
#
# Usage:
#   ./scripts/publish/publish.sh
#   ./scripts/publish/publish.sh --bootstrap-npm   # also manual npm (first-time bootstrap)
set -euo pipefail

BOOTSTRAP_NPM=0
case "${1:-}" in
"") ;;
--bootstrap-npm) BOOTSTRAP_NPM=1 ;;
-h | --help)
	sed -n '2,8p' "$0"
	exit 0
	;;
*)
	echo "error: unknown argument: $1" >&2
	exit 2
	;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"
ROOT="$(publish_root "${SCRIPT_DIR}")"

version="$(assert_versions_aligned "${ROOT}")"
tag="v${version}"

if [[ ${BOOTSTRAP_NPM} -eq 1 ]]; then
	expected_nodes=(
		cyt-tool-compressor-sdk.linux-x64-gnu.node
		cyt-tool-compressor-sdk.linux-arm64-gnu.node
		cyt-tool-compressor-sdk.darwin-arm64.node
		cyt-tool-compressor-sdk.win32-x64-msvc.node
	)
	missing=()
	for node in "${expected_nodes[@]}"; do
		[[ -f "${ROOT}/sdk/typescript/${node}" ]] || missing+=("${node}")
	done
	if ((${#missing[@]} > 0)); then
		echo "error: refusing npm bootstrap; missing bindings in sdk/typescript:" >&2
		printf '  %s\n' "${missing[@]}" >&2
		exit 1
	fi
fi

git -C "${ROOT}" checkout main
git -C "${ROOT}" pull origin main
git -C "${ROOT}" tag -f "${tag}"
git -C "${ROOT}" push -f origin "${tag}"

if [[ ${BOOTSTRAP_NPM} -ne 1 ]]; then
	echo "pushed ${tag}; CI publishes crates.io, PyPI SDK, and npm SDK."
	exit 0
fi

"${SCRIPT_DIR}/publish-npm.sh"
