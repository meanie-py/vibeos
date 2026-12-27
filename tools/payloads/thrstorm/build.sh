#!/usr/bin/env bash
# tools/payloads/thrstorm/build.sh [amd64|arm64|all] — the parent, and the same program as its 64- and 32-bit child.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
one() { # <gcc triple> <suffix>
    "$ROOT/.build-tools/llvm-mingw/bin/$1-w64-mingw32-gcc" -O2 -Wall -mwindows -o "$HERE/thrstorm-$2.exe" \
        "$HERE/thrstorm.c" -lmsvcrt-os -lntdll -lkernel32
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/thrstorm-$2.exe" --tag "thrstorm-$2" --forbid-dll api-ms-win-crt
}
A="${1:-all}"
one i686 i386
[ "$A" = arm64 ] || one x86_64 amd64
[ "$A" = amd64 ] || one aarch64 arm64
echo "[thrstorm] OK"
