#!/usr/bin/env bash
# tools/payloads/wininetwinetest/build.sh — the suite and skip lists for Wine's wininet tests.
# Usage: tools/payloads/wininetwinetest/build.sh <arm64|amd64|i386>
#
# The payload compiler runs this when winetest-{suites,skip}-<arch>.txt are missing or older
# than this directory's sources. The lists are olewinetest's generator pointed at wininet; it
# reads the suite names out of wininet_winetest.exe, so this builds that exe first: the
# compiler runs payloads before the main ninja pass, so on a fresh arch it does not exist yet.
# Skips come from skips.txt, each with its reason.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/wininet/wininet_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja wininet_winetest) >&2 \
  || { echo "[wininetwinetest] ninja wininet_winetest failed; fix: ./vibeos-cli build --arch $A --winetests wininet" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[wininetwinetest] $EXE still missing after ninja" >&2; exit 1; }

SKIPS=()
while read -r spec _; do
  SKIPS+=(--skip "$spec")
done < <(grep -v '^[[:space:]]*\(#\|$\)' "$HERE/skips.txt")

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites wininet --register '' "${SKIPS[@]}" --out-dir "$HERE"
