#!/usr/bin/env bash
# tools/payloads/fsredir/build.sh [amd64]   Output: fsredir.exe, a 32-bit program
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/fsredir.exe" "$HERE/fsredir.c" \
    -lmsvcrt-os -lkernel32 -luser32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/fsredir.exe" --tag fsredir --forbid-dll api-ms-win-crt
echo "[fsredir] OK"
