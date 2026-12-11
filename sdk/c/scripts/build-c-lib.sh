#!/usr/bin/env bash
# shellcheck shell=bash
# Build libcyt_tool_compressor for c and go (CMake, CI, GitHub Release).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
INCLUDE_DIR="${REPO_ROOT}/sdk/c/include"
HEADER_NAME="cyt_tool_compressor.h"

# shellcheck disable=SC1091
source "${REPO_ROOT}/scripts/lib/shorten-paths.sh"
export SHORTEN_ROOT="${REPO_ROOT}"

SUPPORTED_TARGETS=(
	x86_64-unknown-linux-gnu
	aarch64-unknown-linux-gnu
	x86_64-apple-darwin
	aarch64-apple-darwin
	x86_64-pc-windows-msvc
	aarch64-pc-windows-msvc
)

PROFILE="${CYT_TC_LIB_PROFILE:-${CYT_C_LIB_PROFILE:-release}}"
SYNC_HEADER=1
PRINT_ONLY=0
BUILD_ALL=0
PACKAGE_DIR=""
TARGET=""

usage() {
	cat <<'EOF'
Usage: build-c-lib.sh [OPTIONS]

Build the cyt-tool-compressor C library (ffi feature) for c and go.

Options:
  --target TRIPLET     Rust target triplet (default: host)
  --all                Build all supported triplets
  --release            Release profile (default)
  --debug              Debug profile
  --sync-header        Copy header to sdk/c/include (default)
  --no-sync-header     Skip header copy
  --package DIR        Copy libs and header into DIR (for CI)
  --print-artifacts    Print artifact paths and exit
  -h, --help           Show this help

Environment:
  CARGO_TARGET_DIR     Override Cargo output directory
  CYT_TC_LIB_PROFILE   release or debug
  CYT_TC_WRITE_HEADER  1 to refresh checked-in header (default in CI)
EOF
}

die() {
	echo "error: $*" >&2
	exit 1
}

info() {
	echo "==> $*"
}

require_cmd() {
	command -v "$1" >/dev/null 2>&1 || die "missing required command: $1"
}

host_target() {
	rustc -vV | sed -n 's/^host: //p'
}

is_supported_target() {
	local t="$1"
	local x
	for x in "${SUPPORTED_TARGETS[@]}"; do
		[[ "$x" == "$t" ]] && return 0
	done
	return 1
}

cargo_target_dir() {
	if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
		echo "${CARGO_TARGET_DIR}"
	else
		echo "${REPO_ROOT}/target"
	fi
}

artifact_paths_shared() {
	local triplet="$1"
	local prof="$2"
	local base
	base="$(cargo_target_dir)/${triplet}/${prof}"

	case "${triplet}" in
	*-pc-windows-msvc)
		echo "${base}/cyt_tool_compressor.dll"
		echo "${base}/cyt_tool_compressor.dll.lib"
		;;
	*-apple-darwin)
		echo "${base}/libcyt_tool_compressor.dylib"
		;;
	*)
		echo "${base}/libcyt_tool_compressor.so"
		;;
	esac
}

artifact_paths_static() {
	local triplet="$1"
	local prof="$2"
	local base
	base="$(cargo_target_dir)/${triplet}/${prof}"

	case "${triplet}" in
	*-pc-windows-msvc)
		echo "${base}/cyt_tool_compressor.lib"
		;;
	*)
		echo "${base}/libcyt_tool_compressor.a"
		;;
	esac
}

artifact_paths() {
	local triplet="$1"
	local prof="$2"
	artifact_paths_shared "$triplet" "$prof"
	artifact_paths_static "$triplet" "$prof"
}

package_artifacts() {
	local triplet="$1"
	local prof="$2"
	local dest="$3"
	local path

	mkdir -p "$dest"
	while IFS= read -r path; do
		[[ -f "$path" ]] || die "expected artifact missing: $path"
		cp -f "$path" "${dest}/$(basename "$path")"
	done < <(artifact_paths "$triplet" "$prof")

	if [[ "$triplet" == *-pc-windows-msvc ]]; then
		local mingw_lib dll
		mingw_lib="$(cargo_target_dir)/${triplet}/${prof}/libcyt_tool_compressor.a"
		dll="$(cargo_target_dir)/${triplet}/${prof}/cyt_tool_compressor.dll"
		if [[ -f "$mingw_lib" && ! "$dll" -nt "$mingw_lib" ]]; then
			cp -f "$mingw_lib" "${dest}/libcyt_tool_compressor.a"
		fi
	fi

	local header="${INCLUDE_DIR}/${HEADER_NAME}"
	[[ -f "$header" ]] || header="${REPO_ROOT}/${HEADER_NAME}"
	[[ -f "$header" ]] || die "header not found for packaging: $header"
	cp -f "$header" "${dest}/${HEADER_NAME}"
	info "packaged artifacts -> ${dest}"
}

sync_header() {
	local src="${REPO_ROOT}/${HEADER_NAME}"
	[[ -f "$src" ]] || die "header not found (build ffi crate first): $src"
	mkdir -p "${INCLUDE_DIR}"
	cp "$src" "${INCLUDE_DIR}/${HEADER_NAME}"
	info "synced header -> ${INCLUDE_DIR}/${HEADER_NAME}"
}

hide_coreutils_link() {
	[[ "$1" == *-pc-windows-msvc ]] || return 0
	[[ -n "${VCINSTALLDIR:-}" ]] || return 0
	if link --version 2>/dev/null | grep -qi coreutils; then
		info "PATH link.exe is coreutils; letting rustc locate the MSVC linker"
		unset VCINSTALLDIR
	fi
}

build_one() {
	local triplet="$1"
	local prof="$2"

	is_supported_target "$triplet" || die "unsupported target: $triplet (see --help)"
	hide_coreutils_link "$triplet"

	local release_flag=()
	if [[ "$prof" == "release" ]]; then
		release_flag=(--release)
	fi

	info "rustup target add ${triplet} (if needed)"
	rustup target add "$triplet" >/dev/null 2>&1 || true

	info "cargo build -p cyt-tool-compressor --no-default-features --features ffi --target ${triplet} (${prof})"
	local saved_cargo_target_dir="${CARGO_TARGET_DIR:-}"
	export CARGO_TARGET_DIR="${REPO_ROOT}/target"
	export CYT_TC_WRITE_HEADER="${CYT_TC_WRITE_HEADER:-1}"
	cargo build -p cyt-tool-compressor --no-default-features --features ffi \
		--target "$triplet" "${release_flag[@]}" --locked

	if [[ "${triplet}" == *-apple-darwin ]]; then
		local release_dylib deps_dylib
		release_dylib="$(cargo_target_dir)/${triplet}/${prof}/libcyt_tool_compressor.dylib"
		deps_dylib="$(cargo_target_dir)/${triplet}/${prof}/deps/libcyt_tool_compressor.dylib"
		if [[ -f "$release_dylib" ]]; then
			mkdir -p "$(dirname "$deps_dylib")"
			cp -f "$release_dylib" "$deps_dylib"
		fi
	fi

	if [[ "$SYNC_HEADER" -eq 1 ]]; then
		sync_header
	fi

	info "artifacts for ${triplet}/${prof}:"
	local path
	while IFS= read -r path; do
		[[ -f "$path" ]] || die "expected artifact missing: $path"
		echo "  $path"
	done < <(artifact_paths "$triplet" "$prof")

	if [[ -n "$PACKAGE_DIR" ]]; then
		package_artifacts "$triplet" "$prof" "$PACKAGE_DIR"
	fi

	if [[ -n "${saved_cargo_target_dir}" ]]; then
		export CARGO_TARGET_DIR="${saved_cargo_target_dir}"
	else
		unset CARGO_TARGET_DIR
	fi
}

_cyt_build_c_lib_main() {
	while [[ $# -gt 0 ]]; do
		case "$1" in
		--target)
			[[ $# -ge 2 ]] || die "missing value for --target"
			TARGET="$2"
			shift 2
			;;
		--all)
			BUILD_ALL=1
			shift
			;;
		--release)
			PROFILE=release
			shift
			;;
		--debug)
			PROFILE=debug
			shift
			;;
		--sync-header)
			SYNC_HEADER=1
			shift
			;;
		--no-sync-header)
			SYNC_HEADER=0
			shift
			;;
		--print-artifacts)
			PRINT_ONLY=1
			shift
			;;
		--package)
			[[ $# -ge 2 ]] || die "missing value for --package"
			PACKAGE_DIR="$2"
			shift 2
			;;
		-h | --help)
			usage
			return 0
			;;
		*)
			die "unknown option: $1 (try --help)"
			;;
		esac
	done

	require_cmd cargo
	require_cmd rustup
	[[ -f "${REPO_ROOT}/Cargo.toml" ]] || die "not repo root: ${REPO_ROOT}"

	if [[ "$BUILD_ALL" -eq 1 && -n "$TARGET" ]]; then
		die "use either --all or --target, not both"
	fi

	if [[ -z "$TARGET" ]]; then
		TARGET="$(host_target)"
	fi

	if [[ "$PRINT_ONLY" -eq 1 ]]; then
		artifact_paths "$TARGET" "$PROFILE"
		echo "${INCLUDE_DIR}/${HEADER_NAME}"
		return 0
	fi

	if [[ "$BUILD_ALL" -eq 1 ]]; then
		for t in "${SUPPORTED_TARGETS[@]}"; do
			build_one "$t" "$PROFILE"
		done
	else
		build_one "$TARGET" "$PROFILE"
	fi
}

_build_log="$(mktemp)"
trap 'rm -f "${_build_log}"' EXIT
set +e
_cyt_build_c_lib_main "$@" >"${_build_log}" 2>&1
_build_rc=$?
set -e
shorten_paths <"${_build_log}"
exit "${_build_rc}"
