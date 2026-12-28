#!/usr/bin/env bash
# tools/payloads/svc32/build.sh — a 32-bit program as a service.
# Usage: tools/payloads/svc32/build.sh [arch]   Output: svc32-i386.exe
# Always a 32-bit guest (that is the point), whatever arch the media is for: the payload
# builder may call this with the target arch, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A=i386
# GUI subsystem + classic msvcrt, same recipe and reasons as ../comprobe/build.sh.
"$TC/i686-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror -o "$HERE/svc32-$A.exe" "$HERE/svc32.c" \
    -lmsvcrt-os -ladvapi32 -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/svc32-$A.exe" --tag svc32 --forbid-dll api-ms-win-crt
echo "[svc32] OK"
