#!/usr/bin/env bash
# Build NAPI bindings for sdk/typescript (napi-rs v3 CLI).
set -euo pipefail

SDK_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="$(cd "${SDK_DIR}/../.." && pwd)"
NAPI="${SDK_DIR}/node_modules/.bin/napi"

if [[ ! -x "${NAPI}" ]]; then
	echo "error: run npm install in sdk/typescript first" >&2
	exit 1
fi

# Separate target dir: FFI and node cdylib share the same library name on disk.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT}/target/napi}"

cd "${SDK_DIR}"
exec "${NAPI}" build --platform --release \
	--manifest-path "${ROOT}/Cargo.toml" \
	-p cyt-tool-compressor \
	--no-default-features \
	--features node \
	--output-dir . \
	--js native.cjs \
	--dts native.d.ts \
	"$@"
