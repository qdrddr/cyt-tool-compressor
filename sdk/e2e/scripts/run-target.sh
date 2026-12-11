#!/usr/bin/env bash
# Usage: CYT_RELEASE_VERSION=x.y.z ./run-target.sh <rust|python|typescript|go|c>
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${1:-}"

if [[ -z "$TARGET" ]]; then
	echo "usage: CYT_RELEASE_VERSION=x.y.z $0 <rust|python|typescript|go|c>" >&2
	exit 1
fi

maybe_wait() {
	if [[ "${SKIP_REGISTRY_WAIT:-}" == "1" ]]; then
		return 0
	fi
	"${ROOT}/scripts/wait-registry.sh" "$2"
}

export_native_lib_path() {
	local staging="${CYT_E2E_STAGING:?}"
	local triplet="${CYT_RUST_TARGET:-$("${ROOT}/scripts/host-rust-target.sh")}"
	local lib_dir="${staging}/target/${triplet}/release"
	local native_dir="${staging}/sdk/go/native/${triplet}"
	case "$triplet" in
	*-apple-darwin) export DYLD_LIBRARY_PATH="${lib_dir}:${native_dir}:${DYLD_LIBRARY_PATH:-}" ;;
	*-pc-windows-msvc) export PATH="${lib_dir}:${native_dir}:${PATH}" ;;
	*) export LD_LIBRARY_PATH="${lib_dir}:${native_dir}:${LD_LIBRARY_PATH:-}" ;;
	esac
}

prepare_go_c() {
	CYT_E2E_STAGING="$("${ROOT}/scripts/prepare-release-checkout.sh")"
	export CYT_E2E_STAGING
	"${ROOT}/scripts/render-manifests.sh"
	"${ROOT}/scripts/ensure-release-native.sh"
}

case "$TARGET" in
rust)
	maybe_wait crate crate
	(cd "${ROOT}/rust" && cargo test)
	;;
python)
	maybe_wait pypi pypi
	(cd "${ROOT}/python" && uv sync --group test && uv run pytest)
	;;
typescript)
	maybe_wait npm npm
	(cd "${ROOT}/typescript" && npm install && npm test)
	;;
go)
	maybe_wait tag tag
	maybe_wait assets release-assets
	prepare_go_c
	export_native_lib_path
	(cd "${ROOT}/go" && CGO_ENABLED=1 go test ./...)
	;;
c)
	maybe_wait tag tag
	maybe_wait assets release-assets
	prepare_go_c
	C_SDK="${CYT_E2E_STAGING}/sdk/c"
	export CARGO_TARGET_DIR="${CYT_E2E_STAGING}/target"
	cmake -S "${C_SDK}" -B "${C_SDK}/build" -DCMAKE_BUILD_TYPE=Release \
		-DCYT_TC_RUST_TARGET="${CYT_RUST_TARGET:-$("${ROOT}/scripts/host-rust-target.sh")}"
	cmake --build "${C_SDK}/build"
	export_native_lib_path
	ctest --test-dir "${C_SDK}/build" --output-on-failure
	;;
*)
	echo "unknown target: ${TARGET}" >&2
	exit 1
	;;
esac
