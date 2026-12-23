#!/usr/bin/env bash
# tools/payloads/dcwidth/build.sh — cross-compile the handle width test, as a 64-bit program and as the
# 32-bit one it starts.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
for pair in i386:i686:_mainCRTStartup amd64:x86_64:mainCRTStartup; do
    IFS=: read -r arch triple entry <<<"$pair"
    "$ROOT/.build-tools/llvm-mingw/bin/$triple-w64-mingw32-gcc" -O2 -Wall -o "$HERE/dcwidth-$arch.exe" \
        "$HERE/dcwidth.c" -lmsvcrt-os -lntdll -lkernel32 -luser32 -lgdi32 \
        -Wl,--subsystem,windows -Wl,-e,$entry
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/dcwidth-$arch.exe" --tag dcwidth --forbid-dll api-ms-win-crt
done
echo "[dcwidth] OK"
