#!/usr/bin/env bash
# Creates one GitHub issue per `## ` section of docs/wave-issues.md.
#
# Each section must contain a `Complexity: <value>` and a `Type: <value>`
# line; they become the labels `complexity:<value>` and `type:<value>`.
# The heading is the issue title and the remaining text is the body.
#
# Idempotent: labels are created or updated with --force, and an issue whose
# exact title already exists (open or closed) is skipped.
#
# Usage:
#   bash scripts/create-issues.sh             # create the issues
#   DRY_RUN=1 bash scripts/create-issues.sh   # print what would be created
#
# Environment:
#   REPO     owner/name [rulebook78/rulebook-modules]
#   ISSUES   source file [docs/wave-issues.md]
# Requires an authenticated `gh` CLI unless DRY_RUN=1.
set -euo pipefail

REPO="${REPO:-rulebook78/rulebook-modules}"
cd "$(dirname "$0")/.."
ISSUES="${ISSUES:-docs/wave-issues.md}"
DRY_RUN="${DRY_RUN:-0}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Split the file into one directory per issue: title, labels, body.
awk -v dir="$work" '
  function flush() { if (n) close(body) }
  /^## / {
    flush(); n++
    base = sprintf("%s/%03d", dir, n)
    system("mkdir -p \"" base "\"")
    title = substr($0, 4); body = base "/body"
    printf "%s", title > (base "/title"); close(base "/title")
    printf "" > body
    next
  }
  !n { next }
  /^Complexity: *[a-z0-9-]+ *$/ { v = $2; print "complexity:" v >> (base "/labels"); close(base "/labels"); next }
  /^Type: *[a-z0-9-]+ *$/ { v = $2; print "type:" v >> (base "/labels"); close(base "/labels"); next }
  { print >> body }
  END { flush() }
' "$ISSUES"

label_color() {
  case "$1" in
    complexity:trivial) echo c2e0c6 ;;
    complexity:medium) echo fbca04 ;;
    complexity:high) echo d93f0b ;;
    *) echo 1d76db ;;
  esac
}

created=0
skipped=0
for item in "$work"/*/; do
  title="$(cat "$item/title")"
  if [ "$(grep -c . "$item/labels" 2>/dev/null || true)" != 2 ]; then
    echo "missing Complexity or Type line: $title" >&2
    exit 1
  fi
  # Drop leading blank lines of the body.
  body="$(sed '/./,$!d' "$item/body")"
  mapfile -t labels <"$item/labels"

  if [ "$DRY_RUN" = 1 ]; then
    echo "would create: $title [${labels[*]}]"
    continue
  fi

  for label in "${labels[@]}"; do
    gh label create "$label" --repo "$REPO" --color "$(label_color "$label")" --force >/dev/null
  done
  exists="$(gh issue list --repo "$REPO" --state all --limit 200 --search "in:title \"$title\"" \
    --json title --jq "map(select(.title == \"${title//\"/\\\"}\")) | length")"
  if [ "$exists" != 0 ]; then
    echo "exists: $title"
    skipped=$((skipped + 1))
    continue
  fi
  args=()
  for label in "${labels[@]}"; do args+=(--label "$label"); done
  gh issue create --repo "$REPO" --title "$title" --body "$body" "${args[@]}"
  created=$((created + 1))
done
[ "$DRY_RUN" = 1 ] || echo "created $created, skipped $skipped"
