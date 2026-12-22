#!/usr/bin/env bash
# tools/payloads/crtmath/build.sh — the i386 math entry points through every CRT DLL.
# Usage: tools/payloads/crtmath/build.sh [arch]   Output: crtmath-i386.exe
# _ftol, _CI* and __libm_sse2_* exist only on i386, so it is always a 32-bit program. The
# payload builder passes the media's arch (amd64 runs it under WoW64); it is ignored.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A=i386
# GUI subsystem + classic msvcrt, the same recipe as ../cpuprof/build.sh.
"$TC/i686-w64-mingw32-gcc" -O2 -msse2 -o "$HERE/crtmath-$A.exe" "$HERE/crtmath.c" \
    -lmsvcrt-os -lntdll -lkernel32 \
    -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
# Headers + import table read directly (tools/payloads/pecheck.py): the old
# `objdump -p | grep -q` under pipefail passed or failed at random on SIGPIPE.
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/crtmath-$A.exe" --tag crtmath --forbid-dll api-ms-win-crt
echo "[crtmath] OK"
