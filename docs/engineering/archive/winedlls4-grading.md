> **Archived 2026-12-20** because advpack, mpr and mapi32 are ported, graded equal to their C and on master (921dabb1e4d). Leftovers are in the roadmap ledger.

# winedlls4 — advpack / mpr / mapi32 port + cohab-flip grading

Lane `winedlls4` (worktree `vibeos-winedlls4`, from master a5aac116bce) ports advpack.dll,
mpr.dll and mapi32.dll to Rust (`sdk/lib/rust/{advpack,mpr,mapi32}-rust`) with
`rustconv port` (Haiku, sealed), flips each cargo cell to its body crate, and grades every
flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle), the
ieflip shape (`ieflip-grading.md`). Grading record: `~/vibeos-rust-staging/winedlls4-grades/`.

## RESUME HERE

DONE. All three modules are ported, flipped (cargo cells, only `rust_cohab_stub.c` links as C)
and graded on i386, amd64 and arm64: every module x arch is test-for-test IDENTICAL to its own
pre-flip C (table below). Remaining work is the owed list at the end, none of it blocking.

- Spend (Haiku, `spend.py` over this worktree's `.responses/*/meta.json`, plus macro calls):
  advpack $0.056 + $0.0015 macros, mpr $0.066, mapi32 $0.067 (+ macros). Estimate floors
  (sync, Haiku 5.5): $0.03 / $0.04 / $0.04. Caps were 3x floor ($0.09 / $0.12 / $0.12).
- `ros_dbg_log` resolves only once `build-<arch>/sdk/lib/**/libwine.a` exists: resolve
  reads the static libs the module links off the BUILT archive. Re-run `port resolve` after a build.
- mpr has two islands: netspi.h (main group) and npapi.h (wnet.c) both define NOTIFYINFO.
  wnet.rs imports PF_NP*/WNNC_* from `types_1` explicitly. The mpr arm's hand block adds
  nps.c's late `mprres.h` to the main island.

## Known translation-quality gaps (thinking-off escalate pass)

- Most `TRACE`/`WARN`/`FIXME` lines were dropped (e.g. advpack.c 20 in C, 1 in Rust; stub
  FIXMEs became comments). Debug output only; owed: restore them, ideally by a $0 pass.
- mpr `_tryLoadProvider` came back with `getCaps(getCaps(x))`, a `provider_p_placeholder`
  name and DPRINT1 for TRACE; hand-fixed against the C.

## Tool fixes on this branch

- port resolve `_guid_values` reads `DEFINE_OLEGUID` and any same-file 4-arg wrapper of it:
  mapiguid.h spells every IID `DEFINE_MAPIGUID(IID_IMAPIProp,0x20303,0,0)`, so mapi32 linked with
  IID_IMAPIProp/IID_IMAPIPropData undefined. Test: test_guid_values_oleguid.py.
- RtlUshort/UlongByteSwap: wine/winternl.h `static inline` (ntdll exports them fastcall, i386 only),
  so resolve's consensus copy of byteswap-rs's kernel definition as an `extern` was undefined on arm64.
  Fixed by hand-written inlines in mapi32's prelude. NOT in ntdll-sys: adding them to its `nt`
  re-export made kernel32's locale.rs E0659 (its nls_subst defines its own, and both are globbed).
  Owed (tool): resolve keeps a user-mode extern copy if ANY arch's import lib exports the name;
  it should require the arches the call is compiled for.
- `rustconv.trace_restore` ($0): restores the entry TRACE/FIXME a function opens with. 155 restored.
- `_c2rust_fnptr_static_abi`: a c2rust fn-pointer static the C declares `(WINAPI *name)` gets
  `extern "system"` (advpack's pExtract was cdecl: stack leak per cabinet Extract call on i386).

- postprocess `fix_exports` now keys on the spec's `impl_symbol` as well as the export name:
  mapi32 exports 41 functions ONLY as decorated `X@N` (`77 stdcall UlPropSize@4(ptr) UlPropSize`)
  and they shipped without `#[no_mangle]`. Test: test_postprocess_fix_exports.py.
- Body-length audit (`~/vibeos-rust-staging/winedlls4-grades/bodylen.py <m>`) found
  mapi32 `sendmail_extended_mapi` at 47 of 269 C lines: hand-ported in full.
- mapi32 island UNBLOCKs IStream (ntdll-sys has it opaque) so the COBJMACROS wrappers lower;
  with it, resolve's `com_method_names` filter also drops the tree-consensus copy of shlwapi's
  C++-only 3-arg `IStream_Write`, which had shadowed the 4-arg COM macro.

- crate-repair `str_literal_c_string`: a `&str` literal where `*const/*mut i8|u8` is wanted
  becomes its NUL-terminated byte string (mpr: 15 DbgPrint sites). Test in test_crate_repair.py.

## Grading (Wine winetest, shipping Rust vs the module's own pre-flip C)

Method: `grade.sh <arch> <m>winetest <m>winetestc` builds and smokes each payload
(`tools/payloads/<m>winetest{,c}`, the C variant stages `<m>_c.dll` from c_oracle);
`rvc.py <rust serial> <c serial>` makes the per-subtest table and diffs the FAILING-ASSERTION
multiset (file:line + message), not just the counts. Records: `rvc-<arch>-<m>.txt` and `runs.txt`
under `~/vibeos-rust-staging/winedlls4-grades/`.

| module | arch | Rust run | C run | per-subtest (st, pass, fail) Rust = C? |
|---|---|---|---|---|
| advpack | arm64 | 20261209-193955-5L6mV5 | 20261209-183845-GTiV7E | **3/3 identical**: advpack FAIL-EXIT 85/14, files OK 131/0 (1 skip), install OK 31/0 |
| advpack | i386 | 20261209-200730-W7Zfqm | 20261209-183041-uy5Gi7 | **3/3 identical**: advpack 85/14, files 133/0, install 31/0 |
| advpack | amd64 | 20261209-201751-If7J23 | 20261209-202452-y0mQIR (special pool armed) | **3/3 identical**: advpack 85/14, files 133/0, install 31/0. An earlier C run, 20261209-191703-62o2bi, lost `install` to a kernel BUGCHECK 0x19 (see below) |
| mpr | arm64 | 20261209-170555-w3mW4L | 20261209-171826-GhfSPQ | **identical** FAIL-EXIT 278/57, same assertion multiset |
| mpr | i386 | 20261209-183915-jJCtVG | 20261209-192241-HeHDh0 | **identical** 278/57 |
| mpr | amd64 | 20261209-192605-hj6xdU | 20261209-195108-kg3M7e | **identical** 278/57 |
| mapi32 | arm64 | 20261209-191705-xKuJjb | 20261209-173850-8JiGLB | **3/3 identical**, all OK (imalloc 7, prop 393373, util 139) |
| mapi32 | i386 | 20261209-193136-vX5lKd | 20261209-195638-EYXkNt | **3/3 identical**, all OK |
| mapi32 | amd64 | 20261209-200418-Uop2y3 | 20261209-201218-grPwzZ | **3/3 identical**, all OK |

Superseded runs (before a fix; kept as the evidence for it): arm64 advpack 20261209-164227-O3YFxn /
20261209-165212-nLi9IB (`files` TIMEOUT on both = cabinet FCI hang); arm64 advpack Rust
20261209-183041-8TZK1C (`files` 114/17 = file_in_list inversion); arm64 mapi32 Rust
20261209-172905-mhQEvf (prop 5 failures = PROP_IsBadAccess); amd64 advpack Rust 20261209-183323-DLRwf9
(`files` 17 failures + kernel BUGCHECK 0xA after the sweep).

### What grading found (all fixed: 4780dcfd7c3, 31cdb4eec78)

- **cabinet FCI hang (dependency, not advpack).** `files` TIMEOUT at 120 s under BOTH builds.
  Symbolized stuck PC `advpack_winetest.exe+0x84e8` = the test's `mem_free` callback (files.c:190),
  frames `free_folder` (cabinet-rust fci.rs) and `FCIFlushCabinet`, called from the test's own
  `create_cab_file`, BEFORE any advpack call. Cause: `free_folder`'s LIST_FOR_EACH_ENTRY_SAFE
  stepped through `(*cursor).next` after freeing the node, so it followed heap bookkeeping forever.
  Fix plus lint `scan_list_walk_freed_step`, which hits only those 2 sites tree-wide.
- **mapi32 `PROP_IsBadAccess`.** C `case IPROP_READONLY|IPROP_CLEAN:` was ported as a Rust
  or-pattern, so the check accepted the bare flags and refused every valid combination. That is
  prop.c:1311/1315/1323/1332/1398, 5 failures the C build does not have. Fix: named const
  combinations. `scan_case_bitor_pattern` and rustconv's body check (`tools/case_patterns.py`)
  both missed it because C fallthrough labels merge into ONE arm; both now match a contiguous run.
  This is the only hit tree-wide.

- **advpack `file_in_list` and a 24-site class.** With `files` unblocked: Rust 114/17 vs C 131/0.
  ExtractFiles with a file list extracted exactly the complement, because C
  `!lstrcmpiA(szFile, szFileList)` had become `!= 0`. The existing `scan_strcmp_polarity_vs_c`
  keys only on narrow literals. The new `scan_cmp_polarity_vs_c` (callee + first operand) found
  the same inversion at 24 sites in 12 functions across 9 modules, all fixed. Among them:
  - advpack `set_ldids`;
  - mapi32 `FEqualNames`: `!lstrcmpW` is a bitwise not in Rust;
  - d2d1 `d2d_figure_add_vertex`;
  - wininet `set_content_length`;
  - crypt32 x3;
  - msi `is_admin_install`;
  - apphelp, reactos and winspool.
- **pExtract stdcall ABI** (fixed at port time) is now exercised in the guest: `files` runs
  Extract/ExtractFiles through the shipping cabinet-rust FDI and passes 133/0 on i386, where a
  cdecl/stdcall mismatch would show.

### Found by the full `vibeos-cli check` after flip (fixed)

- **advpack `get_temp_ini_path` (reg.rs).** C `if (!GetTempPathW(..)) return FALSE;` came back
  as `!GetTempPathW(..) == 0`. That is a bitwise NOT on a DWORD, true only for 0xFFFFFFFF, so a
  failed GetTempPathW went on with an empty directory. Caught by `scan_bitwise_not_bool`; the
  winetests never fail GetTempPathW.
- **mapi32 `FGetComponentPath` (util.rs).** An `.expect()` on the GetProcAddress pointer, right
  after `is_some()`. It cannot fire, but it was a panic path in a live DLL. Now `if let Some(..)`.
- **Three false positives, each fixed in the tool with a test:**
  - `scan_shadowed_c_define`: an island matching a shared SDK header is not stale. mpr's
    `types_1` (wnet.c, npapi.h `NOTIFY_PRE 1`) was judged against mpr's own netspi.h (`0`).
    This applies only when the module header redefines WITHOUT `#undef`: such a header cannot
    share a TU with the SDK header. An `#undef` override, comctl32.h's `COMCTL32_VERSION 5`
    over commctrl.h's 6, still flags a stale island. That is the real DllGetVersion 6.82 bug,
    and it is now a test.
  - `scan_store_on_failure`: C `*p->f = v` is a store through `p`. `*ctxt->buffer_size = len`
    before `return ERROR_MORE_DATA` was missed, so the faithful Rust looked like it stored on
    failure.
  - `verify_lost_exports`: a `-stub` spec export is spec2def's, not a source file's.
    advpack's `-stub DoInfInstallW` shares a name with install.c's static helper. This also
    retired shell32's baselined `-stub SHGetKnownFolderItem`.
- `scan_const_contradictions` PREFIX_LEN: advpack 5 (advpack.c:41) vs conime 2 (conime.c:415).
  Both are module-private `#define`s and both are right; advpack's const carries the nolint.

Re-graded after these fixes (921dabb1e4d), arm64 Rust vs the same C runs: advpack
20261209-231743-G98zto and mapi32 20261209-232057-zAi5Q0, both 3/3 identical.

### Differences that are not Rust bugs (identical under the C build)

- advpack `advpack` 14 failures: `todo_wine` SetPerUserSecValues rollback checks
  (advpack.c:651-656) and path expectations written for `C:\` while the image runs from `X:\`.
  Environment/C-shared.
- mpr 57 failures: WNetGetUniversalName on every drive letter returns ERROR_NOT_CONNECTED
  (0x8ca) / ERROR_NO_NETWORK (1222). The image registers no network provider. Environment.
- amd64 kernel corruption, intermittent, NOT advpack and not this lane. 2 of 6 amd64 advpack runs
  bugchecked in the kernel, AFTER or between suites, under both builds:
  - 0xA in `MmMapViewOfSection` via `MmFlushImageSection`/fastfat (Rust run 20261209-183323-DLRwf9);
  - 0x19 BAD_POOL_HEADER with mm-section frames (C run 20261209-191703-62o2bi).
  3 runs with `--tripwire SPECIALPOOL=*` (armed: "special pool ACTIVE") were clean
  (20261209-202452-y0mQIR, -202849-RxWfMi, -203235-gp0tgp), and so was the plain Rust re-run.
  `flake-report` has no matching signature. Serial excerpts:
  `~/vibeos-rust-staging/winedlls4-grades/amd64-bugcheck-*.txt`.
  OWED to the mm/kernel lane: farm `--payload advpackwinetestc` on amd64.

## Owed

- About 74 mid-body TRACE/WARN lines are still dropped. `trace_restore` restores only the entry
  trace; debug output only.
- resolve keeps a user-mode extern copy if ANY arch's import lib exports the name. It should
  require every arch the call compiles for (the RtlU*ByteSwap case).
- The amd64 kernel corruption above, for the mm lane.
