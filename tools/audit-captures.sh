#!/usr/bin/env bash
# audit-captures.sh — captures(none)-class post-opt IR audit, end to end.
#
#   tools/audit-captures.sh <i386|amd64|arm64>
#
# Builds the arch with VIBEOS_EMIT_LLVM_IR=1 (reactos-link appends
# --emit=llvm-ir to every kernel crate's RUSTFLAGS, so each CGU's
# post-optimization IR lands next to the normal artifacts), then runs
# the native scan_captures plugin over the rustlib output of each kernel
# (ntoskrnl-cargo, and ntkrnlmp-cargo for SMP) for the arch's target triple(s). The class is toolchain-fixed on LLVM >= 21
# (rust-kernel-patterns.md "RESOLVED AT THE TOOLCHAIN") — run this after
# every rustc/LLVM bump to prove it stayed fixed.
set -euo pipefail

arch=${1:?usage: audit-captures.sh <i386|amd64|arm64> }
shift

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

case "$arch" in
i386) triple_glob="i686-*" ;;
amd64) triple_glob="x86_64-*" ;;
arm64) triple_glob="aarch64-*" ;;
*)
    echo "audit-captures: unknown arch '$arch'" >&2
    exit 2
    ;;
esac

# Env-only toggles don't re-run a kernel crate's build.rs: the ninja edge's
# DEPENDS glob watches files, not env (field-manual §9.6b staleness class).
# Touch a globbed file so the cargo edge re-runs and sees the env. Without the
# cell cache, whose hit restores an image and no .ll.
touch sdk/lib/rust/ntoskrnl-cargo/build.rs sdk/lib/rust/ntkrnlmp-cargo/build.rs
VIBEOS_CELL_CACHE=0 VIBEOS_EMIT_LLVM_IR=1 ./vibeos-cli build --arch "$arch"

# The SMP kernel is built from the same crates with other code in them, so each
# kernel is its own scan: the lint knows a callee by its name alone.
kernels=(ntoskrnl-cargo ntkrnlmp-cargo)
[ "$arch" = i386 ] && kernels=(ntoskrnl-cargo) # there is no SMP one

shopt -s nullglob
worst=0
for kernel in "${kernels[@]}"; do
    paths=()
    # shellcheck disable=SC2231 # glob expansion is the point
    for dir in sdk/lib/rust/target/"$kernel"-*-rustlib/$triple_glob/release/build/*/*/out; do
        paths+=(--path "$dir")
    done
    if [ "${#paths[@]}" -eq 0 ]; then
        echo "audit-captures: no rustlib output of $kernel for $arch — did the build emit .ll?" >&2
        exit 1
    fi
    echo "audit-captures: $kernel, $arch"
    # The front door provisions the monolith; findings use gate semantics.
    rc=0
    ./vibeos-cli lint --arch "$arch" --rules scan_captures "${paths[@]}" "$@" || rc=$?
    [ "$rc" -gt "$worst" ] && worst=$rc
done
exit "$worst"
