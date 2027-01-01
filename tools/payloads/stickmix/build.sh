#!/usr/bin/env bash
# tools/payloads/stickmix/build.sh — cross-compile the media mix-up probe and write its two media.
# Usage: tools/payloads/stickmix/build.sh [arm64|amd64|all]   Output: stickmix-<arch>.exe, a.img, b.img
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/stickmix-$A.exe" "$HERE/stickmix.c" \
        -lmsvcrt-os -lkernel32 -lntdll -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/stickmix-$A.exe" --tag stickmix --forbid-dll api-ms-win-crt
done
python3 "$HERE/check.py" make "$HERE"
echo "[stickmix] OK"
