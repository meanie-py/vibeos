#!/usr/bin/env bash
# tools/payloads/resultslots32/build.sh [arch]   Output: resultslots32-i386.exe
# Always a 32-bit program, whatever arch the media is for, so the argument is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# A win32k service number is 0x1000 plus its place in the table.
svc() {
    local n
    n=$(grep -oE '\bSVC_\(\w+' "$ROOT/win32ss/w32ksvc32.h" | grep -nE "SVC_\($1\$" | cut -d: -f1)
    [ -n "$n" ] || { echo "[resultslots32] $1 is not in w32ksvc32.h" >&2; exit 1; }
    printf -- '-DSVC_%s=0x%x' "$1" $((0x1000 + n - 1))
}
SVC=("$(svc UserMessageCall)" "$(svc UserBuildHimcList)")
# GUI subsystem + classic msvcrt, same recipe and reasons as ../comprobe/build.sh.
"$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror "${SVC[@]}" -o "$HERE/resultslots32-i386.exe" "$HERE/resultslots32.c" \
    -lmsvcrt-os -lntdll -lole32 -luuid -luser32 -limm32 -lgdi32 -ladvapi32 -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/resultslots32-i386.exe" --tag resultslots32 --forbid-dll api-ms-win-crt
echo "[resultslots32] OK"
