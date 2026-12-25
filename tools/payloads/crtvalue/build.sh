#!/usr/bin/env bash
# tools/payloads/crtvalue/build.sh — the CRT's answers against Windows 11's, by value.
# Usage: tools/payloads/crtvalue/build.sh [arm64|amd64|i386|all]   Output: crtvalue-<arch>.exe
#        tools/payloads/crtvalue/build.sh record <dir>   crtvalue.exe + run.cmd, for
#            ./vibeos-cli winref run <dir> --accel whpx   (its output.txt, less CRs and trailing
#            spaces, is win11-x64.txt up to the first END and win11-x86.txt up to the second;
#            record both again whenever an input changes)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-clang [amd64]=x86_64-w64-mingw32-clang [i386]=i686-w64-mingw32-clang )
FLAGS=(-O1 -Wall -Wno-misleading-indentation -Wno-unused-function)
if [ "$ARCHES" = record ]; then
    D="${2:?output directory}"; mkdir -p "$D"
    for A in amd64 i386; do "$TC/${CC[$A]}" "${FLAGS[@]}" -DRECORD -o "$D/crtvalue-$A.exe" "$HERE/crtvalue.c"; done
    printf '@echo off\r\n%%~dp0crtvalue-amd64.exe\r\n%%~dp0crtvalue-i386.exe\r\n' > "$D/run.cmd"
    exit 0
fi
if [ "$ARCHES" = known ]; then # known ARM64LOG AMD64LOG I386LOG: known.inc from the KEPT lines of three guest logs
    { echo "/* function, kind (see known() in crtvalue.c), then the count on arm64, amd64, i386. Counts are of"
      echo " * results; for isw* and towupper a result covers a block of 256 characters. Written by build.sh known. */"
      for i in 2 3 4; do grep -a 'KEPT ' "${!i:?three logs: arm64 amd64 i386}" | tr -d '\r' | sed "s/.*KEPT /$i /"; done |
        awk '{ k = $2 "\", \x27" $3; n[k, $1] = $4; s[k] } END { for (k in s) printf "K(\"%s\x27, %d, %d, %d)\n", k, n[k, 2], n[k, 3], n[k, 4] }' | LC_ALL=C sort; } > "$HERE/known.inc.new"
    mv "$HERE/known.inc.new" "$HERE/known.inc"; exit 0
fi
cd "$HERE" # .incbin "win11-*.txt"
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" "${FLAGS[@]}" -o "$HERE/crtvalue-$A.exe" "$HERE/crtvalue.c" \
        -lmsvcrt-os -lntdll -lkernel32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/crtvalue-$A.exe" --tag crtvalue --forbid-dll api-ms-win-crt
done
echo "[crtvalue] OK"
