#!/usr/bin/env bash
# Start the next Fable pane of the relay on Gaia (the user's Windows desktop, herdr machine
# `Gaia`, checkout X:\Games\minecart) from a pane on Cronus, hand it its kickoff prompt, then
# close the calling pane. The new pane is split off the user's minecart terminal there.
# Usage: notes/spawn-on-gaia.sh <agent-name> "<kickoff prompt>" [--keep]
set -euo pipefail

name="$1"
prompt="$2"
keep="${3:-}"
machine="${SPAWN_MACHINE:-Gaia}"
from_pane="${SPAWN_FROM_PANE:-w4:p2}"
cwd='X:\Games\minecart'

test "${HERDR_ENV:-}" = 1 || { echo "not inside herdr" >&2; exit 1; }
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
if [ -n "$(git status --porcelain)" ]; then
  echo "uncommitted changes; commit and push before handing off" >&2
  exit 1
fi

pane=$(herdr --machine "$machine" pane split "$from_pane" --direction right --cwd "$cwd" | jq -r '.result.pane.pane_id')
herdr --machine "$machine" agent start "$name" --kind claude --pane "$pane" --timeout 120000 -- \
  --model claude-fable-5-1 --permission-mode auto
herdr --machine "$machine" agent prompt "$name" "$prompt"

echo "spawned $name in $pane on $machine"
if [ "$keep" != "--keep" ]; then
  herdr pane close "$HERDR_PANE_ID"
fi
