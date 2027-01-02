#!/usr/bin/env bash
# tools/payloads/tokenadjust/build.sh [arch]   Output: tokenadjust64-<arch>.exe tokenadjust32.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <amd64|arm64>}"
case "$A" in amd64) M=x86_64 ;; arm64) M=aarch64 ;; *) echo "[tokenadjust] amd64 or arm64" >&2; exit 1 ;; esac
build() { # <out> <machine>
    "$ROOT/.build-tools/llvm-mingw/bin/$2-w64-mingw32-clang" -O1 -std=gnu99 -Wall -Werror -o "$HERE/$1" "$HERE/tokenadjust.c" \
        -lmsvcrt-os -ladvapi32 -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/$1" --tag tokenadjust --forbid-dll api-ms-win-crt
}
build "tokenadjust64-$A.exe" "$M"
build tokenadjust32.exe i686
echo "[tokenadjust] OK"
