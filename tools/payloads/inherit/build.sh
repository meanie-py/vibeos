#!/usr/bin/env bash
# tools/payloads/inherit/build.sh [amd64]   Output: inherit64.exe, inherit32.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
for cc in x86_64:64 i686:32; do
    exe="$HERE/inherit${cc#*:}.exe"
    # Classic msvcrt: its lpReserved2 block is what is tested.
    "$ROOT/.build-tools/llvm-mingw/bin/${cc%:*}-w64-mingw32-clang" -O1 -Wall -Werror -o "$exe" "$HERE/inherit.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$exe" --tag inherit --forbid-dll api-ms-win-crt
done
echo "[inherit] OK"
