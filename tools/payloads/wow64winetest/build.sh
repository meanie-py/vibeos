#!/usr/bin/env bash
# tools/payloads/wow64winetest/build.sh <arch> -- the suite and skip lists for the i386 Wine
# suites this payload runs under WoW64. The payload compiler calls it with the BOOT arch
# (amd64); the tests are always i386, so build-i386 is what it builds and lists, and the lists
# are stored under the boot arch's name, which is the name payload.yaml stages.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
SUITES=user32
(cd "$ROOT/build-i386" && bash ../tools/canon-run.sh ninja user32_winetest) >&2 \
  || { echo "[wow64winetest] ninja failed; fix: ./vibeos-cli build --arch i386 --winetests $SUITES" >&2; exit 1; }
EXE="$ROOT/build-i386/modules/rostests/winetests/user32/user32_winetest.exe"
[ -f "$EXE" ] || { echo "[wow64winetest] $EXE still missing after ninja" >&2; exit 1; }
cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch i386 --suites "$SUITES" --register '' --out-dir "$HERE"
if [ "$A" != i386 ]; then
    mv -f "$HERE/winetest-suites-i386.txt" "$HERE/winetest-suites-$A.txt"
    mv -f "$HERE/winetest-skip-i386.txt" "$HERE/winetest-skip-$A.txt"
fi
