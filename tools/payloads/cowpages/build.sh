#!/usr/bin/env bash
# tools/payloads/cowpages/build.sh — cross-compile the copy-on-write view test.
# Usage: tools/payloads/cowpages/build.sh [arm64|amd64|all]   Output: cowpages-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O1 -fms-extensions -Wall -Wno-misleading-indentation -Wno-sign-compare \
        -o "$HERE/cowpages-$A.exe" "$HERE/cowpages.c" \
        -lmsvcrt-os -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/cowpages-$A.exe" --tag cowpages --forbid-dll api-ms-win-crt
done
echo "[cowpages] OK"
