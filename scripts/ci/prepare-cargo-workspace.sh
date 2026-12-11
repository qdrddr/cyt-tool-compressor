#!/usr/bin/env bash
# Placeholder for CI/release: clear-your-tools strips [patch.crates-io] here.
# cyt-tool-compressor has no workspace patches to strip.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORKSPACE="${ROOT}/Cargo.toml"
[[ -f "${WORKSPACE}" ]] || {
	echo "error: missing ${WORKSPACE}" >&2
	exit 1
}

echo "Cargo.toml: no [patch.crates-io] overrides to strip."
