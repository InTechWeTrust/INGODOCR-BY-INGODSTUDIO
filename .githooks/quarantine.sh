# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Reads paths on stdin; fails if any is on the quarantine list (.quarantine at the repository root).
quarantine_check() {
  local what="$1" root list p f
  local -a pats=() bad=()
  root="$(git rev-parse --show-toplevel)"
  list="$root/.quarantine"
  [ -f "$list" ] || return 0
  while IFS= read -r p || [ -n "$p" ]; do
    p="${p%$'\r'}"
    [[ -z "$p" || "$p" == \#* ]] && continue
    [[ "$p" == */ ]] && p="$p*"
    pats+=("$p")
  done < "$list"
  shopt -s nocasematch
  while IFS= read -r f; do
    [ -z "$f" ] && continue
    for p in "${pats[@]}"; do
      # shellcheck disable=SC2053 # the pattern is a glob on purpose
      if [[ "$f" == $p ]]; then bad+=("$f"); break; fi
    done
  done
  shopt -u nocasematch
  if ((${#bad[@]})); then
    printf '\n[quarantine] %s refused: these files are on the quarantine list (.quarantine)\n' "$what" >&2
    printf 'and must never go into git or onto GitHub:\n' >&2
    printf '  %s\n' "${bad[@]}" | sort -u >&2
    return 1
  fi
}

# The machine-wide hook of the same name (secret scan, machine guard), from the global core.hooksPath.
global_hook() {
  local dir
  dir="$(git config --global core.hooksPath 2>/dev/null || true)"
  [ -n "$dir" ] && [ -f "$dir/$1" ] && printf '%s' "$dir/$1"
}
