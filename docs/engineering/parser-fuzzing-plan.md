# Parser fuzzing plan (roadmap Phase 1, item 6)

**Status: SCOPING, 2026-12-12** (still nothing built on 2026-12-20). Owner: none. Nothing built or run; every number below is from reading the
tree at `a8c07cc12c5` unless marked *inferred*.

**Summary.** The roadmap says cargo-fuzz is "close to free" because the difftest harnesses
already build kernel and DLL code for Linux. That is half true. No harness builds a whole kernel
or DLL crate for the host; each compiles one or two shipping `.rs` files via `#[path]` against a
hand-written stand-in for `ntkrnl_sys`. The stand-in is required, not a habit: the real `-sys`
crates get silently wrong layouts on Linux (see Finding 1). So each target costs one small
harness (kbdimage's whole harness is 245 lines), a nightly toolchain decision, and a
corpus. Of the six named targets, PE, registry, FAT/CDFS and INF are good and have genuine-C
oracles on disk. NTFS has no parser in the tree. Fonts and image codecs parse mostly in
vendored C that upstream OSS-Fuzz already covers.

---

## Findings

### 1. What "the difftest harnesses build for Linux" actually is

- 22 harness directories, `sdk/lib/rust/*-difftest`. `vibeos-cli difftest` discovers them from
  the workspace `members` list (`tools/vibeos-test/src/difftest.rs:60`) and runs
  `cargo test --release -p <crate>` once per crate, because feature unification breaks
  combined builds (`tests/qemu/cli/difftest.py:21`). The gate runs them (`gate.py:186`).
- **None of them depends on the real `ntkrnl-sys` or `ntdll-sys`.** They pull shipping code in
  with `#[path = "../../win32k-rust/src/kbdimage.rs"]` (kbdimage), `#[path]` to
  `freeldr-rust/src/bgrt.rs` (bgrt) and `arm64_serial_acpi.rs` (serial-acpi), or `include!` of
  a build.rs copy (mmixer, portcls, sysaudio). A tiny shim crate is renamed to `ntkrnl_sys` to
  satisfy the imports: `kbdimage-difftest/shim-ntk/src/lib.rs` is 26 lines (pool = libc
  `malloc`, `Zw*` = `abort()`). `rtl-sync-difftest/fake-nt` says why: "with the same names and
  Windows widths (`LONG` is 32-bit here too)".
- **Why the real `-sys` crates cannot be used on the host (measured).** `ntkrnl-sys`'s bindgen
  islands spell `pub type ULONG = ::core::ffi::c_ulong` (`bindgen_amd64.rs:241`; same in
  `ntdll-sys`, where `DWORD` is also `c_ulong`). On x86_64-linux `c_ulong` is 64 bits, so every
  struct holding a `ULONG` gets a different layout. `bindgen_amd64.rs` has **0** `size_of`
  assertions, so nothing fails at compile time: a fuzz harness on the real crate would
  quietly test some other program. Across the per-crate islands, 202 of 457
  `types_amd64.rs` files contain `c_long`/`c_ulong` somewhere (not all of those are `ULONG`).
  This is the Rust-side twin of difftest-contract's `__ROS_LONG64__` host profile for C
  (`tools/rustconv/data/difftest/README.md`, "Genuine Windows/Wine C on the host").
- **Whole-crate host builds are also blocked by the runtime.** Cohab staticlibs carry an
  unconditional `#[panic_handler]` with `asm!("hlt")` (e.g. `cmlib-rust/src/lib.rs:48`), which
  collides with std's. `slist` shows the fix (`#![cfg_attr(not(any(test, kani)), no_std)]`),
  but almost no crate has it.

So the unit of work is **one harness per target: a `#[path]` include of the parser modules,
a Windows-width shim, and an adapter that turns bytes into the parser's input**. The pattern is
proven 22 times; it is cheap, but it is not free.

### 2. Tooling state (measured)

`~/.cargo/bin` holds no `cargo-fuzz`, `cargo-afl` or `cargo-kani`. None of the six local
toolchains (`1.92.0` pinned, `1.97.1`, `1.100.1`, `stable`, `nightly`, `nightly-2025-12-14`)
has a fuzzing component. `cargo fuzz` builds with `-Zsanitizer=address` by default, so it needs
nightly. `cargo fuzz build -s none` and `cargo-afl` *may* work on stable; that is inferred and
unverified, so phase 0 checks it. No crate in the tree depends on `libfuzzer-sys`, `arbitrary`,
`proptest` or `quickcheck`.

Several harnesses already fuzz by hand: seeded xorshift mutation in `kbdimage-difftest`
(`MUTANTS=300` byte flips of real layout DLLs), `rtl-difftest`, `cnt-difftest`,
`msvcrt-difftest` and eight more. The difftest README lists "coverage-guided corpus growth and
counterexample minimization/replay" as still owed. **libFuzzer is the upgrade of those loops,
not a new system.**

### 3. The named targets

| Target | Shipping Rust | Genuine C on disk (oracle) | Host-built today? | Verdict |
|---|---|---|---|---|
| PE image parser | `ntoskrnl-rust/src/mm/section_pe.rs` `PeFmtCreateSection` (1293 lines, `d7659b09c95`) | `ntoskrnl/mm/section_pe.c` (inert, cohab-flipped) | No | **Best target.** Reached from `NtCreateSection(SEC_IMAGE)` on any file. Imports only `ExFreePool` plus two callbacks (read-file, allocate-segments) and `IMAGE_*`/`MM_SECTION_SEGMENT` types. Shim: those types at Windows widths, a read callback over the fuzz buffer, `calloc` for segments. |
| PE, loaders | `freeldr-rust/src/peloader.rs` (2162); `ntdll-rust/src/ldr/ldrpe.rs` (`LdrpWalkImportDescriptor`:600, `LdrpSnapThunk`:716); `RtlImageNtHeaderEx` (`ntdll-rust/src/rtl/libsupp.rs:672`, `freeldr-rust/src/libsupp.rs:88`) | yes | No | `RtlImageNtHeaderEx` is tiny and cheap (phase 0). The import walkers need a mapped image plus loader state (phase 3). |
| PE, keyboard layouts | `win32k-rust/src/kbdimage.rs` (805) | `kbdlayout.c` @ `539b424a612` | **Yes**, kbdimage-difftest | Already mutation-fuzzed by hand. Move it onto libFuzzer first: zero shim work. |
| Registry hives | `cmlib-rust` (13 modules, 7271 lines, every `.c` flipped): `HvpInitializeMemoryHive` (`hiveinit.rs:271`), `HvValidateHive` (`cmcheck.rs:1093`), `CmCheckRegistry` (`cmcheck.rs:1154`) | `sdk/lib/cmlib/*.c`, **still host-compiled as `cmlibhost` for `mkhive`** (`sdk/tools/mkhive/CMakeLists.txt:15`) | No | High value: `NtLoadKey` on a hive the user supplies. The C oracle already builds on Linux. `HHIVE` carries Allocate/Free/FileRead callbacks, so I/O shims are easy. The 13 modules call each other through `extern "system"` declarations, so all 13 must be included. Real externs to shim: `DbgPrint` (variadic), `KeQuerySystemTime`, `RtlAssert`, `RtlUpcaseUnicodeChar`, `CmIsSelfHealEnabled`. |
| FAT / CDFS (loader) | `freeldr-rust/src/fat.rs` (3404), `iso.rs` (1283) | `boot/freeldr/freeldr/lib/fs/{fat,iso}.c` (inert) | No | Good. Read-only parsers over `ArcRead`/`ArcSeek` plus five `Fs*` helpers; `fat.rs` calls variadic `sprintf` (host libc is fine). |
| FAT/CDFS/UDF recognizers | `fs_rec-rust/src/{fat,cdfs,udfs,fatx,ext,btrfs,ntfs}.rs` (95–190 lines each) | `drivers/filesystems/fs_rec/*.c` | No | Trivial boot-sector parsers that run on every mounted volume. Phase 0. |
| FAT/CDFS (kernel FSDs) | `fastfat-rust`, `cdfs-rust` | yes | No | Parsing is woven through `Cc*`, IRPs and FCB state, so it needs a fake cache manager. Phase 3 or never. `vfatlib-rust` (format/chkdsk, user mode) is the cheaper way into FAT-in-Rust. |
| **NTFS** | **none** | none | — | **No NTFS parser in the tree.** freeldr's `ntfs.c` was deleted (`boot/freeldr/freeldr/CMakeLists.txt:45`) and `drivers/filesystems/` has no `ntfs`. Only `fs_rec-rust/src/ntfs.rs` remains, a 150-line boot-sector check, covered by the recognizer row. Drop NTFS from the list. |
| INF | `inflib-rust/src/infcore.rs` (742, used by usetup/mkhive); `freeldr-rust/src/inffile.rs` (2925, txtsetup.sif); `setupapi-rust/src/setupapi/parser.rs` (Wine) | `sdk/lib/inflib` (host-built as `inflibhost` for mkhive); freeldr `inffile.c`; Wine `parser.c` | No | Cheapest after the recognizers: text in, tables out. Seed corpus: 38 files in `media/inf`. |
| Fonts | `win32k-rust/src/freetype.rs` (9374 lines of glue, 148 `FT_*` call sites) | — | No | The actual parsing is vendored FreeType 2.14.3 (C, `vendor.yaml:629`), which upstream OSS-Fuzz already fuzzes. Our Rust glue is tangled with GDI object state. **Defer**: fuzz the fontations replacement when Phase 1 item 2 lands. |
| Image codecs | `windowscodecs-rust/src/windowscodecs/`: `ungif.rs` (1095), `bmpdecode.rs` (1702), `icoformat.rs` (995), `tgaformat.rs` (1167), `ddsformat.rs` (3145), `gifformat.rs` (3095) | Wine sources | No | PNG/JPEG/TIFF decoding is vendored C (`vendor.yaml:1434,1499,1532`), the same OSS-Fuzz argument. The Rust worth fuzzing: `ungif.rs` `DGifOpen(userData, readFunc)` is callback-driven (cheap). The rest need a host `IStream` (medium). |

**Better targets the roadmap list does not name, already host-built:**
- `dns-wire`: the resolver's reply parser. Its own doc says it "reads untrusted network bytes,
  so it has no `unsafe` and no FFI … A malformed message is an `Err`, never a panic", and it is
  a plain host crate. A fuzz target tests that claim directly. Hours of work, not days.
- `rpcrt4-rust/src/rpcrt4/ndr_marshall.rs`: NDR unmarshalling, 8925 lines, 180 `unsafe`. This
  is the classic RPC attack surface, and `rpcrt4-ndr-difftest` already compiles it against Wine's C.
- `schannel-tls-difftest`: TLS record handling, already host-built.

## Design

**One harness, two drivers.** Write the parser adapter once, as a `pub fn run(data: &[u8])`
in the difftest crate's lib (or a new `<x>-difftest` for a new target). Then:
- the `cargo fuzz` target is `fuzz_target!(|d| harness::run(d))`, and
- the difftest crate's own test replays every committed crasher through the same `run`, on
  **pinned stable**, inside the existing gate.

So nightly never gates anything: it only finds inputs, and stable replays them.

**Two modes per target.**
- *Crash mode* runs the Rust alone under ASan with debug assertions on.
- *Differential mode* calls the genuine C oracle in the same process, the way
  kbdimage/rtl-difftest do, and flags any divergence.

Differential mode decides the one question crash mode cannot. Fuzz builds turn on overflow
checks, while the shipped code wraps like the C. An arithmetic panic is a bug only if the C
disagrees on that input; when the C wraps the same way, it is a **"faithful port of wrong
C"**, handled under AGENTS.md's "exceed the C" rule.

**Corpora** live in `~/vibeos-fuzz/<target>/`, never `/tmp` (AGENTS.md: a reboot wipes them).
Seeds come from the tree:
- PE: the layout DLLs kbdimage's build.rs already links, plus `build-*/` system DLLs;
- hives: mkhive output;
- ISO/FAT: `livecd.iso` and small images made by `vfatlib`;
- INF: `media/inf`.

Only minimized crashers get committed, as regression cases inside the harness crate.

**Crash class → static check** (AGENTS.md "Translating a plain-C module" step 5). Triage each
crash in four steps: fix it in the Rust, add the minimized input as a regression case, write a
vibeos-lint rule (`tools/vibeos-lint/src/rules/`) driven to an empty baseline, and add a
scanner control that fires on the seed bug in the pre-fix source.

The precedent is `ca362388f38`: three difftest classes became `scan_ptr_byte_diff`,
`scan_misaligned_cast` and `scan_dropped_null_guard`, and those found 26 more sites. Classes
to expect here, inferred from parser bug history:
- header offset plus size arithmetic that overflows before the bounds check (`e_lfanew`, bin
  sizes);
- element counts read from the file and trusted in loop bounds;
- misaligned typed reads of byte buffers (`scan_misaligned_cast` already exists, so extend it
  rather than duplicating it).

If a crash has no generalizable class, the commit says so in a line.

**Mechanize, don't remember** (AGENTS.md, "a wrapper script is a bug report"). Add a
`vibeos-cli fuzz --target <name> --minutes N` subcommand, with its decisions native in
`tools/vibeos-test/src/` (no new Python). It writes `summary.json` with execs, coverage edges,
corpus size and crashers, under the usual `/tmp/vibeos-cli/<ts>-fuzz-<target>/`. It discovers
targets from the workspace the way `difftest` does, so a target cannot silently go missing.

## Placement and cost

- **Not in the smoke gate, and not in `vibeos-cli gate`.** Only crasher replay runs in the
  gate, through `difftest`, and it costs nothing extra.
- Fuzzing itself is a scheduled job, with CPU leased through the existing `host-jobs` broker
  at the lowest priority so builds and smoke always win.
- **The host is saturated.** Measured 2026-12-12 23:39: 24 CPUs, 47 GB RAM (21 GB
  available), load average 32.3 / 28.2 / 27.0.
- Proposed starting budget: 1 core × 60 min per target per night. Six phase-1 targets come to
  6 core-hours/night, about 1% of the host's 576 core-hours/day. Stop a target when coverage
  plateaus for 3 consecutive runs, then drop it to weekly.
- Build cost is a few minutes per target (*inferred*). Disk: corpora in the tens of MB.
  API spend: **$0**.

## Phases and exit criteria

- **Phase 0, toolchain and cheap wins.**
  - The user decides the toolchain (open question 1).
  - Measure whether `cargo fuzz -s none` or `cargo-afl` works on 1.92 stable.
  - Write targets for `dns-wire`, `fs_rec` recognizers, `RtlImageNtHeaderEx`, and kbdimage
    (move its xorshift loop onto libFuzzer).
  - *Exit:* each runs 10 minutes under `vibeos-cli fuzz`, a planted out-of-bounds read is
    found, and its crasher replays red, then green, on stable through `vibeos-cli difftest`.
- **Phase 1, the parsers that matter.**
  - Targets: `PeFmtCreateSection` (differential vs `section_pe.c` under
    `c_host_profile`-style `__ROS_LONG64__`), cmlib hive load plus `CmCheckRegistry`
    (differential vs `cmlibhost`), freeldr `fat.rs`/`iso.rs`, the INF parsers, `ungif.rs`.
  - *Exit:* each target has run ≥ 20 core-hours with coverage plateaued, and every crasher is
    triaged (fix, regression case, and a lint rule or a written "no class").
- **Phase 2, mechanize.** Scheduled job under the broker, plus a `flake-report`-style
  fleet summary.
  - *Exit:* runs unattended for a week, and a crasher reaches the owning lane without a
    human relaying it.
- **Phase 3, hard targets.** `rpcrt4` NDR unmarshalling, ntdll import walking, WIC decoders
  behind a host `IStream`, and `fastfat`/`cdfs` behind a fake `Cc`. Each needs its own
  scoping line before work starts.

Phase 1 corpora become Miri inputs (`miri-plan.md`, phase 2): Miri replays a small minimized
corpus to find UB that does not crash.

## Open questions for the user

1. **Nightly for fuzzing?** `cargo fuzz` with ASan needs nightly. The proposal: a dev-only
   pinned nightly used only by `vibeos-cli fuzz`, never by the build and never via
   `#![feature]`/`RUSTC_BOOTSTRAP`. It sits outside `scan_nightly_surface`'s reach, and
   replay stays on stable. Once the i386 spec stubs leave nightly (`x64-primary-plan.md` cut step 7; the i386 kernel
   cells already went on 2026-12-24), this (and Miri) would be the tree's only nightly. Acceptable, or stable-only (`-s none`/AFL, losing ASan)?
2. Should the list be revised to drop NTFS (no parser exists), defer fonts and codecs until
   item 2's crate swaps, and add `dns-wire`, NDR and TLS?
3. CPU budget: is 6 core-hours/night acceptable on the shared host? Or should fuzzing run on
   another machine (the OptiPlex is earmarked for item 4)?
4. Does a crasher in a lane's module block that lane's next merge, or go on the roadmap's
   "Known bugs" list?
