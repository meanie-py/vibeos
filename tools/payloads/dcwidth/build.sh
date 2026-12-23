#!/usr/bin/env bash
# tools/payloads/dcwidth/build.sh — cross-compile the GDI handle width test. It is always a 32-bit
# program: the bug is in how a 64-bit win32k compares the handles WoW64 passes on.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-gcc" -O2 -Wall -o "$HERE/dcwidth-i386.exe" "$HERE/dcwidth.c" \
    -lmsvcrt-os -lntdll -lkernel32 -luser32 -lgdi32 \
    -Wl,--subsystem,windows -Wl,-e,_mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/dcwidth-i386.exe" --tag dcwidth --forbid-dll api-ms-win-crt
echo "[dcwidth] OK"
