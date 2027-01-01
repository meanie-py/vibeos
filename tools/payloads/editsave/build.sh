#!/usr/bin/env bash
# tools/payloads/editsave/build.sh — cross-compile the test that saves in Notepad, WordPad and the registry editor.
# Usage: tools/payloads/editsave/build.sh [arm64|amd64|i386|all]   Output: editsave-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/editsave-$A.exe" "$HERE/editsave.c" \
        -lmsvcrt-os -luser32 -lntdll -ladvapi32 -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/editsave-$A.exe" --tag editsave --forbid-dll api-ms-win-crt
done
echo "[editsave] OK"
