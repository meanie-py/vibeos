#!/usr/bin/env bash
# tools/payloads/nicswap/build.sh — cross-compile the test. Usage: build.sh [amd64|arm64|all]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
declare -A CC=( [amd64]=x86_64-w64-mingw32-gcc [arm64]=aarch64-w64-mingw32-gcc )
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="amd64 arm64"
for A in $ARCHES; do
    [ -n "${CC[$A]:-}" ] || { echo "nicswap: amd64 and arm64 only" >&2; exit 1; }
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}" -O2 -Wall -Werror -D_WIN32_WINNT=0x0601 -o "$HERE/nicswap-$A.exe" \
        "$HERE/nicswap.c" -lmsvcrt-os -lkernel32 -lntdll -lsetupapi -lcfgmgr32 -liphlpapi -lws2_32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/nicswap-$A.exe" --tag nicswap --forbid-dll api-ms-win-crt
done
echo "[nicswap] OK"
