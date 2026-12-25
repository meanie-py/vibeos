#!/usr/bin/env bash
# tools/payloads/unbuffered/build.sh [arm64|amd64|all]   Output: unbuffered-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${ROOT:-$(cd "$HERE/../../.." && pwd)}"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/unbuffered-$A.exe" "$HERE/unbuffered.c" \
        -lmsvcrt-os -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/unbuffered-$A.exe" --tag unbuffered --forbid-dll api-ms-win-crt
done
echo "[unbuffered] OK"
