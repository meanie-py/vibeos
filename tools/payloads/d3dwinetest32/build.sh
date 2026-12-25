#!/usr/bin/env bash
# tools/payloads/d3dwinetest32/build.sh: the i386 suites and i386 Mesa for the WoW64 probe.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# D3DWINETEST32_SUITES="dxgi d3d11" runs a subset; the default is all, slowest last.
read -ra SUITES <<< "${D3DWINETEST32_SUITES:-gdi32 d3dx9_36 d3drm dxgi d3d11}"
(cd "$ROOT/build-i386" && bash ../tools/canon-run.sh ninja "${SUITES[@]/%/_winetest}") >&2 \
  || { echo "[d3dwinetest32] ninja failed; fix: ./vibeos-cli build --arch i386 --winetests '${SUITES[*]}'" >&2; exit 1; }
for s in "${SUITES[@]}"; do
  EXE="$ROOT/build-i386/modules/rostests/winetests/$s/${s}_winetest.exe"
  [ -f "$EXE" ] || { echo "[d3dwinetest32] $EXE still missing after ninja" >&2; exit 1; }
done
bash "$ROOT/tools/mesa/build-mesa.sh" i386 >&2
# Whole suites, each with a limit: the probe needs the calls each suite makes first.
{
  echo "set WINETEST_PLATFORM=reactos"
  # d3d11 is one test of 166 parts, and slow on softpipe under emulation.
  for s in "${SUITES[@]}"; do
    if [ "$s" = d3d11 ]; then echo "timeout ${s}_winetest.exe 3000"; else echo "timeout ${s}_winetest.exe 900"; fi
  done
  # gdi32 is here for bitmap's test_D3DKMTCreateDCFromMemory: no Direct3D suite destroys such a DC.
  for s in "${SUITES[@]}"; do if [ "$s" = gdi32 ]; then echo "${s}_winetest.exe bitmap"; else echo "${s}_winetest.exe"; fi; done
} > "$HERE/winetest-suites.txt"
: > "$HERE/winetest-skip.txt"
