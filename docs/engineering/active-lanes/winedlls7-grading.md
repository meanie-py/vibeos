# winedlls7: combase / uiautomationcore / mscoree / atl port + cohab-flip grading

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

## RESUME HERE

- atl and mscoree: ported, cargo-check clean on all 3 targets, flipped (commit 5026d7c0d59).
  `chain.sh i386 amd64 arm64` (staging) builds, smokes and grades the six payloads, strictly
  one arch after another; its log is `runs.txt`. Next: read `rvc.py` tables per arch.
- combase / uiautomationcore: translated; crates still converging to cargo-check clean
  (`round.sh <stem> <log>` = macros, integrate, resolve, crate-repair x3, resolve, check).
- Hand fixes are banked (`port hand`): atl per function, mscoree as whole modules
  (`corruntimehost.rs:*` etc.), so a `port replay` keeps them.

## Spend (Haiku 5.5)

From the `translate: N TU(s), $X` lines. Floors are the Haiku `estimate`; real cost runs
higher because translate re-sends context per function.

| module | floor (estimate) | cap | pass 1 (off + on) | re-buy / resume | total |
|---|---|---|---|---|---|
| atl | $0.03 | $1.00 | $0.0667 + $0.0200 | - | $0.087 |
| mscoree | $0.05 | $1.50 + $1.00 | $0.1312 + $0.0496 | $0.0300 (3 TUs, after the call_seal fix) | $0.211 |
| combase | $0.08 | $3.00 | $0.2432 + $0.0275 | $0 (rpc.c reassembled) | $0.271 |
| uiautomationcore | $0.08 | $3.00 | $0.2716 + $0.0100 | - | $0.282 |

Plus `port macros` purchases: mscoree $0.0005. Total about $0.85 of the $15 budget.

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
