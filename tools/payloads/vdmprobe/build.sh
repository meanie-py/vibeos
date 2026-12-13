#!/usr/bin/env bash
# tools/payloads/vdmprobe/build.sh — cross-compile the DOS/16-bit launch probe, both bitnesses.
# Usage: tools/payloads/vdmprobe/build.sh [amd64|i386|all]   Output: vdmprobe-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
# amd64 brings its i386 companion: the payload stages vdmprobe-i386.exe as bin\vdmprobe32.exe
# (build_arch: i386) for the WoW64 half, and the payload compiler only asks for the boot arch.
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] || [ "$ARCHES" = "amd64" ] && ARCHES="amd64 i386"
declare -A CC=( [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc [arm64]=aarch64-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../clockprobe/build.sh.
    "$TC/${CC[$A]}" -O2 -o "$HERE/vdmprobe-$A.exe" "$HERE/vdmprobe.c" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/vdmprobe-$A.exe" --tag vdmprobe --forbid-dll api-ms-win-crt
done
echo "[vdmprobe] OK"
