#!/usr/bin/env bash
# tools/payloads/cbframe/build.sh — cross-compile the callback frame test. Usage: build.sh [amd64|arm64]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
declare -A CC=( [amd64]=x86_64-w64-mingw32-gcc [arm64]=aarch64-w64-mingw32-gcc )
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="amd64 arm64"
for A in $ARCHES; do
    [ -n "${CC[$A]:-}" ] || { echo "cbframe: amd64 or arm64" >&2; exit 1; }
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}" -O2 -Wall -Werror -o "$HERE/cbframe-$A.exe" \
        "$HERE/cbframe.c" -lmsvcrt-os -lkernel32 -luser32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/cbframe-$A.exe" --tag cbframe --forbid-dll api-ms-win-crt
done
echo "[cbframe] OK"
