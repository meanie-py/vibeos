#!/usr/bin/env bash
# tools/payloads/flushgrow/build.sh — cross-compile the flushgrow test.
# Usage: tools/payloads/flushgrow/build.sh [arm64|amd64|i386|all]   Output: flushgrow-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/flushgrow-$A.exe" "$HERE/flushgrow.c" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/flushgrow-$A.exe" --tag flushgrow --forbid-dll api-ms-win-crt
done
# A disk of its own, with one small FAT volume the test finds by its label.
rm -f "$HERE/disk.img"
truncate -s 64M "$HERE/disk.img"
echo "start=2048, type=6" | sfdisk --quiet "$HERE/disk.img"
mkfs.fat -F 16 -n FLUSHGROW --offset 2048 "$HERE/disk.img" $((63 * 1024)) >/dev/null
echo "[flushgrow] OK"
