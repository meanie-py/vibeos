# Reducing unsafe Rust in the kernel

Start with win32k value operations. Its 23,435 unary dereferences account for
45% of the kernel implementation sample. A copied rectangle can be manipulated
entirely in safe Rust. A live window or IRP needs an ownership and synchronization
argument first.

## Reproduce the baseline

Run `tools/codegen unsafe-census` for TSV or save the dashboard input with
`tools/codegen unsafe-census --json > census.json`. Record `git rev-parse HEAD`
alongside it. Compare the same crate set, parser error paths and cfg coverage.
The reports below use source at `ebf6d31716f` with the census at `fea2e077d20`.

| Scope | Files | Functions | Unsafe functions | Of those, explicit ABI | Unsafe blocks | Unary derefs | Offset candidates |
|---|---:|---:|---:|---:|---:|---:|---:|
| Implementation | 705 | 13,159 | 12,333 | 7,823 | 1,034 | 52,003 | 5,444 |
| win32k-rust | 172 | 5,729 | 5,457 | 3,213 | 63 | 23,435 | 2,617 |
| ntoskrnl-rust | 164 | 2,348 | 2,163 | 1,520 | 159 | 8,933 | 874 |
| hal-rust | 74 | 1,143 | 980 | 516 | 541 | 2,012 | 208 |
| Both system binding crates | 56 | 44,121 | 21,494 | 11 | 43,034 | 972 | 110 |

`bodies` includes kernel-rust, its direct dependencies named `*-rust` or `ke-*`,
hal-rust and win32k-rust. The three named rows are subsets. `bindings` covers
all of ntkrnl-sys and win32k-sys, including handwritten helpers such as probe.rs.
`total` combines the two. In JSON, `crates`, `subsystems` (first component under
src) and `modules` (file path without .rs) are alternative views of the same
counts. For example, rank subsystems with

~~~sh
jq '.subsystems | to_entries | sort_by(-.value.deref)[:10]' census.json
~~~

This is a tree-sitter source inventory across every .rs under each src directory.
It includes tests, inactive files and alternate cfg definitions. It skips macro
bodies and arguments, comments and strings. Eight files needed parser recovery
at baseline. Inspect `parse_errors` before trusting local deltas there.
Function counts require bodies. `unsafe_type` counts unsafe function types,
`unsafe_decl` collects remaining unsafe markers such as unsafe extern blocks.
Foreign blocks and mutable statics include declarations. Counts overlap.

Use unsafe functions per total functions (93.7% for bodies), absolute unsafe
functions without explicit ABI (4,510), and operation counts together. An ABI
does not itself require unsafe. Explicit blocks can rise as implicit unsafe
operations become visible. A cast or expression count cannot establish soundness.
Unary * includes safe reference dereferences. Offset candidates are method calls
named add, sub, offset or offset_from. Transmute includes transmute_copy by name.
Assembly includes asm!, naked_asm! and global_asm!. No type resolution or unsafe
call graph is implied. Track changes in generated bindings and retired i386 code
separately from conversions.

## Work in order

1. **Mechanical candidates.** Start with scalar helpers and small Copy records.
   Remove unsafe from a function only after checking caller obligations and
   compiling it as safe. Preserve ABI, signed widths and overflow semantics.
   Pass values to a safe core and write a completed result once. Use checked
   slicing only for buffers with established bounds, initialization, lifetime
   and aliasing. Next review win32k region (1,297 dereferences, 245 offset
   candidates) for rectangle arithmetic independent of allocation or locks.
2. **Keep boundaries explicit.** Retain unsafe at raw exports with caller
   preconditions, register access, asm, MMIO and callback invocation. Document
   validity, IRQL and lifetime at the boundary. Keep volatile and ordering
   semantics. For the [trampoline design](kernel-rust-idioms-design.md), generate
   declarations from one authoritative ABI and migrate internal callers together.
   Audit the 412 implementation transmute candidates against actual signatures.
   Keep fnptr_abi_transmute and calling-convention checks green. A trampoline
   forwarding to an unchanged unsafe body earns no reduction.
3. **Redesign fault handling and ownership.** For user buffers use
   ntkrnl-sys/src/probe.rs fault-protected copies with previous mode, required
   alignment and NTSTATUS propagation. Never borrow user memory after a range
   check. Copy into types valid for arbitrary input bytes, validate discriminants
   and capture nested buffers separately. Exercise faults, partial copies and
   writeback failures. Keep raising_probes, safe_probe_deref, dropped_probes
   and dead_seh_handlers active. See [roadmap §3](../product/vibeos-roadmap.md).
4. **Redesign shared state.** Separate imported data from owned state among
   2,942 static mut sites. Review KE (4,759 dereferences) and ARM3 (2,556)
   under the owning lock or reference protocol. Tie private borrows to guards,
   never across asynchronous IRP handoff. Use the [IRQL queue](archive/irql-raii-conversion-queue.md)
   only after checking each release point. End a guard before pool frees that
   require lowered IRQL. Test early returns and contention as well as boot.

For each batch, retain a before/after report, run focused behavior tests and
`./vibeos-cli check`, then build and smoke i386, amd64 and arm64. Require shell
ready on each. Boot alone does not exercise boundary conditions.

## Pilot — win32k-rust/rect

The old dcutil.rs IntUpdateBoundsRect passes erclBoundsApp as both destination
and input. Simultaneous mutable and shared references would violate that usage.
Copy both inputs before writing, including when the destination starts
uninitialized. All four operations now use safe value algorithms. The eight
cfg-specific ABI definitions and one shared pointer adapter remain unsafe.
The module denies implicit unsafe operations in unsafe functions.

Across cfg variants, unary dereferences fell from 104 to 11, unsafe functions
from 10 to 9 and explicit blocks rose from 0 to 11. Compare
`.modules["win32k-rust/rect"]`. On an x86_64 host run

~~~sh
rustc --edition 2021 --test sdk/lib/rust/win32k-rust/tests/rect_host.rs -o /tmp/rect-test
/tmp/rect-test
~~~

The harness supplies Windows-width fields on Linux. It exercises both input
aliases, fresh output, inverted and touching rectangles, ordering and wrapping
inflation. Target builds separately check the actual bindings and i386 fastcall.
