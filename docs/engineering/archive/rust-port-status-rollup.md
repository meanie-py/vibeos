# Rust Port Status — Detailed Rollup (historical detail dump)

> **ARCHIVED 2026-07-10** — graveyard detail-dump; live headline is `rust-port-status.md`. Self-declared historical. Outstanding items (if any) live in `docs/product/vibeos-roadmap.md`.


> **This is the old-details dump, not the live headline.** For the current as-built
> status see **[rust-port-status.md](../rust-port-status.md)**. This doc keeps the verbose
> per-area detail, the measured snapshots, and superseded numbers we want on record but
> don't want cluttering the live status — a graveyard of detail, kept on purpose. The
> per-file reference lives in the `*-translation-audit.md` set.

**Snapshot date: 2026-06-21** (measured against mainline, then `continue-rust-port == master`;
`continue-rust-port` has since been retired and `master` is the single mainline).

This was a **ground-truth rollup** measured from the tree (CMake source lists + cohab
`# replaced by Rust` markers + Rust crate inventory) as of the date above. Numbers here are a
point-in-time snapshot — the live headline in `rust-port-status.md` is the current truth.

Methodology: per module, count active (uncommented) `.c` still added to the build target vs
`# replaced by Rust` markers vs the Rust crate's `.rs`/LOC. "Glue" = irreducible C that
can't/shouldn't be Rust (C-variadic ABI bridges, `.S`/`.s` asm, LLVM LTO workarounds,
`FORCEINLINE`/macro providers, `__FILE__/__LINE__` trampolines, syscall dispatch tables,
spec2def-generated stubs).

## Headline progress

**The entire boot-critical OS — kernel, boot loader, drivers, and the usermode boot chain —
is translated (glue-only, ~95–100% per area).** The remaining frontier is the **non-boot
usermode DLL tail** (gdi32/advapi32/userenv/ws2_32, the CRT variadic floor, samsrv) — large,
but none of it on the path to a graphical desktop.

Fresh tree inventory (2026-06-21): **1,992 `.rs` files · ~2.87M LOC · 207 crates · 594 cohab
flip markers** (was ~1.4M LOC at the 2026-06-17 rollup — the cdrom/disk/classpnp/uniata/
scsiport/atapi/storahci/storport driver wave, the kernel32 wave, and netstack all landed since).

| Tier | Status | % (area methodology) |
|---|---|---|
| ntoskrnl.exe | body 100% Rust at link; 8-file glue floor | **~100% body** |
| ntdll.dll | body Rust; per-arch `dispatch.S` + gen stubs | **~97%** |
| win32k.sys | body Rust; cargo-driven; glue = shims/floatobj/gendib | **~99%** |
| hal (x86) + arm64 stub HAL | 42 cohab markers; .S NT-ABI + setjmp glue | **~97%** |
| rtl | 80/82 `.c` flipped; `dbgprint_variadic.c` + asm floor | **~99%** |
| freeldr + boot DLLs | 89 modules + cmlib/cport/cmboot; 16-bit `.S` floor | **~99%** |
| drivers (in-scope) | 50/52 done; only buslogic + ks remain C | **~96%** |
| usermode boot chain (smss/csrss/csrsrv/services/lsass/winlogon/userinit) | bodies 100% Rust, cargo-driven | **~95%** |
| user32.dll | Wave 4 landed; DDE + spy.c deferred | **~95%** |
| kernel32.dll | body 100% Rust (heavy-FFI files translated) | **~100% body** |
| static-libs / cargo cmake-off | kernel + 13-spine + 25/25 drivers + win32k byte-equivalent | **~100%** |
| **usermode DLL tail** (gdi32, advapi32, userenv, ws2_32, CRT floor, samsrv, wine libs) | **the remaining frontier** | **early-stage** |

## Kernel proper — DONE (glue-only)

| Binary | Rust (files / LOC) | Active C remaining | Verdict |
|---|---|---|---|
| ntoskrnl.exe | 406 / 451K | 8 glue: io/ke/mm/kdbg `_rust_shims.c`, `variadic_shims.c`, `lto_workaround.c`, `mm_lock_outlines.c`, `ntprintf_trampoline.c` | **100% body** |
| ntdll.dll | 24 / 20K | 0 (per-arch `dispatch.S` asm + setjmp + generated stubs); cargo-driven link, 0 cmake `.a` | **~97%** |
| win32k.sys | 166 / 256K | ~5 `*_rust_shims.c` + i386 `floatobj.c`/asm + gendib tables; cargo-driven (`win32k_residue.a`) | **~99%** |
| hal (x86 i386+amd64) | 46 / 20K | `.S` NT-ABI offsets + i386 setjmp/longjmp V86 trampolines; arm64 = cargo-driven Rust stub HAL (~1.1K) | **~97%** |
| rtl | 20 algorithm rlibs + umbrella (94 `.rs` / ~57K) | `dbgprint_variadic.c` + per-arch asm | **~99%** |
| freeldr | 89 / 75K (+ rosload/uefildr cargo-driven, cmlib-rust, cmboot-rust, cport-rust) | `strsafe_shim.c` + 16-bit/boot `.S` (`drvmap.S`, `fat.S`, `fat32.S`) | **~99%** |

**✅ The "one real architectural blocker" from the prior rollup is GONE.** The x86
`captures(none)` layout-class wall (#35) that kept cportlib/csq/arbiter/lsalib **arm64-only**
is **fully dissolved** — all five (cport/csq/arbiter/lsalib/rossym) now link cargo-native Rust
**uniformly on i386/amd64/arm64** (root cause was an i386 stdcall/cdecl ABI mismatch in cmlib,
not a layout miscompile; commit `e8765d21008`). cmlib is 100% Rust end-to-end, kernel + loader.

## Usermode boot-chain — DONE (cargo-driven, zero cmake `.a`)

smss.exe · csrss.exe · csrsrv.dll · services.exe · lsass.exe · userinit.exe · winlogon.exe —
all 100% Rust bodies, cargo-driven links, zero reused C `.a`. winsrv.dll (consrv + usersrv +
concfg): 46 / 29K Rust; remaining C is shim/stub glue only. lsasrv: 5/16 units flipped (M0–M2);
msgina done bar a `dimmedwindow.cpp` C++ leaf. smlib/csrlib client-side flip is now in-tree.

## Remaining C translation backlog (the real work)

### Filesystems — CLOSED
msfs ✅ · npfs ✅ · cdfs ✅ (boots) · fastfat ✅ (boots arm64 desktop) · fs_rec ✅ · mup ✅.
nfs/udfs/vfatfs(FATX) **dropped from kernel scope** (3rd-party/niche/non-boot); btrfs/ext2/ntfs
were deleted from the tree (`14a0563b291`).

### Non-FS drivers — only 2 C-only left (both non-boot)
**buslogic** (legacy SCSI HBA, off all QEMU paths) · **ks** (kernel streaming, audio-gated).
Everything else done & landed (50/52 in-scope): cdrom (mainline `c2839ebaf5b`), disk, classpnp,
cdfs, fastfat, scsiport, atapi, uniata, pciide(x), partmgr, mountmgr, acpi (ACPICA FFI), pcix,
kdcom/kdgdb/kdvm, pl011, i8042prt, kbdclass, mouclass, hidparse(r), hidclass, hidusb, kbdhid,
mouhid, wmilib, bootvid, framebuf, beep, ramdisk, serial, swenum, usbd, condrv, storport,
storahci, arm64vid, dxg, nmidebug, null, + netstack (from-scratch smoltcp, not a C-translate).

### Usermode / lib tail — the remaining frontier
- **kernel32**: body 100% Rust (the previously-deferred console/comm/lzexpand/profile/tape/
  toolhelp/res are translated; only `kernel32.rc` + generated stubs are active C).
- **user32**: ~95% (DDE ~5.4K + spy.c ~2.7K deferred).
- **big DLLs not yet started**: gdi32, advapi32, userenv, ws2_32/msafd (still C — netstack
  reached them at the *kernel* TDI layer, the usermode winsock DLLs are unported), setupapi, etc.
- **crt**: ~30–40K LOC C floor (printf/scanf/string/math/memory) — largely irreducible variadic.
- **samsrv**: 0% (no crate yet); **dnslib**: partial.

## ⚠️ Flagged regressions / open items (from the 2026-06-21 audit sweep)
- **arm64 kernel stack-size bump regressed out of the tree.** `26408b0f33a` set 0xC000/0x12000
  but a later merge silently dropped the `ke.h` hunk — both build-cache and c-r-p read the old
  12288/61440. The section_table.rs half survived; the stack half did not. **Re-apply owed.**
- **amd64 taskbar BUGCHECK 0x50** still open (non-deterministic ~1/3, win32k child-control
  creation post-`shell ready`; runtime/logic, not a coverage gap).
- **arm64-net flaky 0xF4** (smss EL0 sysreg-write under net load) — non-blocking, plain-boot green.

## Rough scale
~2.87M LOC of translated Rust across kernel + drivers + usermode chain (ntoskrnl 451K, win32k
256K, + the driver wave: cdrom 211K, disk 170K, classpnp 166K, kernel32 161K, uniata 125K,
scsiport/atapi/storahci ~120K each, fastfat 113K, freeldr 75K, cdfs 65K, storport 65K, + ~150
smaller crates). Generated FFI crates (ntkrnl-sys, ntdll-sys, kmdf-sys bindgen output) are large
but are declarations, not translation, and excluded where noted.

## Coverage snapshots, 2026-09-25 to 2026-12-04

Moved from rust-port-status.md on 2026-12-22, when live C reached 0. The numbers were true at the
dates they carry.

### Counting correction (2026-11-07)

**Core reads 63%, not 56%, and most of that jump is a measurement fix, not translation.**
Until 2026-11-07 the generated ledger counted C-oracle twins as live C. These are the
`<target>_c` targets `rustconv.c_oracle` generates, plus modrun probes: EXCLUDE_FROM_ALL
builds of a module's pre-flip C that never ship. Setup read 21K live lines when the only
shipped C was setuplib's 10-line DllMain and setup.exe's launcher; both are Rust now, and Setup is
100%. Shell extensions read 12% and are 97% (13 cohab stubs left). `port_audit.excluded_targets`
drops every EXCLUDE_FROM_ALL target. The prose below predates this and quotes the old numbers.

### TL;DR (2026-12-04, from the generated ledger at `9facfae96c0`)

**Core is 67% covered, with 1.12M live lines of C still compiled, and 86% of that is
Wine-derived** (961K Wine-derived lines at 44% covered; 157K ReactOS-native at 91%). Since the
11-07 cut (64%, 1.22M live) core shed ~106K live lines. Win32 DLLs went 47% → 53% (816K → 737K
live) and DirectX went 17% → 21% (347K → 263K). The driver fleet is the one surface that went
UP, 24K → 81K live (95% → 85%), and that came from the upstream sync, not from any reversal:
`drivers/usb/usbhub3` and `ucx01000` arrived as new C, and portcls (C++) is still C. Every
module now links as a cargo cell (`cmake_linked_modules` baseline empty since batch 253).

**The boot-to-desktop path is still all Rust.** ntoskrnl, HAL, display drivers and keyboard
layouts compile zero lines of C; ntdll 38, CSR 17, win32k USER/GDI 99–100%.

**Where the remaining live C is (2026-12-04, lines, by module; W = Wine-derived):**
mshtml 71K W, msvcrt 43K W (an unlinked reference build; since 2026-12-17 the ledger
measures that and lists it under "Compiled, unshipped", see the msvcrt note below), dwrite 36K W, d3dx9_36 35K W, jscript 34K W, gdiplus 32K W,
windowscodecs 31K W, riched20 25K W, wininet 25K W, dbghelp 24K W,
urlmon 23K W, browseui 22K (native), d2d1 22K W, comdlg32 20K W, d3d11 18K W,
portcls/audio backplane 18K (native C++), usp10 16K W, d3drm 15K W, vbscript 15K W,
ieframe 13K W, dplayx 12K W, d3d10 11K W, devmgr 10K (native
C++; translated, flip pending). Clusters: the **IE engine** (mshtml + jscript + vbscript +
ieframe + urlmon + wininet + winhttp, ~200K) and **DirectX** (263K, all Wine).

**Cost is not the constraint.** Haiku 5.5 has been running $0.03–0.05 per 1K C lines on
plain C (devmgr 10K for $0.30, netcfgx 9K for $0.36, setupapi 406 functions for $0.92), and those are
measured spend, not estimates, so the whole 1.12M remainder is on the order of $35–60 (more for
C++ and the gnarliest bodies).
Integration is what costs: crate-repair, hand fixes, grading against the C, and the flip.

### Earlier snapshot (2026-10-12, from the generated ledger)

**The entire boot-to-desktop path is Rust.** ntoskrnl and HAL compile zero lines of C,
ntdll 38 and CSR 17. win32k USER and GDI are now 99–100% covered and ReactX 84%; the
driver fleet is 91%, services 92%, freeldr 96%, the shell 97%. The OS boots to a graphical
desktop on all three arches with an essentially all-Rust runtime.

**Core is 53% covered (up from 45% on 10-05), with 1.50M live lines of C still compiled
(down from 1.79M), and 83% of that is Wine-derived:** 253K ReactOS-native lines at 85%
covered, 1.25M Wine-derived lines at 21%. The native tail that read 0% a week ago is
nearly gone: control panel applets, CTF/IME, the print spooler, AppCompat, OpenGL and all
89 keyboard layouts are 94–100%. What is left is Wine userland (the Win32 DLLs, 996K live,
31%), the DirectX stack (300K, 0%), and native setup (28K, 36%) and shell extensions (17K,
12%). In-box applications are 77%.

**What moved 10-05 → 10-12** was translation, from every lane, including the native waves A–I (control-plane), the
CRT lane's native-base batches, shell32's Tier-3 batches, the cpp-cluster C++ apps and the
win32k/display work. Rust inventory is now 12.34M lines of `.rs`: **3.88M translation**,
8.41M generated bindings, 48K host harnesses (`tools/codegen port-audit --rust`). Quote the 3.88M,
never the total.

**Wine strategy (2026-10-12):** the Wine-derived remainder is translated from current
upstream Wine, not ReactOS's synced copy, and Wine DLLs ReactOS never pulled in come in
as vendored C intake. See [wine-upstream-intake-plan.md](../wine-upstream-intake-plan.md).

**Earlier, 09-25 → 10-05**, none of it translation:

- **DirectX grew 268K → 300K live lines** from upstream ReactOS's Wine 10.0 DirectX rebase
  (`e98fa71fdcc`, "pass at building Wine-10.0", which added the `d3dcompiler_33`…`47`
  modules), brought in by the upstream-sync lane. Coverage there was 0% before and after.
- **Third-party code now lives under `vendor/`** (the relocation; vkd3d moved 2026-10-03),
  and **stlport and the MSVC toolchain files are deleted** (roadmap §11). ucrt was removed by
  the CRT lane. Compile edges fell by about 400 per arch.
- Rust inventory: 7.22M lines of `.rs`, of which **4.09M are generated bindings**, 47K are
  host test harnesses, and **3.08M are hand-written or paid translation output** (exact
  figures in the ledger stamp). Quoting the 7M as "lines of Rust written" overstates the
  port by more than half. And the 3.08M is Rust, not C: the ledger counts the C it replaced
  (1.45M lines with a Rust twin), and a ratio of about 2:1 is the normal cost of explicit
  casts, `unsafe` blocks and FFI shapes.

#### What the table says

**The boot path is done.** ntoskrnl and HAL compile zero lines of C, ntdll 38, CSR 17;
win32k USER/GDI/ReactX are 71–84% with ~30K live lines left. Nothing in the
boot-to-desktop chain is waiting on a translation.

**Core is 1.79M live lines, and 72% of what is left is Wine-derived** — 507K
ReactOS-native at 69% covered, 1.28M Wine-derived at 19%. Provenance comes from two
sources: vendor.yaml's `ours:` Wine entry (24 paths) and upstream's own import ledger,
`media/doc/WINESYNC.txt` (~316 paths and files). Reading only the first, as the 2026-09-25
morning cut did, labelled gdiplus, shlwapi, riched20, dbghelp, comdlg32, usp10, rsaenh
and ~150 others "native" and reported the split as 50/50. `Forked` entries count as Wine
(shell32 forked in 2007, which is why the Wine twin column includes it).

**The ReactOS-native remainder, by module** (live lines): browseui 22K, cmd 22K, setup
(lib 21K + reactos 20K + usetup 14K), portcls 18K, imm32 16K, spooler base 15K, ndis 13K,
wow64 11K, the sound/rdbss/rxce driver libs ~30K, devmgr 10K (C++), diskpart 9K, cmlib
9K, videoprt 8K, the CTF cluster (msutb/cicero/msctfime ~18K), apphelp 6K,
the static CRT (~12K across stdio/string/math) and keyboard layouts (38K of scancode
tables). Kernel, HAL, ntdll and CSR are at or near zero.

**Where the Wine half sits** (live lines, measured 2026-09-25; the DirectX figure is current): comctl32 87K, wined3d 80K, mshtml 71K, msi 53K,
msvcrt 45K, crypt32 42K, msxml3 35K, jscript 34K, d3dx9_36 34K, setupapi 32K,
windowscodecs 31K, rpcrt4 27K, ddraw 25K, wininet 24K, quartz 24K, urlmon 23K. Two
clusters are worth naming because they are big and could be argued either way under "out
of the box": the **DirectX stack** (300K, all Wine, all live, 0% — wined3d plus the
d3d8/9/ddraw/dsound/dinput/quartz front ends) and the **IE engine** (mshtml + jscript +
vbscript + ieframe + urlmon + wininet, ~177K). XP shipped both, so both are core here.

**Compile edges overcount a first-match cohab — msvcrt is the example** (written against
the 2026-09-25 ledger; the CRT lane has moved since, so read its row for the current
state). The ledger
shows 45K live Wine lines under `dll/win32/msvcrt`, and `msvcrt.dll` itself is done:
`python3 tools/msvcrt_export_coverage.py` reports 1,192 of 1,280 exports Rust-backed, the
88 left being asm and deliberate (`memmove`), and the C++ runtime (`cpp.c`/`except.c`/
`undname.c`) is Rust in `crt-shared-rust`. The C is still COMPILED because
`msvcrt_static` is linked behind the Rust archive as a fallback, and its copies lose
first-match. *(Superseded 2026-10-04, `096f0cf27b6`: no CRT DLL links any C library now.
msvcrt20, msvcrt40 and crtdll link msvcrt-crt-rust `--whole-archive` through
`dll/win32/msvcrt/msvcrt_rust_cohab.cmake`, their own overrides included, and
`msvcrt_static` is compiled only as an unlinked reference that tools read. None of those
45K lines ships. Since 2026-12-04 all five CRT DLLs are cargo cells, and the .cmake is gone.)*
*(Measured 2026-12-17, `85d8afc453e`: the ledger no longer has to be argued with. `port_audit`
counted msvcrt's 31 TUs (and sdk/lib/vcruntime's) as shipped through ordering edges only:
CMake writes `add_dependencies(msvcrt msvcrt_static)` / `add_dependencies(ucrtbase
msvcrt_shared crtmath vcruntime ...)` into the target's phony alias and onto its reactos-link
edge after `||`, and the ISO and cab steps list every built archive after `||`. An archive now
ships only if a link READS it: a C link edge's inputs, or a cargo cell whose own depfile names
it. msvcrt.dll's and ucrtbase.dll's depfiles name libmemcmp.a and their Rust body archives,
never a msvcrt_* or libvcruntime.a, on all three arches. Exactly four directories moved, to
"Compiled, unshipped": dll/win32/msvcrt (31 TUs, 43,184 lines), msvcrt/reactos (3, 270),
sdk/lib/vcruntime (3, 124) and one vcruntime/i386 TU (25).)*
Anywhere else that cohabs with `--allow-multiple-definition` inflates `Live C` the same
way; the per-module export tools are the finer measure there.

**The never-started native tail** is unchanged (per-module figures from 2026-09-25): Setup (56K), keyboard layouts (38K),
CTF/IME (27K), print spooler (27K), shell extensions (19K), AppCompat (7K) — 0% covered,
no crate.
