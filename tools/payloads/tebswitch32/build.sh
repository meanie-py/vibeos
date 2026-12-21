#!/usr/bin/env bash
# tools/payloads/tebswitch32/build.sh — the WoW64 TEB32/fs probe (a 32-bit guest exe).
# Usage: tools/payloads/tebswitch32/build.sh [arch]   Output: tebswitch-i386.exe
# The probe is always a 32-bit guest (that is the point), whatever arch the media is for:
# the payload builder may call this with the target arch, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A=i386
"$TC/i686-w64-mingw32-clang" -O1 -std=gnu99 -Wall -Werror -march=pentium -mtune=generic \
    -fno-omit-frame-pointer -mstackrealign -o "$HERE/tebswitch-$A.exe" "$HERE/tebswitch.c" \
    -lmsvcrt-os -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/tebswitch-$A.exe" --tag tebswitch32 --forbid-dll api-ms-win-crt
echo "[tebswitch32] OK"
