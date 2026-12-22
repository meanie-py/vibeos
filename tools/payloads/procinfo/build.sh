#!/usr/bin/env bash
# tools/payloads/procinfo/build.sh: the 64-bit probe and the 32-bit one it starts.
# Usage: tools/payloads/procinfo/build.sh [arch]   Output: procinfo-amd64.exe procinfo-i386.exe
# Always builds both, whatever arch the media is for, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
declare -A CC=( [amd64]=x86_64-w64-mingw32-clang [i386]=i686-w64-mingw32-clang )
for A in amd64 i386; do
    "$TC/${CC[$A]}" -O1 -std=gnu11 -Wall -Werror -o "$HERE/procinfo-$A.exe" "$HERE/procinfo.c" \
        -lmsvcrt-os -lntdll -lkernel32 -ladvapi32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/procinfo-$A.exe" --tag procinfo --forbid-dll api-ms-win-crt
done
echo "[procinfo] OK"
