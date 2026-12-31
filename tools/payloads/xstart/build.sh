#!/usr/bin/env bash
# tools/payloads/xstart/build.sh [amd64]   Output: xstart64.exe, xstart32.exe, ret64.exe, ret32.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
for cc in x86_64:64:start i686:32:start@4; do
    IFS=: read -r cpu bits entry <<<"$cc"
    clang="$ROOT/.build-tools/llvm-mingw/bin/$cpu-w64-mingw32-clang"
    "$clang" -O1 -Wall -Werror -o "$HERE/xstart$bits.exe" "$HERE/xstart.c" \
        -lmsvcrt-os -lkernel32 -luser32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    "$clang" -O1 -Wall -Werror -nostdlib -o "$HERE/ret$bits.exe" "$HERE/ret.c" -lkernel32 -Wl,--subsystem,console "-Wl,-e,$entry"
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/xstart$bits.exe" --tag xstart --forbid-dll api-ms-win-crt
done
echo "[xstart] OK"
