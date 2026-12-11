#!/usr/bin/env bash
# Wait until cyt-tool-compressor@VERSION is visible on crates.io.
set -euo pipefail

CRATE="${CYT_TC_CRATE:-cyt-tool-compressor}"
VERSION="${CYT_TC_RELEASE_VERSION:?set CYT_TC_RELEASE_VERSION}"

attempts="${CYT_TC_WAIT_ATTEMPTS:-30}"
sleep_s="${CYT_TC_WAIT_SLEEP:-10}"

url="https://crates.io/api/v1/crates/${CRATE}/${VERSION}"

for ((i = 1; i <= attempts; i++)); do
	if curl -fsSL "${url}" >/dev/null 2>&1; then
		echo "${CRATE} ${VERSION} is on crates.io"
		exit 0
	fi
	echo "waiting for ${CRATE} ${VERSION} on crates.io (${i}/${attempts})..."
	sleep "${sleep_s}"
done

echo "error: timed out waiting for ${url}" >&2
exit 1
