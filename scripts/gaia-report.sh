#!/usr/bin/env bash
# Fetch the tester's play-test sessions from Gaia (notes/playtest/<session>/ on the Windows
# desktop: notes.md, note-NN.png, game.log) into notes/playtest/gaia/<session>/ here, and print
# the notes of the newest one.
#
#   scripts/gaia-report.sh          the newest session
#   scripts/gaia-report.sh --all    every session not fetched yet
#   scripts/gaia-report.sh <name>   one session by its folder name (2026-12-13_21-14-07)
set -uo pipefail
host="${GAIA_HOST:-fatbu@10.0.0.102}"
remote='X:/Games/minecart/notes/playtest'
local_root="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/notes/playtest/gaia"
quiet() { grep -v 'post-quantum\|store now\|openssh.com/pq\|^\s*$'; }
mkdir -p "$local_root"
sessions=$(ssh -o BatchMode=yes -o ConnectTimeout=10 "$host" 'dir /b /o-n X:\Games\minecart\notes\playtest' 2>&1 | quiet | tr -d '\r')
if [ -z "$sessions" ]; then
  echo "no sessions on Gaia" >&2
  exit 1
fi
case "${1:-}" in
  --all) want="$sessions" ;;
  "") want="$(echo "$sessions" | head -1)" ;;
  *) want="$1" ;;
esac
for s in $want; do
  if [ "${1:-}" = "--all" ] && [ -d "$local_root/$s" ]; then
    continue
  fi
  scp -q -r -o BatchMode=yes "$host:$remote/$s" "$local_root/" 2>&1 | quiet
  echo "fetched $s → notes/playtest/gaia/$s ($(ls "$local_root/$s" | grep -c '\.png$') screenshot(s))"
done
newest="$(echo "$want" | head -1)"
if [ -f "$local_root/$newest/notes.md" ]; then
  echo; cat "$local_root/$newest/notes.md"
fi
