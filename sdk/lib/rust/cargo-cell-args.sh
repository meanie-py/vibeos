# shellcheck shell=sh
# Shared cargo-invocation policy for the `*-cargo` link cells.
#
# THE POLICY (stable-toolchain-plan.md, Axis B):
#   Every arch links on its BUILTIN triple with pinned STABLE: precompiled
#   core/alloc/compiler_builtins from the rustup `rust-std-*` component, no
#   custom target json. `force-frame-pointers=yes` keeps the frame chain the
#   debug tools walk; `link-self-contained=no` (not arm64) keeps the CRT startup
#   objects out. The linker is pinned in sdk/lib/rust/.cargo/config.toml. i386 is
#   user mode only.
#
# `gcc.cmake:add_cargo_module` is the PRODUCTION copy of this policy (cmake
# cannot source shell), and tests/qemu/cli/lints.py + tools/cargo_orchestrate.py
# hold the Python copies. This file exists so the six dev helper scripts don't
# make a seventh and an eighth. Change one → change all five.
#
# Usage (from the repo root, before `cd sdk/lib/rust`):
#     . sdk/lib/rust/cargo-cell-args.sh
#     cell_args "$arch"
#     cargo build --release --target "$CELL_TARGET" \
#         -p ntdll-cargo --bin ntdll
#     out="sdk/lib/rust/target/$CELL_STEM/release/ntdll.exe"
#
# Sets: CELL_TARGET (--target value)  CELL_STEM (cargo's target/<stem>/ subdir),
#       and EXPORTS RUSTFLAGS.

cell_args() {
    # link-self-contained=no keeps the *-pc-windows-gnu triples' user-mode CRT startup
    # objects (crt2.o/dllcrt2.o) out. aarch64-pc-windows-gnullvm REJECTS the flag
    # ("not supported on this target") and needs no equivalent.
    RUSTFLAGS="-C force-frame-pointers=yes -C link-self-contained=no"
    case "$1" in
        i386) CELL_STEM="i686-pc-windows-gnu" ;;
        amd64) CELL_STEM="x86_64-pc-windows-gnu" ;;
        arm64)
            CELL_STEM="aarch64-pc-windows-gnullvm"
            RUSTFLAGS="-C force-frame-pointers=yes"
            ;;
        *)
            echo "cell_args: unsupported arch '$1' (i386|amd64|arm64)" >&2
            return 2
            ;;
    esac
    CELL_TARGET="$CELL_STEM"
    export RUSTFLAGS
}
