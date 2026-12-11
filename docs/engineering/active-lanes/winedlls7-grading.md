# winedlls7: combase / uiautomationcore / mscoree / atl port + cohab-flip grading

## RESUME HERE (parked 2026-12-10 evening, until Friday 12-11 evening)

**atl, mscoree: DONE; Rust and C match on every subtest on all 3 arches.** Ported, flipped
(5026d7c0d59, 291722b9e7b), plain smoke WARN (= the WARM-build note) on i386/amd64/arm64, and
graded: Rust vs C (`<m>_c`, c_oracle) is identical on every subtest. Records: staging
`winedlls7-grades/runs/<arch>-<payload>/` (summary.json, payload-serial.log.gz, run-dir.txt) and
`rvc-all.txt`.

| arch | mscoree (debugging / metahost / mscoree) | atl (atl_ax / module / registrar) | fusion (asmcache / asmenum / asmname / fusion) | Rust = C |
|---|---|---|---|---|
| i386 | 5 / 58 / 67 pass, 0 fail (run 20261210-111810-iwkXCX vs -112718-zbFmOU) | 12 / 550 / 31, 0 fail (-113810-iVKv4F vs -114444-3kqomP) | 1+1F / 14 (1 skip) / 1025 / 17 (-114840-Hv2RlI vs -115727-Qoj0TA) | 10/10 subtests identical |
| amd64 | same (-140557-2VQ0d6 vs -141535-XusnQr) | same (-142439-qbFvsK vs -143158-G6r9AH) | same as i386 (-144037-uf9GJy vs -145139-CehxQl) | 10/10 identical |
| arm64 | same (-175727-KhsQgD vs -180307-Zi8hF8) | same (-181507-nqSook vs -182835-6aVysV) | 185+10F / 78 / 1025 / 17 (-183919-9mgKsH vs -184657-jqjty5) | 10/10 identical |

Fusion uses the C fusion (no Rust fusion on this branch). x86 matches fex's amd64 baseline exactly.
On arm64, asmcache and asmenum get further (more checks run) under BOTH builds, so that is not a
Rust effect. asmcache's failures are the known pre-existing ones.

**combase, uiautomationcore: translated, NOT yet cargo-check clean; work is on branch
`winedlls7-crates` (worktree `../vibeos-winedlls7-crates`, tip 7fe6da4d93c).**
Last measured: combase 137 errors (i386) after round 4; uia 1348 before round 2's macros
(round 2 lowered 113 constants + 6 module macros, and integrate never ran).
- **Next step:** `port integrate` fails in that worktree with "INITGUID storage: no llvm-mingw nm
  under .build-tools". Give it the toolchain: `.build-tools` is the pinned, content-addressed
  toolchain, which may be shared. Then re-run
  `round-crates.sh combase combase-round6` and `round-crates.sh uiautomationcore uia-round3`.
  After that, fix residuals by class: combase has 17 `list.Flink` sites (winelist vs
  LIST_ENTRY), 7 `_RTL_CRITICAL_SECTION_DEBUG.c2rust_unnamed` initialisers, and
  InterlockedExchangeAdd / ReadNoFence / debugstr_hstring.
- Then review the propvar_validatetype VT_ or-pattern (`(VT_I1 | VT_VECTOR)` is a parenthesised
  OR of consts in a `match`, which is the case-bitor-pattern lint's class; it needs guards), the
  combase `__REACTOS__` arms, and polarity. Bank the rpc.rs / usrmarshal.rs hand edits
  (`port hand`).
- uia tables: the 4 UNVERIFIED tables were checked by `tblcmp.py` (175/36/34/41 entries, 0
  differ, mutation-tested). uia_provider's wcscmp polarity is correct.
- **OWED: merge `winedlls7-crates` into `winedlls7`** (ordinary merge, with no build running),
  then `git worktree remove ../vibeos-winedlls7-crates` and `git branch -d winedlls7-crates`.
- Then: full `./vibeos-cli check` + `check-tooling`, and clear the parked crates' lint findings.
- Hand fixes are banked (`port hand`): atl per function, mscoree as whole modules, so a
  `port replay` keeps them.
- Not pushed and not sent to the integrator (per the brief).

Lane `winedlls7` (worktree `vibeos-winedlls7`, from master e4e4c948235, with `winedlls4` merged
and winedlls5's rustconv fixes taken as bb74e54d64e) ports four Wine DLLs to Rust
(`sdk/lib/rust/<m>-rust`) with `rustconv port` (Haiku, sealed facts/calls/wide). It grades
mscoree and atl against Wine's winetests run on each module's own pre-flip C (`<m>_c`, c_oracle),
the same shape winedlls4 used. Grading record: `~/vibeos-rust-staging/winedlls7-grades/`.

## Scope decision (coordinator, 2026-12-10)

- **mscoree, atl**: full loop: port, flip, smoke x3, grade. That includes Wine's **fusion**
  suite, which reaches fusion.dll only through mscoree's `LoadLibraryShim`.
- **combase, uiautomationcore**: translate only. The crates must cargo-check clean on all 3
  arches, are NOT linked by any cargo cell, and are NOT enabled in the image. Both modules are
  unbuilt by owner decision (upstream-sync-merge-decisions.md, row 9): combase.c externs
  `Ole32DllGetClassObject` / `DestroyRunningObjectTable`, which exist only after the COM split,
  and our ole32 is monolithic Rust. uiautomationcore imports combase. ole32.spec is not touched.

## Fusion baseline (from fex, via the coordinator, 2026-12-10)

fex ran Wine's fusion suite on amd64 against the C mscoree, with C fusion in all three
`Microsoft.NET\Framework\v*` dirs: fusion 17/0 failures, asmname 1025/0, asmenum 14/0 (1 skip:
Wine.dll not in the GAC), asmcache 2/1 failure. Our image already stages the C fusion in all three
dirs (`dll/win32/fusion{,/fusion_1_1,/fusion_2_0}`, cargo cells that link the C; this branch has
no Rust fusion), so `fusionwinetest` (Rust mscoree) vs `fusionwinetestc` (C mscoree) is the
same comparison. A drop, and above all a whole-suite `win_skip`, points first at
LoadLibraryShim (winetest fusion.c:38-55).

## Spend (Haiku 5.5)

From the `translate: N TU(s), $X` lines. Floors are the Haiku `estimate`; real cost runs
higher because translate re-sends context per function.

| module | floor (estimate) | cap | pass 1 (off + on) | re-buy / resume | total |
|---|---|---|---|---|---|
| atl | $0.03 | $1.00 | $0.0667 + $0.0200 | - | $0.087 |
| mscoree | $0.05 | $1.50 + $1.00 | $0.1312 + $0.0496 | $0.0300 (3 TUs, after the call_seal fix) | $0.211 |
| combase | $0.08 | $3.00 | $0.2432 + $0.0275 | $0 (rpc.c reassembled) | $0.271 |
| uiautomationcore | $0.08 | $3.00 | $0.2716 + $0.0100 | - | $0.282 |

Plus `port macros` purchases: mscoree $0.0005, combase $0.0008, uiautomationcore $0.0022.
Total about $0.85 of the $15 budget.

## Translation bugs found and fixed (by reading the Rust against the C)

- mscoree vtable fixup thunks (`corruntimehost.c`, `#include "pshpack1.h"`): the Rust kept only
  the x86_64 struct, not packed, with an empty template. Hand-ported all three `#if` arms with
  size asserts (26 / 132 bytes).
- mscoree FixupVTableEntry tested `COR_VTABLE_64BIT && COR_VTABLE_32BIT` across the two `#if`
  arms, so no image was ever fixed up. ReallyFixupVTable emptied the x86_64 arm. Both now use
  `cfg(target_arch)`.
- mscoree `libmono2_arch_dll`: only the `#else` arm survived. Per-arch statics now.
- atl AtlRegisterClassCategoriesHelper: `WCHAR reg_path[256] = L"CLSID\\"` was left zeroed, so
  unregistering deleted `{clsid}\..` at the HKCR root. The audit had flagged it ("UNSEALED WIDE
  LITERAL ... sized array initializer").
- atl AtlModuleInit: `case sizeof(_ATL_MODULEW)` was baked as the literals 176/240/248.
- combase rpc.c: the `RPCSS_CALL_START/END` macro pair came back as a bare `RPCSS_CALL_END`
  token with the `__TRY/__EXCEPT(rpc_filter)` dropped, so an RPC raise would kill the caller.
  Hand-ported as `rpcss_call`, a guard over ntdll's `RtlSehTryExcept` (ntdll_sys::seh).
- mscoree DllRegisterServer: `__wine_register_resources` is `#define`d to
  `__wine_register_resources_new` and declared `__cdecl` (rpcproxy.h under
  `USE_NEW_WINE_REGISTER_RESOURCES`). The Rust declared it `extern "system"`, so the i386 link
  looked for `___wine_register_resources_new@0` and failed. Now `extern "C"`.
- combase usrmarshal.c: the `IMPL_WIREM_HANDLE` thunks (24 functions) and CLIPFORMAT_UserSize
  were never translated (file-scope macro invocations); hand-written.

## Tool fixes on this branch

- call_seal: a function-pointer declarator's return type (`UINT (WINAPI *p)(..)`) was sealed as
  a callee. The model put the token in the fn type and in the transmute, so every reply failed
  "not exactly once". This cost mscoree three TUs on the first pass.
- table_audit: per-arch `#ifdef __i386__ / #elif / #else` tables are alternatives (each arm
  must match a Rust cfg variant), not a crash, and arch macros are undecidable rather than dead.
- integrate drops `pub use E::*;` when `E` is a local integer type alias (the Rust-enum idiom
  on a lowered C enum). The failed glob (E0432) hid every unresolved name in mscoree's
  config.rs (27 errors reported, 447 behind them), so `port macros` lowered nothing.
- port.require_built accepts `add_subdirectory(X EXCLUDE_FROM_ALL)`.
- gen_driver_types.sh combase arms: USE_COM_CONTEXT_DEF, the generated irpcss.h include dir,
  irot.h for rpc.c's island, and the generated objidlbase.h (IMultiQI, IClientSecurity,
  IServerSecurity, IGlobalOptions, IComThreadingInfo, IPSFactoryBuffer, IRpcProxyBuffer), which
  derive missed because objidl.h reaches it only by include.

## Owed

- combase: translated, unbuilt by owner decision. Grading needs the COM-split decision
  (`Ole32DllGetClassObject` / `DestroyRunningObjectTable`); see upstream-sync-merge-decisions.md
  row 9.
- uiautomationcore: the same (it imports combase).
