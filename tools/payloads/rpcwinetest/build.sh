#!/usr/bin/env bash
# tools/payloads/rpcwinetest/build.sh — regenerate the rpcwinetest sweep lists.
# Usage: tools/payloads/rpcwinetest/build.sh [arm64|amd64|i386|all]   # default: all
# Outputs: winetest-suites-<arch>.txt and winetest-skip-<arch>.txt (gitignored), from
# olewinetest's gen_suites.py pointed at rpcrt4 (nothing to register:
# the suite links rpcrt4 directly). `server` re-launches the suite as its own RPC server
# and runs every transport end to end: 120s was not enough even for the C, hence 900.
#
# The payload builder runs this when those lists are missing or stale. Without it the
# build stopped at "stale or missing output and no .../build.sh", and the fix was
# build_hint's command, remembered and run by hand -- as k32winetest's was before it got
# this script.
#
# gen_suites refuses until rpcrt4_winetest.exe exists, and the payloads stage runs BEFORE
# ninja, so a tree that has never built the suite still needs one plain
# `./vibeos-cli build --arch A --winetests rpcrt4` first (owed: payload lists whose
# guard reads a build output belong after ninja, in vibeos-build's payload_build.rs).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"

ARCHES="${1:-all}"
[ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"

for A in $ARCHES; do
    echo "[rpcwinetest] $A: regenerating sweep lists"
    python3 "$ROOT/tools/payloads/olewinetest/gen_suites.py" --arch "$A" --suites rpcrt4 \
        --timeout rpcrt4=900 --out-dir "$HERE"
done
echo "[rpcwinetest] OK"
