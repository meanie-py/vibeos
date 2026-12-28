#!/usr/bin/env bash
# tools/payloads/rowrite/build.sh [arm64|amd64|all]: rowrite.sys and the program that loads it.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TC="$(cd "$HERE/../../.." && pwd)/.build-tools/llvm-mingw"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64"
declare -A M=( [arm64]=arm64 [amd64]=i386:x86-64 )
declare -A T=( [arm64]=aarch64-w64-mingw32 [amd64]=x86_64-w64-mingw32 )
for A in $ARCHES; do
    "$TC/bin/llvm-dlltool" -m "${M[$A]}" -d "$HERE/ntoskrnl.def" -l "$HERE/ntoskrnl-$A.a"
    "$TC/bin/${T[$A]}-gcc" -O2 -Wall -shared -nostdlib \
        -o "$HERE/rowrite-$A.sys" "$HERE/drv.c" "$HERE/ntoskrnl-$A.a" -Wl,--subsystem,native -Wl,-e,DriverEntry
    "$TC/bin/${T[$A]}-gcc" -O2 -Wall -o "$HERE/rowrite-$A.exe" "$HERE/rowrite.c" \
        -lmsvcrt-os -lntdll -ladvapi32 -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/rowrite-$A.exe" --tag rowrite --gui --forbid-dll api-ms-win-crt
done
echo "[rowrite] OK"
