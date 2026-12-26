#!/usr/bin/env bash
# tools/payloads/exitstorm/build.sh [amd64|arm64|all] — many short processes whose threads end with them.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
one() { # <gcc triple> <arch>
    "$ROOT/.build-tools/llvm-mingw/bin/$1-w64-mingw32-gcc" -O2 -Wall -mwindows -o "$HERE/exitstorm-$2.exe" \
        "$HERE/exitstorm.c" -lmsvcrt-os -lntdll -luser32 -lkernel32
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/exitstorm-$2.exe" --tag "exitstorm-$2" --forbid-dll api-ms-win-crt
}
A="${1:-all}"
[ "$A" = arm64 ] || one x86_64 amd64
[ "$A" = amd64 ] || one aarch64 arm64
echo "[exitstorm] OK"
