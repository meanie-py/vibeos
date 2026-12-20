> **Archived 2026-12-20** because its waves have all landed and its open threads are tracked in cargo-drive-plan.md, immutable-build-artifacts.md and the roadmap.

# Control-plane native translation — `native-batch` (worktree `vibeos-gicv3`)

> **State 2026-10-16.** Since 10-12 this lane ran the cargo-drive program
> ([cargo-drive-plan.md](../active-lanes/cargo-drive-plan.md), waves 1–12) and the shared Rust artifact
> store ([immutable-build-artifacts.md](../immutable-build-artifacts.md)), then two lint
> fixes (`22add78b63f5`). Last landing `22add78b63f5`; nothing uncommitted. The full owed
> list across all three tracks is "Open threads" below.

Control-plane's share of ReactOS base: plain-C system tools, small apps and their DLL
chains, ported with `rustconv port` on Haiku (`-m haiku`). Per-module status is in
[`rust-port-status.md`](../rust-port-status.md) (the "Native wave" rows), never here. The
other base lane is CRT's [native-base-translation.md](../active-lanes/native-base-translation.md); its
"Not ours" list records the split.

## Landed

- **Waves A–H** (2026-10-09 → 10-11): see the rust-port-status rows.
- **Wave I, 2026-10-12, `8dddded607b6`.** 23 modules for $0.72: conime, kbswitch, indicdll,
  welcome, winmine, utilman, umandlg, autochk, format, chkdsk, subst, rundll32, regsvr32,
  expand, runonce, bootok, dllhost, text3d (3dtext), logon, wuauserv, fmifs, vfatlib,
  vfatxlib. Clean ×3, built ×3; about 20 `port` tool fixes with it (the row lists them).

Haiku spend on this lane's current $10 allowance: about $6.13.

## Next

1. **Wave J: `base/setup/reactos`** — **taken by the CRT lane, 2026-10-17** (the text-mode/GUI setup front end, ~6.5K lines).
   `treelist.c` is vendored and stays C. Same shape as Wave I: `port derive` → island →
   scaffold → `translate -m haiku --escalate --cost-cap 2` → resolve → macros → integrate →
   resolve → macros (again: integrate surfaces new callees) → headers → crate-repair ×3
   arches → check → hand-fix and `port hand` → flip → build ×3 → land. Proposed, not yet
   approved by the user: ask before paying.

## Owed (small)

Re-checked by the CRT lane on 2026-10-17, and verified against the tree:

- ~~**The call seal treats calls in the LIVE `#ifdef` arm as optional**~~: done
  2026-10-17 (`ce255f3dc90`, `seal_calls` takes the TU's defines; `e381c6a1a3f` added the
  file-scope `#define`s). Re-audited 2026-12-04 with `python -m rustconv.live_arm_audit`
  over all 1235 flipped C files (534 live-arm calls in 247 functions): ONE real drop, imm32
  `T1_GetTextMetric`'s `#if DBG` TRACE of the face name, hand-restored. The other 8 leads
  were declarations (`void (*fp)(..)`, now skipped) and header macros the Rust expands
  inline (`InitializeObjectAttributes`, `DoesFileExist`, `RtlFillMemory`, `_countof`,
  each read against its body), which the audit now lists separately.
- ~~`_countof!` returns `u32`~~: deliberate (win32macros-rust, lib.rs `_countof`), not owed.
- ~~A merge driver for `gen_driver_types.sh`~~: done, `tools/merge_drivers.py` (case arms and
  the census, via `.gitattributes`), 2026-10-16. `sdk/lib/rust/Cargo.toml` members are not
  covered yet; the integrator resolves those.

## Open threads (2026-10-16)

**Store follow-ups.** Done 2026-10-16: the rollout doc (375/391), daily GC with dead-ref
retirement, GC no longer hashing kept blobs, request revalidation by stat stamps, idle
body-shard retirement, premerge runs in the fleet ledger, and BUILD_INPUTS_MOVED (a build refuses to stamp a tree edited
under it; reported by the CRT lane). Still owed:
- ~~The supervisor preflight re-hashes every blob the lane references on every build
  (13-53 s).~~ Done 2026-12-03 by research: blobs are hashed once per stat stamp, for
  at most 7 days (immutable-build-artifacts.md, "Verified blobs are not re-hashed").
- ~~Discovery itself, ~0.4 s per request.~~ Cached per worktree 2026-12-04 by research.
  Preflight is ~0.8 s warm since the pin batching and manifest summaries (2026-12-04); the
  refs scan that remains is listed in immutable-build-artifacts.md.

**Store-ineligible bodies.** kernel32, ntdll, ks, wer, virtdisk and icuuc became eligible
2026-12-04 (research). The rest, with reasons: immutable-build-artifacts.md, the paragraph
after the eligibility list. The largest left is libm (cnt-rust, so rtl and blrtl). Every
registry body left needs build scripts or proc macros run in the sandbox (libm, smoltcp,
libc, thiserror), so offline registry fetching alone frees none; that decision is yours.

**Cargo-drive.** Wave 13 and the first `--convert` batch on 2026-10-17; new modules
convert by default (`cargo_cell_gen --convert`, enforced by `scan_cmake_linked_rust`).
Still owed, in the plan's "Still refused" list: the C_STATIC_LIBRARY placeholder libraries,
static variants with no `rust_staticlib_variant`, `add_idl_reg_scripts` (evr, mf,
mfreadwrite), psapi's i386 link, user32_vista's never-linked Rust; the kernel and loader
cells' `libcntpr` / `mini_hal` / `freeldr_bios_asm`; bootvid's resource; rung 1's
automatic `--verify`; rungs 4-6. (The wave-2 refusals bmfd through winprint were moved in
later waves.)
- i386 PIC HAL (no `apic`, no minihal) fails E0308, before and after the build.rs removal.

**Translation.** Wave J (`base/setup/reactos`) moved to the CRT lane on 2026-10-17 (its
batch H, already translating). The small owed items under "Owed (small)" stay open.

**Registry items this lane touches:** install-smoke amd64-uefi takes 44–50 min (older
than wave 11).



- **Disk, 2026-10-12:** every lane's build/target dirs were pruned for the pause (fleet
  closed); sccache (150 G cap) and ccache were kept so the first build back is warm.
  Rebuild a lane with `./vibeos-cli build --arch X` before smoke or land.
- **`prune --apply` needs a pinned maintenance owner** (`/tmp/vibeos-qemu-locks/host/
  maintenance-owner`). It was pinned to this worktree for the pause prune and removed
  afterwards; `/tmp` does not survive the WSL restart anyway. Pin it again only for a
  deliberate fleet prune.
