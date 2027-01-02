#!/usr/bin/env bash
# tools/payloads/symexports/build.sh — cross-compile the dbghelp export check.
# Usage: tools/payloads/symexports/build.sh [<arch>]   Output: symexports-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in ${1:-arm64 amd64 i386}; do
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/symexports-$A.exe" "$HERE/symexports.c" \
        -lmsvcrt-os -lntdll -lkernel32 -ldbghelp -Wl,--subsystem,console
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/symexports-$A.exe" --tag symexports --forbid-dll api-ms-win-crt
done
echo "[symexports] OK"
