#!/usr/bin/env bash
# Manual bootstrap or emergency publish of cyt-tool-compressor to npm.
#
# Normal releases: publish-git.sh -> publish-npm.yml.
#
# Usage: ./scripts/publish/publish-npm.sh
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib/shorten-paths.sh
source "${SCRIPT_DIR}/../lib/shorten-paths.sh"
# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"
ROOT="$(publish_root "${SCRIPT_DIR}")"
SDK_DIR="${ROOT}/sdk/typescript"

export SHORTEN_ROOT="${ROOT}"

usage() {
	cat <<EOF
Usage: $(basename "$0")

Publish cyt-tool-compressor to npm from ${SDK_DIR}.

Manual publish needs native .node bindings (all CI targets for a full release).
Build one platform with: npm run build:native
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

require_command npm
version="$(assert_versions_aligned "${ROOT}")"

echo "publishing cyt-tool-compressor@${version} to npm"
npm whoami

cd "${SDK_DIR}"
if [[ -f package-lock.json ]]; then
	npm ci
else
	npm install
fi
npm run build:js

shopt -s nullglob
nodes=(cyt-tool-compressor.*.node)
shopt -u nullglob
if ((${#nodes[@]} == 0)); then
	cat <<EOF | shorten_paths >&2
error: no cyt-tool-compressor.*.node in ${SDK_DIR}
run npm run build:native or copy CI artifacts before manual publish.
EOF
	exit 1
fi

npm publish --access public

cat <<EOF | shorten_paths
published cyt-tool-compressor@${version} to npm
  https://www.npmjs.com/package/cyt-tool-compressor/v/${version}
EOF
