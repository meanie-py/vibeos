# Lane: graviton-spike — our ARM64 on real ARM64

> **Status 2026-12-20:** the Graviton/KVM experiment is paused (2026-09-20, superseded by
> [pi4-bringup.md](pi4-bringup.md)). This doc now tracks the lane's Chrome work. The crashpad
> CHECK is fixed (`7534da34b18`).
>
> **Owner:** lane `graviton-spike`.
>
> **Next:** a sandboxed Run S that stays green across repeats
> ([chrome-sandbox-quest.md](chrome-sandbox-quest.md)).
>
> **Done when:** for Chrome, Run S is green on repeat and renders a page over the network. For
> Graviton, our arm64 boots there; no ENA NIC driver exists yet.

> **RESUME HERE (2026-11-22; item 1 updated 2026-12-20).** This worktree carries the
> Chrome-on-vibeos work (amd64, `--payload chrome`, Chrome staged via `VIBEOS_CHROME_DIR`;
> build the media with `VIBEOS_PAYLOAD=chrome` too or the smoke refuses it; boot it WITH the
> network, see 5). Everything is landed (master `d6de9cac1d2`); the worktree is clean.
> Landed this weekend: the `-smp 4` Chrome wedge (iomgr's plain spinlock on `ApcQueueLock`;
> rule `scan_queued_lock_plain_acquire`); `vibeos-cli sym` for kernel and driver addresses
> (`[MODBASE]` lines); the Chrome payload boots QUIET (`test: quiet: true`); the sweep's
> end-of-run CPU table and the `idlewatch` payload; WOW64 `WM_COPYDATA` sends and
> `Wow64GetThreadContext` on another thread; sandbox steps 1-3 (ACG, kernelbase in every
> process + `AppContainerRegisterSid`, restricted-token handle access; rule
> `scan_null_out_param`). The November "Ready for 5-20 s" stall was one-vCPU saturation by
> winlogon's applets (registry entry). Evidence: `~/vibeos-graviton-artifacts/
> 20261122-chrome-sandbox-runs/` (one tar.gz per run cited in the registry, quest doc and
> commits: summary, payload serial logs, hang CPU state). TEMP diagnostics (`[STARVE]`,
> `[CTXWAIT]`, RQ5A stamps) stay parked on branch `graviton-diag-ctxwait` @ `a09f763602a`,
> not for landing. Next, in order:
> 1. **The sandbox renders a page** (2026-12-04): Run S dumps `hello.html` with its script's
>    output and exits 0 (run 20261204-040529-Vv1CeP). Steps 11-13 are in
>    [chrome-sandbox-quest.md](chrome-sandbox-quest.md). Still owed there: the
>    one-off start-up `CHECK(CreateAlternateDesktop)`; the access check's no-write-up rule.
>    The probe's refused `CreateDesktop` (step 12, "Open beside it") is FIXED (batch 261, master
>    `243e58860c2`): ntmarta's `SetEntriesInAcl` dropped the old ACL's ACEs, so Chrome's
>    deny-RESTRICTED step left its desktop deny-only, and consrv's input thread closed its desktop
>    while still attached (ERROR_BUSY), so desktops never died. `--tripwire OBDENY=1` explains
>    any object-open denial. The one-off CHECK is NOT explained by those: Chrome names the desktop
>    by the browser's PID and only the sandboxed browser makes one per boot, so there was nothing
>    to collide with. Next: Chrome `--repeat` with `OBDENY=1` armed, so a recurrence prints its
>    denial. The win32k reference trace that found the consrv leak is parked on
>    `graviton-diag-deskref` (not for landing).
>    FIXED 2026-12-09 (`7534da34b18`: `LdrShutdownThread` read FLS callbacks as single pointers, not
>    pairs; 0 of 8 boots after). Was open 2026-12-05: Chrome's crashpad HANDLER hits a CHECK at `chrome_elf.dll+0x11d0c1` in
>    2 of 5 `--payload chrome` boots (farm 20261204-222946-PyIdhX; also chrome-m, so not the
>    sandbox). Disassembly: PartitionAlloc's free path, "pointer in no pool" (masks with
>    `~0x7_FFFF_FFFF`, regular pool base 0x8_0000_0000; rbx 0x10_0000_5000 sits just past it).
>    Stack-scan candidates put it in a thread-exit TLS callback (`LdrShutdownThread` ->
>    `LdrpCallTlsInitializers` -> chrome_elf). The freed pointer is in rdi, which
>    dumpinfo now prints. Two crashpad errors it logged were real and are fixed (sysinfo locking a
>    bounced buffer for UserMode; RTL_UNLOAD_EVENT_TRACE.SizeOfImage not SIZE_T); the CHECK
>    still fires without them (smoke 20261205-034016-9sw4hs).
>    Next rung: a sandboxed Run S that stays green across repeats (`--repeat`), then a page
>    over the network. Steps 4-10 landed 2026-11-28/29; labels and unenforced mitigations
>    are NOT enforced (ACG and strict handle checks are). Temporary diagnostics that found
>    steps 10-11 are on branch `graviton-diag-kill` (not for landing).
>    The magenta L over "My Computer" on amd64 screenshots (2026-12-04) was not a rendering bug:
>    the WOW64 ladder's `gui32` rung PatBlt'ed it onto the live desktop and never restored it.
>    It now restores the pixels it drew over.
> 2. netstack BUGCHECK 0xA in the TCP receive bridge: FIXED 2026-12-04 by pend tokens (the
>    earlier ordering fix 74b6c3b25c6 was insufficient; registry entry has the cancelstorm
>    evidence). The same reproducer then found and fixed two more: the "kernel-APC list in freed
>    memory" was iomgr's stranded-completion check walking a stale SavedApcState (8229d5b989b),
>    and an afd double completion at thread exit, 0x44 (c589a3fc64b: an atomic cancel claim in
>    iomgr; `--tripwire IRPTRACE=1` names both completers of a 0x44). Soaked after
>    payload-postmark landed: 17/17 clean (`20261204-181616-w9V7Es-farm-all`). Owed elsewhere:
>    the amd64-bios `--smp 2`
>    USBSTOR_Cancel 0x19 soak (~40 boots; a hypothesis that the same iomgr claim caused it).
>    The rtl8139 "Receive failed" flood handed over from shell32 is FIXED (2026-12-04): the
>    driver resyncs its receive offset after an RCR write, which QEMU's model treats as a
>    ring reset (roadmap registry, ndisprobe entry).
> 3. RQ5A SETTLED 2026-12-04: a false positive on stale union links; the guard now tells a stale
>    ring from a real link by walking to a PRCB ready-list head (registry, idlewatch entry).
> 4. FIXED 2026-12-04: the generated WOW64 struct marshallers widen by C type
>    (`widens_signed`): pointers and ULONG_PTR/DWORD_PTR zero-extend (`WowAmZx`/`WowCbZx`),
>    handles and LONG_PTR/LPARAM still sign-extend. Five fields changed: UNICODE_STRING.Buffer,
>    itemData x2, HELPINFO.dwContextId, COPYDATASTRUCT dwData/lpData.
> 5. On watch: the `--no-net` dhcpcsvc deadlock after a Chrome hang did not reproduce after
>    cpp-cluster's re-port (3/3 clean). If it returns, the "Deadlock: 0x..." line names the
>    owner; send the run to cpp-cluster. Until settled, boot the Chrome payload with network.
> Loading over the network is done (Chrome rung 2, `34e17dfff6e`).

> **2026-09-20: superseded for active work.** The owner chose direct bare-metal
> boot on their Raspberry Pi 4B. Resume from [Pi 4B bring-up](pi4-bringup.md).
> The original TCG-only history below is disputed by the owner's report that
> ARM64 VibeOS already works under Linux KVM. Its ordering claims remain
> unmeasured; do not repeat them as findings. No AWS resources were created.
>
> **2026-10-06: the target is wrong, per the owner.** The aim is vibeos booting
> *as* the Graviton instance (bare metal, on Nitro), not vibeos running in QEMU/KVM
> on a Graviton host, which is what everything below plans. On Nitro the OS sees the
> hardware directly, so the work is drivers, not accelerator plumbing:
>
> - **Disks are NVMe** (EBS and instance store alike): `nvme.sys`, done on all three
>   arches (2026-10-06), on MSI-X interrupts. Nitro's device IDs are untested.
> - **The NIC is ENA** (Elastic Network Adapter), not e1000 or virtio: missing.
> - **PCIe interrupts:** Nitro devices expect MSI-X, which on arm64 is the GICv3 ITS:
>   done in QEMU (2026-10-07). The arm64 HAL drives a GICv3 (system-register CPU
>   interface, redistributors, IPIs by `ICC_SGI1R_EL1`) and an ITS (LPIs, DeviceID from
>   the IORT, through an SMMU if one sits in between; every ITS the MADT lists; messages
>   spread over the CPUs); `smoke --arch arm64 --gic 3 --nvme --smp 4 --smmu` runs
>   nvme.sys on ITS-translated MSI-X behind an SMMUv3. Any SMMU the IORT lists is put in
>   bypass at boot, since no driver programs one. The boot log prints the IORT's shape
>   and where each segment's requester 0 lands, so the first Graviton serial log answers
>   the layout questions. Unmeasured there: whether firmware leaves LPIs on in a
>   redistributor (that CPU is then passed over; if it is CPU0, nvme.sys falls back to
>   INTx). Moving an LPI to another CPU (MOVI) is proven by `--tripwire ITS_MISSTEER`,
>   which binds every LPI one CPU off so only the move at connect delivers it.
> - **PCIe config space:** from the MCFG since 2026-10-08, every bus of every segment;
>   the HAL publishes a root bus per segment past 0 and pci.sys follows bridges
>   (`smoke --arch arm64 --nvme-bridge`: NVMe behind a root port). A segment past 0 is
>   proven in QEMU by `--nvme-segment` (2026-10-09): the HAL presents a pxb-pcie
>   expander's buses as segment 1, and NVMe there runs on ITS MSI-X with requester
>   `0x18100`. That boot found the ECAM mapping every bus up to the highest one for
>   good and exhausting system PTEs; fixed. Graviton's real layout is still unmeasured.
> - **Boot and console:** UEFI and ACPI, which arm64 vibeos already uses. EC2's
>   Graviton console is not a PL011: it is Amazon's 16550-compatible PCI UART
>   (1d0f:8250), which the SPCR names at an MMIO address with byte access (FreeBSD
>   D19507, from an a1 instance). Since 2026-10-08 the loader, kernel and KD drive
>   whichever UART the SPCR/DBG2 describes, PL011 or a 16550 in memory space
>   (`ARM_LOADER_BLOCK.MachineType` carries its register model). Host-tested only:
>   QEMU's virt machine cannot present a firmware-enabled MMIO 16550.
>
> **What QEMU proves before hardware (2026-10-08):**
>
> - `--cpu neoverse-n1|neoverse-v1|neoverse-n2` (Graviton2/3, closest to 4) with
>   `--gic 3 --nvme --smp 4`: desktop.
> - `--headless` (no display, as a server): desktop, after four fixes the loader and
>   display needed (field manual, "A UEFI boot with no display hangs in the loader");
>   arm64vid runs the desktop on a frame in memory.
> - `--boot-nvme`: UEFI boots the image from an NVMe namespace, the way EC2 boots
>   an instance from its EBS root volume, and nvme.sys publishes that volume.
> - `--smp 16` with 16 GiB on Neoverse-N1: desktop. `--smp 64`: QEMU's UEFI never
>   leaves its boot manager under TCG (15 minutes serial-silent, before any of our
>   code runs); `--smp 32` is the largest tried.
> - `--smmu --tripwire SMMU=TRANSLATE`: the HAL drives the SMMUv3 for real (an
>   identity map of RAM and MSI doorbells, a stream table entry per device), and
>   `NVME_BAD_DMA=<hex>` shows a stray DMA reported as a fault. nvme.sys is
>   DMA-remapping compatible, so its controller gets a domain holding only what its
>   DMA adapter maps; `NVME_STRAY_DMA=1` proves a write to RAM it was not given
>   faults. Bypass stays the default, as on Windows without DMA remapping.
>
> **Still unanswerable without the instance:** Graviton's ACPI tables (dump them
> from a Linux instance first: they become host-test fixtures), firmware-left LPI
> state, PCI segment layout, SMMU state at handoff, and whether the 16550 driver
> matches the real UART.
>
> The rest of this document is kept for its history, not as the plan.


**Worktree** `/home/curi/Projects/os-playground/vibeos-graviton` · **branch** `graviton-spike`
· written 2026-09-20 by the control plane · **owner: the user**

Get the arm64 branch running on an AWS Graviton instance. This is a **spike**: the
deliverable is a measured answer and a written-up verdict, not a productionised CI runner.

---

## Why this is worth doing, and it is not the speed

Speed is the obvious pitch — arm64 smoke is **93.9s** under TCG today, and KVM on a native
aarch64 host should be a large multiple faster. Take it; it is real. But it is the smaller
half, and if the lane optimises for it the bigger prize gets missed.

**Every line of ARM64 kernel code we have ever written has only ever executed under TCG,
which does not faithfully model ARM64's weak memory ordering.** Our aarch64 guest runs on an
x86-64 host, and x86 is TSO — near-sequentially-consistent. Loads and stores that on real
hardware may be reordered are, under TCG on x86, very often not. So:

- A missing `dmb`/barrier is invisible.
- A Rust atomic with `Ordering::Relaxed` where it needed `Acquire`/`Release` passes.
- A spinlock that only *accidentally* works because the host wouldn't reorder the payload
  past the lock release passes.
- An SMP race that requires real store buffering to manifest never manifests.

Graviton is real ARM64 silicon. Under KVM, our kernel executes with **real weak ordering for
the first time.** That makes this lane a correctness oracle in the same shape as the
upstream-sync lane: not "make it faster," but **"find the class of bug the current
environment structurally cannot show us."**

Nothing in `docs/engineering/` currently records this (I grepped: zero hits for memory
ordering / weak memory / TCG ordering). The closest relative is
`qemu-record-replay.md:129` — *"MTTCG has no recorded global instruction order across vCPU
threads."* Related problem, different axis.

**Treat the paragraph above as a HYPOTHESIS, not a measurement.** It is the well-known
general property of TCG, and I have not proved it on our tree. **Task 1 proves or kills it**
(below). If it turns out TCG is stricter than assumed on our configuration, say so loudly and
the lane's value reverts to performance — which is still worth having.

This also matters because SMP is a live lane (`vibeos-smp`, `smp-bringup-quest.md`). Anything
this spike learns about ordering belongs in front of that lane.

---

## What the code currently assumes, with line numbers

Two places hardcode "arm64 cannot be accelerated," and **both are correct today and wrong on
Graviton.** They are the whole porting surface for the spike.

**`tests/qemu/vm.py:2353`** — `_is_cpu_heavy()`:
```
- native arm64: always TCG (no aarch64 KVM in WSL2)
```
```python
if self.config.arch.startswith("arm64"):
    return True                      # <- unconditional: arm64 is always CPU-heavy
return not Path("/dev/kvm").exists()
```
On Graviton `/dev/kvm` exists **and works for an aarch64 guest**, so this returns the wrong
answer. Consequence if left alone: every arm64 boot takes a host CPU-broker lease it does not
need, throttling the instance to `build-policy.json` limits for no reason.

**`tests/qemu/backend.py:253`** — `resolve_accel()` returns `"tcg"` for arm64
unconditionally. That one is about the **windows-host** backend, where the reasoning holds
absolutely (WHPX is x86-only). On Linux/native it is not in the path, but read it before
touching anything so you do not "fix" a function that is already right.

**`tests/qemu/vm.py:473-475`** — the arm64 machine is `-M virt -cpu cortex-a72`. Under KVM you
almost certainly want `-cpu host`. **This is the most likely place the spike fails**, and the
interesting failure: `cortex-a72` is an A72 feature set, Graviton is Neoverse (N1/V1/V2). Our
kernel may depend on what A72 advertises, or trip over what Neoverse adds.

**`tests/qemu/vm.py:317` `per_arch_cap`** — serializes same-arch boots for accelerator-*sharing*
backends. Today arm64 is windows-host TCG and early-returns before the cap, so same-arch
smokes run in parallel. Switch arm64 to KVM and **the cap starts biting**: parallel arm64
boots serialize. Astra's qemu-perf lane recorded this same tension for x86+WHPX. Net
throughput could get *worse* even as each boot gets faster. Measure both, and report
wall-clock for a full `gate`, not just single-boot latency.

---

## Tasks, in order

**1. Prove or kill the memory-ordering premise. Do this FIRST — it decides the lane's value.**
Write a litmus test (classic store-buffer / message-passing shape: two threads, no barriers,
observe whether the forbidden-under-SC outcome occurs) and run it three ways: TCG-on-x86 here,
KVM-on-Graviton, and native aarch64 userspace on the instance. If the forbidden outcome shows
up only on Graviton, the premise holds and it is the headline result. If TCG also shows it,
say so — the claim above is then wrong and should be struck from this doc.
*This is a userspace test first; do not start with the kernel.*

**2. Does our arm64 kernel boot under KVM at all?** This is the real risk and it is binary.
TCG is forgiving of things KVM is not: unimplemented system registers, cache maintenance,
PSCI calls, GIC version assumptions, and the CPU model gap above. Expect this to fail the
first time and expect the failure to be informative. Get to `[EXPLORER] _tWinMain entered` +
`shell ready` — **the same marker, unchanged.** Do not lower it.

**3. Can we even build there?** The host becomes aarch64 Linux while the *target* stays
aarch64 PE-COFF, so this is still a cross-compile, just from a different host arch. Check the
pinned clang, `rustup` targets, bindgen/libclang, and the `x86_64-w64-mingw32-*` binutils the
tree reaches for. Cheapest answer may be "build here, ship the ISO" — decide with a
measurement, not a preference.

**4. A/B the numbers.** Today's baselines, TCG on the windows-host backend
(`../archive/qemu-perf-plan.md`): `smoke:i386` 78.6s · `smoke:amd64` 54.9s · **`smoke:arm64` 93.9s** ·
`smoke:net` 99.8s. Report single-boot latency **and** full-gate wall clock, and state the
instance type and cost/hour. **Do not fabricate an A/B** — astra explicitly declined to
publish an unmeasured WHPX comparison and that was the right call.

**5. Write the verdict.** What works, what does not, what it costs, and whether it should
become a real runner. A "no, and here is why" is a complete deliverable.

---

## Rules with teeth here

- **Never weaken a smoke test or lower a boot marker** to get a green on new hardware. The
  marker is the product. If arm64 will not reach `shell ready` under KVM, that is the finding.
- **Never broad-kill QEMUs.** `pkill -f qemu` matches your own ancestors and has SIGKILLed an
  agent's whole process tree twice. Use `./vibeos-cli kill`.
- **Judge build success by artifact existence** (`ls livecd.iso`), never by reported exit code —
  `$?` after a pipe is the pipe's. This bites harder over SSH, where you will be tempted to
  pipe everything through `tail`.
- **Nothing in `/tmp` you care about**, on an instance you will terminate. Paid artifacts and
  results come home to the repo.
- **Path discipline**: resolve `$W=/home/curi/Projects/os-playground/vibeos-graviton` once and
  prefix every path. An absolute path into the main checkout writes to the main checkout.
- `./vibeos-cli land` is the merge queue; docs-only batches now skip the gate entirely, so
  write-ups land in seconds.
- **`verify_signatures` will report `SCANNER_ERROR` in this fresh worktree.** Correct, not
  broken: it needs generated headers from *this* worktree and refuses to borrow a sibling's,
  because a verdict that depends on which siblings exist is not a gate. Fix with
  `./vibeos-cli build --arch i386`. The `land` preflight warns rather than blocks.

## Open questions for the owner — do not spend money deciding these alone

1. **What instance, and what is the budget?** Graviton3/4, how many vCPUs, spot or on-demand,
   and is there a standing hourly cap.
2. **Is the goal CI capacity or correctness validation?** They pull in different directions:
   CI wants many cheap parallel boots, the ordering oracle wants one faithful machine and real
   `-smp`.
3. **How does the instance get the tree** — clone from origin, or ship a tarball? Affects
   whether AWS credentials or a deploy key are needed anywhere.
