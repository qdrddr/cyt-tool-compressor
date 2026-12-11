#!/usr/bin/env bash
# Clone release tag for Go/C E2E (not the workflow checkout tree).
set -euo pipefail

VERSION="${CYT_RELEASE_VERSION:?set CYT_RELEASE_VERSION}"
TAG="v${VERSION}"
REPO="${CYT_E2E_GIT_REPO:-https://github.com/qdrddr/cyt-tool-compressor.git}"

default_staging() {
	local base="${TMPDIR:-/tmp}"
	printf '%s/cyt-tool-compressor-e2e-%s' "${base%/}" "$VERSION"
}

STAGING="${CYT_E2E_STAGING:-$(default_staging)}"

if [[ -f "${STAGING}/sdk/go/go.mod" && -f "${STAGING}/Cargo.toml" ]]; then
	echo "Reusing release checkout CYT_E2E_STAGING=${STAGING}" >&2
	printf '%s\n' "$STAGING"
	exit 0
fi

echo "Fetching ${TAG} into ${STAGING}" >&2
rm -rf "$STAGING"
git clone --depth 1 --branch "$TAG" "$REPO" "$STAGING"

if [[ ! -f "${STAGING}/sdk/go/go.mod" ]]; then
	echo "::error::release checkout missing sdk/go/go.mod (${TAG})" >&2
	exit 1
fi

echo "Prepared CYT_E2E_STAGING=${STAGING}" >&2
printf '%s\n' "$STAGING"
