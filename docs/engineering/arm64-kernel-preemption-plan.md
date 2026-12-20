# Preempting kernel code on arm64: what has to be true first

Status: DRAFT, 2026-12-19, for review by smp-bringup and the user. Read from origin/master
`af42ac4e654` and smp-bringup's unlanded branch `prcb-next` (`3c0ef4216e3`). I have not built or run any
of it.
Owner: proposed only (smp-bringup), see the end. On 2026-12-20 `prcb-next` had still not landed.

## Goal

An interrupt that arrives while arm64 runs kernel code below DISPATCH_LEVEL can switch threads, as it
already can on amd64. Today a kernel loop that never crosses DISPATCH_LEVEL keeps its CPU.

## Where we are

| Interrupted code | Can the interrupt switch threads? |
|---|---|
| User mode | Yes, since 2026-09-30: `KiEL0IrqPreempt` |
| Kernel mode, when IRQL later drops below DISPATCH | Yes, since 2026-09-26: `KfLowerIrql` calls `KiDispatchPreemptArm64` |
| Kernel mode at any other instruction | **No.** `KiIrqEntry` in `trap.S` returns straight to the interrupted code |

Several pieces already work and are kept:

- Syscalls run with interrupts on. `KiTrapReturn` masks them before it loads the return state.
- The interrupt entry saves all vector registers and the return address in the thread's own frame.
- `KiDispatchPreemptArm64` restores the preempted thread's interrupt mask when it resumes.
- New threads unmask interrupts at their first instruction.

**Why most of the kernel should be ready.** Shared code already runs on amd64, which preempts kernel
code at arbitrary instructions. The risk is concentrated in arm64-only code: the HAL, `ke/arm64`, the
per-CPU accessors, and the `target_arch = "aarch64"` branches. A rough count of seven kernel source
directories finds 574 lines naming that target.

## The core problem

x86 reads per-CPU data in one instruction (`gs:[0x188]`). arm64 needs two: read the CPU's block
address from `tpidr_el1`, then load or store through it. If the thread moves to another CPU between
the two, it uses the wrong CPU's data. Nothing can interrupt that way today, so these are all safe now
and become bugs together when preemption is turned on.

## Must be fixed before turning it on

### 1. Changing IRQL (the most serious)

`sdk/lib/rust/hal-rust/src/arm64/halstubs.rs`:

```rust
unsafe fn halp_irql_slot() -> *mut ddk::KIRQL {
    let pcr = halp_pcr();              // mrs tpidr_el1
    ...
    core::ptr::addr_of_mut!((*pcr).CurrentIrql)
}
unsafe fn halp_set_irql(irql: ddk::KIRQL) {
    core::ptr::write_volatile(halp_irql_slot(), irql)
}
```

A thread that moves from CPU A to B inside `KfRaiseIrql` sets A's IRQL to DISPATCH and continues on B
with no protection. B can then be preempted while holding a spinlock, and A stops switching threads.

**Fix:** mask interrupts around the read and write, when the old level is below DISPATCH. The same
applies to `KeGetCurrentIrql` and to lowering from APC_LEVEL to PASSIVE_LEVEL.

**Do not fix this by re-reading `tpidr_el1` and retrying.** A thread can go A to B and back to A
between the reads, pass the check, and still have used the wrong CPU's data.

### 2. Software-interrupt state

`HalRequestSoftwareInterrupt` and `HalpDispatchSoftwareInterrupts` fetch the CPU's state once and use
it several times. A move in between can:

- post a request on the wrong CPU, which is a lost DPC or APC;
- set `soft_int_in_progress` on one CPU and drain on another.

**Fix:** mask interrupts from fetching the state until IRQL is at DISPATCH, or until the request bit
is set. Fetch the state again after anything that can switch.

### 3. `KeGetCurrentThread`

`sdk/lib/rust/ntkrnl-sys/src/mm.rs`, about line 2348, reads `tpidr_el1`, then `CurrentPrcb`, then
`CurrentThread`. The C (`sdk/include/ndk/arm64/ketypes.h`, about line 583) does the same. A move
returns another thread's pointer, which then gets its APC counts or PreviousMode changed. This is
called everywhere, so it should stay cheap.

`ntoskrnl/ke/arm64/zwdispatch.S:33` does the same in assembly, then clears `PreviousMode` through the
result. A move there would mark another thread's user-mode call as coming from the kernel, which turns
off its pointer checks. Fix this one with the rest.

**Written, not landed.** Commit `f604c9c9ff5` on `prcb-next` keeps the current thread in `SP_EL0` while
in the kernel, so the read is one instruction. It covers `KeGetCurrentThread` and `zwdispatch.S`. User
entry sets the register while interrupts are still masked.

**Still open in C:** `sdk/include/ndk/arm64/ketypes.h:583-587` is unchanged on that branch.
`KeGetCurrentThread`, `KeGetPreviousMode` and `KeIsExecutingDpc` still go through the PRCB for any arm64 C
code. Change the first two to read `SP_EL0`.

There are separate copies of these accessors in `ntkrnl-sys`, `ke-inlines`, `ke-macros`,
`iomgr-rust`, `rtlk-rust`, `hal-rust` and `ntoskrnl-rust/src/ARM3/helpers.rs`. Merge what is
left so each fix lands once.

### 4. Other per-CPU reads

The `KeGetCurrentPrcb()` audit of 2026-12-18 covers 181 sites, and `780e28e1111` fixes the races it
found. Sites it marked safe because of amd64 rules carry over. Still to check:

- direct `KeGetPcr()` users, such as `RtlpCaptureStackLimits` in `rtlk-rust/src/libsupp.rs`;
- arm64 C drivers that use the header macros. `sdk/include/xdk/arm64/ke.h:308` is the C copy, and the
  lint does not read C, so a clean lint says nothing about them.

`prcb-next` adds `pinned_prcb()`, which stops the machine if the caller could move to another CPU, and a
lint for raw reads. The lint's list has 19 entries, 7 of them arm64:

| Site | Status |
|---|---|
| `ke/arm64/trap.S:312` | Safe. Runs on user entry with interrupts masked |
| `ke/arm64/ctxswitch.S:135` | Reads the CPU's current thread during the switch. Safe only while every caller stays at DISPATCH or has interrupts masked. Keep that rule, then exempt it |
| `hal-rust/src/arm64/halstubs.rs:99` | **Open.** This is items 1 and 2 |
| `ke-inlines:372`, `ke-macros:83`, `ARM3/helpers.rs:1544`, `rtlk-rust/src/libsupp.rs:56` | Private copies. Replace with the shared accessors |

The lint counts the HAL as one entry, but the IRQL and software-interrupt functions all go through it.
Clearing that entry needs items 1 and 2, not a rename.

### 5. Memory ordering in the context switch

`SwapBusy` is read and cleared with plain loads and stores,
so another CPU can pick up a thread before its saved stack pointer is visible. **This looks live
today** on multi-core hardware. Preemption would make the window far more common. Fix it first, on
its own. smp-bringup has a fix that is not landed yet.

### 6. TLB and cache operations that move CPUs

A `tlbi` or `dc` instruction is completed by a `dsb` on the **same** CPU. A thread that moves between
them never completes the operation. `KiSwapProcess` has a `dsb ish`, but skips it when the page
table does not change.

**Fix:** always run `dsb ish` in the context switch, as Linux does.

## The new interrupt exit

Add `KiEL1IrqPreempt`, called from `KiIrqEntry` after `KiIrqHandler` and before the vector registers
are restored. It returns at once unless all of these hold:

- the interrupted code had interrupts on (bit 7 of the saved SPSR is clear);
- IRQL is below DISPATCH, and interrupt depth is 0;
- `soft_int_in_progress` and `DpcRoutineActive` are 0;
- the current thread is not the idle thread;
- there is pending work, a quantum end, or a next thread.

Then, in order:

1. Set IRQL to DISPATCH, still masked.
2. Unmask.
3. Drain DPC and timer work, then call `KiDispatchPreemptArm64`.
4. Mask.
5. Put back the interrupted IRQL on the **current** CPU, without draining.
6. If more work arrived, repeat from step 1. Otherwise return.

It must not copy `KiEL0IrqPreempt`, which lowers with `KfLowerIrql` while unmasked. In kernel mode that
allows another interrupt before the return, which could nest again and again on one stack. Each level
costs at least 896 bytes (a 0x160 trap frame and a 0x220 vector area), plus the handlers, on a 48 KB
stack.

Kernel APCs need a decision. x86 delivers them at this point when IRQL is below APC_LEVEL. Leave them
out at first: they already run at the next IRQL drop and on return to user mode.

## Can wait

- **Kernel page faults run masked.** `KiSynchronousExceptionEntry` does not unmask, so a long fault
  cannot be preempted. Apply the syscall path's rule later: unmask if the interrupted code was.
- **The three old workarounds** that re-check `ReadySummary`: `ke/wait.rs:396`, `ke/thrdschd.rs:839`
  and `:1320`. The syscall exit in `ke/arm64/trap.rs:366` has a similar check. Count how often each
  fires. Remove one only when it stays at zero.
- **`KI_IN_IRQ_EXCEPTION_RETIRE`** is one flag for all CPUs, so its warning can blame the wrong CPU.
  Make it per-CPU.

## Stages

| | Work | Done when |
|---|---|---|
| 1 | Item 5, alone | Reviewed; multi-core arm64 soak clean |
| 2 | Land `prcb-next` (item 3); one copy of each accessor; items 1 and 2 | Conformance unchanged; cost of IRQL changes and `KeGetCurrentThread` measured |
| 3 | Items 4 and 6; `pinned_prcb()` lint covers `KeGetPcr()` | Lint clean |
| 4 | `KiEL1IrqPreempt` behind a boot flag, off | The tests below pass with it on |
| 5 | Turn it on by default, keeping the flag | Gate green, then a soak at `--smp 4` |
| 6 | Workarounds, masked faults | Counters at zero |

Stages 1 to 3 change no scheduling behaviour and can land separately.

## Tests

- **Spinner:** a kernel thread loops at PASSIVE_LEVEL without calls. A higher-priority thread must run
  within a few clock ticks, at one CPU and at two.
- **Migration stress:** threads of equal priority with short quanta, no affinity, at `--smp 4`. They
  raise and lower IRQL and check `KeGetCurrentThread()` against a value they saved at start.
- **Forced window:** a debug build that can request a reschedule between the two steps of an accessor.
  It must fail on the old accessors, which shows that the test can see the bug.
- **IRQL check:** at every context switch, assert that the CPU's IRQL is what the switch expects.
- **Stack depth:** record the lowest kernel stack pointer during the soak.
- **Real hardware:** run the ordering tests on a multi-core Pi. Emulation on an x86 host is unlikely to
  show missing Arm barriers.

## Decided

| Date | Decision | Source |
|---|---|---|
| 2026-09-26 | Preempt when IRQL drops below DISPATCH | landed, roadmap |
| 2026-09-30 | Preempt on interrupts from user mode; kernel mode left out because of the interrupt-context hazard | landed, roadmap |
| 2026-12-18 | Pin per-CPU reads with `pinned_prcb()` and a lint; current thread in `SP_EL0` | `prcb-next`, not landed |
| 2026-12-19 | Do stages 1 to 3 first. Full kernel preemption (stage 4 on) is a later decision | user |

## Open questions

1. For the user, after stage 3: is full kernel preemption wanted?
2. For rpi-bringup: which multi-core arm64 hardware can run the soak?

## Owners (proposed, not assigned)

- All stages: smp-bringup.
- The `KeGetPcr()` lint and a lint for barriers marked `nomem`: lint-rs.
- Hardware runs: rpi-bringup.
