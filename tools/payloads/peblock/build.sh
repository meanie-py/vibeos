#!/usr/bin/env bash
# tools/payloads/peblock/build.sh [amd64|arm64|all] — the same program in 64 and 32 bit.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
one() { # <gcc triple> <suffix>
    "$ROOT/.build-tools/llvm-mingw/bin/$1-w64-mingw32-gcc" -O2 -Wall -mwindows -o "$HERE/peblock-$2.exe" \
        "$HERE/peblock.c" -lmsvcrt-os -lntdll -luser32 -lkernel32
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/peblock-$2.exe" --tag "peblock-$2" --forbid-dll api-ms-win-crt
}
A="${1:-all}"
one i686 i386
[ "$A" = arm64 ] || one x86_64 amd64
[ "$A" = amd64 ] || one aarch64 arm64
echo "[peblock] OK"
