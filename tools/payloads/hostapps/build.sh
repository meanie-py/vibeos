#!/usr/bin/env bash
# tools/payloads/hostapps/build.sh — cross-compile fsquery, regsd, w11api, w11tok, w32sock, backlog, inhlist, uilang, kbdload, ppid, pipeattr, w11mach and dnsq (the host apps themselves are
# copied, not built). Usage: build.sh [amd64]   Output: fsquery-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
A="${1:-amd64}"; [ "$A" = "all" ] && A=amd64
[ "$A" = amd64 ] || { echo "hostapps: amd64 only" >&2; exit 1; }
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/fsquery-$A.exe" "$HERE/fsquery.c" \
    -lmsvcrt-os -lntdll -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/regsd-$A.exe" "$HERE/regsd.c" \
    -lmsvcrt-os -lntdll -ladvapi32 -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/w11api-$A.exe" "$HERE/w11api.c" -lmsvcrt-os -lntdll -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/w32sock-$A.exe" "$HERE/w32sock.c" -lmsvcrt-os -lws2_32 -ladvapi32 -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/backlog-$A.exe" "$HERE/backlog.c" -lmsvcrt-os -lws2_32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/inhlist-$A.exe" "$HERE/inhlist.c" -lmsvcrt-os -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/ppid-$A.exe" "$HERE/ppid.c" -lmsvcrt-os -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -municode -o "$HERE/pipeattr-$A.exe" "$HERE/pipeattr.c" -lmsvcrt-os -lkernel32
# w11mach twice: native, and 32-bit to run under WoW64.
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/w11mach-$A.exe" "$HERE/w11mach.c" -lmsvcrt-os -lkernel32
"$TC/i686-w64-mingw32-gcc" -O2 -o "$HERE/w11mach32-$A.exe" "$HERE/w11mach.c" -lmsvcrt-os -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/w11tok-$A.exe" "$HERE/w11tok.c" -lmsvcrt-os -lntdll -ladvapi32 -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/uilang-$A.exe" "$HERE/uilang.c" -lmsvcrt-os -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/kbdload-$A.exe" "$HERE/kbdload.c" -lmsvcrt-os -luser32 -lkernel32
"$TC/x86_64-w64-mingw32-gcc" -O2 -o "$HERE/dnsq-$A.exe" "$HERE/dnsq.c" -lmsvcrt-os -ldnsapi -lkernel32
# The same probe as a 32-bit program, so it runs under WOW64 (its LoadKeyboardLayout resolves
# the layout in SysWOW64).
"$TC/i686-w64-mingw32-gcc" -O2 -o "$HERE/kbdload32-$A.exe" "$HERE/kbdload.c" -lmsvcrt-os -luser32 -lkernel32
for P in fsquery regsd w11api w11tok w32sock backlog inhlist uilang kbdload kbdload32 ppid pipeattr w11mach w11mach32 dnsq; do
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/$P-$A.exe" --tag $P --forbid-dll api-ms-win-crt
done
echo "[hostapps] OK"
