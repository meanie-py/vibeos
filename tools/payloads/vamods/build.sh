#!/usr/bin/env bash
# tools/payloads/vamods/build.sh -- riched20 + rpcrt4 `...` entries on va_entry! thunks.
# Usage: tools/payloads/vamods/build.sh {i386|amd64|arm64}   Output: vamods-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A="${1:?arch}"
declare -A CC=( [arm64]=aarch64-w64-mingw32-clang [amd64]=x86_64-w64-mingw32-clang [i386]=i686-w64-mingw32-clang )
"$TC/${CC[$A]}" -O1 -o "$HERE/vamods-$A.exe" "$HERE/vamods.c" \
    -lrpcrt4 -luser32 -lmsvcrt-os -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/vamods-$A.exe" --tag vamods --forbid-dll api-ms-win-crt
echo "[vamods] OK"
