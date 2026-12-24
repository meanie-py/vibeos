#!/usr/bin/env bash
# tools/payloads/winvalues/build.sh — cross-compile the values test, as a 64-bit program and as the
# 32-bit one it starts, and make its empty disk.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
for pair in i386:i686:_mainCRTStartup amd64:x86_64:mainCRTStartup; do
    IFS=: read -r arch triple entry <<<"$pair"
    "$ROOT/.build-tools/llvm-mingw/bin/$triple-w64-mingw32-gcc" -O2 -Wall -o "$HERE/winvalues-$arch.exe" \
        "$HERE/winvalues.c" -lmsvcrt-os -lntdll -lkernel32 -luser32 -ladvapi32 -lws2_32 \
        -Wl,--subsystem,windows -Wl,-e,$entry
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/winvalues-$arch.exe" --tag winvalues --forbid-dll api-ms-win-crt
done
# The driver that writes through ks.sys, from C with the toolchain's own DDK headers.
"$ROOT/.build-tools/llvm-mingw/bin/x86_64-w64-mingw32-gcc" -O2 -Wall -shared -nostdlib \
    -isystem "$ROOT/.build-tools/llvm-mingw/x86_64-w64-mingw32/include/ddk" -o "$HERE/winvalues-amd64.sys" \
    "$HERE/ksdrv.c" -lks -lntoskrnl -Wl,--subsystem,native -Wl,-e,DriverEntry
truncate -s 48M "$HERE/disk.img"
echo "[winvalues] OK"
