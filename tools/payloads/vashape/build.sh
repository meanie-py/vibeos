#!/usr/bin/env bash
# tools/payloads/vashape/build.sh — the va_entry! shape probe: a Rust staticlib (rs/, varargs-rust
# va_entry! + rust-pullers) linked under a C harness that compares against C va_start.
# Usage: tools/payloads/vashape/build.sh [arm64|amd64|i386|all]   Output: vashape-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64 i386"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc [i386]=i686-w64-mingw32-gcc )
declare -A RT=( [arm64]=aarch64-pc-windows-gnullvm [amd64]=x86_64-pc-windows-gnu [i386]=i686-pc-windows-gnu )
# Its own target dir under the payload (gitignored), never a build-<arch> or another worktree's.
TD="$HERE/rs/target"
for A in $ARCHES; do
    (cd "$HERE/rs" && cargo build --release --quiet --target "${RT[$A]}" --target-dir "$TD")
    LIB="$TD/${RT[$A]}/release/libvashape_probe.a"
    [ -f "$LIB" ] || { echo "vashape: $LIB missing after cargo build" >&2; exit 1; }
    # GUI subsystem + classic msvcrt, as ../conva and ../wicjmp; msvcrt-flavoured headers so
    # _vsnprintf is msvcrt's own (the default UCRT headers route it to __stdio_common_vsprintf,
    # which the guest's msvcrt.dll does not export). --allow-multiple-definition absorbs the
    # staticlib's compiler_builtins against libgcc.
    "$TC/${CC[$A]}" -O2 -D__MSVCRT_VERSION__=0x700 -o "$HERE/vashape-$A.exe" "$HERE/vashape.c" "$LIB" \
        -lmsvcrt-os -lntdll -lkernel32 -luser32 \
        -Wl,--allow-multiple-definition -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/vashape-$A.exe" --tag vashape --forbid-dll api-ms-win-crt
done
echo "[vashape] OK"
