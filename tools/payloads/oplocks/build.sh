#!/usr/bin/env bash
# tools/payloads/oplocks/build.sh — cross-compile the oplock test.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/x86_64-w64-mingw32-gcc" -O2 -Wall -o "$HERE/oplocks-amd64.exe" \
    "$HERE/oplocks.c" -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/oplocks-amd64.exe" --tag oplocks --forbid-dll api-ms-win-crt
echo "[oplocks] OK"
