#!/usr/bin/env bash
# tools/payloads/qpcsync/build.sh [amd64|arm64]   Output: qpcsync-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
case "${1:-amd64}" in amd64) CPU=x86_64;; arm64) CPU=aarch64;; *) echo "qpcsync: no build for $1" >&2; exit 2;; esac
OUT="$HERE/qpcsync-${1:-amd64}.exe"
"$ROOT/.build-tools/llvm-mingw/bin/$CPU-w64-mingw32-clang" -O1 -Wall -Werror -o "$OUT" "$HERE/qpcsync.c" \
    -lmsvcrt-os -lkernel32 -Wl,--subsystem,console -Wl,-e,mainCRTStartup
python3 "$ROOT/tools/payloads/pecheck.py" "$OUT" --tag qpcsync --forbid-dll api-ms-win-crt
