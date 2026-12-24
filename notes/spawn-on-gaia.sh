#!/usr/bin/env bash
# Start the next pane of the relay on Gaia (the user's Windows desktop, herdr machine
# `Gaia`, checkout X:\Games\minecart) from a pane on Cronus, hand it its kickoff prompt, then
# close the calling pane. The new pane is split off the user's minecart terminal there.
# It puts the new agent in X:\Games\minecart, the round's folder: use it to hand a round to Gaia.
# A side pane needs its own worktree (notes/PROCESS-gaia.md): from a pane on Gaia use
# notes\spawn-on-gaia.ps1, which makes one. SPAWN_FROM_PANE must name a pane that exists there.
# Usage: MODEL=<id> EFFORT=<level> notes/spawn-on-gaia.sh <agent-name> "<kickoff prompt>" [--keep]
set -euo pipefail

# The user says which model and effort level a pane gets, every time (PROCESS, rule zero).
: "${MODEL:?set MODEL (the user chooses it), e.g. claude-fable-5-2}"
: "${EFFORT:?set EFFORT (the user chooses it): low, medium, high, xhigh or max}"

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
  --model "$MODEL" --effort "$EFFORT" --permission-mode auto
herdr --machine "$machine" agent prompt "$name" "$prompt"

echo "spawned $name in $pane on $machine"
if [ "$keep" != "--keep" ]; then
  herdr pane close "$HERDR_PANE_ID"
fi
