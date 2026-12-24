#!/usr/bin/env bash
# tools/payloads/livehive/build.sh [amd64|arm64] — cross-compile the live CD's settings test.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${1:-amd64}"
case "$ARCH" in
    amd64) CC=x86_64 ;;
    arm64) CC=aarch64 ;;
    *) echo "[livehive] no such arch: $ARCH" >&2; exit 2 ;;
esac
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/$CC-w64-mingw32-gcc" -O2 -Wall -o "$HERE/livehive-$ARCH.exe" \
    "$HERE/livehive.c" -lmsvcrt-os -lntdll -lkernel32 -ladvapi32 -luser32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/livehive-$ARCH.exe" --tag livehive --forbid-dll api-ms-win-crt
echo "[livehive] OK"
