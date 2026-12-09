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
QUEUED for the moment the base builds exit (crate edits): advpack files.rs `pExtract` -> `extern "system"`
(both sites); `python -m rustconv.trace_restore dll/win32/<m> sdk/lib/rust/<m>-rust/src/<m>
--prelude .../prelude.rs --write` x3 (155 entry traces), then crate-repair x3 for variadic promotion.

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
