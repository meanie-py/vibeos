#!/usr/bin/env bash
# tools/payloads/diskerr/build.sh — cross-compile the disk error probe.
# Usage: tools/payloads/diskerr/build.sh [<arch>]   Output: diskerr-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in ${1:-arm64 amd64 i386}; do
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/diskerr-$A.exe" "$HERE/diskerr.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/diskerr-$A.exe" --tag diskerr --forbid-dll api-ms-win-crt
done
echo "[diskerr] OK"
