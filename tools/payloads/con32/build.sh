#!/usr/bin/env bash
# tools/payloads/con32/build.sh — the WoW64 console probe (a 32-bit guest exe).
# Usage: tools/payloads/con32/build.sh [arch]   Output: con32-i386.exe
# Always a 32-bit guest (that is the point), whatever arch the media is for: the payload
# builder may call this with the target arch, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A=i386
# GUI subsystem + classic msvcrt, same recipe and reasons as ../comprobe/build.sh.
"$TC/i686-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror -o "$HERE/con32-$A.exe" "$HERE/con32.c" \
    -lmsvcrt-os -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/con32-$A.exe" --tag con32 --forbid-dll api-ms-win-crt
echo "[con32] OK"
