#!/usr/bin/env bash
# tools/payloads/netroute/build.sh — do the routes that a program sets steer the traffic?
# Usage: [NETROUTE_TARGET=<address>] [NETROUTE_PORT=<port>] [NETROUTE_ADAPTERS=<1 to 4>] tools/payloads/netroute/build.sh [arch]   Output: netroute-<arch>.exe
# The target is an address of this host outside QEMU's user network (10.0.2.0/24): its first one, if not given.
# Something has to accept connections there while the guest runs: tools/payloads/netroute/target.py.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:-amd64}"
case "$A" in amd64) T=x86_64 ;; arm64) T=aarch64 ;; i386) T=i686 ;; *) echo "[netroute] unknown arch $A" >&2; exit 2 ;; esac
TARGET="${NETROUTE_TARGET:-$(hostname -I | awk '{print $1}')}"
PORT="${NETROUTE_PORT:-18099}"
ADAPTERS="${NETROUTE_ADAPTERS:-1}"
[ -n "$TARGET" ] || { echo "[netroute] this host has no address; set NETROUTE_TARGET" >&2; exit 1; }
"$ROOT/.build-tools/llvm-mingw/bin/$T-w64-mingw32-gcc" -O2 -std=gnu99 -Wall -Werror "-DTARGET=\"$TARGET\"" "-DPORT=$PORT" "-DADAPTERS=$ADAPTERS" \
    -o "$HERE/netroute-$A.exe" "$HERE/netroute.c" \
    -lmsvcrt-os -liphlpapi -lws2_32 -luser32 -lntdll -lkernel32 -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
python3 "$(dirname "$HERE")/pecheck.py" "$HERE/netroute-$A.exe" --tag netroute --forbid-dll api-ms-win-crt
echo "[netroute] OK ($TARGET:$PORT, $ADAPTERS adapter(s))"
