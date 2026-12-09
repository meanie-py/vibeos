# winedlls4 — advpack / mpr / mapi32 port + cohab-flip grading

Lane `winedlls4` (worktree `vibeos-winedlls4`, from master a5aac116bce) ports advpack.dll,
mpr.dll and mapi32.dll to Rust (`sdk/lib/rust/{advpack,mpr,mapi32}-rust`) with
`rustconv port` (Haiku, sealed), flips each cargo cell to its body crate, and grades every
flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle), the
ieflip shape (`ieflip-grading.md`). Grading record: `~/vibeos-rust-staging/winedlls4-grades/`.

## RESUME HERE

Done: profile_derive (no ERROR findings), estimate, `port translate --escalate` (all TUs have
bodies), macros, integrate, resolve, crate-repair. All three crates `cargo check` CLEAN on
i386/amd64/arm64 and export_audit CLEAN 3x3 (commit 15849d676d3).
Next: `port flip` x3 + `c_oracle`, ONLY after the base builds in this worktree finish
(no source edits under a running build); then build + smoke x3, grade.
Flipped + c_oracle'd (82d7413a680). First post-flip arm64 build: LINK_FAIL in mapi32
(IID_IMAPIProp/IID_IMAPIPropData, RtlU*ByteSwap undefined) -- both fixed at the tool/shared level
(see below); rebuild x3 next, then the grade loop (`~/vibeos-rust-staging/winedlls4-grades/grade.sh`).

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

**FLEET RULE (2026-12-09, from control-plane, until lint-rs's vfork-rss fix lands after batch 310):** do NOT run a
full `./vibeos-cli check` (broker double-count reserves 18-23 GiB, stalls the integrator). Use
`./vibeos-cli check --only <rules>` (scan_const_vs_clang, scan_struct_vs_clang, scan_comment_named_literals,
scan_dead_seh_handlers, cmake_linked_modules). check-tooling is fine. Wait for the all-clear.
