#!/usr/bin/env bash
# tools/payloads/threadend/build.sh — cross-compile the ended-threads test, as a 64-bit program and as the
# 32-bit one it starts.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
for pair in i386:i686:_mainCRTStartup amd64:x86_64:mainCRTStartup arm64:aarch64:mainCRTStartup; do
    IFS=: read -r arch triple entry <<<"$pair"
    "$ROOT/.build-tools/llvm-mingw/bin/$triple-w64-mingw32-gcc" -O2 -Wall -o "$HERE/threadend-$arch.exe" \
        "$HERE/threadend.c" -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--subsystem,windows -Wl,-e,$entry
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/threadend-$arch.exe" --tag threadend --forbid-dll api-ms-win-crt
done
echo "[threadend] OK"
