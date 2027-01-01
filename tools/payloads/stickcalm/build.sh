#!/usr/bin/env bash
# tools/payloads/stickcalm/build.sh — cross-compile the test of two sticks in normal use and write their media.
# Usage: tools/payloads/stickcalm/build.sh [arm64|amd64|all]   Output: stickcalm-<arch>.exe, a.img, b.img, c.img
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/stickcalm-$A.exe" "$HERE/stickcalm.c" \
        -lmsvcrt-os -lkernel32 -ladvapi32 -lntdll -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/stickcalm-$A.exe" --tag stickcalm --forbid-dll api-ms-win-crt
done
python3 "$ROOT/tools/payloads/stickmix/check.py" make "$HERE"
echo "[stickcalm] OK"
