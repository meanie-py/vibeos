#!/usr/bin/env bash
# tools/payloads/wmiwinetest/build.sh — regenerate the wmiwinetest sweep lists.
# Usage: tools/payloads/wmiwinetest/build.sh [arm64|amd64|i386|all]   # default: all
# Outputs: winetest-suites-<arch>.txt and winetest-skip-<arch>.txt (gitignored), from
# olewinetest's gen_suites.py pointed at wbemprox, registering wbemprox.dll first (the
# suite reaches it through CoCreateInstance).
#
# The payload builder runs this when those lists are missing or stale. Without it the
# build stopped at "stale or missing output and no .../build.sh", and the fix was
# build_hint's command, remembered and run by hand -- as k32winetest's was before it got
# this script.
#
# gen_suites refuses until wbemprox_winetest.exe exists, and the payloads stage runs BEFORE
# ninja, so a tree that has never built the suite still needs one plain
# `./vibeos-cli build --arch A --winetests wbemprox` first (owed: payload lists whose
# guard reads a build output belong after ninja, in vibeos-build's payload_build.rs).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"

ARCHES="${1:-all}"
[ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"

for A in $ARCHES; do
    echo "[wmiwinetest] $A: regenerating sweep lists"
    python3 "$ROOT/tools/payloads/olewinetest/gen_suites.py" --arch "$A" --suites wbemprox \
        --register 'X:\reactos\system32\wbem\wbemprox' --out-dir "$HERE"
done
echo "[wmiwinetest] OK"
