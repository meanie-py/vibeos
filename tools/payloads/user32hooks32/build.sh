#!/usr/bin/env bash
# tools/payloads/user32hooks32/build.sh: the i386 user32 winetest for the WoW64 hook proof.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
(cd "$ROOT/build-i386" && bash ../tools/canon-run.sh ninja user32_winetest) >&2 \
  || { echo "[user32hooks32] ninja failed; fix: ./vibeos-cli build --arch i386 --winetests 'user32'" >&2; exit 1; }
EXE="$ROOT/build-i386/modules/rostests/winetests/user32/user32_winetest.exe"
[ -f "$EXE" ] || { echo "[user32hooks32] $EXE still missing after ninja" >&2; exit 1; }
# The three test files that install hooks, each with a limit.
{
  echo "set WINETEST_PLATFORM=reactos"
  echo "timeout user32_winetest.exe 600"
  for t in win input msg; do echo "user32_winetest.exe $t"; done
} > "$HERE/winetest-suites.txt"
: > "$HERE/winetest-skip.txt"
