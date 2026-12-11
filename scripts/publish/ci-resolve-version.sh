#!/usr/bin/env bash
# Emit VERSION=semver for publish workflows (GitHub Actions).
set -euo pipefail

INPUT_VERSION="${INPUT_VERSION:-}"
PARENT_RUN_ID="${PARENT_RUN_ID:-}"
ARTIFACT_NAME="${ARTIFACT_NAME:-cyt-tool-compressor-release-version}"

version=""

if [[ -n "${INPUT_VERSION}" ]]; then
	version="${INPUT_VERSION}"
elif [[ -n "${PARENT_RUN_ID}" ]]; then
	require_gh() {
		command -v gh >/dev/null 2>&1 || {
			echo "error: gh CLI required" >&2
			exit 1
		}
	}
	require_gh
	export GH_TOKEN="${GH_TOKEN:-${GITHUB_TOKEN:-}}"
	if [[ -z "${GH_TOKEN}" ]]; then
		echo "error: set GH_TOKEN (in Actions: GH_TOKEN=\${{ github.token }})" >&2
		exit 1
	fi
	tmp="$(mktemp -d)"
	trap 'rm -rf "${tmp}"' EXIT
	gh run download "${PARENT_RUN_ID}" -n "${ARTIFACT_NAME}" -D "${tmp}"
	version="$(tr -d '[:space:]' <"${tmp}/cyt-tool-compressor-release-version.txt")"
else
	echo "error: set INPUT_VERSION or PARENT_RUN_ID" >&2
	exit 1
fi

if [[ ! "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
	echo "error: invalid resolved version: ${version}" >&2
	exit 1
fi

if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
	echo "version=${version}" >>"${GITHUB_OUTPUT}"
else
	echo "version=${version}"
fi
