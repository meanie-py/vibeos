#!/usr/bin/env bash
# tools/payloads/tokengroups/build.sh [arch]   Output: tokengroups64-<arch>.exe tokengroups32.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <amd64|arm64>}"
case "$A" in amd64) M=x86_64 ;; arm64) M=aarch64 ;; *) echo "[tokengroups] amd64 or arm64" >&2; exit 1 ;; esac
build() { # <out> <machine>
    "$ROOT/.build-tools/llvm-mingw/bin/$2-w64-mingw32-clang" -O1 -std=gnu99 -Wall -Werror -o "$HERE/$1" "$HERE/tokengroups.c" \
        -lmsvcrt-os -ladvapi32 -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/$1" --tag tokengroups --forbid-dll api-ms-win-crt
}
build "tokengroups64-$A.exe" "$M"
build tokengroups32.exe i686
echo "[tokengroups] OK"
