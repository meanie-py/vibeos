#!/usr/bin/env bash
# tools/payloads/guikill/build.sh [arm64|amd64|all]   Output: guikill-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/guikill-$A.exe" "$HERE/guikill.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/guikill-$A.exe" --tag guikill --forbid-dll api-ms-win-crt
done
echo "[guikill] OK"
