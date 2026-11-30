#!/usr/bin/env bash
# tools/payloads/msxml3winetest/build.sh — the suite and skip lists for Wine's msxml3 tests.
# Usage: tools/payloads/msxml3winetest/build.sh <arm64|amd64|i386>
#
# crypt32winetest's recipe pointed at msxml3: olewinetest's generator reads the suite names
# out of msxml3_winetest.exe, so this builds that exe first (the payload compiler runs
# payloads before the main ninja pass).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/msxml3/msxml3_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja msxml3_winetest) >&2 \
  || { echo "[msxml3winetest] ninja msxml3_winetest failed; fix: ./vibeos-cli build --arch $A --winetests msxml3" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[msxml3winetest] $EXE still missing after ninja" >&2; exit 1; }

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites msxml3 --register '' --out-dir "$HERE"
