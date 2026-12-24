#!/usr/bin/env bash
# tools/payloads/fpflags/build.sh [amd64]   Output: fpflags32.exe, fpflags64.exe, fpexc32.exe, fpexc64.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
for P in fpflags fpexc; do for A in 32:i686 64:x86_64; do
    "$ROOT/.build-tools/llvm-mingw/bin/${A#*:}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/$P${A%:*}.exe" "$HERE/$P.c" \
        -lmsvcrt-os -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/$P${A%:*}.exe" --tag "$P" --forbid-dll api-ms-win-crt
done; done
echo "[fpflags] OK"
