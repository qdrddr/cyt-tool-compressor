#!/usr/bin/env bash
# shellcheck shell=bash
# Minimal lock helpers shared by scripts/pre-commit-hooks/prek-loop.sh.

if [[ -z "${CHUNK_WORKTREE_LIB_SOURCED:-}" ]]; then
	CHUNK_WORKTREE_LIB_SOURCED=1

	_cyt_lock_dir_is_stale() {
		local lock_dir="$1"
		local pid_file="${lock_dir}/pid"
		local holder_pid=""

		[[ -d "${lock_dir}" ]] || return 1

		if [[ -f "${pid_file}" ]]; then
			holder_pid="$(cat "${pid_file}" 2>/dev/null || true)"
			if [[ -n "${holder_pid}" ]] && kill -0 "${holder_pid}" 2>/dev/null; then
				return 1
			fi
			return 0
		fi

		find "${lock_dir}" -maxdepth 0 -mmin +10 2>/dev/null | grep -q .
	}

	_cyt_acquire_lock_dir() {
		local lock_dir="$1"
		local label="$2"
		local lock_wait=0
		local max_wait="${3:-1200}"
		local heartbeat_secs="${4:-0}"
		local holder_pid=""

		while ! mkdir "${lock_dir}" 2>/dev/null; do
			if _cyt_lock_dir_is_stale "${lock_dir}"; then
				rm -rf "${lock_dir}"
				continue
			fi
			if ((heartbeat_secs > 0)) && ((lock_wait == 0 || lock_wait % (heartbeat_secs * 20) == 0)); then
				holder_pid="$(cat "${lock_dir}/pid" 2>/dev/null || true)"
				if [[ -n ${holder_pid} ]] && kill -0 "${holder_pid}" 2>/dev/null; then
					echo "Waiting for ${label} lock (held by pid ${holder_pid}, still running). Stop it with: kill ${holder_pid}" >&2
				else
					echo "Waiting for ${label} lock (reclaiming stale lock for pid ${holder_pid:-unknown})..." >&2
				fi
			fi
			sleep 0.05
			lock_wait=$((lock_wait + 1))
			if ((lock_wait > max_wait)); then
				echo "error: timed out waiting for ${label} lock" >&2
				return 1
			fi
		done
		echo $$ >"${lock_dir}/pid"
		printf '%s\n' "${lock_dir}"
	}

	_cyt_release_lock_dir() {
		local lock_dir="${1:-}"
		[[ -n "${lock_dir}" ]] || return 0
		rm -rf "${lock_dir}" 2>/dev/null || true
	}
fi
