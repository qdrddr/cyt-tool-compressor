#!/usr/bin/env bash
# Shared helpers for scripts/publish/*.sh (source, do not execute).
set -euo pipefail

publish_root() {
	local script_dir="$1"
	cd "${script_dir}/../.." && pwd -P
}

require_command() {
	local cmd="$1"
	if ! command -v "${cmd}" >/dev/null 2>&1; then
		echo "error: required command not found: ${cmd}" >&2
		exit 1
	fi
}

read_crate_version() {
	local root="$1"
	grep -E '^version[[:space:]]*=' "${root}/cyt-tool-compressor/Cargo.toml" |
		head -1 |
		sed -E 's/^version[[:space:]]*=[[:space:]]*"(.*)".*/\1/'
}

read_sdk_python_version() {
	local root="$1"
	grep -E '^version[[:space:]]*=' "${root}/sdk/python/pyproject.toml" |
		head -1 |
		sed -E 's/^version[[:space:]]*=[[:space:]]*"(.*)".*/\1/'
}

read_npm_version() {
	local root="$1"
	grep -E '^  "version": "' "${root}/sdk/typescript/package.json" |
		head -1 |
		sed -E 's/^  "version": "(.*)",/\1/'
}

assert_versions_aligned() {
	local root="$1"
	local crate sdk npm
	crate="$(read_crate_version "${root}")"
	sdk="$(read_sdk_python_version "${root}")"
	npm="$(read_npm_version "${root}")"
	if [[ "${crate}" != "${sdk}" || "${sdk}" != "${npm}" ]]; then
		printf 'error: version mismatch crate=%s sdk/python=%s npm=%s\n' \
			"${crate}" "${sdk}" "${npm}" >&2
		exit 1
	fi
	printf '%s\n' "${crate}"
}
