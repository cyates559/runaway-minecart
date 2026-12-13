#!/usr/bin/env bash
# Pull and build the game on Gaia (the user's Windows play-test desktop) from a pane on Cronus.
# Usage: scripts/gaia-update.sh            (pull origin/main, build dev profile, report)
# The checkout on Gaia is X:\Games\minecart; its `origin` is the zeus bare repo over SMB, so
# push to zeus first. A running minecart.exe does not block the build: the game is launched
# from a copy (scripts/play.ps1), so target\debug\minecart.exe is free to be replaced.
set -euo pipefail
host="${GAIA_HOST:-fatbu@10.0.0.102}"
ssh -o BatchMode=yes -o ConnectTimeout=10 "$host" \
  'powershell -NoProfile -Command "cd X:\Games\minecart; git pull --ff-only 2>&1 | Out-String; cargo build 2>&1 | Select-Object -Last 4 | Out-String; git log --oneline -1 | Out-String"' \
  2>&1 | grep -v 'post-quantum\|store now\|openssh.com/pq\|^\s*$'
