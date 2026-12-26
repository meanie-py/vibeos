#!/usr/bin/env bash
# tools/payloads/tlsprobe/build.sh [amd64] — the sweep runner, and the probe with its DLL in 64 and 32 bit.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
# Named in full: `vibeos-cli build` finds the sources by reading this script.
DLL_C="$ROOT/tools/payloads/chrome/tlsdll.c"
PROBE_C="$ROOT/tools/payloads/chrome/tlsprobe.c"
A="${1:-amd64}"; [ "$A" = all ] && A=amd64
[ "$A" = amd64 ] || { echo "tlsprobe: amd64 only" >&2; exit 1; }
bash "$ROOT/tools/payloads/apitest/build.sh" "$A"
one() { # <gcc triple> <suffix> [flags]
    local cc="$TC/$1-w64-mingw32-gcc" suffix="$2"; shift 2
    "$cc" -O2 -shared -o "$HERE/tlsdll-$suffix.dll" "$DLL_C" -lmsvcrt-os -lkernel32
    "$cc" -O2 "$@" -o "$HERE/tlsprobe-$suffix.exe" "$PROBE_C" -lmsvcrt-os -lkernel32
    python3 "$ROOT/tools/payloads/pecheck.py" "$HERE/tlsprobe-$suffix.exe" --tag "tlsprobe-$suffix" --forbid-dll api-ms-win-crt
}
one x86_64 amd64
one i686 i386 -mwindows
echo "[tlsprobe] OK"
