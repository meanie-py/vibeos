#!/usr/bin/env bash
# tools/payloads/asuser/build.sh — cross-compile the test for failed starts as another user. Usage: build.sh [amd64|arm64|i386]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
declare -A CC=( [i386]=i686-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [arm64]=aarch64-w64-mingw32-gcc )
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="amd64 arm64"
for A in $ARCHES; do
    ENTRY=mainCRTStartup; [ "$A" = i386 ] && ENTRY=_mainCRTStartup
    [ -n "${CC[$A]:-}" ] || { echo "asuser: amd64, arm64 and i386 only" >&2; exit 1; }
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}" -O2 -Wall -Werror -DPSAPI_VERSION=1 -o "$HERE/asuser-$A.exe" \
        "$HERE/asuser.c" -lmsvcrt-os -lkernel32 -lntdll -lpsapi -ladvapi32 -Wl,--subsystem,windows -Wl,-e,"$ENTRY"
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/asuser-$A.exe" --tag asuser --forbid-dll api-ms-win-crt
done
echo "[asuser] OK"
