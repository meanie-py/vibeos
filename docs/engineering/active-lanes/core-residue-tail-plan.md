# Core residue tail

> **Status 2026-12-20:** nearly finished. The ledger in
> [rust-port-status.md](../rust-port-status.md) counts 19 live C files, 2,022 lines, in core
> (measured 2026-12-19), against the 37K this plan opened with. Most of the list under "The
> pieces" is done.
>
> **Owner:** the CRT lane (`msvcrt-homebrew`), assigned 2026-12-04 by the user via control-plane.
>
> **Next:** the C left in that ledger, then the 4 AssocQueryKey failures and the two shlwapi
> suites that still crash (RESUME HERE, items 2 and 3).
>
> **Done when:** the ledger's core live C is zero.

Owner: the CRT lane (msvcrt-homebrew), assigned 2026-12-04 by the user via control-plane.
Queued after the arm64 CRT float exports and the wine_vdmx `tmHeight` bug (roadmap Known
bugs). Budget: Haiku only (`-m haiku`), up to $15 per request; $199 of credit expires
2026-12-22.

**The surface** is about 37K live C/C++ lines in ~40 small pieces. Numbers are from
`tools/codegen port-audit --detail "<surface>"` on master 4c5b8248642. Re-run it before
starting a piece: never price from this list.

## Order of work, per piece

1. `port_audit` on current master. Is it still live, and is it already owned?
2. **Classify before translating ($0).** Data tables, compile-time asserts and test-only code
   may belong in `vendor.yaml` / `excluded`, not in the translation queue.
3. `profile_derive` (blocking ERRORs), then `rustconv estimate` with the Haiku row, then
   `translate --seal-facts --seal-calls --seal-wide -m haiku`, then `crate-repair` x3 arches.
   Read the UNVERIFIED CONSTANTS findings.
4. Cohab flip -> cargo cell -> `vibeos-cli gate`; difftest/c_oracle where a host harness reaches.

## The pieces

1. **Leftovers in modules that already flipped:**
   - print UI: localmon/ui 694, printui 258, ntprint 158;
   - CTF/IME: msctf 251, msctfime 197, msutb 65;
   - consrv 188, usersrv 165, ntgdi 170;
   - dxapi 59, dxgthk 26;
   - bthprops 67, normaliz 47;
   - ntdll etw/rtl 38, shimlib 33, win32u 31, csrlib 17;
   - shell extensions, ~40-76 each: acppage, cryptext, netshell, zipfldr, sendmail, stobject;
   - winlogon, services.
2. **Small apps:** tftpd (2.7K .cpp), rshell (653 .cpp), explorer (413 .cpp), filebrowser 51,
   svchost (229 .cxx), dhcpcsvc 63. The .cpp pieces need the C++ substrate lane's tooling.
3. **Test and boot-time C:** freeldr fdebug 761 and its installer 328, sehtest 314.
   `sdk/include/ndk/tests` (2.6K of compile-time layout asserts) is a CLASSIFICATION
   question (`excluded`, like Tests) before it is a translation one.
4. **Support libraries:** cmlib 8.8K, plus the crt math/string/misc pieces.
   - The GUID data libraries (strmiids, dxguid, uuid) are tables: classification versus
     translation, decided first.
   - **NOT ours: strmbase.** It goes with quartz, which upstream-sync translates as part of
     DirectX (control-plane, 2026-12-04).

## Decisions

- **`sdk/include/ndk/tests`: EXCLUDED (2026-12-05).** Every line is a `C_ASSERT_FIELD`
  (NDK struct offsets against each Windows release); `ndk_tests` links into nothing and emits
  no code. Rust gets these layouts by bindgen from the same headers. `port_audit.py` now has a
  "Header layout asserts" excluded rule (2,624 lines out of the core count).
- **GUID data libraries: TRANSLATE AS DATA, by generator, $0 (2026-12-05).** uuid (186 cargo
  cells link `engine:uuid`), dxguid, strmiids, mfuuid, dmoguids are `DEFINE_GUID`/WIDL `_i.c`
  tables with no code. The precedent is `guids-rust` (8e61fee3e68: wdmguid/poguid/ioevent ->
  217 `#[no_mangle]` statics "from the built archives"), but the tool that generated it was
  never committed. So: a `tools/codegen` command that reads the GUID symbols and bytes from a
  built archive and emits the Rust statics, applied to the five libraries; no LLM involved.
  Measured on libuuid.a (2026-12-05): 2,837 GUID symbols, byte-identical across i386/amd64/
  arm64. Most sit in their own 16-byte `.rdata$<NAME>` section, but 142 (`FOLDERID_*` and
  similar) share one `.rdata` at offsets, so the generator must read symbol section+value, not
  section names. Duplicates across objects are expected (COMDAT), so dedupe by name; but a name
  with TWO VALUES must be refused, not picked. There is one today: `IID_ITfLMLattice`. The
  hand-written `sdk/lib/uuid/ctffunc_g.c:28` copied `IID_ITfFnAdviseText`'s bytes
  (`3527268B-7D53-...`), while `ctffunc.idl:443` and the WIDL object both say
  `d4236675-a5bf-4570-9d42-5d6d7b02d59b`. Which one a consumer gets depends on archive member
  order. The IDL value is right, and Microsoft's metadata agrees (windows-rs: ITfLMLattice
  `0xd4236675_...`, ITfFnAdviseText `0x3527268b_...`). The `_g.c` line is fixed (72e176949ce);
  the generator must still refuse any name with two values.
- **cmlib: NOTHING TO TRANSLATE, retired the dead target (2026-12-05, b9a8fedb59e).** cmlib-rust
  has covered the kernel for a while, and every loader links it with `--features bldr`. The
  8.8K "live" lines were the cmake `blcmlib` target, which nothing linked and which compiled
  only because its directory's `all` listed it. Support libraries 81% -> 87%. $0.

## Status

### RESUME HERE (2026-12-14 01:15, msvcrt-homebrew @ the AssocCreate commits)

The association elements are served: `1cd935ea0fa` (elements.cpp + evalcmd.cpp hand-ported
into shlwapi_shims-rust, AssocCreate routes to AssocCreateElement, shlwapi strings/spec
restored, CQueryAssociations' registry fallback removed) and `27a93b83a60` + the census
reword (shlwapi_apitest's SEH-provoking sources get native SEH). amd64 shlwapigrade
(`/tmp/vibeos-cli/20261214-001209-r3o8of-smoke-amd64`): AssocQueryKey 108 failures -> 4,
AssocQueryString crash -> 0. The 2 cdfs RETURN NARROWED
findings are fixed on master (`78e59515997`); difftest green.
Next:
1. ~~Gate and land~~ DONE: both commits are on master.
2. The 4 AssocQueryKey failures (AssocQueryKey.c:179/184/196): an unregistered extension
   returns ERROR_NOT_FOUND / ERROR_NO_ASSOCIATION where Windows returns S_OK (a key for
   the bare extension). Compare against shlwapigradec first.
3. IsQSForward.cpp (C++, still dummy SEH) and SHPropertyBag (faults in the test itself)
   still crash their suites, the same as on 2026-12-04.

2026-12-05: ndk/tests excluded, cmlib retired, and the five GUID libraries are Rust
(e1538a71252): `tools/codegen guid-lib` generates uuid-rust/dxguid-rust/strmiids-rust/
mfuuid-rust/dmoguids-rust (4,556 GUIDs) from the C `<lib>_c` reference targets, and
guids-rust (kernel) is regenerated by the same tool. Reading the generator's input exposed three
GUIDs with two values (ITfLMLattice in uuid; IBDA_Topology and IComponents between uuid and
strmiids), all fixed at the C source against Microsoft's metadata, plus one GUID the hand-made
guids-rust had missed. Spend so far: $0.

Then the whole set (b3f4b2854f3 .. 0d95e89545d): dx10guid, wdmguid, ioevent, wuguid, adsiid and
mmc_uuids too, 11 crates and 5,212 GUIDs, each an rlib with one archive member per GUID, equal
to its C on i386/amd64/arm64 (read back through the reader and through raw `llvm-nm`).
`guid_libs_fresh` runs in `vibeos-cli check`; `livecd` depends on every `<lib>_c` so a gate
build always has the archives it reads. Two link traps this hit, both in the field manual's
"Cohab link plumbing": a staticlib's panic runtime leaked into unrelated links, and
link_guard dropped every `.rlib` (it now refuses any that is not rustc's own).

Owed: cells still order after `uuid_sources` (ENGINE_LIB_DEPS `engine:uuid`), which only the
C reference needs now. Harmless; drop it when the cells' CMakeLists are next regenerated.

### Batch 1 of the per-piece queue (2026-12-05), Haiku 5.5, all three seals

Translated, fixed to 0 rustc errors on i386/amd64/arm64 (`rustconv port`), and flipped:
cryptext, ntprint, printui, fdebug (2 TUs), wine2ros. lsalib's user-mode variant (secur32)
needed no translation: it is the existing lsalib-rust built `--no-default-features --features
user`, as hidparser-rust is for hid.dll. Spend for the batch: about $0.45, including the tftpd
attempts below.

- **wine2ros has no consumer.** Nothing links it; it compiled only because its directory
  listed it (the blcmlib shape). The flip stands, but smoke cannot exercise it.
- **tftpd flipped (2026-12-05).** 29 of its 30 functions came cheap; `processRequest` (1,015
  lines) ran out of output with Haiku's default thinking on (thinking counts against
  `max_tokens`), and with it off came back with the C's `do { .. continue .. } while
  (cleanReq(&req))` pasted as 31 `if cleanReq(..) == 0 { break; }`, some leaving the wrong loop.
  Fixed in the tool: `port translate --thinking off`, and `dowhile_lower.py`, which rewrites
  such a loop into exact C first (gcc-differential tested; 146 loops in 109 files tree-wide;
  a banked body is never lowered unless named in `--rebuy-fn`). The re-buy ($0.02) was right
  except one `if !(0 != 0) { break 'outer; }`, which stopped the service after one request;
  hand-fixed, and `c_body_checks` now rejects that shape. Then 776 rustc errors, from a few
  roots: anonymous unions named `__anonN` (the island's are `__bindgen_anon_N`), no CRT headers
  on the island allowlist, `errno`/`strcasecmp`/`s_addr` macros, and `time()` (below).
  Not smoked: tftpd is a service nothing starts on the livecd.
- **The msvcrt time family was wrong per arch in five crates** (field manual, "`time()`
  copied from another crate"): `time() -> i64` in finger, syssetup, winmine and services
  (i386 read EDX), and msvcrt's own `_finddata_t` aliases (32-bit time on amd64/arm64). All
  fixed; `scan_crt_time_width` (vibeos-lint) and `port resolve` now refuse the class, both
  reading the 13 names from msvcrt.spec.
- **tftpd `processRequest`: graded, PASS (783f8a266b6, 2026-12-05).** modrun suite `tftpd`
  with probe `tools/payloads/modrun/probes/tftpd.c` drives the pre-flip C (`tftpd_c`) and the
  Rust over loopback UDP: reads, option negotiation, netascii, a write and read-back, malformed
  requests. amd64: C and Rust byte-identical. It found octet transfers opened in text mode
  (strcmp polarity; now the rule `scan_strcmp_polarity_vs_c`) and an AFD defect that left a
  socket bound on an exited thread deaf.
- **installfreeldr (flipped 2026-12-06, $0.02): graded, PASS on i386/amd64** (the only arches
  that build it). `ninja installfreeldr` generates fat.h/fat32.h -- no bootcd needed -- and
  rustconv now derives it (a cargo cell and its `_shims` are one owner; arches whose
  build.ninja lacks the target are skipped; the flip keeps generated `${CMAKE_CURRENT_BINARY_DIR}`
  sources). modrun `installfreeldr`: errors C == Rust; installs checked sector by sector
  against fat.bin/fat32.bin with the BPB kept. The grading found the C's backup loop inverted
  (`!(GetLastError() != ERROR_ALREADY_EXISTS)`: no `.001` after `.000`, endless retry on any
  other error), fixed in the Rust with the divergence commented.
- **explorer `mediabtns.cpp` (DONE, `e59b95a16dd`), rshell `CQuickLaunchBand.cpp`/`misc.cpp` (DONE,
  `07acf07fea1`); were owed:** new C++ inside
  big existing crates (explorer-rust; rshell has a cargo cell but no -rust crate). These need
  per-file translation into the existing crate, not `port scaffold`.

- **getopt (flipped 2026-12-05, $0.011): graded, PASS.** No shipped binary calls it
  (libtiff's only caller, mkg3states.c, is not compiled), so smoke never runs it, and two of
  its seven bodies were wrong as bought. `tools/rustconv/data/difftest/getopt.json` runs the
  genuine getopt.c against getopt-rust through ONE shared C driver in getopt_env.c
  (17 argv tables x 6 optstrings; getopt and getopt_long; opterr and POSIXLY_CORRECT on/off):
  1,408 cases, 0 mismatches, 7/7 mutants detected. The mutant for the hand-fixed
  `IGNORE_FIRST` offset survived until `-+`/`-a-` cases were added. Not graded: the
  Windows-ABI varargs glue (rust_varargs_shim.c -> warnx_v), which a SysV host cannot run.
Next: the per-piece queue (CRT math/printf leftovers, sehtest, then the owed items above).

### Piece 1 batch (2026-12-12), Haiku, all three seals: $0.04

- **Translated and flipped:** localmon/ui (localui-rust, 694), bthprops, filebrowser, dxgthk,
  win32u (DllMain hand-written: Haiku's preamble reply would not parse, twice; the exports are
  the sys-stubs.S syscall stubs and stay asm), svchost `security.cxx` ($0.01; plain C in a
  `.cxx`, so `rustconv translate --free-functions`; svchost now has no C).
- **Retired, no translation needed:** the `consrv`, `usersrv` and `csrlib` cmake targets held
  only a placeholder or shim TU, and nothing linked them. `consrv_rust_shim.c` already had a
  Rust twin (`winsrv-rust/src/consrv/shim.rs`), and winsrv-cargo stopped linking `libconsrv.a`
  at Axis B. The winlogon/services `*_rust_stub.c` placeholders are dropped; each `*_c` OBJECT
  library keeps its generated RPC stub for the decoration probe and binary-drift check.
- **Kept on purpose:** `rtl_um` (rostests' rtl_unittest links it) and `etwtrace`
  (advapi32_shims links it), both stub-only.
- **Excluded: sehtest.c** stays C by design: it is the clang native-SEH self-test, so a Rust
  port would test nothing.
- **Plumbing, not translation targets:** most of the remaining per-module "leftovers" are
  generated `rust_cohab_stub.c` export anchors, `const int` stubs and varargs trampolines.
  port-audit should classify these separately (done: the name rule, then the content guard below).
- **Plumbing is proved by content (2026-12-17, research lane).** The class was chosen by file
  name alone, so nothing stopped a convention-named file from holding real code.
  `plumbing_violation` (port_audit.rs, tree-sitter) now holds every file in it to "no
  logic": declarations, literal or address-list data, and bodies of local declarations,
  `va_*`, at most one call and a return. Control flow, a second call, arithmetic, compound
  assignment or a numeric table fails the survey, like an unclassified source. All 229 pass.
  Seven hand-named shims that predate the naming convention are listed in
  `HAND_NAMED_PLUMBING`, each with its reason, instead of being renamed (scanf_trampoline.c
  alone is in five cargo cells). sehtest now sits under Tests (the 2026-12-12 decision had
  never reached the tool), and sdk/include/asm/genincdata.c under Host tools (only
  native-geninc reads it). Core: 267 TUs / 108,135 lines -> 258 / 107,514. Left out on
  purpose: ole32 rpcss_seh.c / stubmanager_seh.c have real control flow around their guard
  (windowscodecs' rust_setjmp_shim.c was ported 2026-12-20: `setjmp_guard.rs`, graded in the
  guest by `tools/payloads/wicjmp` against the C shim on all three arches); conutils_variadic_shims.c masks a flag and
  dbgprint_variadic.c formats. Those are owed as translations of their logic, with only the
  `...` entry left in C.
- **Queue, checked 2026-12-20:** done are printui and ntprint (`81c51dba849`), msctf/msctfime/msutb
  (`2aaa2514729`), dxapi (`c5fb14a2e57`), normaliz (`4711352575c`) and acppage (`37ec7cf6c84`).
  shimlib has a crate. ntgdi has none; whether it still has live C is for `port-audit` to say.
