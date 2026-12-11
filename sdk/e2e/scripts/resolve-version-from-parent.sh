#!/usr/bin/env bash
# Resolve CYT_TC_RELEASE_VERSION from publish-crates workflow artifact.
set -euo pipefail

EVENT_NAME="${GITHUB_EVENT_NAME:?}"
INPUT_VERSION="${INPUT_VERSION:-}"
PARENT_RUN_ID="${PARENT_RUN_ID:-}"
ARTIFACT_NAME="${ARTIFACT_NAME:-cyt-tool-compressor-release-version}"

VERSION=""
if [[ "$EVENT_NAME" == "workflow_dispatch" ]]; then
	if [[ -n "$INPUT_VERSION" ]]; then
		VERSION="$INPUT_VERSION"
	fi
elif [[ "$EVENT_NAME" == "workflow_run" ]]; then
	if [[ -z "$PARENT_RUN_ID" ]]; then
		echo "::error::workflow_run missing parent run id" >&2
		exit 1
	fi
	require_gh() { command -v gh >/dev/null 2>&1 || {
		echo "error: gh required" >&2
		exit 1
	}; }
	require_gh
	tmp="$(mktemp -d)"
	trap 'rm -rf "${tmp}"' EXIT
	gh run download "${PARENT_RUN_ID}" \
		--repo "${GITHUB_REPOSITORY}" \
		--name "${ARTIFACT_NAME}" \
		-D "${tmp}"
	VERSION="$(tr -d '\r\n' <"${tmp}/cyt-tool-compressor-release-version.txt")"
	if [[ -z "$VERSION" ]]; then
		echo "::error::${ARTIFACT_NAME} artifact was empty" >&2
		exit 1
	fi
fi

if [[ -n "$VERSION" && ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
	echo "::error::invalid release version (expected X.Y.Z): ${VERSION}" >&2
	exit 1
fi

{
	echo "version=${VERSION}"
} >>"${GITHUB_OUTPUT:?}"

if [[ -n "$VERSION" ]]; then
	echo "CYT_RELEASE_VERSION=${VERSION}"
fi
