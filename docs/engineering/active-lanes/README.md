# Active-lane docs

Full design/plan/quest docs for **currently-open worktree lanes** — work in flight, not
yet landed-and-closed. When a lane closes, its doc moves **out** of here: to
`docs/engineering/archive/` (with a closure banner) if it's spent, or back up to
`docs/engineering/` if it graduates into a living reference. Outstanding items from a
closing lane go to `docs/product/vibeos-roadmap.md` (Check-back ledger / Known-bugs
registry), never left to rot in an archived doc.

**Lane index** (`git worktree list` is the live source of truth; each plan carries its own status date):

| Lane (worktree/branch) | Doc |
|---|---|
| `lint-rs` (tooling rewrites; **revived 2026-12-03**) | [tooling-rust-plan.md](tooling-rust-plan.md) — completed native ownership, RR correctness follow-ups, remaining CLI policy/workflows, native entry point, then rustconv |
| `native-batch` (control-plane) | [control-plane-native.md](control-plane-native.md) — plain-C base tools/apps on Haiku *(cargo-drive waves 1–12 and the artifact store since 10-12; owed list in the doc; translation Wave J awaits approval)* |
| `fex-arm` | [fex-bringup-plan.md](fex-bringup-plan.md), [wow64-plan.md](wow64-plan.md) |
| `conformance-ratchet` | [../conformance-ratchet-quest.md](../conformance-ratchet-quest.md) *(paused 2026-10-12; resume from its last progress-log entry)* |
| `smp-bringup` | (quest closed 2026-12-05; lane continues on SMP stability) [archived quest](../archive/smp-bringup-quest.md) |
| `msvcrt-homebrew` | [native-base-translation.md](native-base-translation.md) — native ReactOS base not covered by other lanes *(A′ audio 2026-10-16; batch H — reactos.exe, blue, ndisuio, netio, rtl8139, tdi, tzlib — 2026-10-17; next: tdihelpers shared crate, audio difftests)* · CRT: [msvcrt-from-pieces-plan.md](msvcrt-from-pieces-plan.md) · FreeType: [../freetype-2.14-plan.md](../freetype-2.14-plan.md) · next: [core-residue-tail-plan.md](core-residue-tail-plan.md) |
| `qemu-perf` | [qemu-perf-plan.md](qemu-perf-plan.md) *(QEMU execution layer: windows-host backend, TCG-vs-WHPX, boot concurrency)* |
| `cpp-cluster` | [cpp-cluster-plan.md](cpp-cluster-plan.md) *(C++ apps via `port cppapp`; paused 2026-10-12, next is rapps)* |
| `research` / `win11-flip` | [research-win11.md](research-win11.md) — **RESUME HERE** (parked 2026-11-01) · [../modern-windows-compat-roadmap.md](../modern-windows-compat-roadmap.md) — the API surface left after the NT 10.0 flip (landed `558865d4c44`) · [../winref.md](../winref.md) — the Windows 11 reference VM · older: [x64-primary-plan.md](x64-primary-plan.md) |
| `upstream-sync` | [upstream-sync-plan.md](upstream-sync-plan.md) — strategy · [upstream-sync-merge-decisions.md](upstream-sync-merge-decisions.md) — **what the merge decided, and what it owes** · [upstream-sync-phase4-review-queue.md](upstream-sync-phase4-review-queue.md) — the 194-file review queue *(ONGOING: upstream is a bug oracle, not a patch queue; the big merge landed 2026-09-20, phase 4 is the lane now)* |
| `iecells` | [iecells-grading.md](iecells-grading.md) — **RESUME HERE** (parked 2026-12-08): winhttp/uxtheme/winmm Rust-vs-C winetest grading |

*Recently landed & closed:*
- `warnings-burndown` (**RETIRED 2026-11-29**; UB 115 -> 0, now held by the `rust_ub_deny`
  ratchet; UNCLASSIFIED -> 0; the bug-yielding LOGIC classes cleared. Doc archived to
  [../archive/warnings-burndown-plan.md](../archive/warnings-burndown-plan.md), whose HANDOFF
  lists what is left with a yield note per class and how to re-measure with the census).
- `shell32-com` (**RETIRED 2026-11-29**; quest closed 2026-07-18, later weekends were
  DirectX/audio/NDIS grading. Doc archived to
  [../archive/shell32-com-plan.md](../archive/shell32-com-plan.md), whose HANDOFF names each
  leftover item's new owner).
- `i386-apic-hal` (Phase A landed 2026-07-16 — APIC is now the i386 default HAL, legacy
  PIC behind `--hal-pic`; doc graduated to [../i386-apic-hal-plan.md](../i386-apic-hal-plan.md);
  Phase B lives on in [smp-bringup-quest.md](../archive/smp-bringup-quest.md)).
- `stable-toolchain` (program landed 2026-07-12 — tree is on pinned stable; the one
  sanctioned nightly cell is the i386 kernel's `-Z build-std` softfloat, which retires with
  the wow64 lane. Doc graduated to [../stable-toolchain-plan.md](../stable-toolchain-plan.md)).
