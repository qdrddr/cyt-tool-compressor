#!/usr/bin/env bash
# Manual bootstrap or emergency publish of cyt-tool-compressor to crates.io.
#
# Normal releases: ./scripts/publish/publish-git.sh bump-patch (CI publishes via publish-crates.yml).
#
# Usage:
#   ./scripts/publish/publish-crates.sh [--dry-run]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib/shorten-paths.sh
source "${SCRIPT_DIR}/../lib/shorten-paths.sh"
# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"
ROOT="$(publish_root "${SCRIPT_DIR}")"

export SHORTEN_ROOT="${ROOT}"
DRY_RUN=0

while (($#)); do
	case "$1" in
	--dry-run) DRY_RUN=1 ;;
	-h | --help)
		sed -n '2,8p' "$0"
		exit 0
		;;
	*)
		echo "error: unknown argument: $1" >&2
		exit 2
		;;
	esac
	shift
done

require_command cargo
version="$(assert_versions_aligned "${ROOT}")"

echo "publishing cyt-tool-compressor ${version} to crates.io"
cargo test -p cyt-tool-compressor
cargo publish -p cyt-tool-compressor --allow-dirty --dry-run
if [[ ${DRY_RUN} -eq 1 ]]; then
	echo "dry-run only; not uploading"
	exit 0
fi

if [[ -z "${CARGO_REGISTRY_TOKEN:-}" ]]; then
	echo "error: set CARGO_REGISTRY_TOKEN (or run: export CARGO_REGISTRY_TOKEN=\$(...))" >&2
	exit 1
fi

cargo publish -p cyt-tool-compressor --allow-dirty

cat <<EOF | shorten_paths
published cyt-tool-compressor ${version} to crates.io
  https://crates.io/crates/cyt-tool-compressor/${version}
EOF
