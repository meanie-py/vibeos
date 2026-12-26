#!/usr/bin/env bash
# tools/payloads/sspictx/build.sh [arm64|amd64|all]   Output: sspictx-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${ROOT:-$(cd "$HERE/../../.." && pwd)}"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/sspictx-$A.exe" "$HERE/sspictx.c" \
        -lsecur32 -lmsvcrt-os -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/sspictx-$A.exe" --tag sspictx --forbid-dll api-ms-win-crt
done
echo "[sspictx] OK"
