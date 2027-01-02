#!/usr/bin/env bash
# tools/payloads/setupgui/build.sh — cross-compile the GUI setup's test. Usage: build.sh [amd64]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
"$ROOT/.build-tools/llvm-mingw/bin/x86_64-w64-mingw32-gcc" -O2 -Wall -Werror -o "$HERE/setupgui-amd64.exe" \
    "$HERE/setupgui.c" -lmsvcrt-os -lkernel32 -luser32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/setupgui-amd64.exe" --tag setupgui --forbid-dll api-ms-win-crt
echo "[setupgui] OK"
