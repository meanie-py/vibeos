#!/usr/bin/env bash
# tools/payloads/conva/build.sh — conutils' `...` entry points against the build's own archives.
# Usage: tools/payloads/conva/build.sh [arm64|amd64|i386|all] [BUILD_ROOT]   Output: conva-<arch>.exe
# BUILD_ROOT (default: this checkout) holds build-<arch>/sdk/lib/conutils/libconutils{,_rust}.a,
# so the same probe grades whichever conutils that tree built (the C shim or the Rust trampolines).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
BUILD_ROOT="${2:-$ROOT}"
declare -A TRIPLE=( [arm64]=aarch64-w64-mingw32 [amd64]=x86_64-w64-mingw32 [i386]=i686-w64-mingw32 )
for A in $ARCHES; do
    T=${TRIPLE[$A]}
    LIBDIR="$BUILD_ROOT/build-$A/sdk/lib/conutils"
    for L in libconutils.a libconutils_rust.a; do
        [ -f "$LIBDIR/$L" ] || { echo "conva: missing $LIBDIR/$L; build that arch first" >&2; exit 1; }
    done
    "$TC/$T-windres" -I"$HERE" "$HERE/conva.rc" -O coff -o "$HERE/conva-$A.res.o"
    # GUI subsystem + classic msvcrt, as ../wicjmp. The conutils archives are linked the way
    # cmd.exe links them; --allow-multiple-definition absorbs the Rust staticlib's runtime
    # (panic handler, compiler_builtins) against libgcc, the cohab pattern.
    # msvcrt-flavoured headers: llvm-mingw's default UCRT headers turn _vsnwprintf into
    # __stdio_common_vswprintf, which the guest's msvcrt.dll does not export. The build's own
    # ntdll import library, as cmd.exe links it, for conutils-rust's RtlSehTryExcept.
    "$TC/$T-gcc" -O2 -D__MSVCRT_VERSION__=0x700 -o "$HERE/conva-$A.exe" "$HERE/conva.c" "$HERE/conva-$A.res.o" \
        "$LIBDIR/libconutils.a" "$LIBDIR/libconutils_rust.a" \
        "$BUILD_ROOT/build-$A/dll/ntdll/CMakeFiles/libntdll.dir/libntdll.a" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--allow-multiple-definition -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    rm -f "$HERE/conva-$A.res.o"
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/conva-$A.exe" --tag conva --forbid-dll api-ms-win-crt
done
echo "[conva] OK"
