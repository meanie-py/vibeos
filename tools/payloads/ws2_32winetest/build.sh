#!/usr/bin/env bash
# tools/payloads/ws2_32winetest/build.sh — regenerate the ws2_32winetest sweep lists.
# Usage: tools/payloads/ws2_32winetest/build.sh [arm64|amd64|i386|all]   # default: all
# Outputs: winetest-suites-<arch>.txt and winetest-skip-<arch>.txt (gitignored), from olewinetest's gen_suites.py.
# It needs ws2_32_winetest.exe, so build that once first: ./vibeos-cli build --arch A --winetests ws2_32
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"

ARCHES="${1:-all}"
[ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"

for A in $ARCHES; do
    echo "[ws2_32winetest] $A: regenerating sweep lists"
    python3 "$ROOT/tools/payloads/olewinetest/gen_suites.py" --arch "$A" --suites ws2_32 \
        --register '' --timeout ws2_32=900 --out-dir "$HERE"
done
echo "[ws2_32winetest] OK"
