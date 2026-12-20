#!/usr/bin/env bash
# tools/payloads/d3dx9winetest/build.sh — the suite and skip lists for Wine's d3dx9_36 tests.
# Usage: tools/payloads/d3dx9winetest/build.sh <arm64|amd64|i386>
#
# The payload compiler runs this when winetest-{suites,skip}-<arch>.txt are missing or older
# than this directory's sources. The lists are olewinetest's generator pointed at d3dx9_36; it
# reads the suite names out of d3dx9_36_winetest.exe, so this builds that exe first: the
# compiler runs payloads before the main ninja pass, so on a fresh arch it does not exist yet.
# Skips come from skips.txt, each with its reason.
# It also fetches the Mesa that payload.yaml stages, raises the suites' 120s limit, and sets the
# platform so that todo_wine applies (our test.h, built with USE_WINE_TODOS, keys it on "reactos",
# not "wine"): what Wine's C fails too is not reported as ours.
# D3DX9_PAGEHEAP="mesh effect" runs those suites once more at the end with page heap on, so a heap
# overrun faults at the store that did it instead of later, in ntdll's free lists.
# Every allocation then takes whole pages: raise payload.yaml's vm_memory for such a run. At 1536M
# mesh ran out of commit in Mesa ("[MM] commit limit: refused") and stopped on a breakpoint.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/d3dx9_36/d3dx9_36_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja d3dx9_36_winetest) >&2 \
  || { echo "[d3dx9winetest] ninja d3dx9_36_winetest failed; fix: ./vibeos-cli build --arch $A --winetests d3dx9_36" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[d3dx9winetest] $EXE still missing after ninja" >&2; exit 1; }

bash "$ROOT/tools/mesa/build-mesa.sh" "$A" >&2

SKIPS=()
while read -r spec _; do
  SKIPS+=(--skip "$spec")
done < <(grep -v '^[[:space:]]*\(#\|$\)' "$HERE/skips.txt")

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites d3dx9_36 --register '' "${SKIPS[@]}" --out-dir "$HERE"
sed -i '0,/^[^#]/s//set WINETEST_PLATFORM=reactos\ntimeout d3dx9_36_winetest.exe 900\n&/' "$HERE/winetest-suites-$A.txt"
if [ -n "${D3DX9_PAGEHEAP:-}" ]; then
  echo 'reg.exe add "HKLM\Software\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\d3dx9_36_winetest.exe" /v GlobalFlag /t REG_DWORD /d 0x02000000 /f' >> "$HERE/winetest-suites-$A.txt"
  for suite in $D3DX9_PAGEHEAP; do echo "d3dx9_36_winetest.exe $suite" >> "$HERE/winetest-suites-$A.txt"; done
fi
