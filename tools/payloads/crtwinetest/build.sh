#!/usr/bin/env bash
# tools/payloads/crtwinetest/build.sh <arm64|amd64|i386> -- builds Wine's msvcrt and ucrtbase tests and
# writes their suite and skip lists.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja msvcrt_winetest ucrtbase_winetest) >&2 \
  || { echo "[crtwinetest] ninja failed; fix: ./vibeos-cli build --arch $A --winetests msvcrt,ucrtbase" >&2; exit 1; }
cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites msvcrt,ucrtbase --register '' --out-dir "$HERE"
