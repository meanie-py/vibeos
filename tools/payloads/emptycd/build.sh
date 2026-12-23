#!/usr/bin/env bash
# tools/payloads/emptycd/build.sh — cross-compile the empty CD drive probe.
# Usage: tools/payloads/emptycd/build.sh [<arch>]   Output: emptycd-<arch>.exe, disc.iso
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in ${1:-arm64 amd64 i386}; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/emptycd-$A.exe" "$HERE/emptycd.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/emptycd-$A.exe" --tag emptycd --forbid-dll api-ms-win-crt
done
python3 "$HERE/mkdisc.py" "$HERE/disc.iso"
echo "[emptycd] OK"
