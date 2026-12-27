#!/usr/bin/env bash
# tools/payloads/ntpow/build.sh — 32-bit ntdll!pow vs Windows 11's answers.
# Usage: tools/payloads/ntpow/build.sh i386            Output: ntpow-i386.exe
#        NTPOW_ROWS=1 in the environment: the program names each row that differs from Windows
#        tools/payloads/ntpow/build.sh winref <dir>    winprobe.exe + run.cmd, for
#            ./vibeos-cli winref run <dir> --accel whpx   (re-measures win11_pow.inc's rows)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CC="$ROOT/.build-tools/llvm-mingw/bin/i686-w64-mingw32-clang"
# Always a 32-bit program: the payload builder passes the media's arch, amd64 or arm64 for WoW64.
case "${1:?i386, amd64, arm64 or winref}" in
i386|amd64|arm64)
    "$CC" -O1 -Wall -fno-omit-frame-pointer -nostartfiles -o "$HERE/ntpow-i386.exe" "$HERE/ntpow.c" \
        ${NTPOW_ROWS:+-DNTPOW_ROWS -luser32} -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/ntpow-i386.exe" --tag ntpow --forbid-dll api-ms-win-crt
    echo "[ntpow] OK" ;;
winref)
    D="${2:?output directory}"; mkdir -p "$D"
    "$CC" -O1 -Wall -fno-omit-frame-pointer -o "$D/winprobe.exe" "$HERE/winprobe.c"
    "$CC" -O1 -Wall -fno-omit-frame-pointer -o "$D/winflags.exe" "$HERE/winflags.c"
    printf '@echo off\r\n%%~dp0winflags.exe\r\n%%~dp0winprobe.exe\r\n' > "$D/run.cmd" ;;
*) echo "ntpow runs on i386 and, under WoW64, amd64 and arm64; got $1" >&2; exit 2 ;;
esac
