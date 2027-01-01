#!/usr/bin/env bash
# tools/payloads/cdchange/build.sh — cross-compile the disc change probe and write its two discs.
# Usage: tools/payloads/cdchange/build.sh [<arch>]   Output: cdchange-<arch>.exe, a.iso, b.iso
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in ${1:-arm64 amd64 i386}; do
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/cdchange-$A.exe" "$HERE/cdchange.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/cdchange-$A.exe" --tag cdchange --forbid-dll api-ms-win-crt
done
for D in A B; do
    python3 "$HERE/../emptycd/mkdisc.py" "$HERE/${D,}.iso" --label "DISC_$D" --file "$D.TXT"
done
echo "[cdchange] OK"
