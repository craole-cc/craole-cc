#!/usr/bin/env bash
# ───────────────────────────────────────────────────────────────────────────────
# roadmap-issues.sh — import documentation/roadmap/ into GitHub Issues
#
# Each `phase-N.md` is a parent issue carrying its milestone; each
# `phase-N-*.md` is a sub-issue attached to that parent, labelled from its own
# front matter. The definitions under `documentation/roadmap/` stay the source of
# truth — this script is the bridge to the tracker, not a second copy of it.
#
# Idempotent: issues are matched on their exact title, so a second run attaches
# what is missing and creates nothing that already exists. `--dry-run` prints the
# plan and touches nothing. Pass `--refresh-docs` to also rewrite the index table
# in documentation/ROADMAP.md between its `roadmap:index` markers.
#
# Requires `gh`, authenticated with write access to issues:
#   gh auth status
#
# Usage:
#   scripts/roadmap-issues.sh --dry-run
#   scripts/roadmap-issues.sh
#   scripts/roadmap-issues.sh --refresh-docs
# ───────────────────────────────────────────────────────────────────────────────
set -euo pipefail

REPO="${REPO:-craole-cc/craole-cc}"
DRY_RUN=0
REFRESH_DOCS=0

for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    --refresh-docs) REFRESH_DOCS=1 ;;
    -h | --help)
      sed -n '2,25p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
roadmap="$root/documentation/roadmap"
index="$root/documentation/ROADMAP.md"

declare -A NUM=()  # roadmap id -> issue number
declare -A DBID=() # roadmap id -> issue database id (for the sub-issue API)

log() { printf '  %s\n' "$*" >&2; }
say() { printf '%s\n' "$*" >&2; }

# front matter: the first `key:` inside the leading `---` block
fm() {
  awk -v key="$2" '
    /^---$/ { block++; next }
    block == 1 && index($0, key ":") == 1 {
      sub("^" key ":[ ]*", "")
      print
      exit
    }
  ' "$1"
}

# body: everything after the closing `---`
body() {
  awk '/^---$/ { block++; next } block >= 2 { print }' "$1"
}

existing() {
  gh api --paginate "repos/$REPO/issues?state=all&per_page=100" \
    --jq '.[] | select(has("pull_request") | not) | "\(.number)\t\(.id)\t\(.title)"'
}

# ensure_issue <id> <file> <milestone-number> <parent-id>
ensure_issue() {
  local id="$1" file="$2" milestone="$3" parent_id="${4:-}"
  local title labels parent_line="" found number dbid resp

  title="$(fm "$file" title)"
  labels="$(fm "$file" labels)"

  if [[ -n "$parent_id" ]]; then
    parent_line="Part of #${NUM[$parent_id]} ($(fm "$roadmap/$parent_id.md" title))."
  fi

  found="$(awk -F'\t' -v want="$title" '$3 == want { print $1 "\t" $2; exit }' <<<"$EXISTING")"
  if [[ -n "$found" ]]; then
    IFS=$'\t' read -r number dbid <<<"$found"
    NUM[$id]="$number"
    DBID[$id]="$dbid"
    log "exists  #$number  $title"
    return
  fi

  if [[ "$DRY_RUN" -eq 1 ]]; then
    NUM[$id]="dry-$id"
    log "create  $title  [milestone $milestone]  [${labels}]"
    return
  fi

  local bodyfile
  bodyfile="$(mktemp)"
  {
    [[ -n "$parent_line" ]] && printf '%s\n\n' "$parent_line"
    body "$file"
  } >"$bodyfile"

  local -a args=(-X POST "repos/$REPO/issues" -f "title=$title" -F "body=@$bodyfile")
  [[ -n "$milestone" ]] && args+=(-F "milestone=$milestone")
  local label
  IFS=',' read -r -a label_list <<<"$labels"
  for label in "${label_list[@]}"; do
    label="${label# }"
    [[ -n "$label" ]] && args+=(-f "labels[]=$label")
  done

  resp="$(gh api "${args[@]}" --template '{{.number}} {{.id}}')"
  rm -f "$bodyfile"
  read -r number dbid <<<"$resp"
  NUM[$id]="$number"
  DBID[$id]="$dbid"
  log "created #$number  $title"
}

attach() { # attach <parent-id> <child-id>
  local parent="${NUM[$1]}" child="${NUM[$2]:-}" dbid="${DBID[$2]:-}" title current
  title="$(fm "$roadmap/$2.md" title)"

  if [[ "$DRY_RUN" -eq 1 ]]; then
    log "attach  $title  ->  parent $1"
    return
  fi

  # Ask the child who its parent is. The API answers 422 for a duplicate, and treating that as
  # a failure made a second run look broken when it had done exactly the right thing.
  current="$(gh api "repos/$REPO/issues/$child/parent" --jq .number 2>/dev/null || true)"
  if [[ "$current" == "$parent" ]]; then
    log "linked  $title  ->  #$parent"
    return
  fi
  if [[ -n "$current" ]]; then
    say "WARN: $title is already a sub-issue of #$current, not #$parent; left where it is."
    return
  fi

  if gh api -X POST "repos/$REPO/issues/$parent/sub_issues" \
    -F "sub_issue_id=$dbid" >/dev/null; then
    log "attached $title -> #$parent"
  else
    say "WARN: could not attach $title to #$parent; its body links the parent instead."
  fi
}

harvest_table() {
  local id milestone parent count rows="" open
  for id in phase-1 phase-2 phase-3; do
    [[ -f "$roadmap/$id.md" ]] || continue
    milestone="$(fm "$roadmap/$id.md" milestone)"
    parent="${NUM[$id]}"
    count=0
    for child in "${SUBS[@]}"; do
      [[ "$(fm "$roadmap/$child.md" parent)" == "$id" ]] || continue
      open="$(gh api "repos/$REPO/issues/${NUM[$child]}" --jq .state 2>/dev/null || echo open)"
      [[ "$open" == "open" ]] && count=$((count + 1))
    done
    rows+="| $(fm "$roadmap/$id.md" title) | [#$milestone](https://github.com/$REPO/milestone/$milestone) | [#$parent](https://github.com/$REPO/issues/$parent) | $count |"$'\n'
  done

  awk -v table="$rows" '
    /<!-- roadmap:index:begin -->/ { print; printf "| Phase | Milestone | Parent issue | Open sub-issues |\n| --- | --- | --- | --- |\n%s", table; skip = 1; next }
    /<!-- roadmap:index:end -->/ { skip = 0 }
    !skip
  ' "$index" >"$index.tmp"
  mv "$index.tmp" "$index"
}

# ── plan ─────────────────────────────────────────────────────────────────────
[[ -d "$roadmap" ]] || { say "no roadmap directory at $roadmap"; exit 1; }

PARENTS=()
SUBS=()
while IFS= read -r file; do
  case "$(fm "$file" kind)" in
    parent) PARENTS+=("$(basename "$file" .md)") ;;
    sub) SUBS+=("$(basename "$file" .md)") ;;
  esac
done < <(find "$roadmap" -name 'phase-*.md' | sort)

# parents first, then sub-issues in (parent, order) order
mapfile -t SUBS < <(
  for s in "${SUBS[@]}"; do
    printf '%s\t%s\t%s\n' "$(fm "$roadmap/$s.md" parent)" "$(printf '%04d' "$(fm "$roadmap/$s.md" order)")" "$s"
  done | sort | cut -f3
)

suffix=""; [[ "$DRY_RUN" -eq 1 ]] && suffix="  (dry run)"
say "roadmap: ${#PARENTS[@]} parents, ${#SUBS[@]} sub-issues$suffix"
EXISTING="$(existing)"

for id in "${PARENTS[@]}"; do
  ensure_issue "$id" "$roadmap/$id.md" "$(fm "$roadmap/$id.md" milestone)"
done

for id in "${SUBS[@]}"; do
  pid="$(fm "$roadmap/$id.md" parent)"
  [[ -n "${NUM[$pid]:-}" ]] || { say "WARN: $id names parent $pid, which was not imported"; continue; }
  ensure_issue "$id" "$roadmap/$id.md" "$(fm "$roadmap/$pid.md" milestone)" "$pid"
  attach "$pid" "$id"
done

if [[ "$REFRESH_DOCS" -eq 1 && "$DRY_RUN" -eq 0 ]]; then
  harvest_table
  say "refreshed $index"
fi

say "done: ${#PARENTS[@]} parents, ${#SUBS[@]} sub-issues"
