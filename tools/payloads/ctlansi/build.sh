#!/usr/bin/env bash
# tools/payloads/ctlansi/build.sh [amd64]   Output: ctlansi32.exe, ctlansi64.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
for A in 32:i686 64:x86_64; do
    "$ROOT/.build-tools/llvm-mingw/bin/${A#*:}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/ctlansi${A%:*}.exe" "$HERE/ctlansi.c" \
        -lmsvcrt-os -luser32 -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/ctlansi${A%:*}.exe" --tag ctlansi --forbid-dll api-ms-win-crt
done
echo "[ctlansi] OK"
