#!/usr/bin/env bash
set -euo pipefail

WORKFLOW="${1:?workflow file name}"
VERSION="${CYT_RELEASE_VERSION:?}"
TAG="v${VERSION}"
MAX="${WAIT_SIBLING_MAX_ATTEMPTS:-90}"
SLEEP="${WAIT_SIBLING_SLEEP_SECS:-20}"

JQ_LATEST_RUN="$(
	cat <<'EOF'
([.[] | select(.headBranch == $tag or (.displayTitle | test($tag)))]
| sort_by(.createdAt) | reverse | .[0])
// ([.[] | select(.event == "workflow_run")]
| sort_by(.createdAt) | reverse | .[0])
// empty
EOF
)"
readonly JQ_LATEST_RUN

latest_run() {
	gh run list \
		--workflow="$WORKFLOW" \
		--limit 20 \
		--json databaseId,status,conclusion,headBranch,displayTitle,createdAt,event \
		--jq --arg tag "$TAG" "$JQ_LATEST_RUN"
}

attempt=0
while ((attempt < MAX)); do
	attempt=$((attempt + 1))
	run_json="$(latest_run || true)"
	if [[ -z "$run_json" || "$run_json" == "null" ]]; then
		sleep "$SLEEP"
		continue
	fi
	status="$(printf '%s' "$run_json" | jq -r '.status')"
	conclusion="$(printf '%s' "$run_json" | jq -r '.conclusion // empty')"
	run_id="$(printf '%s' "$run_json" | jq -r '.databaseId')"
	if [[ "$status" == "completed" && "$conclusion" == "success" ]]; then
		echo "${WORKFLOW} run ${run_id} succeeded for ${TAG}"
		exit 0
	fi
	if [[ "$status" == "completed" && -n "$conclusion" && "$conclusion" != "success" ]]; then
		echo "::error::${WORKFLOW} run ${run_id} for ${TAG}: ${conclusion}" >&2
		exit 1
	fi
	sleep "$SLEEP"
done

echo "::error::Timed out after ${MAX} attempts waiting for ${WORKFLOW} (${TAG})" >&2
exit 1
