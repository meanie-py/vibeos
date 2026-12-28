#!/usr/bin/env bash
# tools/payloads/stackfull/build.sh [amd64|arm64|all]   Output: stackfull-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
one() { # <gcc triple> <arch>
    "$ROOT/.build-tools/llvm-mingw/bin/$1-w64-mingw32-clang" -O1 -std=gnu99 -Wall -Werror -mwindows \
        -o "$HERE/stackfull-$2.exe" "$HERE/stackfull.c" -lmsvcrt-os -lkernel32
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/stackfull-$2.exe" --tag "stackfull-$2" --forbid-dll api-ms-win-crt
}
A="${1:-all}"
[ "$A" = arm64 ] || one x86_64 amd64
[ "$A" = amd64 ] || one aarch64 arm64
echo "[stackfull] OK"
