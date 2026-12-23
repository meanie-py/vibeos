#!/usr/bin/env bash
# tools/payloads/comclasses32/build.sh [arch]   Output: comclasses32-i386.exe
# Always a 32-bit program, whatever arch the media is for, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../comprobe/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror -o "$HERE/comclasses32-i386.exe" "$HERE/comclasses32.c" \
    -lmsvcrt-os -lntdll -lole32 -luuid -luser32 -ladvapi32 -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/comclasses32-i386.exe" --tag comclasses32 --forbid-dll api-ms-win-crt
echo "[comclasses32] OK"
