#!/usr/bin/env bash
# tools/payloads/crtwinetest/build.sh <arm64|amd64|i386> -- checks Wine's msvcrt and ucrtbase tests in
# the arch's test tree and writes their suite and skip lists. It builds nothing: a missing or
# stale exe stops here with the command that fixes it.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
A="${1:?usage: build.sh <arch>}"
SUITES=$(grep -v '^\s*#' "$HERE/suites.txt" | grep -v '^\s*$' | paste -sd,)
bash "$HERE/../test-tree-check.sh" crtwinetest "$A" "$SUITES"
cd "$HERE/../../.."
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --build-dir "build-$A-tests" --suites "$SUITES" --register '' --out-dir "$HERE"
