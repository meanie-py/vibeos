#!/usr/bin/env bash
# tools/payloads/regrights/build.sh — cross-compile the registry rights test.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/x86_64-w64-mingw32-gcc" -O2 -Wall -o "$HERE/regrights-amd64.exe" \
    "$HERE/regrights.c" -lmsvcrt-os -lntdll -lkernel32 -ladvapi32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/regrights-amd64.exe" --tag regrights --forbid-dll api-ms-win-crt
echo "[regrights] OK"
