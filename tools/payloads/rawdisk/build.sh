#!/usr/bin/env bash
# tools/payloads/rawdisk/build.sh [arm64|amd64|all]   Output: rawdisk-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${ROOT:-$(cd "$HERE/../../.." && pwd)}"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/rawdisk-$A.exe" "$HERE/rawdisk.c" \
        -lmsvcrt-os -ladvapi32 -lnetapi32 -lntdll -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/rawdisk-$A.exe" --tag rawdisk --forbid-dll api-ms-win-crt
done
echo "[rawdisk] OK"
