#!/usr/bin/env bash
# tools/payloads/riched20winetest/build.sh — the suite and skip lists for Wine's riched20 tests.
# Usage: tools/payloads/riched20winetest/build.sh <arm64|amd64|i386>
#
# The payload compiler runs this when winetest-{suites,skip}-<arch>.txt are missing or older
# than this directory's sources. The lists are olewinetest's generator pointed at riched20; it
# reads the suite names out of riched20_winetest.exe, so this builds that exe first: the
# compiler runs payloads before the main ninja pass, so on a fresh arch it does not exist yet.
# (apitest-sweep-<arch>.exe is apitest's payload output; the compiler builds it as a borrow.)
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/riched20/riched20_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja riched20_winetest) >&2 \
  || { echo "[riched20winetest] ninja riched20_winetest failed; fix: ./vibeos-cli build --arch $A --winetests riched20" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[riched20winetest] $EXE still missing after ninja" >&2; exit 1; }

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites riched20 --register '' --out-dir "$HERE"
