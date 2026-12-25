#!/usr/bin/env bash
# tools/payloads/ptrcheck/build.sh — ptrcheck.sys (Rust, drv/) and the program that loads it.
# Usage: tools/payloads/ptrcheck/build.sh [arm64|amd64|all]
#   PTRCHECK_FAIL=<feature> makes a driver whose boot must fail (the features in drv/Cargo.toml).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw/bin"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="arm64 amd64"
declare -A CC=( [arm64]=aarch64-w64-mingw32-gcc [amd64]=x86_64-w64-mingw32-gcc )
declare -A RT=( [arm64]=aarch64-pc-windows-gnullvm [amd64]=x86_64-pc-windows-gnu )
declare -A MA=( [arm64]=arm64 [amd64]=i386:x86-64 )
FEATURES=(); [ -n "${PTRCHECK_FAIL:-}" ] && FEATURES=(--features "$PTRCHECK_FAIL")
for A in $ARCHES; do
    ENTRY=DriverEntry
    (cd "$HERE/drv" && cargo build --release --quiet --target "${RT[$A]}" --target-dir target "${FEATURES[@]}")
    # A shipping driver takes its panic code from its `*-cargo` crate, which cmake builds with
    # frame pointers and links first; the driver crate itself is built without them.
    (cd "$HERE/drv" && RUSTFLAGS="-C force-frame-pointers=yes" cargo build --release --quiet --target "${RT[$A]}" --target-dir target-cell --features cell "${FEATURES[@]}")
    (cd "$HERE/usr" && cargo build --release --quiet --target "${RT[$A]}" --target-dir target)
    "$TC/llvm-dlltool" -m "${MA[$A]}" -d "$HERE/drv/ntoskrnl.def" -l "$HERE/drv/ntoskrnl-$A.a"
    "$TC/${CC[$A]}" -shared -nostdlib -o "$HERE/ptrcheck-$A.sys" \
        "$HERE/drv/target-cell/${RT[$A]}/release/libptrcheck_drv.a" "$HERE/drv/target/${RT[$A]}/release/libptrcheck_drv.a" "$HERE/drv/ntoskrnl-$A.a" \
        -Wl,--subsystem,native -Wl,-e,"$ENTRY" -Wl,-u,"$ENTRY" -Wl,--no-gc-sections -Wl,--allow-multiple-definition
    "$TC/${CC[$A]}" -O2 -o "$HERE/ptrcheck-$A.exe" "$HERE/ptrcheck.c" \
        "$HERE/usr/target/${RT[$A]}/release/libptrcheck_usr.a" \
        -lmsvcrt-os -lntdll -ladvapi32 -lkernel32 -Wl,--allow-multiple-definition -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/ptrcheck-$A.exe" --tag ptrcheck --gui --forbid-dll api-ms-win-crt
done
echo "[ptrcheck] OK"
