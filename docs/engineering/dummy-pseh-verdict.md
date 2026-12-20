# DUMMY_PSEH Verdict — Replace the Semantics in Rust, Not the Mechanism in C

**Status (2026-12-20): verdict in force; reference.** The dead-handler scan has been at 0 since 2026-11-21 (`536a9761765`).
Owner: none. **Open:** the rest of Tier 1 step 1's callers, and the 8 fastfat sites that wait for untranslated
functions (step 3). Tier 2 is deferred.

Last updated 2026-11-06 (status section, lane `cpp-cluster`); verdict 2026-07-06 (lane
`dummy-pseh-question`). Companion to
[pseh-elimination.md](archive/pseh-elimination.md) (the layer map this supersedes in
direction) and [kernel-exception-handling.md](archive/kernel-exception-handling.md)
(the deferred trap-to-panic bridge — still deferred, see Tier 2).

## The verdict

> **Update 2026-09-26:** Rust kernel code now has real `try_except`/`try_finally`
> (`ntkrnl_sys::seh` over `ntoskrnl/sehtry.c`: native SEH on amd64/arm64, a hand-built
> `fs:[0]` frame on i386). That changes step 3 below: the FS drivers' raise model can be
> wired to its already-translated filters as written, instead of converting every raise
> site to `Result`. Cc/Mm in-page raises, which no `Result` conversion inside cdfs could
> reach, are caught the same way.

**Keep DUMMY_PSEH as the *default* compile mode for C; give Rust code the
three semantics PSEH provided, idiomatically. Kernel-mode catch is no
longer impossible — this lane made it work (see the PoC below) — so
native SEH graduates from "rejected" to "a per-module tool for the
handful of load-bearing C sites," while the Rust program below remains
the direction:**

| What PSEH did | Rust idiom | Status |
|---|---|---|
| 1. Catch hardware faults probing user memory | Validate-first `probe.rs` (`Result<T, NTSTATUS>`) | Exists; SE+OB migrated; keep migrating |
| 2. Catch **software exceptions raised by design** (`ExRaiseStatus`, `MmProbeAndLockPages`, Fat/Cd raise conventions) | **Convert the contract at the callee**: `try_*` Result-returning variants; the raising export survives only as a thin ABI shim for foreign binaries | **The gap. This is the program below.** |
| 3. `__finally` guaranteed cleanup | RAII `Drop` guards (`IrqlGuard`, `SpinLockGuard`, …) | Exists |

**The exception *dispatcher* is infrastructure, not a consumer — it stays and
must remain correct** (it delivers faults/raises to user-mode processes and to
any foreign-compiled driver with real unwind tables). That distinction —
kernel stops *using* SEH but keeps *dispatching* it — was already right in
`pseh-elimination.md` and this audit re-confirmed every piece of it works.

Why this over the alternatives: the direction of the codebase is Rust
(~99%+ of ntoskrnl; only **22** C files with `_SEH2_TRY` remain in the entire
build). Rust has no SEH and doesn't want one — `Result` + `?` + `Drop` *is*
the idiomatic shape of "protected region with cleanup and error propagation."
Rebuilding catch-at-a-distance (any flavor: PSEH_CLANG, native clang SEH, a
panic-unwinder) so that translated code can keep pretending to be C is
backwards. The honest translation of `__try { MmProbeAndLockPages(...) }
__except { Status = code }` is `MmTryProbeAndLockPages(...)?` — and that
conversion is *mechanical* at the callee, where raising and returning are the
same information.

## Evidence base

### A. Real exposure is small and enumerable — not "everywhere, scary"

Of **327** repo files with `_SEH2_TRY`, only **22 are in the actual build**
(identical set on i386/amd64/arm64 — the Rust port already consumed the
rest, including *all* of ntoskrnl's former 14 SEH files and all of win32k).
Classified (full detail: lane analysis, 2026-07-06):

- **Can bugcheck a booted default image** (kernel, loaded, guards
  `MmProbeAndLockPages` against untrusted user buffers): KMDF
  `probeandlock.c`, `tdihelpers/tdi.c` (compiled into afd.sys, reachable via
  any socket), `sptilib.c`, `copysup.c`, `aux_klib.c`. All are *call-shaped*
  raise-catch sites — class 2 above, fixable by Result-contract conversion
  or a reverse shim.
- **App-crash-contained** (user DLLs; a bad caller buffer crashes the
  calling process instead of returning an error): `psapi`, `ws2_32`,
  `advapi32`, `setupapi`, `opengl32`, `eventvwr`, syssetup. Mostly *direct
  dereferences* of caller pointers. Annoying, not fatal; dies with
  translation.
- **Not loaded**: `rdbsslib`/`rxce` (50 of the 327's scariest tries) belong
  to the SMB redirector, which has no service entry in any boot hive.
- **Not real**: fastfat `rust_cohab_stub.c`'s "tries" are the DUMMY shim
  definitions themselves.

On the Rust side, translations preserved DUMMY semantics faithfully:
cdfs-rust/fastfat-rust carry literal no-op `_SEH2_TRY()` shims
(`cdmacros.rs:1453`) with their exception filters (`CdExceptionFilter`,
`FatExceptionFilter`, `FatProcessException`, `CdProcessException`) **fully
translated but unreachable** — dead arms behind `if _SEH2_Volatile0`-shaped
guards. The catch logic exists; only the wiring is dead.

### B. The load-bearing class is raise-by-design — validate-first cannot close it

Validate-first handles class 1 (pre-check the pointer instead of
fault-and-catch). It categorically cannot handle class 2, because the API
*contract* is raise-on-failure:

- `MmProbeAndLockPages` (`ARM3/mdlsup.rs`) **raises** on bad user MDL —
  5 `ExRaiseStatus` sites in that one file. NT-compatible, and every
  internal caller that "handles" the failure is dead code.
- Rust `ProbeForRead`/`ProbeForWrite` (`ex/exintrin.rs:159–193`) raise
  AV/misalignment — these are the NT exports, distinct from the
  Result-returning `probe.rs`.
- 36 live `ExRaiseStatus`/`RtlRaiseStatus` call sites in
  ntoskrnl-rust + cdfs/fastfat/cc crates alone (pool-corruption raises in
  `expool.rs`, quota, wait-limit, uuid, FS error paths), plus ~400 C
  `ProbeFor*` sites still built.
- Terminal behavior today: raise → `RtlDispatchException` finds no scope
  tables (DUMMY code emits none) → `KiDispatchException` →
  **`KeBugCheckEx(0x1E)`**. The only survivable case is a user-pointer
  fault with `PreviousMode == UserMode`, which is delivered to (and kills)
  the offending process.
- This is not theoretical: the field manual's post-shell-ready `C00000D8`
  hunt (cdfs `STATUS_CANT_WAIT` raise), the `[RAISE]`/`[EXRAISE]`
  instrumentation in `rtl-diag/src/exception.rs:97` — added *specifically*
  because unhandled raises bugcheck anonymously — and the
  `amd64-misalign-231` FIXME in `exintrin.rs` are all this class.
- **Live bug found during this audit**: `ex/profile.rs:391` computes
  `probe_result` as unconditionally `STATUS_SUCCESS` around a raising
  `MmProbeAndLockPages`, so its mutex-release/deref/free cleanup arm is
  unreachable — a bad profile buffer bugchecks and leaks. This is the
  poster child for the contract conversion.

### C. The toolchain verdict is stale — and it doesn't change the answer

Empirically re-tested on our exact llvm-mingw clang 19.1.7 (2026-07-06):

- **amd64 + arm64: native `__try`/`__except`/`__finally` compiles today**
  with `-fms-extensions` — correct `.pdata`/`.xdata` scope tables, outlined
  filters, `__C_specific_handler` personality, `_exception_code()` works.
- **Coverage is calls-only**: a direct memory dereference inside `__try`
  does NOT keep the handler alive (LLVM DCEs it; `-fasync-exceptions` is a
  no-op on mingw targets, MSVC-env only). Raise-catch and probe-via-call
  patterns work; `*ptr = x` in the try body silently doesn't.
- **i386: genuinely broken** (`L__ehtable$...` assembler-label errors — the
  32-bit SEH lowering is MSVC-env-only). i386 would need PSEH_CLANG
  (written, disabled, "TODO: debug") — a permanent second mechanism.
- **FORCEINLINE callees inside `__try` become undefined symbols**
  (found 2026-07-10, conformance lane, kmtests): clang refuses to inline
  ANY callee lexically inside a `__try` region (funclet EH restriction,
  every -O level), and our mingw C `__forceinline` is
  `extern inline __attribute__((always_inline, gnu_inline))`
  (`sdk/include/vcruntime/_mingw.h:194`) — **GNU inline semantics, which
  never emit an out-of-line body**. So every header-only FORCEINLINE SDK
  helper called inside `__try` (`RtlSecureZeroMemory`,
  `RtlInitEmptyUnicodeString`, `_InterlockedAdd64` on amd64, …) links fine
  under DUMMY_PSEH and breaks the moment a module flips to
  `_USE_NATIVE_SEH`. Fix pattern: one shim TU per module providing real
  out-of-line definitions **without including the SDK headers** (same-TU
  redefinition of a gnu_inline function is an error) — see
  `modules/rostests/kmtests/kmt_native_seh_shims.c`. Note the C99
  extern-declaration trick (6.7.4p7) does NOT work here — gnu_inline
  inverts it. Budget for this in any future native-SEH migration sweep.
- **The runtime dispatch chain is fully present and real** — this audit
  traced it end-to-end: amd64 ntoskrnl.exe already *contains*
  `__C_specific_handler` + `RtlDispatchException` + `RtlUnwindEx` +
  `RtlVirtualUnwind`; kernel-mode `KiDispatchException` calls
  `RtlDispatchException` on amd64/arm64 (`ke/amd64/except.rs:460`,
  `ke/arm64/stubs.rs:947`); ntdll has the complete user-mode walk
  (`rtl-except` amd64 `.pdata` unwind, i386 `fs:[0]` chain) and exports it.
  arm64's `__C_specific_handler` is translated (`rtl-except/arm64/except.rs:438`)
  and would link the moment something references it.
- **PoC ran (2026-07-06) — kernel-mode catch WORKS end-to-end, for the
  first time in this project's history.** `ntoskrnl/seh_poc.c`
  (`__try { ExRaiseStatus(0xE0DEAD01) } __except(...)`, `-fms-extensions`,
  wired via the cargo-link `c_shims`, called from Phase-1 init) prints
  `[SEH-POC] native __try/__except: caught=1 code=0xe0dead01 (PASS)` on
  serial, and the system continues to a green desktop boot. The full chain
  — raise → `KiDispatchException` → `RtlDispatchException` →
  `RtlLookupFunctionEntry`/`RtlVirtualUnwind` over `.pdata` →
  `__C_specific_handler` → filter → `RtlUnwindEx` → handler — is real and
  correct, translated unwinder included.
- **It only works after fixing a latent target-spec bug this PoC flushed
  out.** On first run the raise **double-faulted at
  `RtlVirtualUnwind+0x165`** (BUGCHECK 0x7F P1=8 — kernel stack exhaustion
  via recursive dispatch: the fatal instruction is the `call memcpy` copying
  a 0x4D0-byte CONTEXT per unwind level). Root cause: **the kernel image
  shipped with no unwind info for any Rust function** — the custom
  `*-kernel.json` rustc targets set `"requires-uwtable": false` (every real
  Windows target sets it `true`; the Win64 ABI mandates `.pdata` for
  non-leaf functions). The image's whole `.pdata` was 380 entries, all from
  the cc-rs C shims; the first Rust frame in any walk hit the bogus
  leaf-fallback (`Rip = [Rsp]`) and the walk went wild. Flipping
  `requires-uwtable: true` (amd64 + arm64 kernel targets) grows `.pdata` to
  ~7,900 entries (~1–3% image size) and the PoC passes. Field manual §9.42.
  **Independent payoff:** this also fixes today's *unhandled*-raise
  diagnostics (clean 0x1E instead of the 0x7F "RtlVirtualUnwind fault
  amplification" cascade the `C00000D8` hunt hit) and makes every
  stack-walk consumer (debugger, `RtlWalkFrameChain`) able to walk Rust
  frames. The PoC stays armed at boot as a permanent self-test tripwire for
  the exception machinery.

So on amd64 (and, pending the ×3 gate, arm64) **native SEH is now a
working, validated option** — for **C**. What keeps it from being *the*
answer: (a) **Rust cannot consume it** *(superseded 2026-09-26: it can, one frame down, through C trampolines; `ntkrnl_sys::seh`, `ntoskrnl/sehtry.c`, all three arches incl. i386, boot-tested by `[SEH-TRY]`)* — Rust has no `__try`; giving Rust
catch semantics still requires the trap-to-panic bridge, which is the
expensive deferred project — so the ~36 Rust raise sites and the dead FS
filters need the `Result` conversion regardless; (b) i386 native SEH does
not compile (`L__ehtable$` assembler errors — MSVC-env-only lowering), so
i386 C would need PSEH_CLANG debugged anyway; (c) calls-only coverage is a
silent trap for deref-shaped try bodies (the user-mode probe class — the
handler quietly never attaches; a lint must guard any module flipped to
native SEH). Where native SEH now *earns its keep*: the five
bugcheck-capable kernel C files (KMDF `probeandlock.c`, afd/tdihelpers,
sptilib, copysup, aux_klib) are all call-shaped raise-catch sites on
amd64/arm64-relevant paths — flipping those modules off DUMMY (per-file
`-fms-extensions`, exactly the seh_poc.c recipe) restores their intended
recovery semantics for a few lines of build config each, without waiting
for their translation. And foreign-compiled modules (MSVC drivers, if ever
supported) get correct dispatch for free — that was always infrastructure
we keep.

### D. User-mode status (for completeness)

`KiUserExceptionDispatcher` (asm, i386/amd64) no longer carries the old
DUMMY_PSEH swallow that resumed continuable software exceptions `< 0xC0000000`:
an exception no handler takes goes second-chance via `ZwRaiseException`, as on
Windows. The dispatcher-side machinery runs a real handler
end-to-end; what's degraded is module-side: `IsBad*Ptr` can't detect bad
pointers (forced-dead except), advapi32/ws2_32/psapi param probes crash the
caller. **First-chance VEH works on all three arches since 2026-11-05**: the C
compiled it out (librtl is built `_NTOSKRNL_`), and rtl-except now gates it on
`RtlpGetMode() == UserMode` instead (`tools/payloads/vehprobe` grades it). VEH
needs no `__try`, so it is the one module-side catch mechanism that works today.
Known TODO: nested-exception
disposition `debugbreak()`s (`amd64/unwind.rs:689,844`).

**Consequence for RPC clients: a failed call kills the caller with exit code 1.** The `RpcExcept`
arm around every stub never runs, the dispatcher resumes the `RPC_S_*` raise (it is `< 0xC0000000`),
`RaiseException` returns, and `RpcRaiseException` then does its "handler continued execution" `ERR`
and `ExitProcess(1)`. Nothing crashes, so no second chance is logged; the only trace is that `ERR`
line. On amd64, wordpad and winver died this way for as long as the spooler was down, because
winspool's printer calls went to a server that was not listening. Until the class-2 `try_` work
reaches rpcrt4, a dead RPC server means every one of its clients dies.

## Status (2026-11-07) — measured, not remembered

The inventory is a lint: **`scan_dead_seh_handlers`** lists every shipping Rust function whose C
twin has an `__except` (or `RpcExcept`) while the Rust catches nothing. Its baseline,
`tools/lint-baseline/scan_dead_seh_handlers.txt`, is the remaining work; `check` fails on any new
row. Each row is tagged by where the twin runs and what its try body does:

| | `raise` (callee raises by contract) | `probe` (C probes user memory) | `other` (bare deref, or a raise further down) |
|---|---|---|---|
| kernel | 0 | 0 | 0 |
| rtl (both) | 0 | 0 | 0 |
| user | 0 | 0 | 0 |

0 in all since 2026-11-21 (235 at the first count, 2026-11-06; 222 after the `raise` rows; 157
after the kernel rows, every one fixed or carrying a reasoned `nolint(dead_seh)`; 135 after
rtl; 106 after the system processes; 62 after kernel32; 0 after the scattered DLLs and
user32). The baseline is empty, so any new dead handler now fails `check`. `raise` means a raiser the Rust still CALLS: a port that turned the C's own
`RtlRaiseStatus` into `return Err` has converted the contract and needs only a probe. Burn-down order: kernel `raise` first (one call from user mode bugchecks the box:
that is how `ReleaseSemaphore` past the maximum was found), then kernel `probe`/`other`, then
user mode (the process dies, not the machine). `tools/payloads/sehprobe` exercises the
user-reachable kernel rows on all three arches; extend it with each fix.

What already landed, which the plan below predates:
- Step 1 is effectively done: 18 crates call `MmTryProbeAndLockPages`, and the direct
  `MmProbeAndLockPages` calls left sit inside `try_except`/`try_finally` (cdfs, fastfat, tdi).
- Real catches exist on both sides: `ntkrnl_sys::seh` (kernel, 2026-09-26) and `ntdll_sys::seh`
  (`try_except`, `rpc_try`; user mode), and first-chance VEH runs on all three arches
  (2026-11-05).
- Step 5's lint is `scan_dead_seh_handlers` (above) beside `scan_raising_probes`; the older
  `scan_dropped_seh_pairs` reads zero only because it matches five raisers per FILE.
- 2026-11-06: the Nt* raise catches (semaphore, mutant, suspend, signal-and-wait, waits) and
  the pipe/mailslot timeout probes. Roadmap: "One user-mode `ReleaseSemaphore` past the maximum".
- 2026-11-06, the rest of the `raise` rows: the fast I/O paths' catches around the cache
  manager (`fsrtl-rust/src/fastio.rs` `cc_caught`), `CcCopyRead`/`CcCopyWrite`'s
  invalid-user-buffer conversion (`cc-rust/src/copy.rs` `copy_or_raise`; sehprobe's
  `cached_read_race` lands faults inside it), `FsRtlInitializeLargeMcb`, mup's
  `BroadcastOpen`, kernel32's Ctrl+C under a debugger, and NULL checks where this tree's
  `ExAllocatePoolWithQuotaTag` returns NULL instead of raising (`NtWriteFile`, `NtUnlockFile`).
- 2026-11-21, the last 57 user rows (lsasrv, samsrv, msgina, advapi32, conutils, conime,
  eventvwr, gdi32, setupapi, syssetup, ws2_32, user32). user32 now catches what its C does: a
  faulting themed hook (uxtheme's Pre/Post WndProc, DefWindowProc, scroll bars, metrics), a
  faulting dialog procedure in `IntCallWindowProcA/W`, a faulting hook procedure in
  `User32CallHookProcFromKernel`, and desktop-heap reads of a window destroyed under the
  caller. IntCallWindowProcA's unicode branch called the wndproc directly instead of through
  `CALL_EXTERN_WNDPROC`, the i386 thunk for wrong-convention wndprocs; fixed. winspool's
  `GetMonitorUI` had been gutted by its own "hand-completion" (`32733e7baf6`) and is restored.
  Three lint fixes: `#if 0` handlers no longer count (epsapi), a twin tie goes to the C tree
  whose CMakeLists names the crate (ddraw-rust ports Wine's ddraw, not the never-built
  `dll/directx/ddraw`), and a ported exported API that catches for its own body no longer
  covers its callers (user32's GetSystemMetrics had silenced LookupIconIdFromDirectoryEx).
  `DhcpRequestParams` carries a `nolint`: the RPC it guards is not in our IDL (roadmap,
  upstream-sync owed list).
- 2026-11-07, every kernel `probe`/`other` row, mostly through `ntkrnl_sys::seh::try_except_all`
  (the plain `__except(EXECUTE_HANDLER)` shape). User-triggerable bugchecks closed on the way:
  the amd64 and arm64 syscall argument copies off an unmapped user stack, i386's (arguments are
  now captured into a kernel buffer, and a user `edx` aimed at kernel memory is refused),
  `MiLockVirtualMemory` touching a NOACCESS/guard page, `NtVdmControl`'s page-0 write. Also the
  Cm queries, `ObQueryNameString`, `MiQueryMemoryBasicInformation`, npfs, `MmCreateTeb`, the
  token privilege copy. Bugs found beside them: `KsAllocateExtraData` wrote every header to the
  same offset; ksecdd had stopped hashing the environment into its entropy; mup raised holding
  its locks and double-completed a create IRP; `RawMountVolume`'s NULL check was dead (the call
  raises). Waivers state their reason in the code: kernel-only buffers (fsrtl notify, afd),
  stubs, KDBG, the bugcheck halt, the system-thread filter that only bugchecks.
- The lint now credits catching helpers crate-wide, `try_except_all`, `KmProtectedCopyMemory`,
  and counts `IoCreateStreamFileObject*` as raisers.
- 2026-11-07, every rtl row (and ntdll's libsupp copies). The heap's wild-pointer checks
  (`RtlFreeHeap`, `RtlMultipleFreeHeap`, `RtlCreateHeap`'s parameter capture), DbgPrint's
  formatting of caller strings, the frame walkers, resource lookup (an access violation becomes
  the status, as `page_fault()` filters), `RtlCopyMappedMemory` (in-page errors only), the
  SID/ACL/SD validators, the thread pool's work-item callbacks. `RtlInterlockedPopEntrySList` on
  amd64/arm64 had no protection at all (only i386 has fault labels): a pop racing a free read a
  freed entry and faulted; it now retries when the header moved, and arm64 does the guarded read
  outside its LDAXP/STLXP window. `rtl-strings` guards only under `kernel`: the boot loader and the
  host difftest link no SEH trampoline. DbgPrint's `DBG_PRINTEXCEPTION_C` raise to a user-mode
  debugger was ported 2026-11-21, once the arm64 `RtlRaiseException` resume bug (fixed
  2026-11-08) stopped blocking it: a debugger that handles the raise takes the string, and one
  that passes it on lands in our catch and the print falls through to DebugPrint.
- The lint's function parser missed generic helpers whose bounds hold `->`
  (`fn f<F: FnOnce() -> T>`); fixed in `twins.rs`. A call to a catching function credits the
  caller, which once let a callee's new catch clear its caller's row falsely
  (`LdrpCheckForLoadedDll`, when `RtlImageNtHeaderEx` gained its catch). Since 2026-11-21 an
  exported API that ports a C function no longer counts as a helper; only crate-internal or
  Rust-only catchers do.
- 2026-11-08, kernel32, all 44 rows: the `lstr*` family (a bad pointer gives 0 / NULL, which
  apps rely on), `Global*`/`LocalUnlock` (a wild handle is caught with the heap lock held and
  the lock is released), the console read/write family (`ERROR_INVALID_ACCESS` on a bad
  caller buffer), `LoadLibraryExW`, `GetModuleFileNameW`, `FindClose` on a garbage handle,
  `DeviceIoControl`, the APC dispatcher, and `OutputDebugStringA`, whose
  `DBG_PRINTEXCEPTION_C` killed the process when a debugger passed it on. (2026-11-21: its
  `!BeingDebugged` shortcut to DbgPrint, our own workaround from 0977613c9f3 for the broken
  catch, is gone from both the Rust and the C, so an undebugged process reaches the DBWIN
  monitor path again.) Its inner "faulted
  during output" also printed after every successful write. Three rows are `nolint`:
  `IsBadReadPtr`/`IsBadWritePtr` query memory and never touch it, and nls_subst's private
  `lstrcpynW` works on its own buffers. Divergences from the C: `IntWriteConsoleOutput` frees
  its capture/heap buffer on the fault path the C leaked. Found on the way: `LocalUnlock` of
  an unlocked block stored a lock count of 1 (the C leaves 0), locking it for good.
- 2026-11-08, the system processes, where a crash ends the session or the machine: ntdll's
  loader (DllMain and TLS callbacks for every attach/detach, `LdrpInitializeProcess`, import
  snapping, `LdrpGetProcedureAddress`, enumerate/unload, the loader lock, the verifier
  provider), services' RPC handle checks, smss's `_main` and SM API dispatch (through
  `SmpUnhandledExceptionFilter`, so a fault names itself in the hard error), winlogon's
  notification DLLs and logon sound, and csrss's consrv/usersrv paths that read client data
  (the console settings section, `vgafonts.cab`, hard-error format parameters). Divergences
  from the C: `LdrpGetProcedureAddress` returns the exception code where the C returned
  STATUS_SUCCESS with no address written; the arm64 IAT snap advances past a faulting thunk
  where the C would retry it forever. Two rows were lint mis-pairings, fixed in `twins.rs`:
  csrss.rs's `_main` tied smss.c and csrss.c and took smss.c alphabetically (a same-stem C file
  now wins the tie), and win32k's `DrawFrameControl` paired with user32's hook wrapper after
  ntuser/draw.c retired (win32k no longer pairs with user32/gdi32 sources).
- winsrv's TUI frontend (not built in C: `TUITERM_COMPILE` is off) declared header macros
  (`RtlStringCbPrintfA`, `ConsoleOutputUnicodeToAnsiChar`, `CreateWindowW`) as externs that
  nothing exports. windows-gnu objects are not function-sectioned, so dead code survives or
  not by which codegen unit it lands in: an unrelated edit made the link fail. They are Rust
  functions now.
- Do NOT catch around `KiInitializeContextThread` for a hand-built thread: its stack is the
  one running, and the trampoline's frames overlap where the context setup writes (arm64 hung
  at boot). KeInitThread catches only when there is a user `Context`.

## The program — Tier 1: convert raise contracts to `Result` (do this)

Mechanical, incremental, each step independently smoke-gateable:

0. ✅ **LANDED (2026-07-08/10, crash-value lane)** — ~~Land the
   `requires-uwtable: true` fix + the boot self-test~~: shipped with the
   uwtable sweep + shared panic handler + user-SEH self-test
   (`466f0096bc3`) and the arm64 unwinder fixes from the fex lane
   (EstablisherFrame=x29, E==1 epilog-index — `f74ee598fa1`/`c447dbdfcdb`).
   Rust frames ship real `.pdata`/`.xdata` on all arches and the unwinder
   works (field manual §9.35). The WinDbg-attach capstone landed too
   (`windbg-kd-attach-handoff.md`).
0b. **Flip the five bugcheck-capable kernel C files to native SEH**
   (amd64/arm64): KMDF `probeandlock.c`, `tdihelpers/tdi.c` (afd),
   `sptilib.c`, `copysup.c`, `aux_klib.c` — call-shaped handlers, the
   validated seh_poc.c recipe, restores real recovery for bad user buffers
   through KMDF/AFD without waiting for translation. (i386 keeps DUMMY
   there; its exposure is the same as today's, not worse.)
1. **`MmTryProbeAndLockPages(mdl, mode, op) -> NTSTATUS`** in mdlsup.rs
   holding the real body; `MmProbeAndLockPages` becomes
   `if let Err(s) = try { ExRaiseStatus(s) }` — a 5-line NT-ABI shim.
   Migrate the ~12 internal Rust callers to the `try_` form. This alone
   fixes the profile.rs bug class and the KMDF/afd bugcheck exposure path
   from the kernel side.
   **DONE 2026-09-25 for the function and three callers** (`MiDoMappedCopy`,
   `MmProbeAndLockProcessPages`, `ex/profile.rs`); `#[no_mangle]`, so any crate
   linked into the kernel image can declare it. Still raising, to migrate: iomgr
   (`iofunc.rs` ×4, `irp.rs` ×2), `ex/sysinfo.rs`, and the driver crates (afd, cdfs,
   fastfat, classpnp, ks, mup, cdrom, win32k `mem.rs`), which also need it in
   `ntoskrnl.spec`. Each site must reproduce its C handler, not just swallow the status.
2. **Same split for the probe exports**: raising `ProbeForRead/Write`
   (exintrin.rs) stay as the ABI edge; internal Rust callers move to
   `probe.rs`. Grep-audit: no internal Rust caller of a raising export.
3. **DONE for cdfs (2026-09-26), via real SEH rather than `Result`.** `CdFsdDispatch`,
   `CdFspDispatch`, `CdPerformVerify` and `CdProcessException` run under
   `ntkrnl_sys::seh::try_except` with the translated `CdExceptionFilter` /
   `CdProcessException`; all 35 `__finally` sites are `try_finally`; the four
   `__except(EXECUTE_HANDLER)` sites (the two MDL locks, `SafeZeroMemory`, the directory
   buffer fill) are real. appstorm's `fsraise` check forces a cdfs raise at every run.
   **DONE for fastfat (2026-09-26)**, the same way: `crate::seh` (fastfat-rust/src/seh.rs)
   adds `fat_try_except`, which takes the ADDRESS of the IrpContext local because the FSD
   entry points assign it inside the body, and moves `FatRaiseStatus` /
   `FatNormalizeAndRaiseStatus` / `FatResetExceptionState` from C stubs into Rust so they
   set `IrpContext->ExceptionStatus` as the macros do (the filter keys on it).
   `FatProcessException` and `FatPerformVerify` were hand-retranslated: the first never
   completed the Irp, the second took its arguments as pointer-to-pointer. 207 of 215 C try
   sites converted; many finallys regained abnormal-unwind code the translation had
   dropped, and ~40 unrelated translation bugs surfaced in the converted regions were fixed
   (see the commit). appstorm's `fsraise` now forces a fastfat raise on arm64
   (`FatNotifyChangeDirectory` on a delete-pending directory -> STATUS_DELETE_PENDING).
   **Owed:** the other 8 sites live in `FatQueryRetrievalPointers`, `FatGetVolumeBitmap`
   and `FatGetRetrievalPointers`, which were never translated and are still
   `STUB_BUGCHECK`s in `drivers/filesystems/fastfat/rust_cohab_stub.c` (as is
   `FatInvalidateVolumes`); convert them when they are translated.
   Original plan for reference:
   **Re-wire the translated FS filters**: cdfs/fastfat error paths call
   `Cd/FatExceptionFilter` + `Cd/FatProcessException` **explicitly on
   `Err`** instead of via the dead `_SEH2_EXCEPT` arm; `Cd/FatRaiseStatus`
   becomes an early-return of `Err(status)` within our crates. The filter
   logic is already translated and correct — only the wiring is dead. This
   is a rustconv-automatable pattern (Stage-2 probe-migrate cousin);
   `docs/engineering/rustconv-pipeline.md` gets a "raise-migrate" stage.
4. **Triage the remaining raise sites** (36 in Rust): keep the raise where
   dying loud is correct (pool corruption in expool.rs — that's a
   bugcheck-worthy invariant), convert where user input can trigger it
   (quota, wait-limit, uuid, anything reachable from a syscall).
5. **Lint it shut**: extend `vibeos-cli check` with a raise-reachability
   scan — no raising export called from internal Rust outside the ABI-shim
   allowlist; no new no-op `_SEH2_*` shims. Same 0-NEW baseline-diff gate
   as the silent-failure scans.
6. **Residual 22 C files**: leave under DUMMY. The five kernel
   bugcheck-capable ones become no-ops once step 1 lands (their `__try`
   guards a callee that no longer raises for kernel-internal paths) or get
   reverse shims per pseh-elimination.md; the user-mode ones die with
   translation. rdbss/rxce stay parked until the SMB redirector is real.

## Tier 2: the trap-to-panic bridge stays deferred

`kernel-exception-handling.md`'s `try_user_access` bridge is the *only*
mechanism that can close the residual class-1 gap validate-first leaves:
the probe-to-use race (user unmaps between `probe_read_user`'s check and a
later direct access) and hot paths that want fault-and-catch instead of
double-touch. Its decision tree remains correct — pull it forward only if
win32k/measured reality surfaces a structurally-fault-dependent pattern, a
CVE-class "malicious pointer bugchecks the box" incident, or the residual
race is observed in the wild. Tier 1 does not conflict with it; it shrinks
the surface Tier 2 would have to cover.

## What it costs, what it buys

- **Cost**: step 1–2 are a day-ish each (callee split + caller migration +
  gate ×3); step 3 is the big one but automatable (rustconv raise-migrate
  over cdfs/fastfat/cc error paths); step 5 is a scanner in the existing
  lint family. No unwinder, no new runtime mechanism, no binary-size or
  panic-model change, no `panic="abort"` fight.
- **Buys**: every "bad user buffer → 0x1E bugcheck" path through
  MDL/probe/FS raise becomes a returned `NTSTATUS`; the translated-but-dead
  FS retry/verify machinery comes alive; the raise-by-design class stops
  growing (lint); and the remaining SEH story fits in one sentence:
  *"Rust returns `Result`; the NT raise ABI is a shim at the edge; the
  dispatcher serves foreign code and user mode."*

## First increment (concrete, this lane)

`MmTryProbeAndLockPages` + migrate its Rust callers + fix
`ex/profile.rs:391` + smoke ×3. Small, high-value, and exercises the whole
pattern the rest of the program repeats.
