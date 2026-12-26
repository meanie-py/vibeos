#!/usr/bin/env bash
# tools/payloads/ssekeep/build.sh — cross-compile the register test, 32-bit and 64-bit.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh. SUBSYSTEM=console
# is for a run on real Windows, whose output is read from stdout.
for trio in i386:i686:_mainCRTStartup:"-msse2 -mfpmath=sse" amd64:x86_64:mainCRTStartup:-msse2 arm64:aarch64:mainCRTStartup:; do
    IFS=: read -r arch triple entry flags <<<"$trio"
    "$ROOT/.build-tools/llvm-mingw/bin/$triple-w64-mingw32-gcc" -O2 $flags -Wall \
        -o "$HERE/ssekeep-$arch.exe" "$HERE/ssekeep.c" -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--subsystem,"${SUBSYSTEM:-windows}" -Wl,-e,"$entry"
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/ssekeep-$arch.exe" --tag ssekeep --forbid-dll api-ms-win-crt
done
echo "[ssekeep] OK"
