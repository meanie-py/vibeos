# C++ apps → Rust via `port cppapp` (lane `cpp-cluster`)

> **Status 2026-12-20:** the queue is nearly empty. usbhub3 (`70e570213cf`), portcls
> (`156235aab8d`), drmk (`2a2036e1120`), browseui + shellfind (`0c2d5b6aaf0`), shdocvw's sublib
> (`77ea90b5b6d`) and framedyn (`31a329b4fcd`) are Rust on master. The "State at pause" section
> below is history.
>
> **Owner:** lane `cpp-cluster`.
>
> **Next:** "Owed" below. Nothing left in the queue is compiled: telnet's CMakeLists returns early
> under llvm-mingw, and ksproxy and idndl are commented out of CMake. Branch `cpp-cluster` holds
> one unmerged commit, `a3e67d30481` (50 cdrom constants): check which still apply to master, then
> land or drop it.
>
> **Done when:** that commit is settled, and "Owed" is empty or moved to the roadmap.

Worktree `vibeos-cpp-cluster`, branch `cpp-cluster`. Translator: Haiku 5.5 (`-m haiku`).
Tool reference: `rustconv-pipeline.md` § "`port cppapp`". Per-module results:
`rust-port-status.md` (rows for sndrec32, the CTF cluster, certutil, certmgr, drwtsn32,
mmc_new, …). This doc holds only what is NOT recorded there: the recipe, the queue, the
next design, and what is owed.

## State at pause (2026-10-12)

- Last landing: batch 4 (certutil, certmgr, drwtsn32, mmc_new) as master `035be072c956`.
  Lane tip `a8d8da8df97`, tree clean, master 42 commits ahead (merge before resuming).
- Batch 4 spend ≈ $0.45. Runtime: appstorm PASS ×3 arches for certmgr/drwtsn32/mmc_new;
  modrun `certutil.yaml` 11 cases identical to the C oracle ×3.
- Nothing in flight. No paid run interrupted.

## Recipe (per app)

Run from the worktree with `PYTHONPATH=$W/tools/rustconv`:

```
port derive <dir>; port scaffold <dir>; port island <stem>; port cppapp <stem>; port integrate <stem>
port translate <stem> -m haiku --cost-cap <$>
port headers   <stem> -m haiku --cost-cap <$>     # paid; needs -m/--cost-cap
port integrate <stem>; port macros <stem>; port integrate <stem>; port resolve <stem>
crate-repair <stem>-rust --arches i386 amd64 arm64
```

- **`resolve` and `macros` must run AFTER translate.** Before it, the prelude facts and
  externs come out empty, and an integrator will hand-write externs (certutil: 76 → 5 errors
  once re-run in the right order).
- `scaffold` is not idempotent; resume a failed prep from the failing stage, not from the top.
- Resume-cache refusals ("already has purchased output which did not replay") after a
  contract/lowering change: re-buy just those names with `port translate --rebuy-fn <names…>`
  (certmgr: 4 bodies, < $0.01). Loop until the log has no new refusals.
- Then flip CMake (`flip_cmake` drops `cppstl` for C++ modules), add an appstorm entry
  (`tools/payloads/appstorm/appstorm.c`) and, for a console tool, a modrun suite + C oracle.
- Owed (AGENTS.md "a wrapper script is a bug report"): the above order lived in a scratch
  `prep3.sh` and a `rebuy.sh` loop. Fold both into the tool — a `port prep <dir>` that runs
  the stages in the right order and resumes, and `--rebuy-refused` on `port translate`.

## Integration by subagents

Integration (driving `cargo check` to 0 on all three targets, $0) parallelizes; translation
and all shared-file edits stay central. The brief that worked (Sonnet; mmc_new) — key rules:

- Only edit `sdk/lib/rust/<stem>-rust/` and `~/vibeos-rust-staging/port/<stem>/hand/`; no
  paid commands (`port translate`, `port fix`, `replay --fix-cap` > 0); no git, ninja,
  vibeos-cli, qemu. Proposed tool/shared-crate fixes go in the report as diffs.
- Bank each hand-edited function: `port hand <stem> <file>.rs:Class::Method` (a method),
  `<file>.rs:Name` (free fn), `<file>.rs:+Item` (new item). Banking a method under its
  synthetic `Class__Method` name re-applies it as an orphan `fn(&mut self)` outside any impl.
  `port hand --drop <stem> <spec>` removes a bad entry.
- Prove banks with `port replay <stem>` (mmc_new: ~27 min) then crate-repair → 0 errors.
- **Never wait with `pgrep -f <pattern>` when the pattern is in your own command line** — it
  matches itself forever (an integrator lost 3 hours to this). Run long stages in the
  foreground with a long timeout.

## SEH quest: dead `__except` handlers (from 2026-11-06)

**RESUME (2026-12-08, landed since):** portcls LANDED (master `156235aab8d`). usbhub3 LANDED too
(`70e570213cf`): 0 rustc errors x3, links x3, DriverEntry's serial section identical to the
C on all three smokes (rust-port-status's usbhub3 row); OWED past DriverEntry to "first UCX
client". Same branch: cdrom/ucx01000's 30 const-vs-clang rows, the data-port DEVPROPKEY fix.
The C tail that was next (cdrom, bootvid+framebuf, cdfs, pcix, drmk, uniata, acpi) has no live C
left in CMake (drmk `2a2036e1120`); pcix keeps a varargs shim. Owed, tools (not re-checked):
kmdf-sys enumerator fact-seal gap; the cpp assembler hoists fn attributes onto unions; the
resolver counts a method `fn X` as X's definition (usbhub3's DeviceConnected alias);
typed_returns cannot restore `return Status` from a bare `return;`; sdk_macros `?:` arms of
different types; one shared ntddmmc Feature*/Profile* definition for cdrom (three files had
three wrong FeatureDefectManagement values); a lint against the recalled amd64
KUSER_SHARED_DATA address (usbhub3 and portcls both inlined it); pcix's empty-TU IndexError;
resolve's false PcNewResourceList warning; drop stash "cpp-cluster: usbhub3 crate-repair
pass-1 output" (by tag).

**Earlier RESUME HERE (2026-12-06, parked for the weekly limit):** portcls is FLIPPED, committed on
`cpp-cluster` @ `011d4cb3335` (tree clean); portcls-rust is 0 errors x3 (`port check`), ~$0.80
total. Media do NOT link yet: every GUID `port data` emitted for guid.cpp (`portcls/guid/*.rs`,
`#[no_mangle] pub static mut`) is UNDEFINED at the cargo cell's ld.lld on all 3 arches
(IID_IDmaChannel, CLSID_Port*, __uuid__KS*, ...), though cargo build is clean. ndis/ucx01000 use
the same shape and link, so diff portcls-cargo's link (LTO / what pulls guid's CGU) against
ucx01000-cargo first. Then: build x3 -> `vibeos-cli gate` -> AC97 modrun (dsound) + hdaprobe ->
rust-port-status row -> land. Owed: resolve's false "PcNewResourceList will not link" (defined in
resource_factory.rs); field-manual entries for this session's classes. C tail survey (all $0):
pcix/cdfs/cdrom/bootvid have small C residue; uniata+framebuf already flipped; acpi is one shim;
drmk needs a new crate + cppapp (1 .cpp). Then usbhub3 ("translate, mark untested").

**Earlier RESUME HERE (2026-12-04):** shlwapi's C++ tail is FLIPPED and graded (rust-port-status's
shlwapi row): identical to the pre-flip C on all three arches. Two generator bugs found by it,
both now static checks (`scan_cpp_vtbl_ahead_of_com`, `scan_variant_scalar_as_ptr`, baselines
empty). ntobjshex regenerated with the fixed layout ($0). Next, in order:
- msctf (CLangBarMgr) and msctfime (CicBridge, CFnDocFeed): `port cppapp` now refuses both
  ("base ITfSysHookSink looks like a COM interface, but the island lays out no ...Vtbl"), so
  each needs `port derive` + `port island` first. Their shipped layout puts `__vtbl` ahead of a
  base the island never lays out as COM, which is why the lint cannot see them: same bug,
  unflagged. Then runtime-check each against its oracle.
- ntobjshex: run the modrun `ntobjshex` suite (`MODRUN_SUITES=ntobjshex`) on the relaid crate.
- devmgr (14 .cpp): no existing output anywhere. `port derive` → estimate; Haiku, <=$1.50
  estimate / $5 cap, all three seal flags (control-plane's pre-approval, 2026-12-03).
- Owed, tooling: arm64's `--apitests` corpus does not build (11 targets: msvcrt _isnan/
  fpcontrol/rand_s, ntdll NtContinue/NtCreateThread/RtlFls/RtlInitializeContext/
  UserModeException, ucrtbase call_setjmp/get_sp, umkm SystemCall/XStateConfig); a named
  apitest selector (`--apitests shlwapi`, like `--winetests`) would make one suite gradeable
  without the rest. The oracle rename cannot reach a LoadLibrary-by-name test.
- Owed from 2026-12-03, still open: `scan_dropped_prints` cannot see cppapp crates; cppapp
  should pre-evaluate `#if` blocks the TU's defines settle (next module, not retroactively).
- Spend this session: $0.

**Earlier RESUME HERE (2026-12-03):** shlwapi's C++ tail COMPILES, not yet flipped. Both crates
(`shlwapi_autocomp-rust`, `shlwapi_shims-rust`) are workspace members at 0 `cargo check` errors
on i386, amd64 and arm64, and a $0 `port replay` of each reproduces the crate byte for byte (27
hand items banked). Next:
- Flip: drop the .cpp files from `shlwapi_shims`/`shlwapi_autocomp` and add both crates to
  shlwapi-cargo's `BODY_CRATES`, then grade with Wine's shlwapi suite (`shlwapiwinetest` vs
  `shlwapiwinetestc`) on all three arches before landing the flip.
- What the repair found, all fixed: the five property-bag factories wrapped `new X` with
  `CComPtr::from_raw` (no AddRef; each returned a freed object -- `cpp_app.ccomptr_new_addrefs`
  now rewrites it on every assemble); the model dropped every ERR (22 propbag, 9 autocomp) and
  every `#if (_WIN32_WINNT < _WIN32_WINNT_VISTA)` block, which is LIVE at shlwapi's 0x502
  (CMemPropertyBag's E_ACCESSDENIED mode checks, CBasePropertyBag's IPropertyBag2 QI).
  atlclasses-rust gained `CComVariant` (feature `variant`) and CSimpleMap's TEqual parameter.
- Owed, tooling (both found here, neither fixed yet):
  - `scan_dropped_prints` cannot see a cppapp crate: it compares against the C transcript a
    plain-C port carries in the .rs, and cppapp output has none. Every C++ port so far is
    unscanned; the counts above came from a by-hand grep of `ERR(`/`FIXME(` per .cpp.
  - cppapp hands the model `#if` blocks the TU's own defines settle (shlwapi: 0x502). The
    lowering should pre-evaluate them with the TU's compile command, as `port macros` does for
    C. That changes the prompt text, so it re-bills banked bodies: do it for the NEXT module,
    not retroactively.
- Spend: none this session. The tail cost $0.17 (Haiku, 2026-11-29).

**Earlier RESUME HERE (2026-11-29):**
- **netcfgx upstream re-port: LANDED** (b33f2a2c997, batch 211, gate 20261129-035612-1fnpOF OK). tcpipconf_notify.c re-translated
  (owner-approved, Haiku 5.5, $0.22), the other four drifted TUs hand-ported, island
  regenerated (now also from netcfgn_undoc.h). rust-port-status's netcfgx row has the detail.
  The 88 ERR/FIXME prints the 2026-08 flip dropped (installer/netinstall/propertypage) are
  restored. Lesson for the next print restore: pairing C error exits with Rust exits by
  position or by guard shape misplaces prints wherever the Rust inlined a `goto` cleanup tail,
  so check every insertion against the C by its ENCLOSING guard before trusting it.
- **dhcpcsvc ApiCriticalSection deadlock: recurred 2026-11-28 with the network ON** (rpi-bringup
  20261128-213554-c48sVt, owner tid 0xAC through 19 timeouts). The diagnostic is on master
  (11374ae095b as 25cee70023c): a waiter stalled 30s prints "DHCPCSVC: ApiLock stalled ... held by tid
  ... since <file:line> ... activity <fnptr>", and rtl-sync's Deadlock line names the process.
  It fired 2026-11-29 (20261129-034342-HtA1dL). The holder is the dispatch thread in the
  send_discover timeout, blocked in sendto. netstack goes silent from that point, so the
  likely cause is netstack's tditrans worker, not dhcpcsvc (roadmap entry has the evidence;
  handed to rpi-bringup). FIXED by rpi-bringup in netstack (getsockname answered inline;
  on master since 52663edb906): 0 of 8 Chrome boots since. The ApiLock diagnostic stays as
  the tripwire. Nothing owed here.
- **rustconv now translates fully cargo-linked Win32 modules** (11374ae095b): the CMake owner
  falls back to the commented source list, and the macro/c2rust stages synthesize a compile
  command (`_derived_cargo_user_entry`). `assembler.refresh_c_transcript` re-points a hand
  re-port's C transcript at the C it now ports.

**Earlier RESUME HERE (2026-11-22, Sunday wind-down):** nothing in flight; everything below is on
master (last: 721fb70af35). `scan_dead_seh_handlers` is at 0 with an empty baseline.

- **Waiting on the owner's decision: netcfgx alternate configuration.** Upstream rewrote
  `dll/win32/netcfgx/tcpipconf_notify.c` by ~3,200 diff lines since our translation (the
  alternate TCP/IP dialog 7139e57ff89, `ITcpipProperties` c04c092a3e6/afbc9224052, the
  DhcpFallbackRefreshParams call b2e9439a538); the C on disk is current upstream. Options put
  to the owner: re-translate the file on Haiku 5.5 (`rustconv estimate`: $0.02 sync floor,
  ~$0.10 at 5x) and carry the existing 7,129-line translation's hand fixes across, or hand-port
  the changed functions. A re-buy of a translated file needs explicit approval; none given yet.
  Taken over from upstream-sync by agreement (2026-11-22); its dhcpcsvc half is done.
- **Watching: dhcpcsvc ApiCriticalSection deadlock** (rpi-bringup's registry entry, --no-net
  chrome boots, 20261122-110401-oILhqO / 080847-vtJV0Y). Did not reproduce 3/3 after the
  dhcpcsvc re-port (20261122-145506-oOy0eZ); root cause never identified. Evidence so far:
  SendARP is not the blocker (netstack answers 0x0012003c at once); the last dhcpcsvc activity
  before the hang was a SEND_DATAGRAM to :67. If it recurs, rtl-sync now prints
  "Deadlock: 0x... (owner thread 0x..., waiter thread 0x...)" before each c0000194 -- start
  from the owner tid. rpi-bringup will send the run dir.
- **Done 2026-11-21/22:** the last 57 dead SEH rows (user32 + scattered DLLs) and three
  dead_seh lint fixes; winspool GetMonitorUI restored; DbgPrint's DBG_PRINTEXCEPTION_C raise;
  OutputDebugStringA's bypass dropped; shell32 iconcache prints; FAILED_UNEXPECTEDLY!'s trace;
  the dhcpcsvc upstream re-port (+ ipconfig's 64-bit PnP-event pointer); the CS deadlock print.
  Reusable recipe from the user32 pass: wrapping a `// _SEH2_TRY { ... } // _SEH2_EXCEPT` block
  is mechanical (closure over the block, uninitialised outer `let`s initialised first, handler
  statements on `.is_err()`); it was a throwaway script, not worth a tool now the count is 0.

- **Gate used per batch:** check, check-tooling, `lint --rules rust_ub_deny` ×3, sehprobe ×3,
  vehprobe ×3 and plain smoke ×3. The sehprobe and vehprobe VERDICT lines are in the
  payload's own serial log, not full.log.
- **dhcpcsvc upstream re-port (landed 2026-11-22, 721fb70af35):** the ~20 upstream dhcpcsvc commits since the
  2026-07-18 translation. Upstream's dhcpcsvc.idl/spec/rosdhcp.h/dhcpcsdk.h are restored
  (842b5458588 had rolled them back to fit the old Rust); the island is regenerated (now also
  from dhcpcapi.h); Server_EnableDhcp / AcquireParametersByBroadcast / FallbackRefreshParams /
  RequestParams and the client DhcpRequestParams, NotifyConfigChangeEx, HandlePnPEvent
  (SetBinaryClassId), Register/DeRegisterParamChange, UndoRequestParams are ported; dhclient
  and adapter gain alternate configuration, AddressType and the option checks. Divergences
  from the C are commented at each site (RPC-supplied option ids bounded, vendor-option walk
  bounded, leaks on allocation failure, the client calling Server_EnableDhcp directly).

## Shell extensions (from 2026-10-17)

**RESUME HERE (2026-11-01):** mmcshext, sendmail, mydocs, acppage, cabview, stobject,
fontext, ntobjshex, netshell and zipfldr are flipped on `atl_rust::dll`, each with a modrun suite
against its C, and all on master; `port replay <stem>` rebuilds each at $0. The shell-extension
queue is DONE. Landing is a merge request to the integrator (`merge-integrator` at last
contact; find it by role). New linters are Rust rules in `tools/vibeos-lint`. Run `check` after
a gate's builds, not beside them.

Closed 2026-11-01: zipfldr's extract/create/delete now run in modrun (a probe thread answers
the wizard and the confirm box), which found the C leaking every SendTo `CZipCreator` (the
Rust frees it, declared divergence). ntobjshex's GetIconLocation "fault in the C too" was the
probe calling through mingw's IUnknown-less C vtable (`scan_mingw_c_vtable`). netshell's 0
connections is the guest's NIC having no Net-class driver and a non-GUID adapter name; filed
in the roadmap registry for netstack, not this lane's to fix.

acppage's regen drift, owed since 2026-10-19, closed 2026-11-01 at $0: with today's
cppapp the bought contracts match again (the drift was the WCHAR* table bug, since fixed), and
`port replay acppage` takes every banked body. The regen brings its glue up to the generator:
`Create()` re-points `m_psp.lParam`, the titled page init, the rendered `g_AllowedExtensions`.
Its whole-module hand bank kept putting a model-written copy of that table back after
integrate dropped it; `apply_hand` now drops rendered duplicates too. The stash
"cpp-cluster: acppage cppapp regen drift" is superseded and can be dropped.

stobject's review found three pipeline bugs, all fixed at the root: an invented GUID
(`DECLARING_HEADER_ADDED` + `scan_guid_values`, which also caught acpi's and iomgr's), a
file-static helper merged across TUs (per-file names), and `STDAPI_` hiding stdcall
(`_spell_stdcall`). Also: `CStringW::from_ansi`/`CStringA::from_ptr` now load a resource ID.

Owed (tracked, not done):
- **Island header promotion for FUNCTIONS.** `port resolve` supplies a missing function from
  tree consensus; cabview's commctrl.h `DPA_DestroyCallback`, declared by nobody in the tree,
  was hand-declared. Promotion is GUID-only now because promoting for functions pulled in
  winreg.h/objbase.h/mmsystem.h for names resolve already handles.
- Function-local enums are now lowered to `const int` before translation (cabview's case).
- Closed 2026-11-22: `FAILED_UNEXPECTEDLY!` prints the C's "Unexpected failure (expr)=hr" trace
  (shellutils.h selects it with `#if 1`, so it ships); one port in win32macros-rust, with
  shell32's and menuband's copies delegating to it. stobject's dropped prints were already back.

## rapps (FLIPPED 2026-10-15)

Tooling done for it (pipeline doc § `port cppapp`): per-instantiation class templates, the
rosctrls.h controls modeled as external classes (only reached methods are translated), ATL
COM objects over `atl_rust::com`, and the window glue for a hand-written
`ProcessWindowMessage`/`GetWndClassInfo`, CRTP through a template, `CWindowImpl<T, TBase>`
and window traits. Translation: 607 functions, $0.58. Five were rejected and are to be
hand-written: cabinet's `FNCLOSE(fnFileClose)` (an FDI macro that names the function), loaddlg's
`CDowloadingAppsListView::AddRow`, and misc's `RegKeyHasValues`, `IsSameRegKey` (a
function-local struct with a constructor) and `GuessInstallerType`.

2026-10-15: the crate is at 0 `cargo check` errors on all three arches. Two Sonnet
integrators split the 25 units (UI / the rest); everything they edited is banked in
`~/vibeos-rust-staging/port/rapps/hand/` (~150 entries), so `port replay rapps` puts it back.
Total spend so far ~$0.71. Fidelity fixes they found beyond type errors: a `!(x & F) != 0`
precedence bug, `GetWndClassInfo` statics rebuilt per call (re-registering the class), and
the GDI+ screenshot math done in double as the C++ does.

2026-10-15, flipped: appstorm opens "ReactOS Applications Manager" on all three arches
(i386 9.0 s, amd64 8.2 s, arm64 47.6 s). `port replay rapps` rebuilds it at $0 from the bank
plus ~155 hand entries. Total spend ~$0.73. Bring-up found six generator bugs, each now a
tool fix with a test: member objects not default-constructed, Drop dispatching through the
derived vtables, `return this;` as a secondary base, `delete member;` dropping its operand's
edits, qualified base calls going virtual (infinite recursion), and a `char*` cast to a
CStringA object. `check` then flagged three more in the shipped Rust: two `!BOOL != 0`
(CWindow::DestroyWindow always FALSE; RemoveSelectedAppFromRegistry always bailing) and an
array passed by value into variadic ConPrintf (`rapps /?`). Bring-up method that worked:
`llvm-symbolizer-18 --obj=<exe> <RIP>` on the serial dump, then `atl_rust::win::trace` probes.

## browseui + shellfind + shdocvw C++ (branch `browseui-cpp`, prepared 2026-12-13, $0)

Three stems, one per OBJECT target (the shlwapi_autocomp pattern), all `--usermode`:
`browseui` (target `browseui_shims`, 26 .cpp + dllinstall.c), `shellfind` (target
`shellfind`), `shdocvw_sublib` (target `shdocvw_sublib`; its own crate so it never touches
iedlls's `shdocvw-rust`, which ports the two .c files). derive/scaffold/island done for all
three; `port cppapp` done only for shdocvw_sublib (233 fns to buy, 41 at $0).

- **Blocker, browseui + shellfind: ATL connection points.** `IConnectionPointContainerImpl<T>`
  and `IConnectionPointImpl<T, const IID*, CComDynamicUnkArray>` (CShellBrowser via
  newatlinterfaces.h's `MyIConnectionPointImpl`, CFindFolder) have no atl_rust layout: cppapp
  refuses shellfind ("external template base ... has no Rust layout") and cpp_model refuses
  browseui first (a `&DIID_X` template argument is "neither a type nor a value"). Owed: an
  `atl_rust::com` connection-point port (container + point + the dynamic sink array) that
  cppapp lays out as an external base, and cpp_model taking a declaration template argument.
  Both are $0; then `port cppapp browseui` / `shellfind` and the dry-runs.
- **shellbars: reuse, do not re-buy.** browseui's TUs hold no shellbars bodies (precomp.h
  only includes the headers); its object map names CBandSite/CBandSiteMenu/CISFBand, and
  shellbrowser calls `CBaseBar_CreateInstance` and `SHEnumClassesOfCategories`. shellbars-rust
  exports all five (`RSHELL_*_CreateInstance`, unmangled `CBaseBar_CreateInstance`, the
  stdcall `SHEnumClassesOfCategories`), loads resources via `GetModuleHandleW(L"browseui.dll")`
  and window instances via `__ImageBase`, so it is module-agnostic: link it into browseui-cargo
  as `engine:shellbars_rust` (rshell's recipe) and route those three object-map rows to the
  exports through thin creators (BandSiteMenu/ISFBand are NOT_AGGREGATABLE: refuse an outer).
  Owed, tooling: cppapp has no "class implemented by another crate" row for an object map; it
  will render `creator::<CBandSite>` for a class with no bodies here. Same for CSearchBar /
  CFindFolder (shellfind-rust must export creators). Owed, runtime: atl_rust's module lock
  count is per staticlib, so browseui's DllCanUnloadNow will not see live shellbars objects
  (menuband's `MenuBandRustModuleLock` pattern fixes it).
- **shdocvw_sublib: DONE, flipped (2026-12-13, $0.26 Haiku).** `port check` 0/0/0 on
  i386/amd64/arm64; no UNVERIFIED CONSTANTS. Hand-fixed and banked as whole-module banks
  (`port hand shdocvw_sublib <unit>.rs:*`) for CFavBand, CExplorerBand, CNSCBand, mrulist,
  objects, utility, shdocvw_h. Paid responses are parked in
  `~/vibeos-rust-staging/port/shdocvw_sublib/responses`. Needs the coordinator's build + smoke.
- **shdocvw has two body crates.** `port flip` now flips a sublib of a cargo cell
  (`_hosting_cell`: an OBJECT library the cell's `EXTRA_DEPENDS` names): the TUs leave the
  sublib list, add_cargo_module gains `BODY_CRATES shdocvw_sublib-rust`, and shdocvw-cargo's
  build.rs links the crate with `.rust_lib(..)` (reactos-link's sibling body, already used by
  ntdll/cscript/psapi; both land in the `body` slot) and moves `"body"` ahead of the imports.
  `.rust_staticlib` stays free for the module's own port. shdocvw.h's `SHDOCVW_refCount` and
  `instance` are `extern` in shdocvw_sublib-rust: shdocvw_main defines them.
  **After iedlls lands** (its `BODY_CRATE shdocvw-rust`, `.rust_staticlib("shdocvw-rust")`,
  shims reduced to `rust_cohab_stub.c`): resolve the CMakeLists by keeping BOTH lines
  (`BODY_CRATE shdocvw-rust` and `BODY_CRATES shdocvw_sublib-rust`) and iedlls's shims list;
  resolve build.rs by keeping iedlls's `.rust_staticlib("shdocvw-rust")` + shims line and this
  branch's `.rust_lib("shdocvw_sublib-rust", &[], true)` + sublib stub line. Both link orders
  already put `"body"` right after `engine:wine`. Each crate defines `rust_eh_personality`
  and a panic handler, as ntdll-rust + smss-csrss-rust do (the cell links with
  --allow-multiple-definition); no other `#[no_mangle]` name is shared.
- **Phase 2: DONE (2026-12-13, $0).** `atl_rust::connpt` (CComDynamicUnkArray,
  IConnectionPointImpl, the container over a connection map, the two CComEnums, AtlAdvise /
  AtlUnadvise, and `cp_advise_dispatch` = MyIConnectionPointImpl::Advise). cppapp: the
  container base is the IConnectionPointContainer vptr, each point base atl_rust's
  `IConnectionPointImpl`, with one vtable per base (slots thunk into connpt; AddRef/Release/
  GetConnectionPointContainer are the object's); BEGIN_CONNECTION_POINT_MAP renders as
  `<T>__CONNMAP` offsets; `fold_connpt_templates` takes MyIConnectionPointImpl as a registered
  external base (refusing any other module template over IConnectionPointImpl, or one with
  more than Advise); `Base<..>::m_vec` keeps only the path (cpp_lower.drop_base_qualifiers),
  and base_path prefers a base NAMED `to` over a flat interface base before it.
  Cross-crate object map: `port cppapp <host> --extern-class C=SYMBOL@CRATE` drops the
  classes and functions of C's header directory from the host model, renders the row
  through the crate's exported creator (arity read from its source: a `(riid, ppv)` export
  gets CComFailCreator's outer-unknown refusal host-side), the UpdateRegistry from C's
  DECLARE_REGISTRY_RESOURCEID, and `ShellObjectCreator<C>(riid, ppv)` in a host body as
  `C__extern_creator(NULL, riid, ppv)`. `port cppapp <guest> --export-creator C` exports
  `C_CreatorClass_CreateInstance`. Module lock: atl_rust feature `guest-module-lock`
  forwards module_lock/unlock/count to the host's `atl_rust::export_module_lock!()` pair
  (rendered in a host with extern classes; hand-added to rshell-rust, whose shellbars-rust
  guest now counts there).
- **Phase 3: DONE (flipped in `0c2d5b6aaf0`, merged 2026-12-18 in `10cd1293ddc`). As of 12-13:** Bought (Haiku, ledgers in
  ~/vibeos-rust-staging/port/<stem>/state.json): shellfind $0.17 (121 fns) + macros $0.0007,
  browseui $1.02 (38 units); no UNVERIFIED CONSTANTS in either (no AUDIT.md in any run).
  - shellfind-rust: integrated, crate-repaired, hand-fixed (banked), `port check` 0/0/0.
    NOT flipped: it flips with browseui (`port flip shellfind` is the sublib path: BODY_CRATES
    on browseui-cargo + `.rust_lib`), because its guest module lock and
    CAddressEditBox_CreateInstance resolve in browseui-rust's body.
  - browseui-rust: integrated (integrate/resolve/macros converged; `port status` still lists
    a no-op `port macros`), crate-repaired; 206 errors on i386 (~1220 before repair).
    Structural, not per-function, and owed before the grind:
    1. CShellBrowser's own `WindowProc` (shellbrowser.cpp ~1500) reads CWindowImplRoot's
       `m_pCurrentMsg` / `m_dwState` / `m_pfnSuperWindowProc` and calls `OnFinalMessage` /
       `ProcessWindowMessage`; cppapp's `__base0: CWindow` has none of them, and base_path
       sent `pThis->m_pCurrentMsg` to the flat interface base `__base6`
       (IShellBrowserService) -- the same capture as CFindFolder's m_vec, through a base
       that is not NAMED `to` (CWindowImpl aliases to CWindow; the owner is
       CWindowImplRoot). mmc_new-rust/src/windowimpl.rs is the precedent for a full
       CWindowImplBaseT in Rust.
    2. ATL `CContainedWindowT` members (CAutoComplete, addresseditbox: 14 errors): the island's
       opaque `ATL_CContainedWindowT<TBase>` has no m_hWnd / SubclassWindow / SendMessage;
       atl_rust needs a CContainedWindow (subclass with a message-map id).
    3. Then the per-function tail: CComPtr-vs-raw arguments (17), SID-less
       IUnknown_QueryService calls (9, the IID_PPV_ARG lowering bug now fixed in cpp_lower;
       these bodies were bought before it), enum members `BSF_ROS_*` / `FSF_*` declared
       inside CShellBrowser, `ReleaseCComPtrExpectZero`, `_ILIsDesktop`, SHELL_Get* helpers.
  - The flip (after 0x3): `port flip browseui` (BODY_CRATE browseui-rust; dllinstall.c stays
    C by `--keep-c`), `port flip shellfind`, and browseui-cargo drops the C++ shellbars
    (`c_from_compile_db("shellbars", ..)`) for `engine:shellbars_rust` as rshell-cargo does.
- Estimate (Haiku): `rustconv estimate` floor $0.16 + $0.01 + $0.04; calibrated on shellbars
  (132 fns bought for $0.166, 5.5x its floor) at ~$0.00125/fn: browseui ~910 paid fns ~$1.15,
  shellfind ~115 ~$0.15, shdocvw_sublib 233 ~$0.30. Cap: $2.50 for all three.

## Queue after rapps

**First: shlwapi's C++ tail** (handed over by smp-bringup 2026-11-29; its notes are in
smp-bringup-quest.md, "shlwapi's C++ tail" and item 5). That's 5 .cpp files, 3,576 lines:
propbag 1985, querysrc 596, utils 465, policy 301, autocomp 229 (ATL CAutoComplete). They
still compile as C++ OBJECT libraries (`shlwapi_shims`, `shlwapi_autocomp`) linked into
`shlwapi-cargo` beside the 17 graded `.c` TUs in `shlwapi-rust`. It goes first because it is
small and finishes a core system DLL rather than a leaf app, and it has an oracle already:
Wine's shlwapi suite, `shlwapiwinetest` vs `shlwapiwinetestc`.
Design, scoped 2026-11-29: do NOT run cppapp into `shlwapi-rust`. Its island serves the
landed, graded C port, and a C++/ATL re-derive of it could regress shipping shlwapi.
`port derive --stem shlwapi_cpp` gives the tail its own crate with its own C++ island (the
tool already refuses a foreign crate and points at --stem). `shlwapi-cargo` then links both
body crates. Settled at $0 on 2026-11-29:
- Two stems, one per OBJECT target. `profile_derive dll/win32/shlwapi --target shlwapi_shims`
  sees policy/querysrc/propbag/utils.cpp. `--target shlwapi_autocomp` sees autocomp.cpp, with
  atlbase.h/atlcom.h/browseui_undoc.h/shlguid_undoc.h in its closure.
- `add_cargo_module` already takes `BODY_CRATES` (gcc.cmake:736), and `crt-shared-cargo` links
  three body crates, so shlwapi-cargo linking extra crates is not new.
- The C shims (`rust_cohab_stub.c`, `rust_varargs_shim.c`) stay in `shlwapi_shims`.
Estimated $0.3-0.6 on Haiku, inferred from rapps ($0.58 for 607 functions). Grade with Wine's
suite on all three arches before the flip, as the .c half was graded.

Shell extensions (DONE): zipfldr, fontext, netshell, stobject, acppage, cabview, mydocs,
sendmail, ntobjshex, mmcshext. Then devmgr, ksproxy + the DirectShow DLLs, telnet, portcls, hdaudbus,
browseui (C++ part), framedyn, iernonce, shimgvw, tftpd, rshell. (explorer.exe is already
Rust — don't requeue it.) iernonce and comdlg32's autocomp.cpp FLIPPED 2026-12-12 (winedlls11).

- **framedyn: DONE, landed 2026-12-18 (`31a329b4fcd`). It was blocked on a missing mechanism:** framedyn.spec exports 1,240
  names; 435 are `CHString` members exported as `thiscall` under their GCC/Itanium symbol
  (`?AllocBuffer@CHString@@IAEXH@Z` -> `_ZN8CHString11AllocBufferEi`), which the C++ build
  defines. cppapp renders a class's methods as Rust methods, so the flip would export none of
  them. Needed first: cppapp emitting an `#[export_name = "<itanium>"]` thiscall shim per
  spec-exported member (the spec carries both names), checked against the spec by a lint.
  Then derive -> cppapp -> translate (~$0.01 floor, chstring.cpp 1,426 lines + provider.cpp).

## Owed

- rapps and cleanmgr carry `CWindow__rcDefault` ZEROED (generated before cppapp refused an
  initializer it cannot render); ATL's is `{ CW_USEDEFAULT, CW_USEDEFAULT, 0, 0 }`. Nothing
  reads it today (atl_rust::win sizes windows itself), so it is latent. cppapp now renders
  brace-list statics against the island and substrate structs: a `port cppapp` + replay of
  each fixes it, alongside the regens already owed below.
- cppapp worker bodies drop the C++'s wine debug prints: 88 `ERR`/`FIXME`/`WARN` calls came
  back as `// ERR(...)` comments across msctf (11 files), msctfime, sendmail, mydocs. Only the
  debug channel loses them, but it is the cluster's whole debug surface. Lower them in
  cpp_lower to `WINE_ERR!`/`WINE_FIXME!` (win32macros-rust) before the model sees the body.
- The worker contract's `T__zeroed()` / `x.__ctor_N()` rule is read as covering ATL types too:
  sendmail came back with `CStringW__zeroed()` + `__ctor_1(p)` for `CStringW s(p)` (hand-fixed
  and banked). Saying in the contract that ATL types use their atl_rust API changes prompt
  text, so do it when a re-buy is planned anyway, or lower ATL locals deterministically in
  cpp_lower (`CStringW x(p)` -> `CStringW::from_ptr(p)`), which costs nothing.
- Deterministic lowering of per-arch `#if` chains in C++ synthetic units (drwtsn32's
  CONTEXT access was hand-written as `cfg` blocks instead).
- certmgr's hand-ported `src/rosctrls.rs`: rosctrls.h is now modeled by cppapp (rapps), so
  a certmgr regeneration should drop the hand port.
- `atl_rust::dll` refuses, rather than approximates, what no module in the queue has used
  yet: aggregation, `OBJECT_ENTRY_AUTO`, other class factories, a class's own `ObjectMain`,
  typelib registration. Port each when a module needs it.
- rapps' `src/gdiplus_flat.rs` is a hand-made extern block, copied from desk-rust's C island:
  the C++ island binds no `Gdiplus::DllExports` function. gen_driver_types should bind the
  flat functions reached by an external class's bodies.
- rapps' remaining local workaround: `CComPtr::CoCreateInstance` (geninst declares
  CoCreateInstance itself; atl_rust would need its `com` feature). The island's
  `ATL__ATL_WNDCLASSINFOW::m_wc` is `WNDCLASSEXA`, and prelude `DLGPROC`/`WNDPROC` are spelled
  over `ntdll_sys::HWND__` rather than the island's; both are transmuted at the call site.
  (2026-10-17: CStringW `ReplaceStr`/`FindOneOf`/`CopyChars`/`GetEnvironmentVariable`,
  `CStringA::Append`, `InterlockedIncrement64`, `unsubclass_window` and `CAtlList::FindPos`
  are shared now, and rapps uses them; `create_window` follows ATL's child-ID rule.)
- **Shipped C++ apps vs this session's generator fixes (2026-10-16).** cicero was
  regenerated (`port cppapp` + `port replay`, $0.18 of re-buys; bodies imported from
  vibeos-msvcrt-homebrew with `port bank-import`) and the whole CTF cluster checks clean x3;
  it fixed 17 override self-dispatch recursions. The 19 in mspaint/msutb/msctfime were
  rewritten in place and banked instead (`tools/scan_override_self_dispatch.py` now gates the
  shape). Member default-construction audit: certmgr's CSplitter members are CWindows (a
  zeroed `m_hWnd` is what their constructor writes) and CSortableHeader has none, mspaint's
  are benign (plan, 2026-10-15) -- so no other regeneration is owed for correctness. Still
  owed: a regeneration of mspaint/msutb/msctfime/msctf/ctfmon to drop their hand-banked
  workarounds. `this` passed as a non-primary base: audited 2026-10-17 (28 sites in the
  13 shipped crates), one wrong in msctf, fixed and banked.
- Port passes that read only `*.[ch]`: audited 2026-10-17. `_wine_channel_macro_calls` and
  `_resolve_anonymous_types` are C-only by design (cppapp preludes define no channel macro;
  c2rust cannot read C++). `initguid_storage` was a real miss (a `.cpp`'s `<initguid.h>`),
  fixed. The C++ crates' preambles still carry a dead `__wine_dbch_<x>` static nothing reads.
- Bare fn aliases in shipped crates: 119 in 45 crates (2026-10-17 count), 48 with a field,
  transmute or null-test use. `rustconv fn-alias-audit <crate> [--apply]` reports them and
  rewrites to `Option<fn>` + crate-repair. Confirmed UB: cmd's `MYEX` (fixed), cabinet's
  `FDICreate`/`FCICreate` null tests on bare-fn parameters, ctfmon's
  `TF_CreateLangProfileUtil` -- all three fixed. The other eight flagged (apphelp, cnt, ucrt,
  msiexec x2, mouhid, freeldr, shell32) transmute values that are null-checked first or
  non-null by contract: safe as written. The remaining ~70 have no null test or transmute.
- certutil: a SHA1/`hashfile` case on a system with a CSP registered (the live CD has none;
  current suite expects "no context", identical in C and Rust).
- Not exercised at runtime: a real drwtsn32 crash dump, mmc_new's console view/snap-ins.
- Parked stashes (apply by sha, never by index):
  `80285d3d193eb2e2bd274fd359b46ec9645aec8f` sndrec32 cppapp regen vs master;
  `26249d88e2a4605243f43c940bc55631d8904a77` cleanmgr cppapp regen (compiles, not runtime-tested).
- shell32's move onto `atlclasses-rust` (coordinate with the shell32-com lane).
