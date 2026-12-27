#!/usr/bin/env bash
# tools/payloads/moveddll/build.sh — cross-compile the moved-DLL check, a 32-bit program on every arch.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../con32/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-gcc" -O2 -Wall -Werror -o "$HERE/moveddll-i386.exe" \
    "$HERE/moveddll.c" -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/moveddll-i386.exe" --tag moveddll \
    --forbid-dll api-ms-win-crt --forbid-dll gdi32 --forbid-dll user32
echo "[moveddll] OK"
