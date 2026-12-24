#!/usr/bin/env bash
# tools/payloads/reclaimtlb/build.sh [arm64|amd64|all]   Output: reclaimtlb-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/reclaimtlb-$A.exe" "$HERE/reclaimtlb.c" \
        -lmsvcrt-os -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/reclaimtlb-$A.exe" --tag reclaimtlb --forbid-dll api-ms-win-crt
done
echo "[reclaimtlb] OK"
