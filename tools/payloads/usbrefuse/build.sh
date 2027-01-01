#!/usr/bin/env bash
# tools/payloads/usbrefuse/build.sh — cross-compile the refused-transfer test.
# Usage: tools/payloads/usbrefuse/build.sh [arm64|amd64|i386|all]   Output: usbrefuse-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    # setupapi implements the CM_* calls (cfgmgr32 only forwards there).
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/usbrefuse-$A.exe" "$HERE/usbrefuse.c" \
        -lmsvcrt-os -lsetupapi -lntdll -lkernel32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/usbrefuse-$A.exe" --tag usbrefuse --forbid-dll api-ms-win-crt
done
echo "[usbrefuse] OK"
