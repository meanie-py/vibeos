#!/usr/bin/env bash
# tools/payloads/usbremove/build.sh — cross-compile the second USB removal test.
# Usage: tools/payloads/usbremove/build.sh [arm64|amd64|i386|all]   Output: usbremove-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/usbremove-$A.exe" "$HERE/usbremove.c" \
        -lmsvcrt-os -lntdll -lkernel32 -lsetupapi -lcfgmgr32 -luuid \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/usbremove-$A.exe" --tag usbremove --forbid-dll api-ms-win-crt
done
echo "[usbremove] OK"
