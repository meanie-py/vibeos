#!/usr/bin/env bash
# tools/payloads/vashim/build.sh -- the user-mode `...` entries moved onto va_entry! thunks.
# Usage: tools/payloads/vashim/build.sh {i386|amd64|arm64}   Output: vashim-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A="${1:?arch}"
declare -A CC=( [arm64]=aarch64-w64-mingw32-clang [amd64]=x86_64-w64-mingw32-clang [i386]=i686-w64-mingw32-clang )
"$TC/${CC[$A]}" -O1 -o "$HERE/vashim-$A.exe" "$HERE/vashim.c" \
    -lmsi -luser32 -ladvapi32 -lole32 -loleaut32 -luuid -lmsvcrt-os -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/vashim-$A.exe" --tag vashim --forbid-dll api-ms-win-crt
echo "[vashim] OK"
