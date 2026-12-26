#!/usr/bin/env bash
# tools/payloads/rename32/build.sh [amd64]   Output: rename32.exe, a 32-bit program
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/rename32.exe" "$HERE/rename32.c" \
    -lmsvcrt-os -lkernel32 -ladvapi32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/rename32.exe" --tag rename32 --forbid-dll api-ms-win-crt
echo "[rename32] OK"
