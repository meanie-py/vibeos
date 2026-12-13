#!/usr/bin/env bash
# tools/payloads/shellprobe/build.sh — cross-compile the desktop icon lookup probe.
# Usage: tools/payloads/shellprobe/build.sh [arm64|amd64|i386|all]   Output: shellprobe-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe as ../clockprobe/build.sh.
    "$TC/${CC[$A]}" -O2 -o "$HERE/shellprobe-$A.exe" "$HERE/shellprobe.c" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 -lgdi32 -ladvapi32 -lole32 -lshell32 -luuid \
        -Wl,--subsystem,windows
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/shellprobe-$A.exe" --tag shellprobe --forbid-dll api-ms-win-crt
done
echo "[shellprobe] OK"
