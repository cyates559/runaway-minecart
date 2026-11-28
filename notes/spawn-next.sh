#!/usr/bin/env bash
# Start the next Fable pane in the relay, hand it its kickoff prompt, then close the calling pane.
# Usage: notes/spawn-next.sh <agent-name> "<kickoff prompt>" [--keep]   (--keep = don't close the caller)
set -euo pipefail

name="$1"
prompt="$2"
keep="${3:-}"

test "${HERDR_ENV:-}" = 1 || { echo "not inside herdr" >&2; exit 1; }
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"

if [ -n "$(git status --porcelain)" ]; then
  echo "uncommitted changes; commit and push before handing off" >&2
  exit 1
fi

pane=$(herdr pane split --current --direction right --cwd "$PWD" --focus | jq -r '.result.pane.pane_id')
herdr agent start "$name" --kind claude --pane "$pane" --timeout 60000 -- \
  --model claude-fable-5-1 --permission-mode auto
herdr agent prompt "$name" "$prompt" --timeout 30000
herdr agent focus "$name" >/dev/null

echo "spawned $name in $pane"
if [ "$keep" != "--keep" ]; then
  herdr pane close "$HERDR_PANE_ID"
fi
