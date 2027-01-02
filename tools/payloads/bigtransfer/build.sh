#!/usr/bin/env bash
# tools/payloads/bigtransfer/build.sh [arm64|amd64|all]   Output: bigtransfer-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCHES="${1:-all}"; [ "$ARCHES" = all ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64 [amd64]=x86_64 )
for A in $ARCHES; do
    "$ROOT/.build-tools/llvm-mingw/bin/${CC[$A]}-w64-mingw32-clang" -O1 -Wall -Werror -o "$HERE/bigtransfer-$A.exe" "$HERE/bigtransfer.c" \
        -lmsvcrt-os -lntdll -lkernel32 -lws2_32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/bigtransfer-$A.exe" --tag bigtransfer --forbid-dll api-ms-win-crt
done
# 30 MB in which every four bytes hold their own number, so that a wrong page shows.
python3 -c "import array,sys; array.array('I', range(30 << 18)).tofile(open(sys.argv[1], 'wb'))" "$HERE/big.bin"
echo "[bigtransfer] OK"
