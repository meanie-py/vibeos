#!/usr/bin/env bash
# tools/payloads/env32/build.sh [amd64]   Output: env64.exe, env32.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
sed -E 's/\\/\\\\/g; s/.*/"&",/' "$HERE/windows11.txt" > "$HERE/windows11.inc"
for cc in x86_64:64 i686:32; do
    exe="$HERE/env${cc#*:}.exe"
    "$ROOT/.build-tools/llvm-mingw/bin/${cc%:*}-w64-mingw32-clang" -O1 -Wall -Werror -o "$exe" "$HERE/env32.c" \
        -lmsvcrt-os -lkernel32 -ladvapi32 -lshell32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$exe" --tag env32 --forbid-dll api-ms-win-crt
done
echo "[env32] OK"
