#!/usr/bin/env bash
# tools/payloads/ideprobe/build.sh — cross-compile the SATA disk probe and make its disk.
# Usage: tools/payloads/ideprobe/build.sh [arm64|amd64|i386|all]   Output: ideprobe-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -Wall -o "$HERE/ideprobe-$A.exe" "$HERE/ideprobe.c" \
        -lmsvcrt-os -lntdll -lkernel32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/ideprobe-$A.exe" --tag ideprobe --forbid-dll api-ms-win-crt
done
# The disk, 37 MiB: each 32-bit word of sectors 2048..4095 holds its own index, the rest is zero.
python3 - "$HERE/disk.img" <<'PY'
import array, sys
with open(sys.argv[1], "wb") as f:
    f.truncate(37 << 20)
    f.seek(2048 * 512)
    f.write(array.array("I", range(2048 * 512 // 4)).tobytes())
PY
echo "[ideprobe] OK"
