# Promoting amd64 to the primary x86 arch

> **Status 2026-12-25:** cut steps 1-6 are on master. The native i386 kernel, HAL, boot loader
> and drivers are deleted (step 6, `cf86ca76914`, batch 527, landed 2026-12-25; the commit is dated 2026-12-24: 211 files, about 1.03M
> lines, most of them generated i386 driver bindings). The commit before the cut is tagged
> `i386-kernel-final` (`231ff199509`). The gate no longer boots i386 (step 4, `396c13aa210`,
> 2026-12-23; `tools/gate-arches.txt` is amd64 and arm64) and the tools refuse to boot it (step 5,
> `24ef5b21314`, 2026-12-24). i386 is still built, as user mode for WoW64: the cut's merge
> message says SysWOW64 on the amd64 media keeps the same 866 files.
>
> **Owner:** the `research` lane (user decision, 2026-12-20).
>
> **Step 7:** i386 user mode is built with SSE2 on the builtin triple; no build passes `-sse,-sse2`
> or uses nightly. **Next:** the code the cut left behind, listed in "Left over after the cut" at the
> end of step 6.
>
> **Done when:** that list is empty. The i386 user-mode build stays.

**Goal: when someone downloads an ISO to try vibeos, it is the amd64 one, and x86
applications run well on it.** Deprecating i386 as a *shipped* arch is the
follow-on prize (a real pile of tech debt retires with it).

**DIRECTION SET 2026-09-13: the 32-bit KERNEL is approved for deprecation.** The
owner's framing, relayed through `control-plane`: *"regarding i386, yeah we'll
need the DLLs and stuff, but we can drop the 32-bit kernel."* That is precisely
the split this document is built around and which the next section derives, so
the reframe below is no longer a finding awaiting a decision — it is the
direction. What retires is the i386 kernel, HAL and boot path; what stays is the
i386 user-mode PE set, for as long as we run x86 apps at all. No date attaches to
it and nothing here proposes ripping it out in one go; see **Sequencing**.

Opened 2026-09-13 by the `research` lane, as a survey. The depth work below was
mostly owned by `wow64-amd64` when this was written; the split has since been
resolved and most of it is now `research`'s — see **Ownership**, which is the
one place that answers it.

---

## The finding that reframes the goal

**i386 does not go away when the i386 kernel does.** SysWOW64 on an amd64 livecd
is populated *from a sibling `build-i386` tree* — `dll/win32/wow64cpu/CMakeLists.txt`
stages the full transitive import closure of the stock guests (computed by
`wow64-closure.py`, all-or-nothing, `FATAL_ERROR` on a partial set) out of
`${REACTOS_SOURCE_DIR}/build-i386/...`, plus the nine probe guests from
`build-fex-hello/` and ~15 stock applets. A WoW64-capable amd64 ISO literally
contains i386-built binaries, because that is what a 32-bit process loads.

So the thing that can retire is the i386 **kernel, HAL and boot path**. The i386
**user-mode build** has to survive for as long as we support running x86 apps —
which is the whole point of the promotion. Worth stating plainly because the
tree currently implies otherwise: `sdk/cmake/gcc.cmake:638` says *"That cell is
retired by the wow64 lane (i386 kernel goes away), not fixed here."*

That is optimistic as written, and the reason is one line up. `add_cargo_module`
gates on `ARCH STREQUAL "i386"` alone (`gcc.cmake:638-645`, `:803-807`), so
**every** i386 `*-cargo` cell gets nightly + `-Z build-std` + the custom
`i686-kernel.json`, user-mode ones included — `dll/ntdll`, `base/system/smss`,
`winlogon`, `lsass`, `services`, `csrss`, `basesrv`, `mlang`, `cabinet`. But the
reason for that cell is `rustc-abi: x86-softfloat`, which is a *kernel-mode*
constraint (no SSE at kernel IRQL). User-mode i386 has no such problem and
`i686-pc-windows-gnu` is a builtin stable triple.

**DONE 2026-10-14 (`bcb0fe0b676`), was "worth one experiment, not yet tested":** split the i386 cargo cell by
`KIND` — kernel cells keep the softfloat json and nightly, user-mode cells move
to the builtin triple on pinned stable.

*Scoped 2026-09-13 by reading only, no experiment run, because "flip the branch"
understates it.* `i686-kernel.json` carries ~10 non-default fields. Most are **link
plumbing the amd64/arm64 migration already proved neutralisable** — their old jsons
were "the builtin spec minus the user-mode CRT link plumbing", which moved to link
time (`reactos-link` stub archives + `-C link-self-contained=no`), with
`frame-pointer: always` restored as `-C force-frame-pointers=yes` and
`panic-strategy: abort` living in the workspace `Cargo.toml` profile. So
`dynamic-linking`, `allows-weak-linkage`, `eh-frame-header` and `requires-uwtable`
are covered by precedent. **Two fields are not, and they are the whole task:**
`rustc-abi: x86-softfloat`, the stated reason the cell exists and a kernel-IRQL
constraint the split assumes user-mode does not share; and
`abi-return-struct-as-int: true`, which gcc.cmake's own note calls "read solely by
the 32-bit x86 callconv, so it is inert **here**" — *here* being the 64-bit
targets. On i386 it is live, so **the amd64/arm64 ABI-identical proof does not
transfer at all**: it held precisely because the only flipping field was inert
there. Get that one wrong and the symptom is a silently wrong struct return, not a
build error. `cpu: pentium` also needs carrying across as `-C target-cpu=pentium`.
A scoped ABI task with one real unknown, then. **Done 2026-10-14 (`bcb0fe0b676`):** all 160 i386
user-mode cells link the builtin `i686-pc-windows-gnu` on stable, and since cut step 7 the spec2def stubs do too.

**MEASURED 2026-09-13 against the builtin spec** (`rustc --print target-spec-json --target
i686-pc-windows-gnu`), which shrinks the task and retires the risk flagged just above:
`abi-return-struct-as-int` is **`true` on BOTH**, so the field I called the unresolved ABI
danger agrees, and `data-layout` is byte-identical. `frame-pointer: always`,
`function-sections: false`, `allows-weak-linkage: false`, `eh-frame-header: false` already
match, so none needs a restoring `-C` flag, and `panic-strategy: abort` is carried by the
workspace `Cargo.toml` profile. What actually differs: `rustc-abi` (custom `x86-softfloat` vs
builtin **`x86-sse2`**), `cpu` (`pentium` vs `pentium4`), `dynamic-linking`, `requires-uwtable`.

**And the direction of travel is the REVERSE of this item's premise.** The question was whether
user-mode i386 can leave softfloat for the builtin triple. Measured answer: anything disabling
SSE2 on i386 *needs* a softfloat ABI, because rustc is phasing out exactly the combination 55
crates in this tree already use — see "i386 crates build on a deprecated SSE/ABI combination"
in the roadmap registry. On the custom json, the kernel cells are the ones already correct. If it holds, the nightly surface shrinks
to the i386 kernel today and reaches zero the day that kernel retires, *without*
waiting for SysWOW64 to stop needing an i386 ntdll. If it does not hold, we learn
why, and the "last nightly cell" item gets an honest blocker instead of an
assumption. Do not quote the payoff until someone has run it.

## Where the fex lane's work transfers — the marshalling is ALREADY amd64-verified

`wow64.c:144-149` is explicit: the CPU layer differs by host — a JIT on arm64 (FEX), a native
heaven's-gate mode switch on amd64 (`wow64cpu`) — but "both export the identical `BTCpu*`
contract this file resolves by name, so only the DLL name and the `WOW64INFO`
NativeMachineType change". The marshalling sits **above** that contract. A 32-bit guest talking
to a 64-bit CSR server is a POINTER-WIDTH problem, not a CPU-layer problem, so the arm64/amd64
split does not apply to it at all.

**And the provenance runs amd64-first, not arm64-first.** The CSR/LPC family
(`ReadOnlyStaticServerData`'s 8-byte read at a 4-byte stride, `BASE_STATIC_SERVER_DATA`
narrowing, the CSR reply `Data` union, `BasepCreateThread`) was found, instrumented and
verified **on amd64**, against the native heaven's-gate path; arm64 followed as confirmation.
Both now report 9/9 on `smoke --ladder`. So treat that work as **verified on the host this plan
cares about** — do not re-derive it as though it were arm64 results of uncertain transfer.

**The arm64 half of that 9/9 is softer than it reads, as of 2026-09-13.** fex relays two guests
faulting `c0000005` inside FEXCore's code cache on one arm64 boot — `lua32.exe` in
`LookupCache::FindBlock` (ESR 0x92000006) and `file32.exe`, one of OUR nine ladder guests, in
`ContextImpl::InvalidateThreadCachedCodeRange` (ESR 0x92000004). They checked the two things
that would make it an artifact: the processes loaded `libwow64fex.dll` at different bases, each
read from that process's own load line, and `file32` is a parity guest that normally passes.
**One boot, two guests — a strong lead, NOT a repro**, and a second sample was running when this
was relayed; it is recorded here with that caveat attached and must not be quoted without it.
`vendor/fex` is vendored near-unmodified (one recorded vibeos patch,
`6afc128553f`; see `vendor-patches/fex.md` — and note the record itself claimed
"Unmodified" until 2026-10-03, so do not take that word from a doc without
checking `git log -- 'vendor/fex/*'`) — but note that even unmodified locates the
faulting CODE, not the CAUSE: how we configure, build and wire FEXCore is ours, so an upstream
source file faulting under our workload does not establish an upstream defect. That inference
is the same one being unwound over the x64 question below, and it should not be made twice. Consequence for this plan: nothing in it leans on arm64 WoW64
being solid — amd64's CPU layer is our own `wow64cpu`, no emulator in the picture — but an
arm64 `--ladder` green is a weaker signal than an amd64 one until this is settled, so do not
read the two as interchangeable evidence.

*(This section previously said the opposite, on a control-plane summary that lane has since
retracted and that I recorded under its attribution. The `wow64.c` quote above is checked in
this tree; the amd64-first provenance is fex's, relayed.)*

## The x64-on-arm64 question is NOT this lane's — and nothing here turns on it

Recorded so it is not re-derived, and because a premise briefly travelled through this
document's neighbourhood. It was relayed on 2026-09-13 that there is no x64-on-arm64 path in
the tree — true as an observation: `libwow64fex.dll` is built as the *x86-guest* BTCpu plugin
and there is zero ARM64EC in our own source. The owner challenged the step that was then taken
from it: *"we've messed up if arm64 can't run x64 ... FEX is capable of x64 — it's the only
reason we picked this instead of box64."* He is right that the observation describes **how we
build and wire FEX**, not what FEX can do; nobody had checked which of the two it was before it
was passed on as a limit. The fex lane is auditing `build-fex.sh`, the FEXCore flags and the
BTCpu wiring to separate ours from upstream's.

**This lane does not wait on that answer and is not contingent on it.** The work here is the
marshalling/WoW64 layer, which sits ABOVE the `BTCpu*` contract — the separation this document
and the fex lane drew independently (see the transfer section). Whether arm64 gains an x64
guest path changes what runs on top of the marshaller; it does not change the marshaller. In
the owner's words: *"the research lane is on deprecating the 32-bit kernel by improving WoW64.
It doesn't (shouldn't) rely on FEX, which is the instruction side."* Checked against the ranked
gaps below: none of them names a guest architecture, and none would be written differently
under either answer.

---

## What "primary" means — partly decided 2026-09-13

The headline question is answered: **the 32-bit kernel goes.** See the goal
section for the owner's wording. What that does *not* settle is the gate policy,
which is a separate set of questions and still open:

- Which arch's red blocks a land? (Today all three are peers.)
- What is the default `--arch`? There is deliberately none, and that rule has
  paid for itself. "Primary" must not quietly reintroduce one.
- Which ISO is *the* download, and does the other two staying green remain a
  gate requirement or become a best-effort?

These remain the user's call, and the engineering below is orthogonal to them:
nothing in the ranked gaps changes depending on how they are answered.

---

## Cleared — checked, and not blockers

Recorded because each is a plausible-sounding blocker that costs an afternoon to
re-derive, and all three came back negative.

1. **SEH parity.** i386 does *not* hold real `fs:[0]` PSEH while the 64-bit
   arches make do. `sdk/cmake/gcc.cmake:42-47` sets `USE_DUMMY_PSEH 1` for i386
   under llvm-mingw too, with `USE_PSEH_CLANG` commented out as a TODO. All three
   arches are on DUMMY_PSEH; the direction of travel is
   `docs/engineering/dummy-pseh-verdict.md` (Rust semantics, not a C mechanism)
   and it is arch-neutral. Demoting i386 costs nothing here.

2. **Component coverage.** ~40 `if(ARCH STREQUAL "i386")` gates in `drivers/`
   read like i386-exclusive builds — the whole USB stack, fastfat, hidusb, the
   audio stack. Every one opened is Rust target-triple selection
   (`i686-pc-windows-gnu` + `-C target-feature=-sse,-sse2`), not an exclusion.
   Same component set on all three arches. (Separately: that identical 12-line
   block is copy-pasted into 40+ CMakeLists. Real debt, arch-neutral, and a
   candidate for the "a wrapper script is a bug report against the tool" rule.)

3. **HAL and SMP.** amd64 is the strong arch here, not the weak one — it was
   already APIC before the `i386-apic-hal` lane brought i386 up to parity. The
   2026-07-12 "amd64 AP-start caps at ONE AP" finding is fixed: the SMP quest
   records amd64 `-smp 2` 2/2 and `-smp 4` 2/2 post-change. And BIOS
   `freeldr.sys` was pruned, so uefildr is the only loader — amd64 boots UEFI
   like the others.

**Also stale: the roadmap's headline WoW64 blocker.** "Every 32-bit guest is
refused by CSR — the shared section can't map into a WoW64 process (OPEN)" was
closed 2026-09-12/13 by `c277b0000d4` (M19: CSR/LPC works, a 32-bit binary
reaches PASS) and `a154628337b` (`BasepCreateThread` marshalled; **all nine probe
guests PASS on amd64**). The registry entry is corrected in the same commit as
this doc.

## Found by running it, 2026-09-13

Both of these sat between "the gate can watch the ladder" and "an amd64 tree has
a ladder to watch", and neither was visible from reading.

- **An amd64-only tree could not build its own WoW64 test guests.**
  `tools/fex/build-hello-compute.sh` opened with a hard `exit 1` when the FEX
  vendor build was missing, then built eleven things: two arm64 probes that
  genuinely need FEXCore, and the nine i386 guests that do not. On amd64 the CPU
  layer is our own `wow64cpu.dll` — no emulation — so FEX is not in that picture
  at all. Fixed (`aaaddafa1f4`): the guard now scopes to the step that needs it.
  Relevant beyond the script, because "amd64 is primary" means an amd64 tree must
  be self-sufficient for its own x86 coverage.
- **The nine guests were the last PE family stamping wall-clock.** Those direct
  clang links bypass `toolchain-llvm-mingw.cmake`, and with it the
  `--no-insert-timestamp` that `_VIBEOS_LLD_COMMON` gives everything CMake builds
  (deterministic-builds rung 2). Two links of `Hello32.c` two seconds apart
  differed in exactly 2 bytes tracking the clock — and hello32 links nothing, so
  it could not have been the importlibs. It matters because the guests are staged
  onto the livecd, so a rebuild changing nothing still moved the media, and media
  identity is what `smoke` staleness and the gate stamp key on. Fixed
  (`5a322b1c9be`); `vibeos-cli repro report` now reads `TimeDateStamp 0`.
- **A warm build silently ships the last configure's staging, and CMAKE_CONFIGURE_DEPENDS
  cannot fix it.** Staging is snapshotted at configure time; a warm `vibeos-cli build` does not
  reconfigure (`_maybe_canonize` early-returns at `build.py:437` for an already-canonical dir —
  *not* `:464`, which governs the nuke-and-reconfigure branch a warm build never enters). The
  obvious fix is this file's own idiom, since `wow64cpu/CMakeLists.txt` already lists
  `wow64-closure.py` and `nettcpip.inf` in `CMAKE_CONFIGURE_DEPENDS`. **Measured with a
  throwaway CMake project rather than assumed:** a listed path that does not exist causes no
  reconfigure loop (safe), a listed file that CHANGES does re-run configure (positive control
  passed), but a path that first APPEARS does **not** — which is exactly the case that bites.
  So the idiom closes "guests rebuilt" and cannot close "guests staged for the first time".
  Handled instead where it can be: `ladder.gate_decision` now distinguishes *built but
  unstaged* from *never built* and names the re-configure, turning a silent skip into an
  instruction.
- **The staging probe I wrote to prevent wasted drains caused one.** `media_has_guests`
  byte-scanned the image for `hello32.exe`, which is in EVERY amd64 livecd regardless of
  staging — winlogon's own error path carries the name in plain ASCII. It returned
  staged=True on a boot with zero guests, which then sat through the full 420s ladder
  drain to conclude `LADDER_NOT_STAGED`. Fixed (`907988eeb5f`) to read the
  `boot/<media>.cmake.lst` manifest's CD-path side. Filed in the field manual under
  "A NAME inside an image does not prove the FILE is in it". **The measured consequence
  matters for sequencing: an unstaged boot given `--ladder` costs the whole ceiling**,
  which is why the media check has to be right before this reaches a shared gate.
- **One un-buildable DOOM binary was gating all nine graded guests.** The staging guard
  required every entry of one list — the nine machine-verdicted guests AND ~20 stock applets
  AND `doom-i386.exe` — though `ladder.py` says the applets are not graded. DOOM cannot be
  built here at all: its shareware WAD URL 404s. So the ladder was unreachable, not merely
  unstaged. Split into required vs best-effort (`d7c995a8e17`).
- **The drain burned its whole 420s ceiling on a PASSING run.** `watch()` began from an empty
  buffer, so a guest reporting during the boot's settle read was waited for until timeout.
  Correct verdict, seven minutes of waste, invisible to every correctness check because the
  two halves of the serial are rejoined before grading. Found only because a duration log line
  existed. **Fixed and MEASURED: 420.2s -> 94.3s on the same boot with the same 9/9 verdict**
  (total smoke 554s -> 154s), so the standing cost of the ladder in a gate is ~94s on top of a
  ~60s amd64 boot, not the 420s ceiling. Filed in the field manual as "A watcher that starts from an empty buffer waits for
  what already went past".

---

## Real gaps, ranked by what a user hits

1. **Guest processes — GAP CLOSED 2026-09-19, both halves.** `CreateProcess`
   from a 32-bit guest, and cross-process `CreateRemoteThread`. Every installer
   and every app that shells out hits this. `wow64-plan.md` calls it "the largest
   remaining hole" and names the CSR-LPC-32 layer as its prerequisite — which
   landed. Its status was therefore genuinely **unknown**, not known-broken, so
   measuring it on today's tree was the first move rather than a design question.

   **The measurement now exists.** `tools/fex/hello-compute/Spawn32.c` is an
   eleventh guest that self-spawns (same .exe plus one argument, so no second
   binary can go unstaged) and reports five rungs: `CreateProcessW`
   (CREATE_SUSPENDED), `IsWow64Process` on the child, `ResumeThread` across the
   process boundary, the child reaching its exit, and the exit code surviving.

   **It is DIAGNOSTIC, not a parity guest**, and that distinction is new
   machinery (`ladder.DIAGNOSTIC`). A guest that measures a gap we already know
   is open must not red every lane's gate — the fleet's answer to a check that
   reds for a known reason is to disable the check. So `ladder.check` never fails
   on it and `ladder.summary` prints its code; when it comes back `0x600D` the
   summary says so **in words** and tells the reader to promote it into `LADDER`,
   where a regression can red it again. The grading split is not a staging split:
   `staged_guests()` still includes it, because CMake's ladder list is
   all-or-nothing and an unbuilt diagnostic guest would cost every parity guest
   its coverage.

   **MEASURED 2026-09-19 on amd64, and the prediction below was WRONG — the
   real answer is worse and more interesting.** A 32-bit guest calling
   `CreateProcessW` does not get a clean refusal. `NtCreateProcessEx`
   **SUCCEEDS**, `MmCreatePeb` builds the child's WoW64 i386 PEB32, two
   `NtWriteVirtualMemory` calls put the process parameters into it — and then
   the kernel takes **BUGCHECK 0x1E (`c0000005`)**. All ten parity guests PASS
   on the same boot; the machine dies only when spawn32 runs.

   Symbolicated against `ntkrnlmp.exe` — **not** `ntoskrnl.exe`, which is the
   trap the roadmap registry already documents, and which cost me one wrong
   answer before I caught it (`ntoskrnl.exe` resolved the faulting PC to
   `NtShutdownSystem`, a plausible-looking symbol from an image the machine is
   not running):

        faulting PC   ProbeForWrite         ex-rust/src/exintrin.rs:267
        caller        MiDoPoolCopy          ntoskrnl-rust/src/ARM3/virtual.rs:987

   **Root cause, confirmed against the C rather than inferred.**
   `ntoskrnl/mm/ARM3/virtual.c:876` wraps both probes in
   `_SEH2_TRY { … } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) { Status =
   _SEH2_GetExceptionCode(); }`. The Rust translation kept the body and
   **dropped the handler**, at four probe sites across `MiDoMappedCopy` and
   `MiDoPoolCopy`. So `ProbeForWrite` raises via `ExRaiseAccessViolation()`,
   nothing catches it, and KMODE_EXCEPTION_NOT_HANDLED follows. The tell is
   visible in the Rust alone, without the C beside it: `_FailedInProbe` is set
   to 1, the probe is called, it is set back to 0, and a later `if Status < 0 {
   if _FailedInProbe != 0 { … } }` recovery branch tests a combination nothing
   between those lines can now produce. **A recovery path that has become
   unreachable is the fingerprint of a deleted handler.**

   **This is NOT a WoW64 bug and the entry is filed here only because spawn32
   is what found it.** Any caller of `NtWriteVirtualMemory` into another
   process with a bad target address and `PreviousMode != KernelMode` reaches
   the same sites; a 32-bit guest was merely the first thing in the tree
   to do it. The sanctioned fix is the validate-first `probe.rs`
   (`Result<T, NTSTATUS>`) idiom that `dummy-pseh-verdict.md` already prescribes
   and that SE and OB have migrated to — an unfinished migration, not a new
   mechanism. Registered in the roadmap's bug registry; owned there, not here.

   **FIXED 2026-09-19, and the measurement moved on.** All four probe sites and all three
   copies in `MiDoMappedCopy`/`MiDoPoolCopy` now use `ntkrnl_sys::probe`
   (`probe_user_buffer` + `safe_copy_raw`). Converting only the probes was not enough and
   the tree said so rather than my reasoning it out: the same 0x1E came back inside
   `memcpy`, because the C's TRY covered `RtlCopyMemory` too. With both fixed the boot is
   clean and spawn32 reports a verdict instead of killing the machine.

   **The real next blocker, now visible for the first time:**

        NtCreateProcessEx        => 00000000   (child created, PEB32 built)
        NtWriteVirtualMemory     => 00000000
        NtWriteVirtualMemory     => 00000000
        NtWriteVirtualMemory     => 8000000d   STATUS_PARTIAL_COPY
        CreateProcessW           => FALSE, GetLastError 0x12b (ERROR_PARTIAL_COPY)

   **AND THAT IS NOW FIXED TOO — the path reaches the refusal this entry predicted
   at the top, three bugs later.** The failing write was the one kernel32 calls
   "Write the PEB Pointer", into `RemotePeb->ProcessParameters`. `RemotePeb` comes
   from `TEB->NtTib.ArbitraryUserPointer`, which `ps/process.c:866` fills in as
   `CurrentThread->Tcb.Teb->NtTib.ArbitraryUserPointer = Process->Peb`. Two
   compounding mismatches for a 32-bit caller: `KTHREAD.Teb` is the SIXTY-FOUR-bit
   TEB, and the value is the child's 64-bit PEB when a 32-bit parent needs its
   PEB32. The guest was reading a TEB32 slot nothing had ever written.
   `Wow64pPublishRemotePeb32` in `wow64_manual.c` now bridges it — the same shape,
   and the same fix, as the win32k last-error channel already in `wow64.c`, which
   exists because the kernel writes TEB64 and the guest reads TEB32. Today's state:

        NtCreateProcessEx        => 00000000
        NtWriteVirtualMemory x4  => 00000000      (all four now succeed)
        NtCreateThread           => c0000002      REFUSED, cross-process (task #64)
        CreateProcessW           => FALSE, GetLastError 1 (ERROR_INVALID_FUNCTION)

   **So the original traced prediction was right about the DESTINATION and wrong
   about it being NEXT** — three defects stood in front of it: a dropped
   `_SEH2_EXCEPT` (bugcheck), a wrong `STATUS_PARTIAL_COPY` constant hiding in the
   dead error path, and this missing TEB32 channel. Each was invisible until the
   one before it was fixed. That is the general shape worth keeping: **a stack of
   bugs is discovered strictly in order, and "the next blocker" is only ever
   knowable one at a time.**

   **Task #64 turned out to be TWO tasks, and the cheap half is DONE (2026-09-19).**
   The thunk refused every `ProcessHandle != -1` on one reason — the target's
   wow64.dll must run a per-thread entry and `Wow64ProcessPendingCrossProcessItems`
   is empty — but that reason only covers `CreateRemoteThread` into a **running**
   process. The **initial** thread of a brand-new child needs no channel at all,
   and the tree says so in two places: the child's `Wow64LdrpInitialize` takes the
   guest entry from `PEB32->ImageBaseAddress` and the image's own NT headers,
   never from a CONTEXT the parent passed (`wow64.c`), and it is reached from
   `LdrpInitializeProcess` on the strength of `ProcessWow64Information` on ITSELF
   (`ntdll-rust/src/ldr/ldrinit.rs:2379`), so it does not care who created the
   thread. The standing existence proof is that winlogon spawns all ten ladder
   guests exactly this way; the only difference for a 32-bit parent is that its
   `NtCreateThread` passes through the thunk and a native parent's does not.

   `Wow64pCreateForeignInitialThread` (`wow64_manual.c`) now takes that half:
   `RtlCreateUserThread` against the foreign handle, which does the stack
   allocation and host CONTEXT build in the target. The guest's
   CONTEXT32/INITIAL_TEB32 are deliberately ignored — they describe a 32-bit start
   the child recomputes for itself. Two conditions gate it, both load-bearing
   rather than defensive: the target must be a WoW64 process (a 32-bit parent
   spawning a **64-bit** child is a different, still-refused case), and the
   target's `PEB->Ldr` must be NULL, which is the kernel's word for "has not run
   user code yet" and exactly the precondition the argument above rests on. A
   running target falls through to the old refusal, which is the
   `CreateRemoteThread` half and still owed.

   **Measured the same day, and it moved:**

        [WOW64] NtCreateThread: cross-process INITIAL thread pid=2ec tid=2f0 suspended=1
        [WOW64] NtCreateThread(0x37) [manual] => 00000000

   All ten parity guests PASS on the same boot, no bugcheck.

   **The FOURTH defect in the stack, and the harness named it itself:**

        [WOW64] LPC: api 00010000 has NO payload marshaller — body copied verbatim,
                     fields past CsrCaptureData may be wrong
        [WOW64] LPC request: Api=00010000 DataLen=156
        [WOW64] LPC reply: api Status=c0000008          STATUS_INVALID_HANDLE
        [spawn32] rung1 CreateProcessW FAILED, GetLastError 0x6   ERROR_INVALID_HANDLE

   `0x00010000` is `BasepCreateProcess`, and `BASE_CREATE_PROCESS`
   (`subsys/win/basemsg.h:84`) opens with `HANDLE ProcessHandle; HANDLE
   ThreadHandle; CLIENT_ID ClientId;` — four pointer-width fields before anything
   else, so the verbatim body copy hands basesrv handles assembled from the wrong
   words. It is the identical failure `WOW64_CSRAPI_BASEP_CREATETHREAD` was written
   for, one struct larger, and the "no payload marshaller" warning existing at all
   is why it cost one boot instead of a hunt. Note this is a marshaller, not thread
   creation: **task #64's remaining half is `CreateRemoteThread`, and this is a
   separate, better-understood piece of work in front of it.**

   **DONE 2026-09-19, and it cost far less than this paragraph first estimated.** The
   estimate assumed the embedded `BASE_SXS_CREATEPROCESS_MSG` had to be widened — two
   `SIZE_T`s, three pointers, four `UNICODE_STRING`s whose `Buffer`s are guest pointers.
   It does not: `BaseSrvCreateProcess` (`smss-csrss-rust/src/basesrv/proc.rs:97`) never
   reads `Sxs` at all, because the SxS work belongs to a different API
   (`BaseSrvSxsCreateActivationContext`). Reading the server before budgeting the client
   turned thirty fields into eleven. `Sxs` is zeroed rather than left as whatever the
   verbatim copy put there, and a non-zero guest `Sxs.Flags` now prints, so the day the
   server starts reading it that announces itself instead of going quiet.

   Offsets were **measured, not derived**, per the note this paragraph used to carry, and
   the measurement had a control worth reusing: the structs were transcribed into a
   standalone `offsetof` dumper built with the llvm-mingw i686 and x86_64 targets, and
   its `sizeof` line has to reproduce 140/96 and 232/160 — the numbers
   `ntdll-sys/src/size_check_{i386,amd64}.rs` already asserts. A bad transcription fails
   as a size mismatch instead of as quietly wrong offsets. (The hand-derivation done
   first agreed, but agreement found afterwards is not what made it trustworthy.)

   One field needs naming because it does not look like what it is: `ProcessHandle`
   carries up to two FLAG bits in its low bits (kernel32's `AddToHandle`/
   `RemoveFromHandle`), which the server reads back as `Handle & 3` before masking.
   Zero-extension preserves them, which is the only reason the naive widening is correct.

   **Measured after the fix — rungs 1 through 4 PASS, all ten parity guests still PASS:**

        [spawn32] rung1 CreateProcessW OK
        [spawn32] child pid 0x000002e4
        [spawn32] rung2 child is a 32-bit guest OK
        [spawn32] rung3 ResumeThread OK
        [spawn32] rung4 child exited OK
        [spawn32] rung5 wrong child exit code 0x00000080      verdict 0xBAE5

   So cross-process `ResumeThread` works (rung 3 was written to catch a partial fix, and
   it did not fire), and the child really is a 32-bit guest by the SYSTEM's reckoning.

**The FIFTH defect, and it is the structurally interesting one: a 32-bit parent can
only fill the child's PEB32, but the child's SIXTY-FOUR-bit loader runs first.** The
child dies before printing a single loader line:

        [KI-EXC] spawn32.exe code=0xc0000005 rip=000007ffb7004c4f
        [EXIT-THR] image=spawn32.exe exit_status=0x80

`ntdll.dll` is based at `0x7FFB7000000`, so that PC symbolicates to
`LdrpInitializeProcess`, `ldrinit.rs:1827` — the first line of the function that
dereferences anything:

        ImagePath = (*(*Peb).ProcessParameters).ImagePathName.Buffer;

`PEB64->ProcessParameters` is NULL. The asymmetry is the whole bug. When a NATIVE
parent spawns an i386 child, its 64-bit kernel32 writes 64-bit process parameters into
PEB64, the child's loader finds them, and `wow64.dll` then DERIVES the 32-bit copy —
that is the `[FEX-WOW64C] PEB32->ProcessParameters built at ...` line every working
guest prints. A 32-bit parent cannot do the first step: it builds a 32-bit
`RTL_USER_PROCESS_PARAMETERS` and, since `Wow64pPublishRemotePeb32`, correctly writes
it into the child's PEB32. Nothing fills PEB64, and PEB64 is what runs first.

Note what this says about the earlier fix: `Wow64pPublishRemotePeb32` was right about
WHERE the guest's kernel32 should write, and that is exactly why this defect was
invisible until now — it was hidden behind two failures that stopped the child before
its loader ever ran.

**FIXED, and `spawn32` reports `0x600D` — five rungs, five defects, gap closed.**
`Wow64pPublishPeb64Params` widens the block the guest wrote and points PEB64 at it,
before the thread exists, because once it is running the loader has already
dereferenced that pointer. A failure there fails the creation rather than starting a
child that cannot survive its own first instruction.

It copies no string bytes at all, which is the part worth keeping. Every `Buffer` the
guest built already lives in the CHILD's address space below 2GB, and a 64-bit pointer
addresses those characters perfectly well — so the 64-bit strings point at the very
same memory and only the fixed header is rebuilt. The environment block is shared the
same way. The output is marked NORMALIZED with absolute pointers, which is what makes
the denormalized input free: a denormalized `Buffer` is an offset from the block base,
so resolving it is one addition done here instead of by every reader. Which fields that
applies to was read out of `rtl-ppb`'s `RtlDeNormalizeProcessParams` rather than
guessed — the eight `UNICODE_STRING`s, and deliberately not `Environment`, which is a
separate allocation. The live boot takes the denormalized path.

        [WOW64] PEB64->ProcessParameters published at 0000000000160000
                (widened from PEB32 block 00050000, strings denormalized)
        [spawn32] rung1 CreateProcessW OK          [spawn32] rung4 child exited OK
        [spawn32] rung2 child is a 32-bit guest OK [spawn32] rung5 child exit code intact OK
        [spawn32] rung3 ResumeThread OK            [spawn32] verdict 0x0000600d

**The `offsetof`-with-a-control method paid for itself here rather than in theory.**
Transcribing `RTL_USER_PROCESS_PARAMETERS` from `wine/winternl.h` gave `sizeof`
676/1040 against the 656/1008 that `ntdll-sys/src/size_check_{i386,amd64}.rs` asserts:
that header carries five trailing fields (`EnvironmentSize`, `EnvironmentVersion`,
`PackageDependencyData`, `ProcessGroupId`, `LoaderThreads`) which are not in the struct
this tree builds against. **Nothing above `RuntimeData` moved**, so every field offset a
derivation would have produced was correct and the BLOCK SIZE was wrong — the one error
a field-by-field review does not catch, caught by a line of output that had to match a
number already in the tree.

**`spawn32` PROMOTED from `DIAGNOSTIC` to `LADDER` the same day**, which is what its own
contract says to do when a diagnostic guest starts passing: it measured an open gap, the
gap is closed, and leaving it ungraded would mean a regression in the thing it proved
could pass unnoticed. Three consequences, all landed: it is built unconditionally
(both reasons for the opt-in are spent — the bugcheck was the dropped `_SEH2_EXCEPT`,
and "red by design" ended when it went green), it joined the all-or-nothing
`_wow64_ladder` CMake set, and **its launch order INVERTED** — it used to run dead last
because it could kill the machine, and a graded guest must now run BEFORE `sqlite32`,
which carries the registered BUGCHECK, or an sqlite32 crash silently costs spawn32 its
verdict. That is the same rule that already cost lua32 a verdict once. Ladder now reports
**11/11 guests PASS** on amd64.

The `DIAGNOSTIC` table is empty again, and its tests were re-pointed at a synthetic
guest rather than deleted — the machinery is what the next guest aimed at a known-open
gap will need, and coverage deleted because a table happens to be empty rots
unexercised until the moment someone depends on it.

**`CreateRemoteThread` — the other half of task #64 — CLOSED the same night, and it
did not need the channel either.** The refusal covered both callers on the harder
one's reason, and splitting them showed the hard one was smaller than advertised. Two
things make the in-process path unusable through a foreign handle, and only one is
interesting:

- The SEED is a pointer into the creator's heap. Allocate it in the target instead;
  `WOW64_THREAD_SEED` gained a `Remote` flag so the consumer frees it with
  `NtFreeVirtualMemory` rather than corrupting the heap with `RtlFreeHeap`.
- The START ROUTINE is a code address in the creator's copy of `wow64.dll`.

**That second one is where assuming would have cost a night.** "It is a system DLL,
it is always at the same base" is the comfortable reading, and it is FALSE here —
measured, on the live boot: `wow64.dll delta NONZERO - relocated`. The two processes
load it at different addresses, so the naive version starts a thread at whatever
happens to live at that address in the target. `Wow64CreateForeignGuestThread` walks
the TARGET's loader list for its own `wow64.dll` and translates
`Wow64pGuestThreadStart` through the measured delta; equal bases would make the delta
zero and cost only the walk. Loader-walk offsets measured with the usual control
(`PEB_LDR_DATA` 72, `LDR_DATA_TABLE_ENTRY` 152 on amd64).

**And that is why `Wow64ProcessPendingCrossProcessItems` is still empty and does not
need to be filled.** Win10 keeps that work list so the TARGET can do per-thread setup
on its own schedule; here the new thread's start routine IS the target's
`Wow64pGuestThreadStart`, so the setup happens in the target, on the new thread, by
the target's own code. The property the list exists to provide is obtained by
construction. It would start to matter only if the target had to act at a moment it
chooses — guest-memory invalidation after a foreign `WriteProcessMemory` being the
obvious candidate, which a JIT CPU layer would need and the native one does not.

**`spawn32` grew rungs 6 and 7** — `CreateRemoteThread` into the running child, and
the injected thread running to completion. Two independent observers of the same
event: the thread's own exit code, and the child noticing a named event it set.
Rung 7 caught a race in the TEST rather than the feature on its first run — the child
called `ExitProcess` the moment it was signalled, overwriting the injected thread's
`0x0DEF` with the process code, so rung 7 read the child's verdict back to itself. A
thread's exit code only exists while its process does; a third event now holds the
child open until the parent has collected rung 7.

        [FEX-WOW64C] foreign guest thread tid=2ec eip=7c4e112c esp=0050fffc
                     start=00000000001A1C90 (wow64.dll delta NONZERO - relocated)
        [spawn32] rung6 CreateRemoteThread OK, tid 0x000002ec
        [spawn32] remote thread: running INSIDE the child
        [spawn32] child: saw the injected thread's signal
        [spawn32] rung7 remote thread ran to completion OK
        [spawn32] verdict 0x0000600d          ladder: 11/11 guests PASS

**Seven rungs, seven defects-or-designs, one gap.** Nothing is owed on guest processes.

   *(Superseded, kept as a dated waypoint: while the `STATUS_PARTIAL_COPY` write was
   still failing I wrote here that the next question was "why the child's parameter
   block is not mapped where the parent is writing it." It was not a mapping fault at
   all — it was the missing TEB32 `RemotePeb` channel described above, and the block was
   always mapped. Do not follow that lead; it is closed.)*

   **A SECOND translation bug, found only because the first fix made the status
   visible — and it corrects something I wrote here an hour ago.** The first clean run
   reported `c000009b` and `ERROR_PATH_NOT_FOUND`, and I wrote that kernel32 maps
   partial-copy misleadingly to a path error. **That was wrong.** `STATUS_PARTIAL_COPY`
   is `0x8000000D`; `0xC000009B` is `STATUS_DFS_EXIT_PATH_FOUND`, so the Win32 mapping
   was doing its job correctly on a status that was itself a lie. All three
   "Return partial copy" sites in `virtual.rs` carried the wrong constant. Note where
   the wrong value sits: `STATUS_INSUFFICIENT_RESOURCES` is `0xC000009A`, used a few
   lines earlier in the same function — the bad constant is its numeric neighbour, which
   is what a plausible-looking invention looks like. Fixed by adding a named
   `STATUS_PARTIAL_COPY` to `ntkrnl-sys::base` and using it; verified the guest now
   reports `ERROR_PARTIAL_COPY` (299). **The general lesson: a wrong status code hides
   behind a correct-looking error message, and the first thing a restored error path
   buys you is the ability to see the next lie.**

   **Consequence for this lane, and a correction to the design above:** a
   diagnostic guest that BUGCHECKS cannot be carried by "report, never red".
   That promise covers a bad exit code and is worth exactly nothing against a
   dead machine, which reds the boot for every lane in the fleet. So spawn32 is
   **opt-in** — built only under `VIBEOS_WOW64_SPAWN=1`, staged `if(EXISTS)`
   rather than in the unconditional `_wow64_ladder`, and run by winlogon **dead
   last**, after even the stress guests, so that when it does take the machine
   down every other verdict has already been reported. That last rule is
   sqlite32's, and spawn32 is a harder case than sqlite32, not a softer one.

   **The original traced prediction, kept because being wrong is the point.**
   `CreateProcess` builds a child in two steps — `NtCreateProcessEx`, then
   `NtCreateThread` for the initial thread, passing the CHILD's `ProcessHandle`
   (`kernel32-rust/src/proc_create.rs`, the "Create the Kernel Thread Object"
   call). `wow64_manual.c`'s `NtCreateThread` thunk refuses any `ProcessHandle`
   that is not `-1`, deliberately: a cross-process thread has no per-thread entry
   in the target and nobody would initialize it. So rung 1 is predicted to fail
   and `CreateProcess` to report what its own source calls "a process is not
   allowed to exist without a main thread". **It was traced from source, NOT
   observed** — written down so the first boot could confirm or correct it, and
   the boot corrected it. The error was assuming that a refusal I had read in
   the thunk would be the FIRST thing the path hit; the kernel died two
   syscalls earlier than the code I was reading. Reading one layer and
   predicting the whole stack is the mistake, and it is an easy one to make
   when the layer you read says something definite.

2. **Registry redirection — DONE.** The wow64-amd64
   lane landed it: `878e0ac0b67` (E24) puts Wow6432Node redirection in the **CM parse**, not in
   wow64.dll, because registry opens are overwhelmingly RELATIVE — advapi32 caches a handle to
   `\REGISTRY\MACHINE` and passes RootDirectory + a subpath, so a user-mode rewrite would need
   a handle-to-path syscall on every open. `911b1e1d82b` (E21) fixed `NtOpenKey` denying every
   `KEY_WOW64_32KEY` open outright. This lane closed the runtime hole with `reg32.exe`, the
   tenth ladder guest, which `878e0ac0b67` structurally could not test from outside.

   **The last residue is closed too, re-verified on this tree 2026-09-19.** This entry used to
   say "one function left": two live `Wow64 not yet supported` sites in `RegDeleteKeyExW`,
   dropping an explicit `KEY_WOW64_32KEY`/`64KEY` on a DELETE and so deleting from the native
   hive when the caller had asked for the other view. `reg.rs:1073-1081` now passes the view
   selectors straight into `NtOpenKey`, which is all that was needed once E21 stopped refusing
   them and CM started honouring them. The only `Wow64 not yet supported` text left in
   advapi32 is the comment recording that fix, plus two commented-out `RegLoadMUIString`
   lines. **This entry has now called the feature an open silent bug and then a nearly-closed
   one; both were true when written and neither is now.** Original scoping kept below, because
   it is why it mattered:

   *Was:* **a silent wrong answer, not a missing feature.**
   `sdk/lib/rust/advapi32-rust/src/reg/reg.rs:1073-1079` prints
   `ERR!("Wow64 not yet supported!")` and then proceeds into the native hive. No
   `Wow6432Node`; `KEY_WOW64_32KEY` / `KEY_WOW64_64KEY` are logged and ignored. A
   32-bit app writes its configuration into the 64-bit view and the next one
   reads someone else's. This is exactly the class that makes "runs x86 apps
   well" false in a way a probe ladder cannot show, because the ladder does not
   look at the hive. Task #66.

3. **The instrument is not in CI — DONE 2026-09-13 on ALL THREE arches, and it works.**
   arm64 joined 2026-09-13 05:40: a prefix collision in the manifest glob (`{stem}*.lst` with
   stem `boot` matching `bootcd.*.lst`, a different medium) had the manifest probe answering
   "no guests" and shadowing the ramdisk probe that had the right answer, so the opt-in never
   fired there. With that fixed, every arm64 gate runs the ladder — `gate_argv=['--ladder']`
   where it was `[]` — at a **measured 84.7s drain**, consistent with the 94.3s seen on amd64
   and nowhere near the 420s ceiling.

   **Scope, corrected 2026-09-13 06:30 — coverage is CONDITIONAL on staged media, not
   universal.** The gate now *asks* for the ladder on every arch; the ladder then declines
   unless that arch's media carries both a WoW64 CPU layer and the guests. A default arm64
   build stages neither: `qemu/mkramdisk.sh`'s entire FEX block is gated on `VIBEOS_FEX=1`
   **and** on `build-fex-hello/fexprobe.exe` existing, which needs the FEX vendor build. So a
   first post-fix arm64 gate shows `ladder:arm64 skip 0.0s — no WoW64 CPU layer on this arch's
   media`, and amd64 likewise skips in a tree without `build-i386`/`build-fex-hello`.

   What that buys, stated exactly: **a FEX-staged tree gets arm64 gate coverage it never had**
   (that is the fex lane today), default trees are unchanged at 0.0s with no new red surface,
   and the standing ~85-94s cost applies only where the media is staged. So "the instrument is
   in CI" is true conditionally. **Making arm64 WoW64 coverage continuous is a separate
   question** — whether default arm64 media should stage the FEX CPU layer — with a real cost
   attached, and it is not answered here. **It is a USER decision, not a lane's.**

   **ANSWERED 2026-09-13: default-on.** The owner, relayed through
   `control-plane`: *"Yes, obviously, this was not even a question that we should
   have paused on"*, and on the `VIBEOS_FEX=1` gate itself — *"if even the fex
   lane is forgetting to stage and smoke fex then the build env-var is just a way
   for us to embarrass ourselves."* So the env-var gate in `qemu/mkramdisk.sh`
   comes out and default arm64 media stages the CPU layer. **This lane
   recommended the opposite** (keep it opt-in, on the fleet-wide cost) and was
   overruled on judgment rather than on numbers — the 84.7s drain and the ~+55%
   arm64 gate wall-clock below are what made it a real decision instead of a
   guess, and they are still the cost being accepted. Implementation is not
   assumed to be this lane's; `mkramdisk.sh` and `build-fex.sh` are the fex
   lane's files and that lane is auditing them right now.

   **Both unmeasured numbers are now measured (2026-09-19), and they settle it:
   `tools/fex/build-fex.sh` takes 68 seconds and `build-fex-arm64` occupies 25M.**
   This paragraph asked for them rather than guessing, and the guess would have been
   high — the staging debate was conducted against a cost that turns out to be one
   minute and a rounding error of disk, per worktree, once.

   What was already known: FEX source is **vendored in-tree** (`vendor/fex`, 58M),
   so this is not a fetch, licensing or availability problem — it is a per-worktree
   *build* cost. **Correction:** this said "exactly one worktree carries a
   `build-fex-arm64` today", meaning the fex lane's. Measured across the fleet
   2026-09-19: `vibeos-research` is the only one, and `vibeos-fex` has none. The recurring cost once staged is the ~85s ladder drain per arm64 gate, already
   measured. **Unmeasured, and deliberately not guessed here:** how long `tools/fex/build-fex.sh`
   takes and how much disk `build-fex-arm64` occupies — the only tree that has one belongs to
   another lane, and reading a sibling's generated artifacts is exactly what the fleet-isolation
   rule forbids. Whoever decides this should get those two numbers from the fex lane rather than
   from an estimate.

   `gate` now opts each arch in on its own media (`ladder.gate_decision`), and the amd64
   ladder is **GREEN end to end: 9/9 guests PASS**, correct codes throughout. Getting there
   took three fixes beyond the wiring, all listed under "Found by running it" above. What
   remains is one confirmation run of `gate --arches amd64` showing the `ladder:amd64` stage,
   deferred only because running a gate during one's own landing is what the pre-land
   checklist forbids. Original scoping, kept because it is why this mattered: The nine probe guests are spawned by winlogon
   *after* explorer, and the smoke's success condition IS the desktop marker — so
   `smoke`/`gate` stop watching before the ladder starts. `tests/qemu/cli/ladder.py`
   exists and is good (per-guest expected exit codes, `LADDER_NOT_STAGED` vs
   `LADDER_FAIL`, a generous drain window so a slow host is not a fake failure),
   but it is reachable only as `smoke --ladder`. `gate` never passes the flag.
   This has already cost twice: `selfmod32` exited `0xBAD9` on amd64 from the day
   E17 landed it, and `thread32` sat dead on rung 1 until `a154628337b`. If amd64
   is promoted *for* x86 compatibility, the gate has to watch the thing it was
   promoted for.

4. **Stock 32-bit GUI apps cascade into an execute-at-NULL fault — 58 faults each, and NOT
   established as amd64-only.** notepad, mspaint and wordpad each take 58 faults where every
   other image in the same boot takes 0 or 1: one fault executing from a STACK address, then 57
   at `eip=00000000` with `rw=8` (instruction fetch, not a data deref) with every GPR zeroed,
   each dispatched to 32-bit SEH at a deeper `esp` — a re-faulting cascade that consumes stack
   rather than one bad call. Specific to the stock GUI apps, not general WoW64 breakage: the
   CSR/LPC ladder is green in the same boot and `[WOW64CB] WINDOWPROC` callbacks dispatch and
   return correctly.

   **Now verified on master** (`06ec737b452`, registry entry), which upgrades this from the
   relayed claim it was — and the registry carries a correction this plan had wrong. **I called
   it amd64-ONLY; that is not established.** `sqlite32.exe` took the same signature once on
   arm64 (`eip=00000000`, `rw=8`, crashing before its first print) and did NOT reproduce on an
   immediate re-run. The reason arm64 does not show the *stock-app* cascade is simply that it
   never launches those applets — absence of a trigger, not absence of the bug. So it is
   weaker evidence against amd64-as-primary than I filed it as: a WoW64 defect this plan should
   track, not an amd64 disqualifier.

   *Worth noting as a pattern in this document: three claims filed here as amd64-specific have
   since proved otherwise — the marshalling provenance, the nightly cell, and now this. An
   "amd64 is primary" frame makes amd64-only the comfortable reading of any new finding.*

5. **Two amd64 test traps that will masquerade as WoW64 bugs.** The amd64 livecd's system
   volume is a **read-only CD**, so any file-write test returns `ACCESS_DENIED` (0x5) — the
   ladder's own `file32` guest skips its write rung for exactly this reason
   (`tools/fex/hello-compute/File32.c:204-207`). And the system volume is `X:` on the amd64
   livecd where arm64's ramdisk is `C:`, so a hardcoded drive letter passes on one and fails on
   the other (`File32.c:33-34`). Both checked in this tree. Anyone writing amd64 32-bit app
   tests should read that file first.

6. Lower, and latent rather than urgent: the 209 audit-baseline entries
   (dominated by win32k's kernel-graphics-driver surface — `SURFOBJ`/`BRUSHOBJ`/
   `XLATEOBJ`, ~81 entries, unreachable from a user-mode guest — plus
   `PORT_MESSAGE` and `TOKEN_GROUPS`); IOCTL embedded-pointer buffers (task #42);
   guest `int3` dispatch.

---

## What WoW64 must prove before the i386 kernel goes (2026-12-12)

> **RESUME HERE (status checked 2026-12-20).** `wow64-syswow64-exes` @ `39706466216` LANDED (378,
> with the manifest regenerated in `246b8007356`). Next, in order:
> 1. **.nls in syswow64.** DONE on `wow64-nls-com`: media/nls stages every NLS file in
>    syswow64 too (128 twins); appstorm32's ntsort ERR went from 90 lines to 0.
> 2. **In-proc COM servers in syswow64.** DONE on `wow64-nls-com`: the twin set takes
>    every `[OleControlDlls]` module of syssetup.inf (67 servers). The servers alone were not
>    enough: a WoW64 NtCreateKey always created in the 32-bit view, so ole32's create of
>    `SOFTWARE\Classes` made an empty `WOW6432NODE\Classes` that hid every class
>    (CO_E_CLASSSTRING); `Classes` is now a shared key (`CmpWow64IsSharedKey`). Probe
>    `comserv32` (5 script-stack ProgIDs, i386 images) PASS; reg32 unchanged.
> 3. **cmd: no window.** DONE on `wow64-cmd-window`: a generated CONSRV table marshals the
>    connect and every console API, and consrv hands a WoW64 process's second (guest kernel32)
>    connect the console it already has. Probe `con32` 17/17. BASESRV/USERSRV rows: DONE on
>    `wow64-csr-servers` (all four servers from the generated table, a failing test for any
>    API without a row). Guest ctrl-handler delivery: smp-bringup's `wow64-ctrl-events`.
> 4. **drwtsn32: no window.** DONE on `wow64-cmd-window`: not a CSR gap. The WoW64 WINDOWPROC
>    callback refused a 646-byte WM_NCCREATE (a fixed 512-byte cap); now bounded by its buffer.
>    appstorm32 54/55 (`20261221-055236-90kEMj`); dxdiag and iexplore pass too.
> 5. **c0000005 msconfig.** DONE on `wow64-scm-narrow`: msconfig!GetServices faulted reading
>    `QUERY_SERVICE_CONFIGW.lpBinaryPathName`. svcctl.idl returns the config, enumerations, lock
>    status and Config2 as raw `LPBYTE` (its own FIXME), so the 64-bit services.exe's 8-byte offset
>    slots reached the 32-bit advapi32 as they were. The 32-bit advapi32 under WoW64 now narrows each
>    reply in place before its offset fix-up (`advapi32-rust/src/service/wow64.rs`, offsets checked
>    against clang for both targets). appstorm32 55/55 (`20261221-073813-CV2noj`).
>    **Filed, not done: the width-neutral SCM wire format.** MS-SCMR (v35) makes
>    RQueryServiceConfigW and RQueryServiceLockStatusW typed NDR (`[out] LPQUERY_SERVICE_CONFIGW`),
>    gives RQueryServiceConfig2W DWORD-offset wire structs (`SERVICE_DESCRIPTION_WOW64`,
>    `SERVICE_FAILURE_ACTIONS_WOW64`, `SERVICE_REQUIRED_PRIVILEGES_INFO_WOW64`), and leaves the
>    enumeration entries' width open (Wine uses DWORD offsets). Doing that needs an IDL change and
>    regenerated svcctl stubs for three arches, plus services.exe and every native client changed
>    in lockstep. Widening on the client moves strings, and an ERROR_MORE_DATA enumeration cannot
>    widen in place (the server fills by wire size): it needs Wine's separate-buffer conversion and
>    a recomputed BytesNeeded. Only remote SCM across arches needs it. When it lands,
>    `service/wow64.rs` goes away.
>
> The MM teardown pool corruption is closed (2026-12-20, `known-bugs-closed.md`). After landing, remove the
> vibeos-fusion-stdcall worktree once fusion lands with conformance's winedlls7.

Measured on amd64 by `fex` for `control-plane`. Today `smoke:i386` is the only thing that
runs the 32-bit user-mode build as a whole. This section maps what that proves, what the
amd64 WoW64 lane covers in its place, and what has to exist before `smoke:i386` can retire.

### The two gate gaps (the main findings)

1. **The WoW64 Wine oracle never runs in the gate.** winlogon runs Wine's user32 suite as an
   i386 process under WoW64 (`user32_winetest.exe`: wsprintf and class subtests, or the whole
   suite on a sweep boot). It stages only when `build-i386` was built with rostests, and the
   gate's i386 tree never is. The gate's amd64 smoke serial has no `user32_winetest` line at
   all (gate `20261212-045011-k8erFW`). Every test the 32-bit lane runs is one we wrote.
2. **The stock-applet phase is never captured.** After the graded program, winlogon launches
   the stock i386 applets under WoW64 (winmine, calc, notepad, sol, charmap, mspaint, regedit,
   winver, taskmgr, wordpad, clipbrd, osk, magnify). They are not graded, and the gate's
   capture ends first: the same serial stops while winmine's imports are still loading.

What the gate does grade is narrow. All 12 i386 ladder guests pass (hello32, gui32, win32,
file32, async32, marshal32, fault32, thread32, selfmod32, reg32, spawn32, apc32), each built
to test one marshalling axis. That boot opens 18 of the ~290 i386 modules the amd64 media
stages in `syswow64` (counted from its `[WOW64] NtOpenFile` lines): advapi32,
advapi32_vista, gdi32, kernel32, kernel32_vista, kernelbase, lpk, msvcrt, ntdll_vista,
rpcrt4, user32, usp10, uxtheme, version, winmm, ws2_32 and ws2help. The static import
closure of the graded guests alone is 293 modules, so "linked" is no measure of coverage.

### Coverage map: what `smoke:i386` proves, and what covers it on amd64

| Proven today on i386 | amd64 WoW64 equivalent | Gap (concrete) |
|---|---|---|
| The 32-bit system processes (smss, csrss/winsrv, winlogon, services, lsass) and the explorer shell | None needed: an amd64 system runs those 64-bit, and they retire with the kernel | — |
| The 32-bit shell stack loads and draws: explorer → shell32, comctl32, browseui, shdocvw, ole32, oleaut32 | Staged in syswow64, never run by a graded guest | A graded guest or app that opens shell32 UI: a file dialog, a folder view. appstorm32 does this. |
| Stock i386 apps and control-panel applets run | Launched after the graded program but neither graded nor captured | **Gap 2.** appstorm32 grades ~55 apps and applets as an x86 process, so every launch resolves to the i386 copy. **Measured on amd64 (2026-12-13): 31 pass, 24 fail** (runs `20261213-071932-3Y1zKu`, `20261213-093810-lQJ0U1`), against 55/55 for the same sweep on native i386 from the same tree (`20261213-084123-zAk0mB`): the 24 are WoW64 gaps, not regressions. It gates as a ratchet, `tools/payloads/appstorm32/ratchet-amd64.txt`: no listed item may stop passing. **Then 50/55** (`20261213-141359-iE418P`) after two thunk fixes: HWND_MESSAGE sign-extends, and SystemProcessInformation is converted for 32-bit callers. The 5 left are owed, below. |
| Wine suites graded natively on i386 against the 32-bit DLL build: msxml3, the ~20 `portwinetest` modules, others in `rust-port-status.md` | Only `user32_winetest`, and not in the gate | **Gap 1**, plus one payload variant per suite: the test exe at `build_arch: i386`, its module staged into syswow64 (appstorm32's `guest_sets` is the mechanism) |
| i386-only code paths in user mode: stdcall/thiscall decoration, the x87 CRT, `except_i386` SEH, i386 asm thunks | They run under WoW64, but only when a guest reaches them | fault32 (SEH) and selfmod32 cover some. **The x87 CRT is covered since 2026-12-21:** payloads `crtmath`, `fenv32`, `matherrs32` and `ntpow` run as 32-bit guests on amd64. Their first run found syswow64 had no crtdll, msvcrt20 or msvcrt40 (Windows ships all three); they are closure roots now. |
| A 32-bit process can start a batch file, `cmd /c`, or any system program (reg, regsvr32, rundll32, msiexec, xcopy...) | **Failed** until the closure tool's `--system32-twins`: none of the 132 system32 programs had an i386 copy in syswow64 except ~20 hand-picked applets, so `CreateProcess("x.bat")` from a 32-bit process returned error 2 (vdmprobe, below). The same call from 64-bit runs it. | **Closed** on the amd64 livecd: every Win32 system32 program now gets an i386 twin, derived from the media manifests, and configure fails if an amd64 system32 program has no i386 build. spawn32 rung 15 grades `system32\cmd.exe /c exit 7`: it passes for both widths, with all 26 ladder guests PASS (run `20261212-185320-WPiBiP`, payload boot). **Owed:** the FEX ramdisk stages only cmd.exe, since all twins there would cost ~250 MB of guest RAM. |
| Kernel-mode conformance (the kmtest ratchet) | Runs on amd64 and arm64 already | None for user mode: it retires with the kernel |
| Every NT syscall a 32-bit program makes reaches the kernel natively | Through the WoW64 syscall tables: a generated thunk, or a hand marshaller (`Wow64ManualDispatch`) for an entry left `None` | **4 of 303** nt entries have neither: NtQueryQuotaInformationFile, NtSetQuotaInformationFile, NtReadFileScatter, NtWriteFileGather. Each fails loud by name at runtime (STATUS_INVALID_SYSTEM_SERVICE), never passes through. Ratchet: lint `wow64_thunk_coverage`, baseline `tools/lint-baseline/wow64_thunk_coverage.txt` (2026-12-20). **Owner:** wow64-amd64 (fex). |
| Every USER/GDI call reaches win32k natively | The win32k table, same scheme | **75 of 740** entries have neither, failing loud the same way, in two groups. (a) **12 app-visible:** NtUserGetCursorInfo, GetGUIThreadInfo, TrackMouseEvent, GetComboBoxInfo, GetMenuBarInfo, ChangeDisplaySettings, SetCursorContents, InitTask, ValidateHandleSecure, ValidateTimerCallback; NtGdiAddEmbFontToDC, NtGdiFONTOBJ_cGetGlyphs. **Owner:** wow64-amd64 (fex). (b) **63 DirectDraw/D3DKMT/DxEng:** NtGdiDd*, NtGdiDdDDI*, NtGdiDvp*, NtGdiDxgGenericThunk, NtDxEngGetRedirectionBitmap. **Owner:** upstream-sync, which owns the DX suites (assigned by control-plane 2026-12-21). Low priority. The first probe ran (payload `d3dwinetest32`, `20261221-023148-RETj6j`): 32-bit Direct3D reached only D3DKMT CloseAdapter and CreateDevice, and those two plus DestroyDevice and SetVidPnSourceOwner have thunks since `5ee2be1f0ce` (2026-12-21), so 59 are left. The ratchet baseline (`tools/lint-baseline/wow64_thunk_coverage.txt`) no longer lists those four; it holds 60 win32k rows, 56 of them DirectX. Same ratchet. |
| A 32-bit process's CSR messages reach csrss | The manual marshaller widens CSR messages by server | All four servers (csrsrv, basesrv, consrv, usersrv) go through the generated table (`tools/codegen csr-layout`). Ratchet: vibeos-codegen `every_dispatched_api_has_a_row`. **Owner:** wow64-amd64 (fex). |
| Device IOCTLs from 32-bit callers | `NtDeviceIoControlFile` passes buffers through; a pointer-bearing IOCTL needs widening in user mode (wow64-rust `Wow64pIoControl`: the afd codes) or an `IoIs32bitProcess` arm in its driver | smp-bringup audited every driver on the amd64 media (2026-12-21); their per-driver IOCTL table in this plan is the record. Live driver arms: classpnp, cdrom pass-through, sptilib (SCSI/ATA pass-through for scsiport, atapi and usbstor); fastfat's arms are behind an unenabled `wow64` feature and cdfs's is commented-out C. The real gaps it found are closed: afd SUPER_ACCEPT (`48bd705336f`), KS KSPIN_CONNECT and KSSTREAM_HEADER (`8a18b25d6fa`) and netstack ICMP_ECHO_REPLY (`373701c761d`), all 2026-12-21; what remains is latent or low priority. **Owner:** smp-bringup. |

### Driver IOCTLs a 32-bit process sends: which have a 32-bit path (audit 2026-12-21)

WoW64 passes `NtDeviceIoControlFile` / `NtFsControlFile` buffers through unchanged, except the
AFD codes that `wow64_manual.rs` `Wow64pIoControl` widens in user mode. Any other IOCTL whose
struct holds a pointer, HANDLE or SIZE_T (or a field after one) reaches the driver in the 32-bit
layout, so the driver has to branch on `IoIs32bitProcess` (live, `iomgr-rust/src/irp.rs`).
Audited: every driver on the amd64 media, reading the Rust each one actually builds from.
"Caller" is the 32-bit DLL in SysWOW64 that sends it. smp-bringup owns this table.

| Driver: IOCTL | What differs | 32-bit path today | 32-bit caller | Status, Next, Done when |
|---|---|---|---|---|
| afd: SEND, RECV, *_DATAGRAM, SELECT, EVENT_SELECT, ENUM_NETWORK_EVENTS, ACCEPT, GET_TDI_HANDLES | WSABUF arrays, poll handles, event and listen handles | yes, the WoW64 marshaller | msafd (all of Winsock) | Done; ladder `marshal32` select + sendto rungs |
| afd: SUPER_ACCEPT | `AFD_SUPER_ACCEPT_INFO.AcceptHandle` at 4 vs 8 (20 vs 32 bytes) | **yes, from this audit** | msafd `AcceptEx` | **Done when** `marshal32`'s superaccept rung passes in the gate (0xBB0D before the marshaller). A 32-bit `AcceptEx` returns only once a client connects: marshalled IOCTLs complete synchronously (wow64-plan.md M15c) |
| afd: the other 28 codes | none: ULONGs, `LARGE_INTEGER`, `TRANSPORT_ADDRESS`, opaque context blobs | n/a | msafd | no action |
| **ks / portcls / usbaudio: pin create (`KsCreatePin`)** | `KSPIN_CONNECT.PinToHandle`; the data format follows at +64, read at +72 (`portcls pin_wavecyclic_cpp_h.rs:717`) | **yes, in ks** (`KspValidateConnectRequest`) | wdmaud.drv (mmixer) via ksuser, both in SysWOW64 | **Done** 2026-12-21 (`wow64-ks-audio`): ks widens the request on `IoIs32bitProcess` before portcls or AVStream reads it. That also needed `IoIs32bitProcess` to stop calling every IRP_MJ_CREATE native (its UserIosb is IopParseDevice's stack). Proof: `tools/payloads/waveprobe` on amd64, a WoW64 `waveOutOpen` + `waveOutWrite` plays 48000 of 48000 bytes (0xC000000D at pin create before) |
| **ks / portcls / usbaudio: KS_WRITE_STREAM / KS_READ_STREAM** | `KSSTREAM_HEADER` 48 vs 56 bytes (`Data` pointer, `_WIN64` `Reserved`); `KsProbeStreamIrp` refuses the 48-byte header | **yes, in ks** (`KsProbeStreamIrp`, `KsWow64NarrowStreamIrp`) | wdmaud.drv (`waveOutWrite`) | **Done** 2026-12-21: `KsProbeStreamIrp` widens 48-byte headers into a buffered copy; portcls and ks completion narrow them back, so a read's copy-back lands in the 32-bit layout. waveprobe records too: a WoW64 `waveIn` buffer fills 24000 of 24000 bytes. usbaudio and AVStream minidrivers that probe with ALLOCATEMDL get the same widening; none is exercised by a payload yet |
| ks: KS_ENABLE_EVENT; STREAM_ALLOCATOR / MASTERCLOCK properties | `KSEVENTDATA` handles; HANDLE-sized property data | no | none staged (ksproxy/DirectShow would) | Latent; fix with the KS work |
| netstack: ICMP_ECHO_REQUEST | `ICMP_ECHO_REPLY.Data`, `Options.OptionsData` pointers: 28 vs 40 bytes | **yes, in netstack** (`IcmpEchoReply32`) | iphlpapi `IcmpSendEcho` (32-bit `ping`) | **Done** 2026-12-21 (`wow64-icmp-reply`): the dispatch records `IoIs32bitProcess` and the worker writes the 28-byte reply (size check, success and timeout). Only the options block was visibly wrong before: `Data` at 16 read as its low half, which is the whole WoW64 address, while TTL/TOS/flags/`OptionsData` came from its zero upper half. Proof: `tools/payloads/pingprobe` (net), a WoW64 `IcmpSendEcho` to 10.0.2.2 reports TTL 128 like native (TTL 0 before: `20261221-041605-OvAohA-smoke-amd64`) |
| netstack: TCP_QUERY_INFORMATION_EX | `Context[]` (ULONG_PTR) moves the size, 36 vs 40 | effectively yes: only the leading `TDIObjectID` is read | iphlpapi | no action |
| **KMDF: `WdfRequestIsFrom32BitProcess`** (every KMDF driver's 32-bit arm) | n/a: it is the test the arms branch on | **yes, from this audit**: `vendor/wdf/CMakeLists.txt` defines `BUILD_WOW64_ENABLED` on amd64/arm64 | cdrom, and any KMDF driver with a 32-bit arm | **Done** 2026-12-21 (`audiosrv-alive`): `FxIrp::Is32bitProcess` (fxirpkm.hpp, the define's only use) returned FALSE without it, so KMDF called every WoW64 caller native. Windows' 64-bit KMDF is built with it |
| cdrom: GET_CONFIGURATION; SCSI pass-through validation | `GET_CONFIGURATION_IOCTL_INPUT.Reserved[2]` (`VOID* POINTER_32`): 16 vs 24 bytes; `SCSI_PASS_THROUGH32` sizes | **yes**, with the KMDF row | not found in-tree (disc-burning apps) | **Done** 2026-12-21: the `_INPUT32` binding had 8-byte pointers (bindgen dropped `POINTER_32`), now `[ULONG; 2]` asserted 16 bytes, and the arm is on for every 64-bit build instead of behind the unset `wow64` feature. Proof: `marshal32`'s getconfig rung sends the 16-byte input to the QEMU CD-ROM: profile 0008 back (`20261221-071126-InQW3W-smoke-amd64`); 0xBB0F, `ERROR_BAD_LENGTH`, before, and still with the cdrom fix alone (`20261221-064900-ZGiLOx`), which is how the KMDF row was found |
| fastfat: MOVE_FILE, MARK_HANDLE, INVALIDATE_VOLUMES; SCSI pass-through FORMAT filter | HANDLE fields; the pass-through CDB at 28 vs 36 | **yes**: the arms are `cfg(target_pointer_width = "64")` instead of Cargo features nothing enabled | not found (defrag, backup tools) | **Done** 2026-12-21: compiling the arms for the first time found MOVE_FILE's handle unsigned (`LongToHandle` takes a LONG) and `LongToHandle` declared as an import (it is a basetsd.h macro; now an inline fn). Proof: `marshal32`'s markhandle rung, a 12-byte `FSCTL_MARK_HANDLE` on a temp file on the FAT volume, is accepted (`20261221-071126-InQW3W`); the other three arms compile and are unexercised |
| cdfs: INVALIDATE_VOLUMES | bare HANDLE, length must be 8 | no (C arm never translated) | tool-only, TCB privilege | low |
| npfs: PIPE_QUERY_CLIENT_PROCESS | `NP_CLIENT_PROCESS` pointers: 44 vs 56 | no | none found | low |
| ramdisk: CREATE_RAM_DISK | `RAMDISK_CREATE_INPUT` union (SIZE_T, PVOID): 56 vs 72 | no; refused by its size check | kernel only | no action |
| hidclass: GET_COLLECTION_DESCRIPTOR | preparsed blob: `HID_COLLECTION.Offsets[]` at 32 vs 48 | no | none staged: hid.dll, xinput not in SysWOW64 | Latent: becomes real when a 32-bit HID client is staged |
| wdmaud.sys: every IOCTL | `WDMAUD_DEVICE_INFO` 352 vs 376 | no; refused cleanly by its size check | none: wdmaud.drv uses mmixer, not the legacy path | no action while mmixer is the path |
| SCSI/ATA pass-through (scsiport, atapi, usbstor, storport via sptilib; classpnp, cdrom filters) | `DataBufferOffset` / `DataBuffer` | yes (`sptilib.rs:455`, `:689`; classpnp `class_part_b.rs:719`) | `sptiprobe` | Done |
| mountmgr, ksecdd, beep, serial, disk/partmgr/storport/vioblk/nvme, uniata, ndisuio, ndis, usbhub/usbport, kbdclass/mouclass, hidclass's other three | none: offsets, ULONGs, `LARGE_INTEGER` | n/a | kernel32 volume APIs, advapi32 RNG, `Beep`, comm APIs, wlanconf | no action |
| null, condrv, msfs, fs_rec, mup, pciide, blue | no user IOCTLs, or only 64-bit csrss opens them | n/a | — | no action |

Order: AcceptEx (done) → 32-bit audio (done 2026-12-21) → ICMP reply (done 2026-12-21)
→ KMDF, cdrom and fastfat arms (done 2026-12-21). The audit's two non-WoW64 findings went to the
security backlog.

### NTVDM: what retiring the i386 kernel loses for DOS and 16-bit

**Decision (user, 2026-12-12): we do not carry NTVDM.** There is no DOS and no 16-bit
Windows (WOW16 ran inside NTVDM), matching 64-bit Windows, which never shipped either. DOS
users can use DOSBox. This is a decision, not an owed gap.

**So retiring the i386 kernel loses nothing here: NTVDM is not in this tree on any arch.** There is
no `subsystems/mvdm` and no `ntvdm.exe` in `build-i386` or `build-amd64`; only a stray
`sdk/include/reactos/libs/fast486/fast486.h` remains. 64-bit Windows never ran 16-bit code
either. Measured on amd64 with the `vdmprobe` payload (run `20261212-113658-XCeayi`):

| `CreateProcess` of | from a 64-bit process | from a 32-bit process (WoW64) |
|---|---|---|
| `dos.com` (a DOS .COM) | error 2 (FILE_NOT_FOUND: kernel32 looks for the absent ntvdm.exe) | error 87 (INVALID_PARAMETER) |
| `dosmz.exe` (an MZ-only DOS exe) | error 2 | error 87 |
| `ne16.exe` (a 16-bit Windows NE exe) | error 2 | error 87 |
| `ctl.bat` (control) | runs, exit 7 | **error 2: no cmd.exe in syswow64**; with `--system32-twins`, runs, exit 7 (run `20261212-185320-WPiBiP`) |

Not measured: i386 (no i386 builds this round). By the code, it takes the same path as the
64-bit column, since `ntvdm.exe` is absent there too.

**After the fix (2026-12-13):** all three images return 193 from both a 64-bit and a WoW64
caller, and `ctl.bat` runs with exit 7 from both (runs `20261213-071932-3Y1zKu`,
`20261213-085903-xTfllu`). spawn32/spawn64 rung 16 passes in both widths, with all 26 ladder guests passing
(`20261213-083325-aycAV3`).

**Target behaviour:** do what x64 Windows does for every 16-bit and DOS image (`.com`,
MZ-only, NE), from both 64-bit and WoW64 callers: `ERROR_BAD_EXE_FORMAT` (193), not error 2
or 87, so a 16-bit installer stub fails with the message Windows gives.
- **Evidence for 193.** Microsoft states it for 16-bit Windows apps: "Attempts to launch 16-bit
  applications fail with the following error: ERROR_BAD_EXE_FORMAT"
  (learn.microsoft.com, *Running 32-bit Applications*). For DOS images no Microsoft page names
  a code. Every section status that routes one to the VDM (WIN_16, NE_FORMAT, PROTECT,
  NOT_MZ) maps to 193 under RtlNtStatusToDosError (Wine's `ntdll/tests/error.c`), so 193
  there is inferred, not quoted.
- **Implementation.** `kernel32-rust` `proc_create.rs` refuses both VDM entry points up front,
  behind `VDM_SUPPORTED = false`, which keeps the translated VDM path compiled.
- **Grading.** spawn32 rung 16 (both widths) and vdmprobe.

### The proposed post-i386 gate: what replaces `smoke:i386`

32-bit regressions must still turn something red once the i386 kernel is gone, so the
replacement is an amd64 boot that grades 32-bit user mode:

1. **`ladder:amd64` stays required.** These are the 12 guests above and already gate.
2. **`wow64-wine:amd64`, new and required.** The gate's i386 user-mode build gains rostests,
   so `user32_winetest` stages, and the lane grades the user32 suite under WoW64 against a
   committed ratchet (the conformance-lane pattern: no new failures, wins recorded). It grows
   suite by suite as each Wine pair gains its `build_arch: i386` variant, msxml3 and the
   `portwinetest` set first, because those already have i386 baselines to start from.
3. **`appstorm32:amd64`, new and required: measured, gating as a ratchet.** The stock apps
   and applets as an x86 process. 50 of 55 items pass (31 before the thunk fixes below); those are committed in
   `ratchet-amd64.txt`, and the payload test fails if any of them stops passing (`grade_ratchet`
   reports new passes as wins to add). It closes gap 2 and the shell-stack row as far as the list
   reaches; the rest is owed below.
4. **`smoke:i386` then retires**, when these three have run green in the gate for a stretch.
   Until then it stays the fallback that keeps a WoW64 regression survivable (Sequencing
   item 0).

Owed, in order:
1. appstorm32's failures on amd64, in this order (control-plane, 2026-12-13):
   1. ~~**32-bit control.exe exits 1** (16 `cpl-*` items)~~ **Fixed**, and not by control.exe:
      it exits 1 on success too (it hands the applet to rundll32). Two WoW64 thunks were wrong.
      NtUserCreateWindowEx zero-extended hWndParent, so HWND_MESSAGE (-3) became an invalid
      owner and every 32-bit message-only window failed, and with it every 32-bit COM
      apartment ("invalid owner window handle for OleMainThreadWndClass", 77 a sweep, then 0).
      NtQuerySystemInformation(SystemProcessInformation) handed 32-bit callers the 64-bit
      layout, so Toolhelp's pids were garbage and appstorm could not find the windows of
      apps that were on screen (desk.cpl, osk). All 16 applets, clipbrd and osk now pass.
      Lint `scan_wow64_handle_zext` keeps the typed form of the first out.
   2. **No .nls in syswow64** (0 of 128): the 32-bit kernel32 logs "sortkey.nls/sorttbls.nls
      unavailable… falls back to the accent-blind Wine table". Either stage them or exempt
      `.nls` from the redirect, as Windows does. A silent fallback collation is the quiet
      degradation we do not ship.
   3. **No window** (cmd, drwtsn32): fixed on `wow64-cmd-window` (see RESUME HERE).
   4. **c0000005** (msconfig): fixed on `wow64-scm-narrow` (see RESUME HERE).
   Also missing from syswow64: .cpl access/bthprops/joy/odbccp32i/openglcfg/wined3dcfg, two
   .scr, eight .msc, .ocx msisys/wshom, four .tlb.
2. ~~Rostests in the gate's i386 tree.~~ Done for user32_winetest (P2 status, below).
3. `build_arch: i386` variants of the Wine pairs.
4. System32 twins on the FEX ramdisk.

Done:
- Every system32 program has an i386 twin in syswow64 (`--system32-twins`).
- DOS/16-bit launches fail with `ERROR_BAD_EXE_FORMAT` (`VDM_SUPPORTED`, spawn32 rung 16).
- appstorm32 measured on amd64 and ratcheted (31/55, then 50/55).
- The cost of the twins on amd64: the ISO grows 507.5 to 553.6 MB (+46 MB); boot times of
  50.6, 35.7 and 39.3 s with them (`20261213-063815-K87zOR`), against 58.8 s for one boot before
  (`20261212-113658-XCeayi`). Not a matched A/B: host load varies, and gate boots range 74-182 s.

---

## Cut plan: what still needs the i386 kernel, and the order to cut it (2026-12-18)

**Status: D1 and D2 APPROVED by the user, 2026-12-18 (via control-plane). Nothing deleted yet.**
Order fixed: steps 1-2 first, then P1-P3; control-plane reviewed the P3 evidence on
2026-12-23 and approved step 4.
The bump plan's §3a prep goes to CRT. Owner:
the `research` lane (user, 2026-12-20; it was the conformance lane's from 2026-12-18). It is on the critical path: Rust 1.100
hard-errors on `-C target-feature=-sse,-sse2` (`rust-1.100-bump-plan.md` §3b), and the bump
retires `varargs-rust`'s `va_entry!` thunks, onto which the C-variadic trampolines (the last
cohab C) are moving on 1.92: 20 shim files moved on 2026-12-21 (`9c573aa7054`, `2402160b1b7`).
Inventory taken on master `7f4a5f52b35`;
file:line references below are from that tree.

**What stays.** The i386 *user-mode* build: `build-i386` remains a tree that amd64's build
consumes. That covers the WoW64 closure in `dll/win32/wow64cpu/CMakeLists.txt`, the SysWOW64
system32 twins (derived from `boot/media/i386.json` by `payload_closure.rs:586-660`), the
ladder guests, `mkramdisk.sh`'s FEX staging for arm64, and the `build_arch: i386` payloads
(appstorm32, shellprobe, vdmprobe, sptiprobe). Every step below keeps that path green.

### Two corrections to this plan's earlier claims

1. **The nightly toolchain does not retire with the kernel.** spec2def's Rust stubs build for
   *every* i386 module, user DLLs included, on `.rust-nightly` with `-Z build-std=core` against
   `tools/spec-stubs-core/i686-kernel.json` (`sdk/cmake/gcc.cmake:1415-1450`: "Stable i686
   cannot stand in: it requires sse2 and the C here is -march=pentium"). The "last nightly
   cell" bullet below and AGENTS.md's "one nightly build user" both miss this. It goes only
   when i386 user mode can assume SSE2 (decision D2).
2. **`-sse,-sse2` is not kernel-only.** It sits in 97 files: 84 are kernel/driver (66 driver
   `*-cargo/build.rs`, plus storage cohab and libcntpr CMake). The other 13 apply it to all
   i386 Rust, user DLLs included (`sdk/lib/rust/.cargo/config.toml:4-6`,
   `cells/i386.jsonl` ×694, `gcc.cmake:1139`, reactos-link, cargo_orchestrate, the user-mode
   libs rtl/cmlib/cryptlib/evtlib/inflib/lsalib/concfg). Retiring the kernel makes those 13
   droppable; it does not drop them (`rust-1.100-bump-plan.md` §3b item 7 says the same).

### Decisions for the user

- **D1. Retire the native i386 boot.** APPROVED 2026-12-18 ("we don't need to boot it if we don't have a kernel"). No more `smoke:i386`, no i386 livecd, no i386 kernel,
  HAL or freeldr. As accepted on 2026-09-13: no native boot on 32-bit-only hardware, and no
  32-bit kernel drivers. Visible to users: `build --arch i386` stops producing `livecd.iso`
  and `smoke --arch i386` goes away.
- **D2. i386 user mode may assume SSE2.** APPROVED 2026-12-18 ("basically every 64-bit CPU has SSE2 or emulates it"). (Pentium 4 / 2001 and later). Every WoW64 host
  (amd64, and FEX on arm64) has it, and Windows 8+ itself requires it. This is what lets
  `-sse,-sse2` go from the 13 shared sites and spec-stubs move to the stable builtin triple,
  which ends nightly. The cost is behaviour, not features: LLVM starts emitting SSE2 in i386
  user code, and `cnt-rust` pulls libm/musl-math into i386 ntdll/msvcrt (§3b item 7 of the
  bump plan). The ladder, appstorm32 and the difftests must cover that change.

### Preconditions (the replacement gate must exist first)

**Status 2026-12-20: P1 and P2 written and green on their first real gate**
(`wow64-gate-winetest`, batch 476; gate `20261220-172256-jE3pw8`, i386+amd64, 9/9 lanes).
- P1 runs **once a day, not every gate.** The sweep boots 1308 s against ~4 min for every
  other lane, and a ratchet-only sweep cannot fit the ~3 min a gate may grow: each item takes
  8–11 s, so 50 items is ~9 min, plus 61 s of setup and two VM boots. A gate building i386 and
  amd64 runs it when `.cache/appstorm32-last-green.json` is over 24 h old (a red run keeps it
  due), otherwise it shows as a skip stage. `VIBEOS_GATE_APPSTORM32=always|never` overrides.
  Its media is the gate's own amd64 build remastered with the payload (~45 s,
  `gate_child::appstorm32_media`), not a second build.
- P2 is graded inside `smoke:amd64`'s ladder rather than as its own lane: the gate's i386
  build adds `--winetests user32` (one target; ~30 s cold, 0 warm), and the ladder grades the
  `[WT]` lines against `tools/conformance-baseline/amd64/wow64-winetest.txt` (class 50,
  wsprintf 0, measured on gate `20261220-170429-tnHZrA`). msxml3 and the `portwinetest` set
  are still owed as `build_arch: i386` variants.
- **Merged with `i386-gate-lanes`** (2026-12-20, branch `wow64-test-tree`): the lanes are
  `gate_run::PAYLOAD_LANES`, parallel and scheduled per lane (`.cache/<lane>-last-green.json`,
  `VIBEOS_GATE_<LANE>=always|never`). `wow64-wine:amd64` (payload `wow64winetest`: the whole
  i386 user32 suite plus the apitest sweep runner under WoW64) joins appstorm32 as the second,
  daily: 667 s on gate `20261220-202537-uqiE7S`, graded by
  `tools/payloads/wow64winetest/ratchet-amd64.txt` (7 of 21 subtests pass). The gate builds
  user32_winetest in the i386 TEST TREE (`build --test-tree`, build-i386-tests), never in
  build-i386, and wow64cpu stages it from there. user32 msg, sysparams and win were
  skipped as hangs after gate `20261220-195317-kk5Kc4`; they only take longer than the sweep's
  120 s (150, 95 and 83 s), and have a boot of their own, `wow64-wine-slow:amd64` (payload
  `wow64winetest-slow`), daily, in a gate that does not also run this one. Owed: the failing subtests.
- **P2's tail done (2026-12-21, branch `wow64-p2-tail`):** msxml3 and the 21 `portwinetest`
  suites joined user32 in `wow64-wine:amd64`, as i386 exes in the test tree rather than as
  `build_arch: i386` pair variants: one list, `tools/payloads/wow64winetest/suites.txt`, read
  by the gate's test-tree build (`gate_child::wow64_suites`), build.sh and the staging (build.sh
  refuses a listed suite with no staging line). The test tree builds the 23 in ~5 min cold, a
  no-op warm. First run (smoke `20261221-080241-aX2uld`): 55 subtests, 23 PASS (now the
  ratchet; user32 `edit` newly passes), 32 FAIL, 0 timeouts, payload stage 667 s. Owed: the 32
  failures sorted into "fails natively too" (the DLL) and "fails only under WoW64" (the
  marshalling), which needs the same suites run on native amd64 from an amd64 test tree.
- Both lanes on one gate (i386+amd64, `--no-build`, both forced): 17m08s against ~4 min without
  them, all overlapped; appstorm32 is the long pole (985 s).
- P3's stretch starts when batch 476 lands.

As first written (before the above):
neither of the two new lanes from "The proposed post-i386 gate" was a gate stage:
`gate_run.rs`/`gate_child.rs` had no appstorm32 or WoW64-winetest lane, and the gate's i386
tree built no rostests. So, in order:

- **P1.** `appstorm32:amd64` becomes a gate lane, graded by its existing ratchet
  (`tools/payloads/appstorm32/ratchet-amd64.txt`, 50/55).
- **P2.** `wow64-wine:amd64`: rostests in the gate's i386 tree, so `user32_winetest` stages
  into SysWOW64 and is graded under WoW64 against a committed ratchet. msxml3 and the
  `portwinetest` set follow as `build_arch: i386` pair variants (`winetest-pairs.toml` has
  none yet).
  - **P2 status, 2026-12-22: SysWOW64 carries the whole 32-bit user mode.** It was the import
    closure of a few roots, so a DLL that a 32-bit app imports or loads by name was often missing
    (inetmib1, oledlg, shcore...). `payload_closure::system32_twins` now twins every Win32 module
    amd64 ships in system32, less `tools/fex/wow64-no-twin.txt` (a name and a reason per line).
    In 23 suites (`20261222-073133-ZhlLvS`, against `20261222-043019-aHFua3`), inetmib1 `main` and
    oledlg `main` now pass; shcore ran 0 tests before and now runs 226 with 4 failures, as it
    does natively. Paired with the native run `20261222-070605-1c8CLE`
    (payload `winetest64`), msrle32 `msrle` was the only subtest that failed only under WoW64 (fixed since, below).
    Cost: amd64 livecd.iso 626.0 to 696.3 MB, syswow64 659 to 835 files; time to the desktop
    marker is unchanged (18.9-19.9 s before, 18.2-20.1 s after, three boots each).
  - **msrle32 was a registry-view bug, not a missing registration; fixed 2026-12-22 (fex,
    `4170d3cf5c9`).** Once a 32-bit program had created a key under
    `Wow6432Node\Microsoft\Windows NT\CurrentVersion`, winmm's CurrentVersion handle was the
    32-bit key and its relative open of `drivers32` missed: the fallback to the 64-bit view covered
    only opens that cross SOFTWARE (trace `20261222-060812-T9USk5`). Relative opens now fall back
    too, and the subtest passes (`20261222-071940-eMqTEv`).
  - **win32u.dll has no twin yet.** ntdll's `LdrpEnterGuestLayer` finds the 64-bit layer's imports
    through the 32-bit program's own directory first, so an i386 win32u.dll in syswow64 is bound
    into wow64.dll and every 32-bit program dies at start (0xC0000139). The post-build rule
    `wow64_layer_binding` fails the build on any such name. **Owner:** research. **Next:** load the
    layer and its imports from System32 only (on hold), then remove the rule and the
    no-twin line together.
  - **COM classes need no 32-bit copy for what we ship (2026-12-22).** payload `comclasses32` asks a
    32-bit process for every registered class: 520 classes, 473 servers loaded, 364 class objects,
    the same line for line on native i386 and under WoW64. wmiutils `path` ran 0 tests because
    `syswow64\wbem` was missing, not for want of a `WOW6432Node\CLSID`. Third-party 32-bit servers
    are the roadmap's "A 32-bit installer can break the 64-bit version of a COM class".
    The FEX ramdisk on arm64 has no twins.
- **P3.** Both lanes run green in the gate for a stretch alongside `smoke:i386`. I propose
  one weekend sprint of landings. Until then `smoke:i386` stays as the fallback.
  - **Reviewed 2026-12-23 (control-plane).** appstorm32 was green in every run from
    `20261220-172256-jE3pw8` to `20261223-064415-y7szzD`. wow64-wine's last red was
    `20261222-193114-vCr48B`; it is green in every gate since that ran it.
  - **Every red wow64-wine gate since 20 Dec, with its cause** (from research, checked against
    each run's logs). Only the two marked *probable* are not proven.
    1. `20261220-195317-kk5Kc4`: user32 `msg`, `sysparams` and `win` hit the sweep's 120 s limit.
       They are slow, not hung. `b4afc1bf03e` skipped them; since `1c52b4527f3` they run in full
       in wow64-wine-slow.
    2. `20261221-165628-IwxiJy`, user32 `class`: the sweeper hung, past its own 120 s limit.
       *Probable:* the console-window request that csrss could lose, fixed by `268318442da`.
    3. `20261221-173857-2O6OD5`: the lane's media build failed (PAYLOAD_BUILD_FAIL), as the i386
       test tree held only user32. No test ran. `3e0d516c00d` makes the lane build its own tree.
    4. `20261221-194333-cB92CS`, user32 `input`: the same hang as 2, the same *probable* cause.
    5. `20261222-145912-IrmVU1`, wow64-wine-slow, `msg`: 850 failed lines, 846 allowed. Some of
       its checks depend on timing; `dd39c9fc1f4` and `b4cd0da63b4` name them.
    6. `20261222-175825-vumeo1`, two failures. wow64-wine-slow, `win`: 259 failed lines, 158
       allowed, a real regression from that batch's taskbar change. The batch did not land; the
       rewritten change is `94a8c7eb9d6`. wow64-wine, `input`: 5774 checks ran, 5775 expected.
       The count varies; `534daaabd78` lowered the floor.
    7. `20261222-193114-vCr48B`, `dce`: 26 failed lines, 18 allowed, from an intermittent win32k
       DC bug. `14ce5f006ca` names the checks and `267d0304c27` fixes the bug.
  - **What would settle 2 and 4.** Neither run left a thread dump, so what is known is indirect:
    both builds lack the fix, and both logs stop as the log of `20261222-014917-MJ2Jzi` does (also
    `input`), whose RAM showed this cause. To prove it, loop `class` and `input` with 2 vCPUs on a
    build from before `268318442da` until one hangs, and find csrss waiting in GuiInitFrontEnd in
    `hang-cpustate.txt`. A new hang on a build with the fix would disprove it.
  - **Neither red `conformance:i386` gate since 20 Dec was an i386 fault.** In
    `20261220-231702-zz2X3u` a lane reused media without kmtest, so nothing ran. In
    `20261221-024135-MxMpvN` five known TcpIpConnect failures had moved to new lines, on all
    three arches (`6e92a299396`).

### Cut order (each step its own landing, through the gate)

1. **Split the arch lists.** `vibeos_build::ARCHES` (`tools/vibeos-build/src/lib.rs:66`)
   validates `build --arch`, *and* sets the gate default (`gate_run.rs:25-27`), *and* sets
   the push-stamp requirement (`gate_stamp.rs:30-35`). Split it into BUILD arches (i386,
   amd64, arm64) and BOOT/GATE arches. Move `tools/git-hooks/pre-push:46` `FULL`,
   `cli_land.rs:22-23`, `land.py:61,222` and `cli_controller.rs:16,39-43` onto the right one.
   This changes nothing yet: i386 is still in both lists.
2. **A user-mode-only i386 target.** Today `build --arch i386` builds `livecd`, and there is
   no user-mode-only switch. Add a ninja target set covering what amd64's WoW64 closure,
   the ladder, FEX staging and the system32 twins consume. Keep `boot/media/i386.json`, or
   re-derive the twins from the i386 install manifest. Prove it by building amd64 + arm64
   against a `build-i386` that has no kernel and getting a byte-identical SysWOW64.
3. **P1–P3** (above).
4. **Drop i386 from the BOOT/GATE list.** That retires the gate lanes `smoke:i386`,
   `ladder:i386`, `conformance:i386` (kmtest-smp2) and `stortest:i386`, plus the i386
   kmtest provisioning (`gate_child.rs:527-531, 640-700`) and `verdict.rs`'s
   `i386_mp_win32k_av_0x1e` flake rule. The integrator's gate time drops by one arch's boots.
   *Done:* `gate-arches.txt` is amd64+arm64.
   The gate still BUILDS all of `vibeos_build::ARCHES` by default and boots only the
   gate arches (`gate_run::boot_arches`; i386 gets a `smoke:i386` skip stage), so
   `arm64-fex`, `appstorm32` and `wow64-wine` keep their build-i386 guests. kmtest is
   provisioned for the boot arches only. `land`'s warmth check covers every build arch,
   because the landing gate still compiles build-i386. `known_flakes()` is empty.
   A push stamp names the arches that booted and those that were built, and needs every build arch.
5. **Delete the i386 boot path.**
   - CLI/QEMU: the i386 VM configs (`config.rs:471-476, 574-584, 718, 762-771, 879-880, 900`),
     `smoke_run.rs` i386 arms, `--isa-ide`, gdb/verdict/checkpoint/rr i386 kernel addresses,
     install-smoke, the `qemu/{start,run,preflight}.sh` i386 paths, `qemu/i386_dbgc_cmp.bin`,
     the OVMF32 pins in `qemu/firmware.sha256` and `firmware.rs`.
   - Conformance data: `tools/conformance-baseline/i386/kmtest*.txt` together with the
     `include_str!` test that reads them (`conformance.rs:1325-1326`,
     `conformance_run.rs:1284-1285`), `kmtest-tests-i386.txt`, and the tracked
     `fusionwinetestc/mscoree_c-i386.dll`. Payloads with no `arches:` field (154 of 163)
     simply stop being bootable on i386; no edit is needed.
6. **DONE in batch 527 (`cf86ca76914`, landed 2026-12-25): delete the i386 kernel build.** The 15 `build_std` cells (`cells/i386.jsonl`: ntoskrnl,
   ntkrnlmp, hal, halmp, win32k, uefildr, rosload, kdcom, bootvid, framebuf, lfbbvid,
   classpnp, hidparse, netstack, vioblk; csrss and smss build on the user triple since
   2026-12-23); the 19 `i686-kernel.json` of the cells (4 look stale already); the `gcc.cmake` i386 kernel-kind arm (:802-833, :1102-1111) and
   `cargo-cell-args.sh:15,52-57`; `.cargo/config.toml`'s `[target.i686-kernel]`; the
   `ntoskrnl/*/i386` and `boot/freeldr/*/i386` trees and their `if(ARCH STREQUAL "i386")`
   arms; the kernel-only `-sse,-sse2` sites (the 84 above); check-tooling's 4 i686
   escape-hatch rows (`tooling.rs:299-314`); and the lint-baseline lines for the deleted files.
   Kept: `hal/halx86` (shared with amd64, only its i386 arms go).

   **Approved by the user, 2026-12-21 (via control-plane), with conditions; not met yet.** The
   approval covers the 27 hand-translated `.rs` files only the i386 kernel uses, their generated
   bindings and the matching `cfg(x86)` arms. All of these come first:
   - `appstorm32` and `wow64-wine` green in the gate for a stretch, counted in days: both on at
     least six landed master commits from batch 511 on, over at least three days, and the
     sysparams, menu, mstask and oleacc results explained (control-plane, 2026-12-23). A red
     run counts against the stretch. Extra appstorm32 runs count only with the full list, on an
     unmodified landed commit. research's menu, button and window stack fixes must have landed.
     If user32 `class` or `input` hangs once on a build with `268318442da`, the probable cause
     above is wrong: the stretch starts again, and the hang gets a dump before anything else.
   - Steps 4 and 5 landed. The sweeper stall is fixed (roadmap, "LiveCD setup never finishes").
   - Nothing that user-mode i386 or SysWOW64 needs is in the cut: re-derive the list on current
     master, prove each file has no other user, and send it to control-plane. If it is not the
     27, say how; anything extra goes back to the user.

   Paid `.responses` banks are not covered: park them. The cut is its own merge request and
   gate, with all three builds.

   **Landed 2026-12-25** (batch 527; the commit is dated 2026-12-24) as `cf86ca76914` ("the native i386 kernel, HAL, boot loader and drivers
   go"): 211 files deleted and 169 changed against its first parent, all approved by name per the
   merge message. Tag `i386-kernel-final` marks `231ff199509`, the last master commit with the
   kernel (two merges before the cut).
   **Left over after the cut** (read from `cf86ca76914`; none of it is built for a kernel any more):
   - the `gcc.cmake` kernel-kind arm (:808-833), `cargo-cell-args.sh:15, 52-57` and
     `[target.i686-kernel]` in `sdk/lib/rust/.cargo/config.toml:18`. No crate under
     `sdk/lib/rust` has an `i686-kernel.json`, so they match nothing. The only
     `i686-kernel.json` left is `tools/spec-stubs-core/`'s, gone since step 7. Step 7 left the arms and the section, without the
     nightly pin and the `-sse` flag they read;
   - `ntkrnl-sys/src/{bindgen,hal_bindgen,offset_check,size_check}_i386.rs` and
     `inline/ke_i386.rs`, with the 8 `scan_cc_mismatch` baseline rows for `bindgen_i386.rs`;
   - 30 files under `ntoskrnl/*/i386` and `boot/freeldr/*/i386`, classified in
     `~/vibeos-rust-staging/i386-cut/leftovers-after-cut.md`: 2 still built for amd64, 21 the C
     originals of Rust that amd64 builds, 6 only for i386 kernel branches, 1 with no user;
   - `build-and-test.sh` in ntoskrnl-cargo, hal-cargo, kdcom-cargo and bootvid-cargo, which build
     for the `i686-kernel` target, gone since step 7, so they cannot run; only docs name them (found
     by conformance);
   - `compile_asm_with_gcc` (`sdk/cmake/gcc.cmake:1691`), which has no caller;
   - `target_arch = "x86"` branches in Rust that has no i386 build any more: at most 2,891 lines
     in 211 files of ntoskrnl-rust, ntkrnl-sys, win32k* and hal* (an upper bound, by conformance:
     it counts `not(...)`, comments, and crates i386 user mode may still use);
   - the i386 branches of `modules/rostests/kmtests/CMakeLists.txt`, dead since
     `i386-no-test-drivers` (batch 528);
   - the `build --hal-pic` option, which now only refuses.

   **Do not delete by folder name.** `sdk/lib/rust/ntoskrnl-rust/src/i386/` is not a leftover:
   amd64 builds `page.rs` and `kdserial.rs` from it. The same holds for `config-rust/src/i386/`
   (`cmhardwr.rs`) and freeldr's `arch/i386/`. Nothing on this list is deleted without the user.
7. **(D2) Drop `-sse,-sse2` from i386 user mode**, at the 13 shared sites, and move
   spec-stubs-core to the stable builtin triple. That retires `.rust-nightly` and makes
   `scan_nightly_surface`'s exemption comment moot. Then replace `i386_abi`'s
   `pinned_rustc_abi_tripwire` with a source lint that forbids `target-feature=-sse`
   anywhere. With the spec stubs off `i686-kernel.json`, the code that still knows that target goes
   too (found by conformance, read from `cf86ca76914`): `reactos-link/src/{lib,artifact_store}.rs`;
   `tools/vibeos-build/src/{artifact_config,artifact_executor,artifact_runtime_tests,cargo_orchestrate,provenance,trim}.rs`;
   `tools/spec-stubs-core/cached.cmake` and the JSON itself; the tests
   `tests/qemu/cli/{test_cli_units,test_storage,test_trim}.py`, `trim.py` and
   `tools/test_{artifact_config,artifact_executor,cargo_orchestrate,link_guard}.py`; comments in
   `rust-toolchain.toml`, in the Cargo.toml of hal-cargo, halmp-cargo and vioblk-cargo, and in
   `generictable/src/lib.rs`. **This is the rust-1.100 unblock**: hand `rust-1.100` (`240188fe016`) to its
   owner. The bump plan's §3a items (cargo build-dir layout, the ~15 hardcoded `1.92.0` pins,
   undeclared toolchain parts) are independent of all this and can land in parallel, now.

   **Done (2026-12-25).** What came out differently from the plan:
   - ntdll's `pow` clears and reads MXCSR's exception flags and hands them to the x87 status word,
     where a caller of the Windows function looks. That answers the open point under Finding 1.
   - WoW64 did not keep the guest's floating-point state everywhere (a 32-bit exception handler, a
     resumed context, a user callback). `tools/payloads/ssekeep` grades that against Windows 11.
   - `ntpow` also grades the 13 other maths functions 32-bit ntdll exports, against values
     recorded on Windows 11: at most one last digit apart, special cases exact. 34 rows of sin, cos and
     tan are graded against the exact value instead, computed to 2,600 bits and checked with GNU bc:
     Windows' own answers are off there, because x87 `fsin` and its kin reduce with a 66-bit pi.
   - **Alignment, once owed, is settled.** In all i386 images, every SSE access that needs 16-byte
     alignment is to a stack its function realigned (53,401), to a constant (37,368), or through a
     pointer to our own 128-bit integers and zlib's state (155). No such instruction depends on a type of 4 or 8 bytes'
     alignment, so rtl-heap's six types and `PROPVARIANT` are harmless.
   - **Tests on `e6e00536177`** (batch 533 plus step 7), amd64: appstorm32 51 of 51 (`20261226-074457-sJyUv3`),
     wow64winetest (`20261226-071629-suv6fT`) and its slow half (`20261226-072913-JGRHiy`), 32-bit
     crtwinetest 17 of 17 (`20261226-080931-X11QR4`), `ssekeep` (`20261226-065926-0xWIIr`), `ntpow`
     (`20261226-070852-6J4AdI`), smoke (`20261226-081913-PeZvsU`), i686 difftest
     (`20261226-082110-JgEtNA`). No fault in the four 32-bit suites but the tests' own bad pointers.
   - `scan_ud2` took a jump-table entry in the new code for a `ud2`; the lint knows the shape now.
   - About 100 build files still pass `+sse,+sse2`, which the triple implies. Harmless.

   **Order: after step 6, not before (scoped 2026-12-21).** A user-mode-only D2 while the
   kernel exists would not unblock 1.100: the hard error is `-sse,-sse2` on the *builtin*
   i686 triple whatever the module kind, and 80 i386 kernel drivers build on that triple
   (`cells/i386.jsonl`: 695 builtin cells = 80 kernel + 615 user, classified by
   `build-i386/usermode-dropped.txt`; only 17 cells use `i686-kernel.json`), as do the
   kernel-only CMake libs (cmlib, rossym, arbiter, csq, usbdex, the atapi/legide/pciidex
   cohab). It would not be clean either: 38 of the 48 i386 cargo target-dir shards mix
   kernel and user cells that share dependency crates, so per-kind RUSTFLAGS need a
   shard-by-kind split, and `.cargo/config.toml`, reactos-link, `artifact_executor` and
   `cargo_orchestrate` key the flag on (arch, frame-pointers), not kind. All of it would be
   thrown away by step 6. The "13 shared sites" above undercounts: about 25 flag-applying
   build sites remain outside the driver `build.rs` files.

   **D2 measured 2026-12-21 (throwaway branch `d2-measure`, never landed).** Method:
   `-sse,-sse2` dropped from every site an i386 user-mode build reaches (workspace config,
   `cells/i386.jsonl`, `cargo-cell-args.sh`, `gcc.cmake`, `cargo_orchestrate`,
   `artifact_executor`/reactos-link's audited flags and generic i386 rule, the rtl/cmlib/
   cryptlib/evtlib/inflib/lsalib/rossym/libcntpr/concfg CMake); `build --arch i386
   --usermode` (no kernel cell compiles, so the kernel side is untouched); amd64 built
   against it. Ledger and logs: `~/vibeos-rust-staging/d2-measure/`.
   - **It reaches the binaries.** xmm instructions before → after: ntdll 898 → 9684,
     kernel32 898 → 5441, gdi32 996 → 3418, shell32 898 → 6557.
   - **msvcrt was already SSE2.** 18815 → 18815 although the cell rebuilt (cache miss): its
     xmm code is `libm::math::*` and `compiler_builtins::math::*` (lgamma, jn, sincosf,
     tgamma...), which come from crates the flag never reached (the builtin triple's prebuilt
     `compiler_builtins` is pentium4). i386 user mode under WoW64 has been running SSE2 code
     all along; "no SSE in i386 user mode" was never fully true.
   - **Finding 1, a link break D2 must carry:** with SSE2, `cnt-rust`'s `cnt_libm` turns on and
     defines `pow`/`fmod` (`cabi/math.rs:1384`), duplicating the x87 `pow_asm.s`/`fmod_asm.s`
     that `ntdll-cargo/build.rs` links: `duplicate symbol: _pow`, refused by link-guard. Fix:
     drop those two from ntdll-cargo's i386 asm list, as libcntpr already does for its eleven
     (`libcntpr.cmake:519`). `win32k-cargo/build.rs:87-88` has the same pair and goes with
     step 6. Everything `cnt_libm` defines (atan, atan2, exp, exp2, fmod, log, log10, pow,
     tanh, `_hypot`, and the `f` forms) must not also come from x87 asm in any user link;
     crtmath still lists several, but no DLL links it (msvcrt is `msvcrt-crt-cargo` alone),
     and the build linked clean with only the ntdll fix.
     *ntdll part done 2026-12-21 (msvcrt-homebrew):* a scan of every i386 PE for x87
     transcendental opcodes found one user-mode user, ntdll (`pow`, plus an unexported `fmod`
     nothing needed). Its `pow` is now Rust (`cnt-rust/src/cabi/pow_win32.rs`, feature
     `win32-pow`), builds with or without SSE2 and defines `_pow` once either way; both asm files
     are out of `ntdll-cargo/build.rs`. win32k's pair still goes with step 6. The integer helpers
     (alldiv..., ftol, chkstk) stay asm.
     Graded against Windows 11's 32-bit ntdll (26300.9457, 2,524 rows): every NaN, zero and
     infinity case matches to the bit, 73 rows differ by one last digit (ours is the correctly
     rounded one on 99.7% of ordinary rows, Windows' on 96%, the old asm's on 49%), and Windows
     raises a spurious Inexact on 128. The rounding mode changes only an overflow, in both.
     Pinned by `ntpow-difftest` (host, i686) and `tools/payloads/ntpow` (guest).
     **For the flag flip:** with SSE2 the body's exception flags land in MXCSR, not the x87
     status word, and the wrapper pins only the x87 rounding mode. The `ntpow` payload reads the
     x87 word, so its flag check goes red then: decide where Windows' caller would look, and
     change the wrapper or the check.
   - **Finding 2, a cut-step-2 gap (fixed in `ebf7bc2b0a5`):** `build_arch: i386` payloads
     refused a `--usermode` build-i386 ("not built from this tree"), since only a full build
     wrote a receipt. A usermode build now records `<tree>.i386-usermode.json`.
   - **amd64 against the SSE2 build-i386:** build ok, `smoke --ladder` WARN (pass;
     `20261221-070206-jtyEJR`); appstorm32 52/55 (`20261221-075235-9Vwjge`), all 50
     ratchet entries still PASS and `dxdiag`, `iexplore` newly pass (cmd, drwtsn32, msconfig
     fail, outside the ratchet as before).
   - **Types that Rust aligns less strictly than the C on i386** (rtl-heap's six and shell32's
     `PROPVARIANT`, 4 against 8; rows of `tools/lint-baseline/scan_struct_vs_clang.txt`): settled,
     see "Done" above.
   - **Difftests:** host `difftest` OK (`20261221-070705-ZA11HR`). The libm/musl bodies D2
     pulls into i386 are the same Rust source the host run grades. An i686 run, the only way
     to grade the `cfg(target_arch = "x86")` arms, does not build today: `cnt-difftest` and
     `msvcrt-difftest` are not portable to `i686-unknown-linux-gnu` (host gcc `-m32
     -march=i686` rejects the reference C's SSE2 intrinsics without `-msse2`;
     `msvcrt/misc.c`'s `__i386__` path calls an undeclared `DebugBreak`; the cnt harness
     names `_copysignf`, which cnt-rust does not define on x86). **Owed with step 7**: port
     both harnesses to i686 (or add a `[package.metadata.difftest] target` variant).
     *Ported (branch `i686-difftest`):* `cargo test -p cnt-difftest --target
     i686-unknown-linux-gnu` passes 85/85. msvcrt-difftest builds there, and its float suite
     (`--test math`, 2151 rows) passes. That port found one real translation bug
     (musl-math `exp2`'s unsigned `2*asuint64(x)`). It also set the Windows FP environment
     the harness had assumed: the x87 control word 0x027F, and per-side x87 isolation
     around `_control87`.
     *Done (msvcrt-homebrew, 2026-12-21):* every msvcrt suite is green on i686 too, and
     `vibeos-cli difftest --arch i686` grades the ported harnesses (`i686 = true`: cnt,
     msvcrt, msvcrt-scanf, plus the i686-only seh/kbdimage32/rpcrt4-ndr32); the gate runs
     `--arch all`. None of the reds was a translation bug in msvcrt; each was the host not
     modelling an i386 ABI rule:
     - **stdcall** (undname, time/process/file): msvcrt-sys's i386 bindgen said
       `extern "stdcall"`, which rustc keeps callee-pops on i686 Linux, so each call into a
       cdecl C stand-in (`lstrcpynA`, `GetTimeZoneInformation`) left the stack 4*nargs off.
       The generator now spells WINAPI `extern "system"` (the same ABI on i686 Windows, plain
       C off it, and what the hand-written imports already said).
     - **8-aligned 64-bit members** (file's stat/utime rows): rustc aligns `i64`/`f64` to 4
       on i686 Linux, so 11 binding records (stat, finddata, `_timespec64`,
       `FILE_BASIC_INFORMATION`, `PEB`) had host layouts unlike Windows'. The generator now
       gives them `align(8)` plus explicit pads on i386 (a no-op on Windows).
     - **va slots** (printf_port/printf_shells, process's `_v*spawnle` envp, scanf's
       secure size, the vfprintf rows): one shared packer, `msvcrt_difftest::va`, rounds each
       argument to the pointer width as `VA_SLOT` does, and the flat `stdarg.h` matches.
     - **a 32-bit `size_t`/`long`** (wave16's wcrtomb failure arm, scanf's OOB counter, misc's
       hash): `as isize as i64` for a `(size_t)-1`, `c_ulong` for an `unsigned long`.
     - **pool history** (one vfprintf row): `_fdopen` keeps a reused slot's `_bufsiz` on both
       sides and the two FILE pools differ, so `VWorld` starts both from a fresh slot.
   - **Not measured:** arm64/FEX (no FEX build in that worktree); the real step 7 gets it
     from the gate's `ladder:arm64-fex`.
8. **Docs.** AGENTS.md (:13-15, :139-141, :154-155), `agent-reference.md` (:28, :280,
   :372-373, :573-580, :706), `tests/qemu/cli/README.md`, `qemu/README.md`,
   `stable-toolchain-plan.md`, `i386-apic-hal-plan.md` (archive), this file. Close the
   roadmap's i386-kernel-only Known-bugs entries as retired, not fixed: 0x1E family, idle
   APC loss, timedate clock, CD-ROM arrival, the bare-i386 winetest child hang (native
   half), the session-pool gate.

Not touched: the i386-only *user* lints (`scan_xchg_ebx_deref` scans build-i386's PEs), the
rustconv arch lists (i386 stays a build arch), `flake_report` (old i386 rows age out).

---

## What deprecating the i386 kernel retires

Stated with the caveat above: the i386 *user-mode* build stays.

- **The nightly kernel cells**, and since step 7 nightly itself. Before the cut:
  `gcc.cmake:638` — i386 is the only arch on `-Z build-std` plus a custom
  `i686-kernel.json`, because `rustc-abi: x86-softfloat` has no builtin triple.
- The `-C target-feature=-sse,-sse2` softfloat dance repeated across 40+ driver
  CMakeLists.
- The x87 / FDIV-errata debt in the CRT: 18 i386 FDIV fixups in asm, 16 `_CI*`
  x87 shims, 17 SEH/setjmp asm plus `except_i386`, 6 `i386/inout.s` port I/O.
  `rust-port-status.md` counts 13 i386-only files / 772 lines existing solely to
  serve x86-32.
- `__stdcall` name decoration — the ABI class `#[no_mangle]` structurally cannot
  spell (`rust-port-status.md:314`) — and the thiscall-in-`ECX` / `retl $N` C++
  ABI arm, which is x86-only.

Note how much of that list is *kernel* debt and how little is user-mode. That is
the same split as the finding at the top, and it is the main reason this is worth
doing.

---

## Sequencing

0. **Retiring the i386 kernel is now the direction, not a proposal** (2026-09-13).
   It does not reorder the list below: the ladder is still what tells you whether
   WoW64 held, and WoW64 holding is the precondition for the i386 kernel being
   safe to drop. Sequence the retirement *behind* the gaps, not ahead of them —
   the i386 kernel is the fallback that makes a WoW64 regression survivable today.
1. **Ladder into the gate — DONE 2026-09-13, all three arches.** Cheap, and it is
   the measuring instrument for everything below it. `gate._smoke_once` already forwards an `extra` list and
   `gate.py:803` already builds a `smoke_extra`, so the wiring is small. The real
   work is the staging policy, not the flag: guests stage only when the sibling
   `build-i386` / `build-fex-hello` trees exist, so a gate that demands the ladder
   unconditionally will report `LADDER_NOT_STAGED` on any lane without them. It
   has to distinguish "the ladder regressed" from "this worktree never staged a
   guest" and stay silent on the latter — the same discipline `ladder.py` already
   applies inside a single run, lifted to gate policy. That is what shipped:
   `ladder.gate_decision` opts each arch in from its own media and records a loud
   `skip` with a reason when it declines, so an unstaged tree is silent rather
   than red. With FEX staging going default-on (above), arm64 stops being the
   conditional case.
   **The merge queue was that unstaged tree** — its integration worktree had no
   `build-fex-hello/`, so every batch skipped the amd64 ladder. Fixed 2026-09-26:
   `build --arch amd64` builds absent/stale guests itself (`wow64-guests` stage, a
   loud skip when there is no `build-i386` to link against), and the staging
   CMake depends on each guest's nearest existing directory, because CMake drops a
   configure dependency on a file that does not exist yet.
2. **Measure guest `CreateProcess`** — DONE (spawn32 rungs 1-7, "Real gaps" above). Gate item between "runs
   applets" and "runs an installer".
3. **Registry redirection** — DONE (`reg32.exe`, see Ownership). A silent wrong answer outranks a missing feature.
4. The kernel/user cargo-cell split — DONE 2026-10-14 (`bcb0fe0b676`). It was independent of the above, and
   the only item here that touches the toolchain.

## Ownership

**2026-12-20 (user): `research` owns the i386 kernel retirement** and resumes it once the
build-speed results are in. All four Sequencing items are done.

**RESOLVED 2026-09-19 — this paragraph used to hand items 2 and 3 to
`wow64-amd64` and it is out of date.** The split was settled the other way:
`research` takes item 1 (done), item 3 registry redirection (done — `reg32.exe`,
the tenth guest, closes the runtime hole that `878e0ac0b67` structurally could
not test from outside) and item 2 guest `CreateProcess` (done —
`spawn32.exe`, a graded ladder guest). Item 4 is done too (`bcb0fe0b676`).

Left standing rather than deleted, because the reason matters: the coordination
cost of "coordinate before starting" was real, and it was paid twice over the
same two items before anyone wrote the answer down.
