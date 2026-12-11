#!/usr/bin/env bash
# Download C FFI tarballs from GitHub Release into staging for Go/C E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STAGING="${CYT_E2E_STAGING:?run prepare-release-checkout.sh first}"
VERSION="${CYT_RELEASE_VERSION:?set CYT_RELEASE_VERSION}"
TRIPLET="${CYT_RUST_TARGET:-$("${ROOT}/scripts/host-rust-target.sh")}"
SLUG="${CYT_E2E_GITHUB_REPO:-qdrddr/cyt-tool-compressor}"
TAG="v${VERSION}"
ARCHIVE="cyt-tool-compressor-ffi-${TRIPLET}.tar.gz"

native_dir="${STAGING}/sdk/go/native/${TRIPLET}"
target_dir="${STAGING}/target/${TRIPLET}/release"
mkdir -p "${native_dir}" "${target_dir}"

tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

echo "Downloading ${ARCHIVE} from ${TAG}" >&2
gh release download "${TAG}" -R "${SLUG}" -p "${ARCHIVE}" -D "${tmpdir}"
tar -xzf "${tmpdir}/${ARCHIVE}" -C "${native_dir}"

shopt -s nullglob
for artifact in "${native_dir}/"*; do
	[[ -f "$artifact" ]] || continue
	cp -f "$artifact" "${target_dir}/$(basename "$artifact")"
done
shopt -u nullglob

shared=""
case "${TRIPLET}" in
*-pc-windows-msvc) shared="${target_dir}/cyt_tool_compressor.dll" ;;
*-apple-darwin) shared="${target_dir}/libcyt_tool_compressor.dylib" ;;
*) shared="${target_dir}/libcyt_tool_compressor.so" ;;
esac
[[ -f "$shared" ]] || {
	echo "::error::missing shared library after extract: ${shared}" >&2
	exit 1
}

header_dst="${STAGING}/sdk/c/include/cyt_tool_compressor.h"
if [[ -f "${native_dir}/cyt_tool_compressor.h" ]]; then
	mkdir -p "$(dirname "$header_dst")"
	cp -f "${native_dir}/cyt_tool_compressor.h" "$header_dst"
fi

echo "Release native ready: ${native_dir} -> ${target_dir}" >&2
