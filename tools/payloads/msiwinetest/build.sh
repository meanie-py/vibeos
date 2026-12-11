#!/usr/bin/env bash
# tools/payloads/msiwinetest/build.sh — regenerate the msiwinetest sweep lists.
# Usage: tools/payloads/msiwinetest/build.sh [arm64|amd64|i386|all]   # default: all
# Outputs: winetest-suites-<arch>.txt and winetest-skip-<arch>.txt (gitignored), from
# olewinetest's gen_suites.py pointed at msi, registering msi.dll first (its
# automation subtest reaches it through CoCreateInstance).
#
# The payload builder runs this when those lists are missing or stale. Without it the
# build stopped at "stale or missing output and no .../build.sh", and the fix was
# build_hint's command, remembered and run by hand -- as k32winetest's was before it got
# this script.
#
# gen_suites refuses until msi_winetest.exe exists, and the payloads stage runs BEFORE
# ninja, so a tree that has never built the suite still needs one plain
# `./vibeos-cli build --arch A --winetests msi` first (owed: payload lists whose
# guard reads a build output belong after ninja, in vibeos-build's payload_build.rs).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"

ARCHES="${1:-all}"
[ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"

for A in $ARCHES; do
    echo "[msiwinetest] $A: regenerating sweep lists"
    # gen_suites reads the suite names out of msi_winetest.exe, and the payload compiler runs
    # this before the main ninja pass: build it here, or a freshly configured build dir
    # always fails ("msi not built"), as the winetest-pair build.sh files already know.
    (cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja msi_winetest) >&2 \
        || { echo "[msiwinetest] ninja msi_winetest failed; fix: ./vibeos-cli build --arch $A --winetests msi" >&2; exit 1; }
    python3 "$ROOT/tools/payloads/olewinetest/gen_suites.py" --arch "$A" --suites msi \
        --register 'X:\reactos\system32\msi' --out-dir "$HERE"
done
echo "[msiwinetest] OK"
