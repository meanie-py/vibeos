#!/usr/bin/env bash
# tools/payloads/viewprot/build.sh — cross-compile the section view protection test.
# Usage: tools/payloads/viewprot/build.sh [arm64|amd64|all]   Output: viewprot-<arch>.exe
# `viewprot-amd64.exe rows > win11.inc` on Windows measures the expected rows again (add a last line `0`).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O1 -fms-extensions -Wall -Wno-misleading-indentation -Wno-sign-compare \
        -o "$HERE/viewprot-$A.exe" "$HERE/viewprot.c" "$HERE/cowview.c" \
        -lmsvcrt-os -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/viewprot-$A.exe" --tag viewprot --forbid-dll api-ms-win-crt
done
echo "[viewprot] OK"
