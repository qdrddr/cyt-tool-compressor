#!/usr/bin/env bash
# Build a MinGW-compatible libcyt_tool_compressor.a import library from MSVC DLL.
set -euo pipefail

usage() {
	cat <<'EOF'
Usage: prepare-windows-cgo.sh LIB_DIR [NATIVE_DIR]

Generate libcyt_tool_compressor.a beside cyt_tool_compressor.dll for Go cgo.
If NATIVE_DIR is set, also copy the .a to sdk/go/native/<triplet>/.
EOF
}

die() {
	echo "error: $*" >&2
	exit 1
}

require_cmd() {
	command -v "$1" >/dev/null 2>&1 || die "missing required command: $1"
}

lib_dir="${1:-}"
native_dir="${2:-}"

if [[ -z "$lib_dir" || "$1" == "-h" || "$1" == "--help" ]]; then
	usage
	exit 0
fi

dll="${lib_dir}/cyt_tool_compressor.dll"
import_a="${lib_dir}/libcyt_tool_compressor.a"

[[ -f "$dll" ]] || die "expected DLL missing: $dll"

if [[ -f "$import_a" && ! "$dll" -nt "$import_a" ]]; then
	if [[ -n "$native_dir" ]]; then
		mkdir -p "$native_dir"
		cp -f "$import_a" "${native_dir}/libcyt_tool_compressor.a"
	fi
	exit 0
fi

require_cmd gendef
require_cmd dlltool

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

cp "$dll" "${tmpdir}/cyt_tool_compressor.dll"
(
	cd "$tmpdir"
	gendef cyt_tool_compressor.dll
	dlltool --input-def cyt_tool_compressor.def --dllname cyt_tool_compressor.dll --output-lib libcyt_tool_compressor.a
)

cp "${tmpdir}/libcyt_tool_compressor.a" "$import_a"
if [[ -n "$native_dir" ]]; then
	mkdir -p "$native_dir"
	cp -f "$import_a" "${native_dir}/libcyt_tool_compressor.a"
fi

echo "==> prepared MinGW import library: ${import_a}"
