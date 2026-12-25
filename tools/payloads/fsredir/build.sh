#!/usr/bin/env bash
# tools/payloads/fsredir/build.sh [amd64]   Output: fsredir.exe and keep32.exe, 32-bit programs
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
for name in fsredir keep32; do
    "$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/$name.exe" "$HERE/$name.c" \
        -lmsvcrt-os -lkernel32 -luser32 -ladvapi32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/$name.exe" --tag "$name" --forbid-dll api-ms-win-crt
done
echo "[fsredir] OK"
