#!/usr/bin/env bash
# tools/payloads/test-tree-check.sh <payload> <arch> <suite,suite...> -- refuses a missing or stale
# test tree (build-<arch>-tests, made by `vibeos-cli build --test-tree`), naming the command that
# fixes it. It builds nothing.
set -euo pipefail

TAG="${1:?usage: test-tree-check.sh <payload> <arch> <suites>}" A="${2:?arch}" SUITES="${3:?suites}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TREE="$ROOT/build-$A-tests"
FIX="./vibeos-cli build --arch $A --test-tree --winetests $SUITES"
for s in ${SUITES//,/ }; do
    EXE="$TREE/modules/rostests/winetests/$s/${s}_winetest.exe"
    [ -f "$EXE" ] || { echo "[$TAG] $EXE is missing; fix: $FIX" >&2; exit 1; }
done
# Stale = built from a different source tree. The door stamps test-tree.json with the tree
# `git add -A` would commit (vibeos_build::warmth::test_tree_name, asked here too), so ANY edit
# since then refuses; re-running the fix is a no-op when nothing the suites use changed.
STAMP="$TREE/test-tree.json"
[ -f "$STAMP" ] || { echo "[$TAG] $STAMP is missing (not built by --test-tree); fix: $FIX" >&2; exit 1; }
NOW=$(cd "$ROOT" && PYTHONPATH="$ROOT" python3 -c 'import sys; from pathlib import Path; from tests.qemu.cli import warmth; print(warmth.test_tree_name(Path(sys.argv[1])))' "$ROOT")
BUILT=$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d["tree"], ",".join(sorted(d["suites"].split())))' "$STAMP")
WANT="$NOW $(tr ',' '\n' <<<"$SUITES" | sort | paste -sd,)"
if [ "$BUILT" != "$WANT" ]; then
    echo "[$TAG] $TREE is stale: built from '$BUILT', the tree is now '$WANT'; fix: $FIX" >&2
    exit 1
fi
