#!/usr/bin/env bash
# Usage: tools/payloads/hosttools/build.sh [amd64|all]   Output: hosttools-<arch>.exe
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TC="$ROOT/.build-tools/llvm-mingw"
ARCHES="${1:-all}"; [ "$ARCHES" = "all" ] && ARCHES="amd64"
declare -A TARGET=( [arm64]=aarch64-pc-windows-gnullvm [amd64]=x86_64-pc-windows-gnullvm
    [i386]=i686-pc-windows-gnullvm )
OUT="$ROOT/.cache/hosttools"
cd "$HERE" # for rust-toolchain.toml's pinned version
for A in $ARCHES; do
    T="${TARGET[$A]}" CPU="${TARGET[$A]%%-*}"
    # The unwinder goes into the program (crt-static); the guest has no libunwind.dll.
    FLAGS="-C target-feature=+crt-static"
    U="$(tr 'a-z-' 'A-Z_' <<<"$T")"
    env "CARGO_TARGET_${U}_LINKER=$TC/bin/$CPU-w64-mingw32-clang" RUSTFLAGS="$FLAGS" \
        CARGO_TARGET_DIR="$OUT" cargo build --offline -q --release --target "$T"
    cp "$OUT/$T/release/hosttools.exe" "$HERE/hosttools-$A.exe"
    python3 "$(dirname "$HERE")/pecheck.py" "$HERE/hosttools-$A.exe" --tag hosttools --forbid-dll libunwind
done
echo "[hosttools] OK"
