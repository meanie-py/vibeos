#!/usr/bin/env bash
# tools/payloads/topmost/build.sh — cross-compile the topmost-window order test.
# Usage: tools/payloads/topmost/build.sh [arm64|amd64|all]   Output: topmost-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}" -O2 -Wall -o "$HERE/topmost-$A.exe" "$HERE/topmost.c" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 -lgdi32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/topmost-$A.exe" --tag topmost --forbid-dll api-ms-win-crt
done
echo "[topmost] OK"
