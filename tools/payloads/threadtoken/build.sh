#!/usr/bin/env bash
# tools/payloads/threadtoken/build.sh — cross-compile the thread token test. Usage: build.sh [amd64|arm64|i386|all]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="amd64 arm64 i386"
for A in $ARCHES; do
    [ -n "${CC[$A]:-}" ] || { echo "threadtoken: amd64, arm64 or i386" >&2; exit 1; }
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}" -O2 -Wall -Werror -o "$HERE/threadtoken-$A.exe" \
        "$HERE/threadtoken.c" -lmsvcrt-os -lkernel32 -ladvapi32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/threadtoken-$A.exe" --tag threadtoken --forbid-dll api-ms-win-crt
done
echo "[threadtoken] OK"
