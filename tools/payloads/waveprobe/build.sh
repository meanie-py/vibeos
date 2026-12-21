#!/usr/bin/env bash
# tools/payloads/waveprobe/build.sh — cross-compile the WoW64 waveOut playback probe.
# Usage: tools/payloads/waveprobe/build.sh [<arch>]   Output: waveprobe-{amd64,i386}.exe
# Always builds BOTH: the amd64 media stages the i386 build too (build_arch: i386), and the
# payload compiler passes only the media's arch, which left the i386 exe stale.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
for A in $ARCHES; do
    # GUI subsystem + classic msvcrt, same recipe and reasons as ../regdiff/build.sh.
    "$TC/${CC[$A]}" -O2 -o "$HERE/waveprobe-$A.exe" "$HERE/waveprobe.c" \
        -lmsvcrt-os -lntdll -lwinmm -ladvapi32 -lkernel32 -luser32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    # Headers + import table read directly (tools/payloads/pecheck.py): the old
    # `objdump -p | grep -q` under pipefail passed or failed at random on SIGPIPE.
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/waveprobe-$A.exe" --tag waveprobe --forbid-dll api-ms-win-crt
done
echo "[waveprobe] OK"
