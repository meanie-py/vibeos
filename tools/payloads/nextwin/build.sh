#!/usr/bin/env bash
# tools/payloads/nextwin/build.sh — cross-compile the next-active-window test.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/x86_64-w64-mingw32-gcc" -O2 -Wall -o "$HERE/nextwin-amd64.exe" "$HERE/nextwin.c" "$HERE/special.c" \
    -lmsvcrt-os -lntdll -lkernel32 -luser32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/nextwin-amd64.exe" --tag nextwin --forbid-dll api-ms-win-crt
echo "[nextwin] OK"
