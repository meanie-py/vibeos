#!/usr/bin/env bash
# tools/payloads/userlogon/build.sh — cross-compile the test of a system used by an ordinary user.
# Usage: tools/payloads/userlogon/build.sh [arm64|amd64|i386|all]   Output: userlogon-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -o "$HERE/userlogon-$A.exe" "$HERE/userlogon.c" \
        -lmsvcrt-os -ladvapi32 -luserenv -luser32 -lshell32 -lnetapi32 -lwinspool -liphlpapi -lws2_32 -lcrypt32 -lole32 -luuid -lntdll -lkernel32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/userlogon-$A.exe" --tag userlogon --forbid-dll api-ms-win-crt
done
echo "[userlogon] OK"
