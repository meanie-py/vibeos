#!/usr/bin/env bash
# tools/payloads/ieframewinetest/build.sh — the suite and skip lists for Wine's ieframe and
# shdocvw tests (the IE-stack pair ported by lane iedlls).
# Usage: tools/payloads/ieframewinetest/build.sh <arm64|amd64|i386>
#
# The ieframe suite is DISABLED in the image's rostests list (winetests/CMakeLists.txt,
# "Gecko not installed"); `--winetests "ieframe shdocvw"` builds it into this payload only,
# never into the default image. The lists are olewinetest's generator pointed at both suites;
# it reads the suite names out of the exes, so this builds them first. Skips come from
# skips.txt, each with its reason.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
for S in ieframe shdocvw; do
  EXE="$ROOT/build-$A/modules/rostests/winetests/$S/${S}_winetest.exe"
  (cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja ${S}_winetest) >&2 \
    || { echo "[ieframewinetest] ninja ${S}_winetest failed; fix: ./vibeos-cli build --arch $A --winetests \"ieframe shdocvw\"" >&2; exit 1; }
  [ -f "$EXE" ] || { echo "[ieframewinetest] $EXE still missing after ninja" >&2; exit 1; }
done

SKIPS=()
while read -r spec _; do
  SKIPS+=(--skip "$spec")
done < <(grep -v '^[[:space:]]*\(#\|$\)' "$HERE/skips.txt")

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites ieframe,shdocvw --register '' "${SKIPS[@]}" --out-dir "$HERE"
