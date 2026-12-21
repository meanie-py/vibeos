#!/usr/bin/env bash
# tools/payloads/comserv32/build.sh — the WoW64 in-proc COM server probe (a 32-bit guest exe).
# Usage: tools/payloads/comserv32/build.sh [arch]   Output: comserv32-i386.exe
# Always a 32-bit guest (that is the point), whatever arch the media is for: the payload
# builder may call this with the target arch, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A=i386
# GUI subsystem + classic msvcrt, same recipe and reasons as ../comprobe/build.sh.
"$TC/i686-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror -o "$HERE/comserv32-$A.exe" "$HERE/comserv32.c" \
    -lmsvcrt-os -lntdll -lole32 -luuid -ladvapi32 -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/comserv32-$A.exe" --tag comserv32 --forbid-dll api-ms-win-crt
echo "[comserv32] OK"
