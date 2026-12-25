# Re-architecting the kernel along Rust seams

**Status: SCOPING, 2026-12-12.** Roadmap Phase 1 item 3 (`docs/product/vibeos-roadmap.md`,
"Phase 1"; Tier 2 crate-split and trampoline bullets; §6). Rechecked 2026-12-20: steps 1-6 of §6 are not
started. The kernel-safety work has meanwhile landed its own `ObRef` and IRP ownership types
([`kernel-safety-design.md`](kernel-safety-design.md)), so settle §4 against those first.
Owner: none. **Next:** step 0 (census baseline): its precondition, retiring the i386 kernel, was met on 2026-12-24 (`cf86ca76914`). Numbers
are measured at worktree HEAD `a8c07cc12c5` unless marked *inferred* or attributed.

**Summary.** The crate split is further along than its plan says (ex landed; only ke and
mm/ARM3 remain, 148K LOC). Its severance rule left ~2,200 hand-written `extern` declarations
across the kernel crates, 155 names declared in two or more crates. That is the same "two
copies of the truth" the trampoline refactor exists to kill, so the two are one program:
**generate cross-crate declarations from one authority, then finish the split on top of the
generator.** Safe ownership comes after, as three small types (object reference, IRP, MDL) in
a new crate below the subsystems. Of §6, 6a is already done, 6b is mostly done or not worth
doing, and 6c should be dropped.

---

## 1. What already exists (link, don't repeat)

| Doc | Owns |
|---|---|
| [`ntoskrnl-crate-split-plan.md`](ntoskrnl-crate-split-plan.md) | extraction recipe, the six severance rules, rebuild numbers (20.5s to 11.2s) |
| [`kernel-rust-idioms-design.md`](kernel-rust-idioms-design.md) | reachability ceiling (DDK-ABI vs private objects), IRP façade idea, guard typestate, asm safety |
| [`rust-in-kernel.md`](rust-in-kernel.md) | cohab/cargo-cell link mechanics |
| [`rust-port-status.md`](rust-port-status.md) | coverage (ntoskrnl: 0 lines of C compiled) |
| [`export-trampoline-design.md`](export-trampoline-design.md), [`unsafe-reduction-plan.md`](unsafe-reduction-plan.md) (on master, `d6554669ee8`) | **source of truth** for trampolines (EngMulDiv pilot, `tools/codegen trampoline`) and for unsafe measurement (`tools/codegen unsafe-census`, `fea2e077d20`) |

Two of these were stale. The crate-split plan's status block (corrected 2026-12-20)
and `rust-port-status.md` "Kernel crate topology" both said ex is *parked*
and the monolith is 170K. The plan's own body says ex landed (the `[T; 0]` extern-array bug),
and `kernel-rust/Cargo.toml` depends on `ex-rust`. Second, the idioms doc's "Phase 1 bulk
breakout" (same-signature `Foo_rs` pass-through, gate-once across all exports) is
**superseded** by the trampoline design, which converts a provider and all its direct callers
together. The trampoline design states that a trampoline forwarding to an unchanged unsafe
body earns no reduction. This doc follows the newer design.

## 2. Current shape (measured)

### 2.1 Crates

The method: `find <crate>/src -name '*.rs' | xargs cat | wc -l`. no_mangle is
`grep -E '^\s*#\[(unsafe\()?no_mangle'` and counts cfg variants, so the i386 fastcall and
non-x86 pairs are counted twice. 200 `extern "fastcall"` definitions exist.

| Crate | LOC | `#[no_mangle]` | | Crate | LOC | `#[no_mangle]` |
|---|--:|--:|---|---|--:|--:|
| **ntoskrnl-rust** (monolith) | 147,640 | 1,899 | | ps-rust | 25,929 | 252 |
| iomgr-rust | 45,553 | 348 | | ob-rust | 23,830 | 168 |
| ex-rust | 43,412 | 466 | | fsrtl-rust | 21,734 | 135 |
| se-rust | 37,044 | 269 | | kdbg-rust | 14,049 | 99 |
| config-rust | 34,426 | 296 | | kd64-rust | 12,377 | 284 |
| pnpmgr-rust | 27,522 | 152 | | fstub-rust | 12,209 | 93 |
| 11 smaller (lpc, dbgk, cc, wmi, po, kd, inbv, rtlk, vdm, vf, dbgprint) | 37,857 | 582 | | **kernel-rust** umbrella | 1,674 | 1 |

Total: 23 body crates, ~485K LOC, **4,962** `#[no_mangle]` lines. `ntoskrnl/ntoskrnl.spec`
has 3,492 non-comment lines. `ntkrnl-sys` (bindings) is 528,524 LOC. Every extracted crate's
only Rust dependencies are `ntkrnl-sys` + `dbgprint-rust` (+ `win32macros-rust` for ex). All
cross-subsystem calls are link-time symbols, as the plan's rule 1 requires.

**The remaining monolith** is ke 66,736, ARM3 48,548, mm 14,274, pnpmgr residue 4,324, arch dirs
(i386 2,820, arm64 1,199, arm 1,073, amd64 977), kse 2,483. The plan's figures (ke 58K, mm+ARM3
59K) are July's. ke grew. Coupling inside the monolith (`crate::<sub>` path mentions) is small:
ke→ARM3 5, ARM3→ke 5, ARM3→mm 8, mm→ARM3 20, mm→ke 7. The `ke↔ARM3` cycle the plan feared is
single-digit in each direction.

### 2.2 The hand-written boundary (the thing to delete)

Single-line `fn X(...);` foreign declarations across the 22 crates (all but dbgprint) number **2,175**, with
1,360 distinct names. 1,051 are in the monolith, 180 in iomgr and 136 in ex. **155 names are
declared in two or more crates.** `KeRaiseIrql`/`KeLowerIrql` are declared in 10 each,
`KeGetPreviousMode` in 9. This is a floor, because multi-line declarations are not counted. The
`50ed118f1e7` campaign drove `clashing_extern_declarations` to 0 *within* crates.
Cross-crate drift has no equivalent gate except `scan_extern_decl_drift` (baseline 70) and
`verify_ffi` (160). `scan_cc_mismatch` is down to 14, although the roadmap still says 316.

Many exports already have a trampoline shape by hand. 23 `fn *Inner` bodies exist behind dual
ABI exports, for example `IofCompleteRequest` / `IofCallDriver` →
`IofCompleteRequestInner` / `IofCallDriverInner` in `iomgr-rust/src/irp.rs:1305-1539`. The
generator should recognise this shape and not fight it.

### 2.3 Raw ownership traffic

These are call sites in the 22 kernel crates (all but dbgprint), excluding `fn` declaration lines.

| What | Sites | Notes |
|---|--:|---|
| `Ob[f]ReferenceObject*` | 677 | of which `ObReferenceObjectByHandle` 428 |
| `Ob[f]DereferenceObject*` | 1,586 | ps 286, iomgr 256, lpc 181, ob 148, se 147, monolith 129 |
| IRP originate (`IoAllocateIrp`, `IoBuild*Request`) / `IoFreeIrp` | 147 / 44 | kernel-originated IRPs: the ownable half |
| `IoCallDriver` / `IoCompleteRequest` | 149 / 146 | |
| `IoSetCancelRoutine` / `IoAcquireCancelSpinLock` | 48 / 39 | cancel handoff |
| `PIRP` / `PMDL` type mentions | 529 / 177 | one `*mut IRP`; everything goes through the bindgen typedef |
| `IoAllocateMdl` / `IoFreeMdl` / `MmProbeAndLockPages` / `MmUnlockPages` | 16 / 29 / 8 / 19 | small, so a good typestate pilot |
| `Tail.Overlay` pokes / `IoGetCurrentIrpStackLocation` | 190 / 64 | DDK-layout fields, which stay raw |
| `impl Drop` in kernel crates | 3 | `PfnLockGuard` (ARM3/helpers.rs:1583), two in config |
| guard constructions | 93 | `SpinLockGuard` 31, `IrqlGuard` 30, `PfnLockGuard` 24, `SpinLockAtDpcGuard` 8 (types in `ntkrnl-sys/src/guards.rs`) |
| `static mut` | 2,422 | |

The `scan_ob_refcount` baseline holds **8 known `OBREF_LEAK_RETURN` sites**: dbgk ×3, ex/profile,
ARM3/sysldr, mm/section, ps/process, ps/thread. These are real leak-on-early-return paths, and
they are the natural first customers of an RAII reference.

From the attributed unsafe census (`3276531febd`, not re-measured here), ntoskrnl-rust has
2,163 unsafe functions out of 2,348 and 8,933 unary derefs, with KE at 4,759 derefs and ARM3 at
2,556.

## 3. Target seam architecture

```
L3  kernel-rust        umbrella staticlib; extern crate per subsystem (unchanged)
L2  ke  mm  ex  ob  io  ps  se  config ...   subsystem crates, bodies are native Rust fns
      └─ each provider owns GENERATED ABI adapters (#[no_mangle] extern "system"/"C")
L1.5 ntos-api          GENERATED declarations of every cross-crate kernel symbol, one each
L1  ntos-safe          ObRef<T>, OwnedIrp/IrpRef/PendingIrp, Mdl<State>, the guards
L0  ntkrnl-sys         bindgen layouts + inline intrinsics (unchanged; rebuild-everything blast radius)
```

**The seams follow the plan's subsystem lines.** The open split is ke as the hub, with mm and
ARM3 as one crate (they share PFN/VAD state and the 20+8 cross-mentions). The arch dirs fold
into ke under `#[cfg]`. kse and the pnpmgr residue fold into iomgr or pnpmgr. Do not split ARM3
from mm. That seam is a historical ReactOS directory name, not an ownership line.

**`ntos-api` replaces the 2,175 hand declarations.** It is a generated crate. For each kernel
export it holds exactly one `extern` declaration, produced by the trampoline generator from the
same resolved signature as the provider's adapter (`export-trampoline-design.md` steps 1–3).
Every subsystem depends on it. It depends on nothing but `ntkrnl-sys`, so it does not break the
plan's rule 1, because no subsystem depends on another subsystem. It changes only when a
signature changes, and then everything that should rebuild does. Rule 5's latent ABI-mismatch
class becomes a generator conflict at generation time instead of an i386 undefined-symbol at
link time.

**Native cross-crate calls are an open design choice (Q1).** Within a crate, the trampoline
design already gives callers the typed native function. Across severed crates there are two
routes. (a) Callers keep calling the ABI symbol through `ntos-api`: zero new mechanism, but no
typed signature at the call site. (b) `ntos-api` also declares `extern "Rust" { fn
__nt_ob_reference_by_handle(...) -> Result<ObRef<_>, NTSTATUS>; }`, the provider defines it
`#[no_mangle] pub fn`, and a safe `#[inline]` wrapper sits in `ntos-api`. That route is stable
Rust, the same compiler builds both sides, and it carries `ntos-safe` types across the seam.
It is unproven here. Pilot it on one subsystem pair before committing, and check the symbol is
not added to the PE export table (`--exclude-symbols`/no spec entry).

**`ntos-safe` is new and small, and it is not `ntkrnl-sys`.** Any `ntkrnl-sys` change rebuilds
every kernel crate (plan, "The prize"). The wrappers will churn while they are designed. Move
`guards.rs` there too, keeping re-exports in `ntkrnl-sys` for drivers.

## 4. Safe ownership types

All three wrappers are `#[repr(transparent)]` over the raw pointer. They never alter a DDK
layout: drivers, the vendored C (WDF, ACPICA) and binary drivers read IRP/MDL fields at fixed
offsets (idioms doc, "reachability ceiling"). `into_raw()`/`from_raw()` are the explicit ABI
exits, and those are the only `unsafe` the type exposes.

**`ObRef<T: ObType>`** holds a counted pointer reference. `Clone` calls
`ObfReferenceObject`. `Drop` calls `ObfDereferenceObject`, or the `ObDereferenceObjectDeferDelete`
flavour for refs that may drop at DISPATCH_LEVEL (`ObRefDeferred<T>`). `ObType` supplies the
runtime `POBJECT_TYPE` global (`PsProcessType`, `IoFileObjectType`, ...) so
`ObRef::by_handle(h, access, mode) -> Result<(ObRef<T>, ACCESS_MASK), NTSTATUS>` cannot take the
wrong type. Ownership handed to C, such as stashing in `FileObject->DeviceObject` or returning
through an out-param, goes through `into_raw()`. First customers: the 8 baselined
`OBREF_LEAK_RETURN` sites, then ps/iomgr/lpc (723 of the 1,586 derefs). The win is measurable
as `scan_ob_refcount` reaching 0 and staying there by construction.

**IRP: three types, one rule: whoever holds the value may touch the IRP.**
- `OwnedIrp` is ours and not in flight (`IoAllocateIrp`/`IoBuild*`). `Drop` = `IoFreeIrp`.
  `send(self, dev) -> Sent` consumes it. A completion routine returning
  `STATUS_MORE_PROCESSING_REQUIRED` gets it back as `OwnedIrp`. The 147 originate sites and 44
  `IoFreeIrp` sites live mostly in iomgr, and those are the target.
- `IrpRef<'d>` is borrowed for one dispatch call. `complete(self, status, info, boost)`
  consumes it. `mark_pending(self) -> PendingIrp` is the only way to return `STATUS_PENDING`,
  so returning pending without marking stops compiling. That is a real NT bug class.
- **Cancel stays out of the type.** Ownership after `IoSetCancelRoutine` is decided at runtime
  by an interlocked exchange that a racing `IoCancelIrp` may win. No lifetime can express that.
  Route every cancellable queue through `csq-rust` (`IoCsq*`, already Rust, 74 consumer files).
  Its remove operations return `Option<OwnedIrp>`, so the type system encodes the outcome of
  the race and does not pretend to prevent it. Hand-rolled cancel spin-lock queues (39
  `IoAcquireCancelSpinLock` sites) are migration candidates, not wrapper candidates.
- The idioms doc's IRP *façade* (DTO mailbox) is a later, separate experiment. Nothing here
  depends on it.

**`Mdl<S>` typestate** goes `Allocated → Locked → Mapped`. `MmProbeAndLockPages` raises on a
bad user range, so `lock()` must go through `ntkrnl-sys/src/probe.rs` / `seh::try_except` and
return `Result`. `Mapped` yields `&'m mut [u8]` tied to the MDL borrow, never to the user range
(unsafe-reduction plan step 3). `Drop` unwinds in reverse order: unmap, unlock, free.
Attaching to an IRP moves it: `OwnedIrp::set_mdl(Mdl<Locked>)`, because
`IofCompleteRequestInner` frees `Irp->MdlAddress` chains itself (`irp.rs:1539ff`). The surface
is small (16 allocations, 8 probe-and-lock sites), so this is the cheapest pilot of the three.

**Not wrapped:** `DEVICE_OBJECT`, `KTIMER`/`KDPC`/`KSPIN_LOCK` (read asynchronously by dispatch
code, per the idioms doc), and anything in `Tail.Overlay`/stack locations beyond typed
accessors.

## 5. §6 verdicts (what to do vs drop)

| Item | Verdict | Evidence |
|---|---|---|
| 6a `Obf(De)ReferenceObject` atomic | **Done. Drop the item.** | `ob-rust/src/obref.rs:474-509`: `InterlockedIncrement/DecrementSizeT` on `PointerCount` on every arch, faithful to `ntoskrnl/ob/obref.c:317`. `HandleCount` is interlocked too (`obhandle.rs:541,812,973`). |
| 6a handle-table refs | **Done as designed.** | `ex-rust/src/handle.rs` has 44 interlocked/atomic ops: CAS-locked entries, same as NT. What is left is *ownership* (`ObRef`, §4), not atomicity. |
| 6b pool lookaside | **Done.** | interlocked SList, Kani/loom-tested (`slist-loom`) |
| 6b PFN/"MFN" lock-free lists | **Drop unless profiled.** | `MiAcquirePfnLock` 214 sites + `PfnLockGuard` 24. The PFN lock protects multi-list membership, share counts and PTE state together, and lock-free per-list queues would break those joint invariants. No contention data exists: smoke is 1–4 vCPU TCG. If real hardware (Phase 1 item 4) shows PFN-lock contention under `cpuprof`, the move is a partitioned or per-page lock bit, not lock-free lists. *Inferred, not measured.* |
| 6c futex-style pushlock/fast mutex | **Drop.** | NT dispatcher objects already are kernel wait queues. Pushlocks already spin and then wait (`ex-rust/src/pushlock.rs`, 59 atomic ops). "Futex" is a user-mode concept, and its NT form is `WaitOnAddress` over keyed events (`ex-rust/src/keyedevt.rs` exists; no `RtlWaitOnAddress` in the tree). If an app needs it, that is a small ntdll feature, not an XL kernel rewrite. |
| (new) IRQL typestate guards | **Keep, fold in.** | `IrqlGuard<const L>` from the idioms doc. 93 guard sites today. `KeRaiseIrql`/`KeLowerIrql` are still declared `extern` in 10 crates. Those should become the inline guard. |

## 6. Order, and how each step is proven

**Preconditions (all from the roadmap's own order):** the i386 kernel is retired (§9; met 2026-12-24, `cf86ca76914`). That
deletes the 200 fastcall dual definitions and stdcall `@N` decoration, roughly halving the
generator's ABI matrix, so starting trampolines before it is wasted work. Also: `unsafe-scope`
has landed, and the trampoline generator meets its own "Expansion criteria" (target
preprocessing, persisted provider evidence, negative fixtures).

| # | Step | Proven by |
|---|---|---|
| 0 | Refresh the stale crate-split status, take an `unsafe-census --json` baseline of the kernel crates | doc diff, census JSON + commit id |
| 1 | `ntos-safe` + `ObRef`; convert the 8 baselined leaks | host unit tests against a mock header (pattern of `win32k-rust/tests/rect_host.rs`); `scan_ob_refcount` 8→0 with baseline deleted; kmtest `ObReference ObHandle ObType ObQuery`; smoke ×3 |
| 2 | Generator emits `ntos-api` for one leaf pair (e.g. lpc's 53 exports + its callers); then all extracted crates | PE export table identical per arch (name, ordinal; RVAs may move), which is the trampoline design's `llvm-readobj --coff-exports` check made a tool; `scan_extern_decl_drift`/`verify_ffi` only fall; `./vibeos-cli check`; smoke ×3 |
| 3 | Split mm(+ARM3) then ke, *consuming* `ntos-api` instead of hand-writing externs (recipe otherwise unchanged) | the plan's recipe: `llvm-nm` symbol presence, export diff, lint baselines as pure relocation, smoke ×3, `--clean` build ×3; kmtest `Ke* Mm*` subset. ke last, and alone: "a bad severance here hangs every arch" |
| 4 | `Mdl<S>`, then `OwnedIrp` for kernel-originated IRPs in iomgr | kmtest `IoIrp IoMdl MmMdl IoReadWrite MmMapLockedPagesSpecifyCache`; `--tripwire "SPECIALPOOL=Irp "` (`TAG_IRP`, `irp.rs:120`; on master it covers only IRPs not served from the per-CPU lookasides; smp-bringup's `apc-uaf` branch makes `IoAllocateIrp` skip the lookaside while special pool covers `'Irp '` (Windows verifier behaviour), so require that to have landed) on all arches; `irp_trace` armed (`irp.rs:1461`) to catch double completion; smoke ×3 |
| 5 | `IrpRef`/`PendingIrp` + csq migration in our own drivers, one driver per batch, hottest first (classpnp, fastfat, cdfs, usbport, atapi) | per-driver `modrun` suite vs its `_c` oracle where one exists; `cancelstorm` payload for cancel paths; `usbstorm`/`kmtest-pnpstorm` where relevant; smoke ×3 |
| 6 | Native cross-crate calls (Q1 option b), if piloted green | unsafe-census delta per crate (unsafe fns without ABI must fall); no export-table change |

Steps 1 and 2 are independent and can run in parallel. Step 3 needs 2. Steps 4–5 need 1.
Difftest-contract (`rustconv difftest-contract`) fits pure helpers that the wrappers expose
(MDL page-count math, IRP stack-location arithmetic). It does not fit ownership, which
only a booted kernel exercises.

## 7. Risks

- **ABI with C that still exists.** Vendored WDF (KMDF) and ACPICA are C. Third-party binary
  drivers are the project's reason to exist. Mitigation: wrappers are layout-transparent, and
  every step's acceptance includes an unchanged export table. Nothing changes a DDK struct.
- **NT semantics that resist ownership.** Cancel races (§4); `STATUS_MORE_PROCESSING_REQUIRED`
  reclaiming an IRP mid-completion; master/associated IRPs (`MasterCount` in
  `IofCompleteRequestInner`); MDL chains; object refs held across an APC or a deferred delete;
  drops at DISPATCH_LEVEL. Each is handled by an explicit `into_raw` exit, not by a cleverer
  type. Where a type cannot say it, the code stays raw and gets a `// SAFETY:` note.
- **Behaviour drift from RAII.** Moving a dereference to `Drop` changes *when* it happens.
  Guards dropped late caused real bugs (`guard_drop_late` lint exists for this). Last-reference
  deletion under a held spinlock is the specific trap, and `ObRefDeferred` exists for it.
  Review every conversion's drop point against the C, as the IRQL-RAII queue already learned
  ("trivial" labels ~50% wrong).
- **Compile/link.** `ntos-api` is a high fan-in crate. A signature change rebuilds every
  kernel crate, which is correct but costs a full kernel rebuild. Generic wrappers
  monomorphize per crate under `lto=false`/`cgu=256`, so code size grows slightly *(inferred,
  measure at step 1)*. `extern "Rust"` natives add symbols to the link but must not reach the
  export table. ke/mm splits raise the crate count. The per-iteration floor (~11s archive +
  `lld`) is unchanged.
- **Generator scope creep.** The July note records two dead-end shortcuts, and the trampoline
  design says never bulk-apply a mismatch list. Keep the pilot grammar narrow and widen it by
  fixtures.

## 8. Open questions for the user

1. **Cross-crate natives (§3 option b):** pilot `extern "Rust"` declarations in `ntos-api`, or
   keep ABI-only calls across crates and confine typed natives to intra-crate?
2. **Is compile time still a goal of the split,** or only seams? If only seams, the ke/mm split
   can wait until after `ObRef`/MDL/IRP, and the single `ntos-api` crate is fine. If compile
   time matters, `ntos-api` should be per-subsystem to cut fan-in.
3. **Confirm the §6 drops** (6a done, 6b PFN lock-free and 6c futex dropped). Should the roadmap
   §6 section be rewritten to the "new" guard-typestate row?
4. **IRP façade** (idioms doc): keep it parked behind §4's ownership types, or schedule it as
   an arm64-only experiment?
5. **Driver-side IRP ownership (step 5)** touches paid translations of the DDK class drivers (classpnp/cdrom/disk).
   Is a per-driver migration acceptable, or should drivers stay raw and only ntoskrnl adopt the
   types?
