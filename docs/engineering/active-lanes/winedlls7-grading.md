# winedlls7: combase / uiautomationcore / mscoree / atl port + cohab-flip grading

> **Status 2026-12-20:** mscoree and atl are ported, graded and on master (`6aabad10f58`,
> 2026-12-18). combase and uiautomationcore are parked, not built, by owner decision.
>
> **Owner:** conformance-ratchet (its quest doc lists winedlls7 among its porting lanes).
>
> **Next:** re-grade mscoree after `38d8808da0e`, and mscoree/atl on amd64 and arm64 after the
> merge. The fusion subtest crash needs a re-run: `f5e52f812b4` (GetCORVersion is stdcall) landed
> after it.
>
> **Done when:** those runs match the C, and the COM split is decided
> (upstream-sync-merge-decisions.md row 9).

## RESUME HERE (2026-12-12)

**All four crates cargo-check clean on i386/amd64/arm64** (3f40fa50cfe). combase and
uiautomationcore stay parked: no cargo cell, not in the image (owner decision, see Scope).
`winedlls7-crates` was merged (290c8cc2bf8), its worktree removed and the branch deleted. Then
origin/master was merged (dd1a43c189f), and `fix_silent_unimpl.py` ran over the 4 preludes
(cc1625b113c).

- **Re-grade after the master merge (i386):** mscoree and atl are still identical, Rust vs C:
  mscoree 3/3 (run 20261212-040614-bDsbFr vs -041536-IpzJ2f) and atl 3/3 (-042508-xFM4On vs
  -043525-pIxKqv). Records: staging `winedlls7-grades/runs-1212/`.
- **Fusion after the merge:** master's `fusionwinetest` now ships fex's Rust fusion too, and its
  `fusion` subtest crashes on i386 (c0000005, EIP 0x12f0e1 on the stack, run
  20261212-044950-wYoPO2). **The crash follows the Rust fusion, not mscoree:** `fusionmscoreec`
  (C mscoree, same Rust fusion, run 20261212-154254-D859Kq) crashes at the same EIP, and all 4
  subtests are identical between the two (asmname 1025/0, asmenum 14/0 with 1 skip, asmcache
  2/1, fusion crashed). fex's lane owns it. `fusionwinetestc` (C fusion) hit BUILD_TIMEOUT on
  the starved host and has not run.
- **Plain build + smoke on the merged tip (cc1625b113c), all 3 arches:** i386 WARN (run
  20261212-155348-L5k2La), arm64 WARN (20261212-095106-rhkg2N), amd64 WARN
  (20261212-211341-cBNw28; the build took 316m on the starved host). WARN is only the
  warm-build note.
- **Full `check` on that tip** (20261212-211608-1Aq00l) found 24 new findings in 11 rules.
  Fixed in 38d8808da0e: six real translation bugs (mscoree parse_override_entry's inverted
  `!_strnicmp`; uia `uia_condition_clone` with every ConditionType label lowered to `1`;
  uia `!ref_ == 0` in uia_element_array_Release; two uia `goto exit` that fell through into
  a memcpy; combase stub_manager_delete's dead page-fault handler, now a real
  `page_fault_catch`). Three rule false positives fixed in the rules (pack_drift's
  arch-conditional twins, shadowed_c_define's `#ifndef` defaults, cmake_linked_modules'
  EXCLUDE_FROM_ALL targets). Two cross-crate const pairs were baselined. The 11 rules re-ran
  green (20261212-231016-Ef7Ep6). `check-tooling` is OK on fbcb20ee2ca
  (20261213-001525-S7Okws). The uia ConditionType bug was in the "clean" crates all
  along: `port check` only began counting unreachable arms with master's ef6cfa2d503.
- **OWED:** rebuild + smoke + re-grade the mscoree change in 38d8808da0e (override parsing,
  not on the boot path); mscoree/atl post-merge re-grade on amd64/arm64 (5h builds);
  `fusionwinetestc` (C fusion) never ran; fex's Rust fusion `fusion` subtest crash (fex's
  lane); combase/uia grading needs the COM-split decision (merge-decisions row 9).

### Before the merge (2026-12-10): full grading on all 3 arches

| arch | mscoree (debugging / metahost / mscoree) | atl (atl_ax / module / registrar) | fusion (asmcache / asmenum / asmname / fusion) | Rust = C |
|---|---|---|---|---|
| i386 | 5 / 58 / 67 pass, 0 fail (run 20261210-111810-iwkXCX vs -112718-zbFmOU) | 12 / 550 / 31, 0 fail (-113810-iVKv4F vs -114444-3kqomP) | 1+1F / 14 (1 skip) / 1025 / 17 (-114840-Hv2RlI vs -115727-Qoj0TA) | 10/10 subtests identical |
| amd64 | same (-140557-2VQ0d6 vs -141535-XusnQr) | same (-142439-qbFvsK vs -143158-G6r9AH) | same as i386 (-144037-uf9GJy vs -145139-CehxQl) | 10/10 identical |
| arm64 | same (-175727-KhsQgD vs -180307-Zi8hF8) | same (-181507-nqSook vs -182835-6aVysV) | 185+10F / 78 / 1025 / 17 (-183919-9mgKsH vs -184657-jqjty5) | 10/10 identical |

Fusion uses the C fusion (no Rust fusion on this branch). x86 matches fex's amd64 baseline exactly.
On arm64, asmcache and asmenum get further (more checks run) under BOTH builds, so that is not a
Rust effect. asmcache's failures are the known pre-existing ones.

- uia tables: the 4 tables the audit could not verify were checked by `tblcmp.py`
  (175/36/34/41 entries, 0 differ, mutation-tested). uia_provider's wcscmp polarity is correct.
- Hand fixes are banked (`port hand`): atl per function; mscoree, combase and uiautomationcore
  as whole modules, so a `port replay` keeps them.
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
- Tool: `port macros` and `port resolve` hand a name back and forth. When resolve's
  tree-consensus block owns `S_OK`, macros drops it from its own block. Resolve then rebuilds its
  block without the name (it is no longer unresolved there), so the crate loses it for one round:
  combase went 137 -> 663 errors, and another round restored it. Neither block should give up a
  name the other has just dropped.
- Tool: the SDK-macro lowering casts `IsEqualIID`'s arguments `(p as _)`, which fails on a
  `&GUID` argument. Call sites here pass `&raw const` instead; the lowering should cast through
  `*const GUID`.
- Tool: profile_derive puts a TU's pre-include `#define` after the headers in the merged wrapper
  (fixed here only by the gen_driver_types hand block).
