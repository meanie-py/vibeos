#!/usr/bin/env bash
# tools/payloads/wow64winetest/build.sh <arch> -- checks the i386 Wine suites this payload runs
# under WoW64, then writes their suite and skip lists. The suites come from the i386 TEST TREE
# (`vibeos-cli build --arch i386 --test-tree --winetests ...`, dir build-i386-tests), never from
# canonical build-i386: building them there would make the winetest options sticky in it and
# stage user32_winetest.exe onto every later i386/amd64 media (boot/bootdata/CMakeLists.txt's
# A/B control). This script builds nothing: a missing or stale exe stops here with the command
# that fixes it. The payload compiler calls it with the BOOT arch (amd64); the lists are written
# under that name, which is the name payload.yaml stages.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch> [slow]}"
SUITES=$(grep -v '^\s*#' "$HERE/suites.txt" | grep -v '^\s*$' | paste -sd,)
# The slow subtests, which wow64winetest-slow runs in a boot of its own. (They
# were skipped as hangs until 2026-12-22: the sweep killed them at 120 s, still printing.)
SLOW=(user32:msg user32:sysparams user32:win)
OUT="$HERE" LISTS=()
if [ "${2:-}" = slow ]; then
    OUT="$HERE-slow"
    for s in "${SLOW[@]}"; do LISTS+=(--only "$s"); done
else
    for s in "${SLOW[@]}"; do LISTS+=(--skip "$s"); done
fi
TREE="$ROOT/build-i386-tests"
# Each suite needs its staging line; without one the sweep would list an exe that isn't there.
for s in ${SUITES//,/ }; do
    grep -qF "build-i386-tests/modules/rostests/winetests/$s/${s}_winetest.exe" "$HERE/payload.yaml" \
        || { echo "[wow64winetest] suites.txt lists $s but payload.yaml stages no ${s}_winetest.exe" >&2; exit 1; }
done
bash "$HERE/../test-tree-check.sh" wow64winetest i386 "$SUITES"
cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch i386 --build-dir "$TREE" --suites "$SUITES" --register '' \
    "${LISTS[@]}" --out-dir "$OUT"
if [ "$A" != i386 ]; then
    mv -f "$OUT/winetest-suites-i386.txt" "$OUT/winetest-suites-$A.txt"
    mv -f "$OUT/winetest-skip-i386.txt" "$OUT/winetest-skip-$A.txt"
fi
