#!/usr/bin/env bash
# Bump versions, commit, push, tag, and open a GitHub Release.
#
# Usage:
#   ./scripts/publish/publish-git.sh v1.0.1
#   ./scripts/publish/publish-git.sh bump-patch
#   ./scripts/publish/publish-git.sh --skip-tests bump-patch
#   ./scripts/publish/publish-git.sh --skip-tests --skip-hooks bump-patch
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/publish/lib/common.sh
source "${SCRIPT_DIR}/lib/common.sh"
# shellcheck source=scripts/lib/shorten-paths.sh
source "${SCRIPT_DIR}/../lib/shorten-paths.sh"

ROOT="$(publish_root "${SCRIPT_DIR}")"
export SHORTEN_ROOT="${ROOT}"

usage() {
	cat <<EOF
Usage: $(basename "$0") [--skip-tests] [--skip-hooks] TAG | bump-patch | bump-minor | bump-major

Pre-publish gate (default): task ci (cargo + SDK smoke tests).

Tag push triggers GitHub Actions (see .github/workflows/):
  publish-crates.yml   -> crates.io (cyt-tool-compressor)
  publish-c-ffi.yml    -> GitHub Release C FFI assets + sdk/go/vX.Y.Z tag
  publish-pypi.yml     -> PyPI (cyt-tool-compressor)
  publish-npm.yml      -> npm (cyt-tool-compressor)
  e2e-published-sdk.yml -> after crates publish (registry + Go/C release tests)
EOF
}

validate_tag() {
	local tag="$1"
	if [[ ! "${tag}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
		echo "error: invalid tag (expected vX.Y.Z): ${tag}" >&2
		exit 1
	fi
}

version_files() {
	cat <<EOF
${ROOT}/Cargo.toml
${ROOT}/Cargo.lock
${ROOT}/pyproject.toml
${ROOT}/uv.lock
${ROOT}/sdk/python/pyproject.toml
${ROOT}/sdk/typescript/package.json
${ROOT}/sdk/c/CMakeLists.txt
EOF
	if [[ -f "${ROOT}/sdk/typescript/package-lock.json" ]]; then
		echo "${ROOT}/sdk/typescript/package-lock.json"
	fi
}

stage_version_files() {
	local file
	mapfile -t files < <(version_files)
	for file in "${files[@]}"; do
		[[ -f "${file}" ]] || continue
		git add -- "${file}"
	done
}

semver_tag_pattern='^v[0-9]+\.[0-9]+\.[0-9]+$'

collect_version_tags() {
	git fetch origin --tags --quiet 2>/dev/null || true
	git tag -l 'v[0-9]*.[0-9]*.[0-9]*' | grep -E "${semver_tag_pattern}" || true
	if command -v gh >/dev/null 2>&1; then
		gh release list --limit 1000 --json tagName --jq '.[].tagName' |
			grep -E "${semver_tag_pattern}" || true
	fi
}

latest_version_tag() {
	local -a versions=()
	mapfile -t versions < <(collect_version_tags | sort -uV)
	if ((${#versions[@]} == 0)); then
		echo "error: no vMAJOR.MINOR.PATCH tags found; pass an explicit tag" >&2
		exit 1
	fi
	printf '%s\n' "${versions[-1]}"
}

resolve_bump_tag() {
	local bump_kind="$1"
	local latest major minor patch semver
	latest="$(latest_version_tag)"
	semver="${latest#v}"
	IFS='.' read -r major minor patch <<<"${semver}"
	case "${bump_kind}" in
	bump-patch) patch=$((patch + 1)) ;;
	bump-minor)
		minor=$((minor + 1))
		patch=0
		;;
	bump-major)
		major=$((major + 1))
		minor=0
		patch=0
		;;
	*)
		echo "error: unknown bump kind: ${bump_kind}" >&2
		exit 1
		;;
	esac
	printf 'v%s.%s.%s\n' "${major}" "${minor}" "${patch}"
}

previous_tag() {
	local tag="$1"
	git tag -l 'v[0-9]*.[0-9]*.[0-9]*' --sort=-version:refname |
		while read -r candidate; do
			if [[ "${candidate}" != "${tag}" ]]; then
				printf '%s\n' "${candidate}"
				return 0
			fi
		done
}

release_notes() {
	local tag="$1"
	local prev_tag repo
	prev_tag="$(previous_tag "${tag}")"
	require_command gh
	repo="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"
	if [[ -n "${prev_tag}" ]]; then
		printf '**Full Changelog**: https://github.com/%s/compare/%s...%s\n' \
			"${repo}" "${prev_tag}" "${tag}"
	else
		printf 'Release %s\n' "${tag}"
	fi
}

PUBLISH_SKIP_TESTS=0
PUBLISH_SKIP_HOOKS=0
PUBLISH_ARGS=()
while (($#)); do
	case "$1" in
	--skip-tests) PUBLISH_SKIP_TESTS=1 ;;
	--skip-hooks) PUBLISH_SKIP_HOOKS=1 ;;
	-h | --help)
		usage
		exit 0
		;;
	-*)
		echo "error: unknown option: $1" >&2
		usage >&2
		exit 1
		;;
	*) PUBLISH_ARGS+=("$1") ;;
	esac
	shift
done

if ((${#PUBLISH_ARGS[@]} != 1)); then
	usage >&2
	exit 1
fi

require_command git
require_command gh

arg="${PUBLISH_ARGS[0]}"
case "${arg}" in
bump-patch | bump-minor | bump-major)
	tag="$(resolve_bump_tag "${arg}")"
	echo "${arg} resolved next tag: ${tag}"
	;;
*) tag="${arg}" ;;
esac

validate_tag "${tag}"
semver="${tag#v}"

cd "${ROOT}"
branch="$(git branch --show-current)"
if [[ -z "${branch}" ]]; then
	echo "error: detached HEAD; checkout a branch before publishing" >&2
	exit 1
fi

if [[ ${PUBLISH_SKIP_TESTS} != 1 && ${CYT_TC_PUBLISH_SKIP_TESTS:-} != 1 ]]; then
	echo "Running pre-publish gate (task ci)..."
	require_command task
	task ci
fi

"${SCRIPT_DIR}/sync-version.sh" "${semver}"

stage_version_files
if git diff --cached --quiet; then
	echo "version manifests already at ${semver}; skipping commit"
else
	if [[ ${PUBLISH_SKIP_HOOKS} == 1 || ${CYT_TC_PUBLISH_SKIP_HOOKS:-} == 1 ]]; then
		git commit --no-verify -m "version bump to ${tag}"
	else
		git commit -m "version bump to ${tag}"
	fi
fi

git push origin HEAD

git tag -f "${tag}"
git push -f origin "${tag}"

notes="$(release_notes "${tag}")"
if gh release view "${tag}" >/dev/null 2>&1; then
	gh release delete "${tag}" -y
fi
gh release create "${tag}" \
	--title "${tag}" \
	--notes "${notes}" \
	--prerelease

cat <<EOF | shorten_paths
published ${tag}:
  branch: ${branch}
  commit: $(git rev-parse --short HEAD)
  release: https://github.com/$(gh repo view --json nameWithOwner --jq .nameWithOwner)/releases/tag/${tag}
EOF
