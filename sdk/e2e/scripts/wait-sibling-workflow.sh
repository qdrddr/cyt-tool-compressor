#!/usr/bin/env bash
set -euo pipefail

WORKFLOW="${1:?workflow file name}"
VERSION="${CYT_RELEASE_VERSION:?}"
TAG="v${VERSION}"
MAX="${WAIT_SIBLING_MAX_ATTEMPTS:-90}"
SLEEP="${WAIT_SIBLING_SLEEP_SECS:-20}"

JQ_LATEST_RUN="$(
	cat <<'EOF'
[.[] | select(
  .headBranch == $tag
  or (.displayTitle | test($tag))
  or ($sha != "" and .headSha == $sha)
)]
| sort_by(.createdAt) | reverse | .[0] // empty
EOF
)"
readonly JQ_LATEST_RUN

release_sha() {
	if git rev-parse --verify -q "${TAG}^{commit}" >/dev/null 2>&1; then
		git rev-parse "${TAG}^{commit}"
		return 0
	fi
	git ls-remote origin "refs/tags/${TAG}" 2>/dev/null | awk 'NR==1 { print $1; exit }'
}

latest_run() {
	local sha
	sha="$(release_sha || true)"
	gh run list \
		--workflow="$WORKFLOW" \
		--limit 30 \
		--json databaseId,status,conclusion,headBranch,headSha,displayTitle,createdAt,event |
		jq --arg tag "$TAG" --arg sha "$sha" "$JQ_LATEST_RUN"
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
