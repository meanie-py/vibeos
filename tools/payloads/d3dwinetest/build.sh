#!/usr/bin/env bash
# tools/payloads/d3dwinetest/build.sh — the suite and skip lists for Wine's Direct3D 10/11 tests.
# Usage: tools/payloads/d3dwinetest/build.sh <arm64|amd64|i386>
#
# The payload compiler runs this when winetest-{suites,skip}-<arch>.txt are missing or older than
# this directory's sources. olewinetest's generator reads the suite names out of the test exes, so
# they are built first: the compiler runs payloads before the main ninja pass.
# It also fetches the Mesa that payload.yaml stages, raises the 120s limit for the suites that
# render, and sets the platform so that todo_wine applies (our test.h, built with USE_WINE_TODOS,
# keys it on "reactos", not "wine"): what Wine's C fails too is not
# reported as ours.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
SUITES=(d3d11 dxgi d2d1 dwrite)
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja "${SUITES[@]/%/_winetest}") >&2 \
  || { echo "[d3dwinetest] ninja failed; fix: ./vibeos-cli build --arch $A --winetests '${SUITES[*]}'" >&2; exit 1; }
for s in "${SUITES[@]}"; do
  EXE="$ROOT/build-$A/modules/rostests/winetests/$s/${s}_winetest.exe"
  [ -f "$EXE" ] || { echo "[d3dwinetest] $EXE still missing after ninja" >&2; exit 1; }
done

bash "$ROOT/tools/mesa/build-mesa.sh" "$A" >&2

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites "$(IFS=,; echo "${SUITES[*]}")" --register '' --out-dir "$HERE"
LIST="$HERE/winetest-suites-$A.txt"
{
  echo "set WINETEST_PLATFORM=reactos"
  # d2d1 fails without a word otherwise: its warnings name the step that failed.
  echo "set DEBUGCHANNEL=warn+d2d"
  echo "timeout d3d11_winetest.exe 5400"
  echo "timeout dxgi_winetest.exe 900"
  echo "timeout d2d1_winetest.exe 1800"
  cat "$LIST"
} > "$LIST.new"
mv "$LIST.new" "$LIST"
