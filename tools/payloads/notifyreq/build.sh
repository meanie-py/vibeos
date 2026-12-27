#!/usr/bin/env bash
# tools/payloads/notifyreq/build.sh: cross-compile the test of the WMI and mount manager requests.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
for a in x86_64:amd64 aarch64:arm64; do
    "$ROOT/.build-tools/llvm-mingw/bin/${a%:*}-w64-mingw32-gcc" -O2 -Wall -o "$HERE/notifyreq-${a#*:}.exe" \
        "$HERE/notifyreq.c" -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/notifyreq-${a#*:}.exe" --tag notifyreq --forbid-dll api-ms-win-crt
done
echo "[notifyreq] OK"
