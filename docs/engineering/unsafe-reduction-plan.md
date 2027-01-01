# Reducing unsafe Rust in the kernel

**Status (2026-12-20):** in progress. The census and `unsafe-lower` tools and the win32k-rust/rect pilot are on
master (`fea2e077d20`, `d6554669ee8`). Owner: Codex (safety work, per the roadmap). **Next:**
[`kernel-safety-adoption-plan.md`](kernel-safety-adoption-plan.md) sets the order of families. "Work in order"
below says how to do each batch. There is no finish line here: the roadmap rejects the raw count as a goal.

Start with win32k value operations. Its 23,435 unary dereferences account for
45% of the kernel implementation sample. A copied rectangle can be manipulated
entirely in safe Rust. A live window or IRP needs an ownership and synchronization
argument first.

## Adoption dashboard

This snapshot compares the adoption stack through `21365ec7e85` with its
mainline base `f57adfcca0c`. It covers **186 modified Rust files** present
at both commits. The stack includes changes awaiting build and boot
verification. These numbers describe source changes in that sample only.

| Family | Native calls before | Native calls after | Typed calls before | Typed calls after |
|---|---:|---:|---:|---:|
| Object releases and owners | 567 | 505 | 37 | 80 |
| Pool frees and buffer owners | 943 | 825 | 19 | 72 |
| Spin locks | 113 | 91 | 8 | 28 |
| Push locks | 25 | 9 | 2 | 27 |
| Executive resources | 68 | 59 | 2 | 37 |
| Fast and guarded mutexes | 46 | 30 | 1 | 17 |
| Dispatcher waits | 206 | 161 | 0 | 43 |
| IRP stack skips and forwarding | 74 | 24 | 0 | 48 |
| Window holds | 64 | 41 | 1 | 24 |
| Leaving USER for callbacks | 17 | 17 | 1 | 18 |

The native resource column counts both shared and exclusive Lite calls
and the eight calls to `ExEnterCriticalRegionAndAcquireResourceExclusive`
present in each revision. A typed owner can replace several cleanup paths. A scoped callback can
still call a native primitive. For example, the USER row retains all 17
direct leave calls while scopes take responsibility for reentry. Do not
sum these columns into a safety score or a conversion percentage.

Reproduce the sample with the same scanner on both commits. Add
`--json` for full commit IDs, the file lists and both sets of source
locations. The Markdown report also shows typed operations without a
corresponding native counter. A dash means the scanner lacks a counterpart.

```sh
tools/codegen unsafe-census --adoption --compare f57adfcca0c 21365ec7e85
tools/codegen unsafe-census --adoption --compare f57adfcca0c 21365ec7e85 --json > adoption.json
jq '.after.sites[] | select(.operation == "native.push")' adoption.json
```

The comparison reads Git blobs under `sdk/lib/rust/*/src/` without
checking out either version. A parse failure stops the report. Renames
appear as a deletion and addition. In this sample two new files, no
deletions and seven modified paths outside the filter were omitted.
The filter skips safety library, system binding and cargo wrapper crates,
plus global barriers, bindgen output, architecture type files and offset
checks by filename. Handwritten adapters in implementation crates can
still appear. Review the [call-site rules](kernel-safety-design.md#reviewing-adoption-by-source-location)
when interpreting the results. To track a fixed cohort across multiple
waves, supply the same explicit files to `--adoption` each time.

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

## Compiler-guided removal and review

Run `tools/codegen unsafe-lower` to preview redundant blocks. For a ranked
review list and per-site coverage, use

~~~sh
tools/codegen unsafe-lower --json > /tmp/unsafe-review.json
jq '.classes, .unused_blocks' /tmp/unsafe-review.json
jq '[.functions[] | select(.class=="review_pointer")][:10]' /tmp/unsafe-review.json
jq '[.functions[] | select(.class=="review_contract" and (.abi|not))][:10]' /tmp/unsafe-review.json
~~~

The command runs offline release-mode Cargo checks of kernel-rust, hal-rust and
win32k-rust on the three built-in Windows targets, each with and without SMP.
It selects the default i386 APIC configuration from hal-link. It forces both
`unused_unsafe` and `unsafe_op_in_unsafe_fn` even where the crate suppresses
warnings. The isolated Cargo cache and logs live in `.cache/unsafe-lowering`.
These are type checks. Custom kernel targets, legacy PIC, nondefault features,
linkage and guest behavior need separate verification.

`tools/codegen unsafe-lower --write` removes only wrappers around static array
or record initializers. Rustc must flag the same keyword in all six checks
outside macro expansion. The syntax tree must show a single aggregate with
no surrounding statements or comments lost by removing the braces. The tool
checks each file against its input snapshot, reruns the six checks after edits
and rolls back its own edits on check failure. Review the diff and run the
source and boot gates. JSON from --write describes the pre-edit locations.

At `d6554669ee8`, 16 of 19 reported blocks met the rule. The other three
illustrate why partial coverage matters. Two are in the amd64 exception code.
In ARM3/helpers.rs, mi_make_executable_page is a no-op on non-PAE i386 but
dereferences the PTE on amd64 and ARM64. Removing its block based on i386
alone would break both other targets.

Function tags are review leads sorted by distinct implicit operation offsets
(rustc E0133 warnings across the matrix). They never trigger edits.

- `scope_ops` identifies functions with implicit operations. Review the place
  expression, borrowing and evaluation order before wrapping a diagnostic span.
  An assignment through a pointer needs the store to remain a store.
- `review_pointer` also finds an is_null call and repeated compiler-flagged
  dereferences on the same identifier. Check control flow, shadowing, alignment,
  lifetime, aliases and whether the address is user-controlled before borrowing.
- `review_contract` has no observed implicit operation, explicit unsafe block
  or macro invocation. Check cfg reachability and caller invariants. An inactive
  function can have zero warnings, and a safe-looking assignment can establish
  a length trusted by an unsafe reader.
- `inspect_body` includes macros, inner items, attributes or explicit blocks
  with no observed implicit operation. `parse_error` requires manual inspection.
- `review_boundary` flags explicit blocks, suspected unsafe closures or calls
  to possible safe-signature wrappers. A pointer candidate, parse error or
  unobserved function keeps that tag and still gets the source evidence.

### Reviewing a change across function boundaries

Both `unsafe-census --json` and `unsafe-lower --json` include a `boundaries`
object. Compare the same files before and after a change. To inspect selected
files without Cargo, run this from the checkout root.

```sh
tools/codegen unsafe-census --boundaries sdk/lib/rust/cdrom-rust/src/cdrom.rs > /tmp/boundaries.json
jq '.functions[] | select(.closure_calls + .wrapper_calls > 0) | {name,via}' /tmp/boundaries.json
```

`deref_assignments` counts assignments through a syntactic dereference,
including fields. `write_calls` counts calls named write, write_bytes,
write_volatile or write_unaligned. `explicit_derefs` and `explicit_calls`
include ordinary safe operations in unsafe blocks. `closure_calls` attributes
calls to local closures with explicit unsafe work or a suspected implicit
store. `wrapper_calls` follows safe-signature functions with explicit blocks
through safe forwarders, including cycles. Each lexical call counts once.
The per-function `via` map gives names and counts. The columns overlap.

Wrapper matching uses the last name within a crate's src tree. Include all
relevant files. Same-name methods, shadowing, inactive configurations and
ordinary references can give false positives. Macros, opaque aliases,
indirect calls, external dependencies and cross-crate calls can hide work.
Check the callees and the compiler evidence. No count establishes safety.

For example, the rejected stores patch at `a5f04df473a` had 1,856 fewer
dereference assignments across its 591 Rust files but 2,953 more suspected
closure calls. The regression test reduces the CD-ROM writer to two calls.
Require an explanation of which operations were eliminated on a real path
or which obligation is now enforced by the type system. Combining conditional
stores can simplify review while leaving runtime writes and caller obligations
unchanged. Moving the stores behind a callable earns no safety credit.

### Scoped references from handle lookups

Use `tools/codegen obref-codemod` on explicit files. By default it prints
the line, NT entry and output slot for each candidate. Restrict a review
to one or more functions with repeated `--only`. A requested function
without a match fails before writing. Omit the filter for a second pass
to see which sites remain.

```sh
tools/codegen obref-codemod sdk/lib/rust/ex-rust/src/event.rs
tools/codegen obref-codemod --write --only NtClearEvent sdk/lib/rust/ex-rust/src/event.rs
```

Before writing, bind `crate::HANDLE_REFS` to the ordinary reference and
dereference functions as in `ex-rust/src/lib.rs`. The tool shadows the
output slot with an `ObRef` inside a success arm or after a top-level
lookup failure check that returns immediately. It consumes the guard at
the original release point, including cleanup just before a plain status
return. This preserves the order relative to unlocks and output writes.
A failed copy can return directly, even inside an optional output check.
The guard releases the reference on that exit.

Two adjacent lookups can be converted together when failure of the second
releases the first and returns. Each successful lookup owns a separate
count even when both handles resolve to the same address. Success with a
null output returns `STATUS_UNSUCCESSFUL` and drops any earlier guard.
Check that this defensive return cannot bypass other required cleanup.

The tool only sees syntax. Inspect the actual handle type, callback pair,
raw aliases, call contracts, other resources held on early exits and
whether a release is legal there. Reject any arm with an ownership
transfer or a deferred user of the reference. Macro arguments are opaque
except for simple field addresses through core pointer macros. Hand
review is still necessary for indirect operations. Leave mixed borrowed
and owned slots, tagged or batched releases and shared cleanup paths for
separate review.

The first pass covered 41 lookups, including 11 direct copy-error returns
in the process and thread queries. The second covered 31 lookups in
25 entry points, including four pairs. Those counts describe source paths.
The test fixture builds the generated code against `kernel-safety` and
checks the number and timing of releases for 16 modeled outcomes.
It does not establish which failures can occur on a running kernel.

### Tagged pool temporaries

Run `tools/codegen pool-codemod` on explicit Rust files. It reports
function names and local slots by default. Inspect the lifetime through
every call, then select reviewed functions using repeated `--only` flags.

```sh
tools/codegen pool-codemod sdk/lib/rust/hidusb-rust/src/urb.rs
tools/codegen pool-codemod --write --only HidUsb_AbortPipe sdk/lib/rust/hidusb-rust/src/urb.rs
```

The crate must depend on `../kernel-safety` before writing. Eligible sites
allocate with `ExAllocatePoolWithTag`, return on null and end with a
matching unconditional `ExFreePoolWithTag`. Additional frees immediately
before simple returns are supported. The rewrite keeps the original
allocation, shadows the pointer with a [storage owner](kernel-safety-design.md#temporary-native-buffers)
and consumes it at the old cleanup points. A parse error or unmatched
requested function stops the run before writes.

This is a syntax filter. Check that each tag is constant, that the free
routine has the system ABI and that drop is legal on every path. Exclude
ownership transfers, deferred consumers and aliases that can outlive
cleanup. Test a second pass for zero changes.

The first review covered 34 allocation sites and 43 frees across 11
caller crates. The two architecture variants of the font query count as
separate source sites. The unsafe baseline moves from 105 to 108 in
`kernel-safety` (one constructor and two model sites) and from 5,648 to
5,646 in Win32k (two redundant wrappers). The other callers stay level.

### References given back at several exits

`tools/codegen obref-flow` takes the lookups that `obref-codemod` leaves: those
with more than one release. It follows every way from the lookup to the end of
its block and converts only when each of them gives the reference back exactly
once or passes it on in a form the tool knows.

```sh
tools/codegen obref-flow sdk/lib/rust/se-rust/src/tokenlif.rs
tools/codegen obref-flow --write --only NtFilterToken sdk/lib/rust/se-rust/src/tokenlif.rs
```

Each release becomes `drop(x)` at the same place, so its order relative to
locks, IRQL and other references stays. A pointer that may be null becomes
`Option<ObRef<T>>`, which `kernel-safety`'s `MaybeRef` lets the rest of the
function use like the pointer. Where something else takes the reference over
(an IRP, a stored field, `ObInsertObject`), `into_raw()` hands it on. The tool
turns its own result back and refuses a file where that doesn't give the
source again. Every site it leaves is listed with a line and a reason.

It reads syntax, like the other tools here. Review the hand-overs by hand, above
all where a clean-up function gives back what an IRP holds.

**Pool memory and handles have no such tool.** Allocations and opens into a
local variable, counted with the same walk on 31 December 2026:

| | Pool memory | Kernel handles |
|---|---:|---:|
| Into a local variable | 648 | 286 |
| Already owned by a guard | 15 | 0 |
| Each way releases it once (releases) | 114 (121) | 99 (165) |
| No simple failure check right behind the call | 237 | 105 |
| A way on which the walk sees no release | 102 | 33 |
| Another reason | 180 | 49 |

The third row is what a tool could convert: about one in five for pool memory
and one in three for handles, most of them with a single release. Calls that
store straight into a field aren't in the table; neither are three files the
parser couldn't read at the time. A way without a visible release isn't
necessarily a leak, as the pointer may have been passed on. A guard type for
handles is undecided.

### Project-wide triage

Use the project mode to look beyond the kernel census. Run it from a Git
worktree with the Cargo dependencies and target libraries already installed.

~~~sh
tools/codegen unsafe-lower --project --json --sites > /tmp/unsafe-project.json
jq '.operations, .classes, .parse_errors, .eligible' /tmp/unsafe-project.json
jq '[.functions[] | select(.class=="review_pointer") | {file,line,name,pointer_uses}][:20]' /tmp/unsafe-project.json
jq '[.functions[] | select(.operations.raw_deref>0) ] | sort_by(-.operations.raw_deref)[:10]' /tmp/unsafe-project.json
jq '.sites["sdk/lib/rust/ntoskrnl-rust/src/ARM3/helpers.rs"][:10]' /tmp/unsafe-project.json
~~~

- The source scan reads tracked Rust across the repository, including staged
  translations without a Cargo package. Paths in project mode are repo relative.
  See `skipped` for generated sources, symlinks and two Virtual Floppy Drive
  resource scripts with an .rs extension. The default mode retains SDK-relative
  paths and the smaller kernel scope.
- The compiler pass uses SDK workspace libraries. ARM64 uses FreeLDR UEFI
  and omits the x86-only kdgdb transport. Host differential tests and
  slist-loom pull in std, and the four generated RPC stubs require the canonical
  widl build. They stay out of this Cargo invocation. Check vioblk separately
  because feature unification with netstack would enable an allocator. The
  tool also checks standalone tools and tests, including usbxhci-host on
  x86_64-pc-windows-msvc. The Windows ntdll oracle, binary link cells and
  standalone files without these manifests have source inventory only.
- `file_masks` records evidence from Cargo artifacts' dep-info and diagnostics.
  Bits 0–5 represent i386 UP, i386 SMP, amd64 UP, amd64 SMP, ARM64 UP, ARM64 SMP
  respectively. Bit 6 records standalone host checks. Zero means no evidence.
  A file hit does not prove every item compiled. `unobserved` keeps functions
  without file evidence out of the contract queue. Only matching warnings in
  all six OS checks can trigger `--project --write`.
- `operations` counts distinct E0133 spans by rustc message category.
  Pointer methods, union fields, mutable and extern statics, calls, assembly
  and other operations have separate counts. Unknown messages stay in
  `other`. `implicit_sites` deduplicates by start byte, so operations sharing
  one offset can yield a higher total. The optional `sites` map gives one-based
  line and byte column, half-open byte range, expansion flag and config mask.
  For direct raw dereferences, `access` describes the enclosing expression,
  including `size_of_val` for potentially invalid size-only borrows.
  Macro expansion locations can refer to the definition. Use site totals for
  the whole project, since nested functions can overlap in the ranked list.
- `pointer_uses` groups repeated checked names by syntax. Examine stores for
  write-only destinations, updates for read-modify-write, addresses for
  borrows and values for repeated loads. A value can be implicitly borrowed.
  Preserve conditional reads, ordering around calls and independent aliases.
  Where only the pointee size is needed, use `size_of::<T>()`. Forming
  `&*p` for `size_of_val` already requires a valid initialized pointee.

Tree-sitter 0.24 misparses some casts followed by `<=`. Both inventories
retry those error sites using a same-width comparison in a temporary parser
buffer. The retry must parse cleanly and identify a comparison following a
cast at each original offset. All source slices and edits use original bytes.

Starting from `d48b3f47eea`, the wider pass removed 835 wrappers in 351
files across 126 crates. After merging `5623e79847e`, 23 of those edits
were superseded and the six-way pass removed 289 more wrappers, for
1,101 removals relative to that merge parent.

The separate pointer review replaced 29 uses of
`size_of_val(&*...)` with type sizes, including the null gpsi in DriverEntry.
The kernel implementation census changed from 51,910 to 51,855 unary
dereferences. Explicit blocks there rose from 1,029 to 1,043 as output
writes and reads gained local unsafe scopes. All 12,331 unsafe function
contracts stayed in place.

For the remaining pointer queue, prioritize size-only borrows, then multiple
stores on mutually exclusive exits. Keep reads around locks, callbacks,
volatile accesses, device mappings and user probes distinct until their
protocols are understood. A repeated name alone cannot justify replacing
the raw pointer with a reference.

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
