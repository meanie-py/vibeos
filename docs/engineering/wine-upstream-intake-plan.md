# Wine upstream intake: translate current Wine, not ReactOS's copy

**Status (2026-12-20):** Phase 1's tools are in use (`wine_gap.py`, `wine_pin.py`: `63b42729660`, `3f067e2bca8`).
Phase 2 is not started: nothing in `vendor.yaml` or `port_audit` carries an intake flag. Phase 3 is running,
module by module at Wine 11.23 (for example sxs `1cc5f4bdcb2`, wmic `c5498c2ae18`, riched20 `a9f9aaab045`).
Owner: upstream-sync for Phase 3, whose plan is now
[active-lanes/upstream-sync-plan.md](active-lanes/upstream-sync-plan.md); CRT for Phase 2's pilot.
**Next:** Phase 2's pilot, `vcruntime140` with `vcruntime140_1` (owner CRT, after its open work, no date).

**Decided 2026-10-12 (user).** Upstream Wine becomes the source of truth for everything
Wine-derived. We translate the latest Wine, not the copy ReactOS synced. DLLs ReactOS never
pulled in come in as vendored C *intake* and are translated from there. Long term, Wine is
tracked the way the upstream-sync lane tracks ReactOS: semantic ports as upstream moves,
not a patch queue. This makes roadmap §7b ("Wine DLL re-implementation in Rust") concrete.

Rust stays the end state. Vendoring here is a way IN, never a parking place: every intake
module is translation debt the ledger shows, not code moved out of the denominator.

## Why

- **Most of what is left is Wine.** At 2026-10-12 the core is 53% Rust, with 1.50M lines
  of live C, 1.25M of which are Wine-derived and 21% covered (`port_audit.py`). ReactOS's
  own code is 85% done.
- **Translating ReactOS's copy freezes a fork twice.** ReactOS syncs Wine on its own
  cadence (195 of the 267 modules in `media/doc/WINESYNC.txt` are at Wine 10.x, a few are
  pinned far older on purpose, dsound at 1.3). Wine is at 11.19. Translating the 10.x copy
  to Rust and then freezing it inherits ReactOS's lag and adds our own. Every later Wine
  fix would have to be re-ported by hand.
- **There is a real gap ReactOS never pulled.** See the measurement below. Some of it
  (Media Foundation, the MSVC runtimes) is exactly what modern apps load.

## The gap, measured

`python3 tools/wine_gap.py --wine ~/src/wine` (Wine 11.19, shallow clone at `~/src/wine`):

| Area (modules absent here) | Modules | Lines | Useful on NT |
|---|---:|---:|---|
| Other Win32 (comctl32 v6, taskschd, msado15/oledb32, sapi, wmp, iertutil, long tail) | 208 | 235K | yes |
| Unix backends (winex11, winevulkan's unix side, winegstreamer, audio drivers) | 18 | 222K | no |
| Media Foundation / DirectShow / audio (mf, mfplat, evr, xaudio2…) | 63 | 89K | yes |
| MSVC runtimes (msvcp60/90/1xx, vcruntime140, concrt) | 35 | 72K | yes |
| 16-bit | 60 | 71K | no |
| WinRT `windows.*` (mostly stubs) | 29 | 42K | yes, low value |
| Networking / web / security (webservices, wsdapi, kerberos…) | 12 | 33K | yes |

Of 741 upstream DLLs, 377 (707K lines) are absent, plus 55 of 116 programs (60K).
**260 useful absent DLLs (241K lines) import only DLLs that exist here.** That is
DLL-level: whether the FUNCTIONS they call are exported is the next question below. The
most-wanted missing imports are `mfuuid`/`mfplat`/`wmcodecdspuuid` (the Media Foundation
cluster, 22–23 dependents each), so MF comes in as a block, not piecemeal.

Caveat: matching is by module name, so something ReactOS carries under another name
(comctl32 v6 is the likely case) reads as absent. Check before acting on any one row.

## Plan

### Phase 1: pin upstream Wine as source (no translation yet)

- **Vendor a pinned Wine tag as SOURCE**, not shipped binaries: the C that translation
  reads and difftest grades against. Recorded in `vendor.yaml`; not in the build.
- **A drift measurement:** per function, diff ReactOS's Wine-10.x copy against the pin for
  the Wine DLLs we carry. This sizes what "translate current Wine" actually changes, and
  it tests Phase 3's claim that re-syncing is cheap before anything relies on it.
- **`rustconv` reads the pin** for a Wine-derived module, through the existing
  `--target`/profile machinery: the island and the compile flags still come from OUR build
  (ReactOS's `CMakeLists.txt` for that DLL), the function bodies from the pin. A function
  the pin has and our tree lacks is new surface; one our tree has and the pin dropped is a
  ReactOS-ism to keep. Both are reported, never silently resolved.

### Phase 2: intake of missing DLLs as vendored C

- Bring a missing DLL in from the pin as C, built by our CMake (a `Makefile.in` → CMake
  generator, so intake is a command, not a recipe), listed in `vendor.yaml` with an
  `intake: true` flag so it is translation debt, not third-party code.
- **`port_audit.py` gets an "Intake (awaiting translation)" row**, counted in the core
  denominator, so the coverage number stays honest when C comes in.
- **Pilot first (changed 2026-12-26):** `vcruntime140` with its small sibling `vcruntime140_1`, then
  `msvcp140`. Reason: programs ask for them. Installed MSVC programs import `VCRUNTIME140`,
  `VCRUNTIME140_1` and `MSVCP140` without shipping a copy, and the demand went unseen because
  `win10_surface gap` puts these DLLs in its separate `redistributables` list, which nobody reported.
  The pair is small (about 1.6K lines at Wine 11.19), has no unix side, and most of `vcruntime140`'s
  exports forward to our ucrtbase; `vcruntime140_1` brings `__CxxFrameHandler4`, which our ucrtbase has as
  a stub. It also exercises what intake needs anyway: `PARENTSRC`, C++ translation units and `-arch=` spec rows.
  **Owner:** CRT, after its open work, no date.
  - **First step: C++ exceptions.** Whether our C++ exception handling holds for real MSVC programs decides
    whether the pilot is worth anything. So the pilot starts with a test program built with MSVC (or
    clang-cl) that throws and catches across functions and DLLs, with destructors and with
    `__CxxFrameHandler4`, run on Windows 11 and on vibeos.
  - **Moved down:** taskschd needs Wine's `schedsvc` (its `SchRpc*` server; ours is ReactOS's ATSvc
    service), so on its own it isn't a working leaf. webservices is a clean leaf, but no program we
    know of asks for it; it is the fallback if the pilot must not touch the CRT.
  - Then the Media Foundation cluster as one block (with `mfuuid`/`wmcodecdspuuid` static GUID libs),
    then the other MSVC runtimes.
- **Later, a page of its own: Microsoft's redistributable.** Many programs bring `vc_redist`, which puts
  Microsoft's DLLs into System32. Does the installer run on vibeos, does it replace our file, and does its
  version check see ours as newer or older? Not part of the pilot.
- **Each intake DLL's unresolved functions feed the API work.** Build it, then run
  `tools/win10_surface.py gap` over the built PE: every import we don't export, ranked. That
  is the same burn-down the research lane is running for the Windows 11 retarget
  ([modern-windows-compat-roadmap.md](modern-windows-compat-roadmap.md) Rung 0, and its
  extended conformance suite graded against real Windows 11, [winref.md](winref.md)). Intake
  DLLs add their callers to that ranking; they don't start a second list.

### Phase 3: semantic ports as Wine moves

The upstream-sync model ([active-lanes/upstream-sync-plan.md](active-lanes/upstream-sync-plan.md):
upstream is an oracle, not a patch queue), applied to Wine:

- When the pin moves, the change lands per FUNCTION: rustconv's translation cache is keyed
  on each function's C body, so only changed functions are re-bought, and an unchanged one
  replays for $0.
- A changed function whose Rust is hand-edited (banked with `port hand`) is not re-bought
  blindly: the upstream diff is ported into the Rust as a semantic change and graded with
  `rustconv difftest-contract` against the new Wine C, as upstream-sync does for ReactOS.
- **Measure a DLL that is already Rust from the tag its RUST follows, not from our old C.**
  `python3 tools/wine_pin.py baseline <module> --rust <crate>/src --c-was <tag>` puts each
  file on a Wine tag by its function names, then counts what changed from there to the pin.
  A file whose names never move gets a list of functions with the tag each last changed in,
  and you check that list by hand. Wine's respellings (DOUBLE->double, heap_free->free)
  don't count. This matters because the 2026-12 ole/oleaut sync showed each file following
  its own snapshot. oleaut32's typelib was at ~11.0 while our C said 10.0, so old-C->pin
  counted 25 changes where there were 6. ole32's stg_prop was OLDER than our C, so it shipped
  without fixes the C had and the old-C diff could not see them. Record each file's verdict in
  [flipped-drift-queue.md](active-lanes/flipped-drift-queue.md)'s status column.
  `python3 tools/wine_pin.py sweep` does this for every flipped Wine DLL at once and ranks
  them by work. The C's tag comes from WINESYNC.txt, and the crate is the one the cargo cell
  links. It flags OLDER_THAN_C files and DLLs that have no C upstream any more.
- Bump cadence follows Wine's stable releases (X.0 each January) at minimum; development
  tags only when a specific fix is wanted.

## What does NOT come in

- **Unix backends** (winex11, winewayland, winemac, ALSA/Pulse/OSS/CoreAudio, winebus,
  winevulkan's unix half, winegstreamer's unix half, opencl, wpcap): Wine talking to the
  host OS. On NT the real driver stack fills that role.
- **16-bit** modules: no NTVDM on our targets.
- **Wine's own NT core** (ntdll, kernelbase, win32u and the user32/gdi32 parts routed through
  `win32u` or unix calls): we have our own kernel, win32k and Rust ntdll. These are read as
  an ORACLE for behaviour, never taken as code.

## Open questions

- **Which DLLs stay ReactOS's copy?** A Wine DLL ReactOS has diverged from heavily
  (comctl32, shell32 parts, user32) may be worth keeping as ReactOS's version and treating
  the pin as an oracle only. Decide per DLL from the drift measurement.
- **Wine's private exports.** Upstream DLLs call `__wine_dbg_*`, `wine_get_version` and other
  Wine-only ntdll extensions. ReactOS already shims many for its own syncs (`sdk/tools/
  winesync`, the `wine/` headers); intake needs the full list, from `win10_surface.py gap`
  on the first built pilot.
- **NT 5.2 vs NT 10 targets.** Some current Wine assumes Vista+ behaviour (that is why
  dsound is pinned at 1.3). Intake waits on the research lane's API surface for those; the
  `gap` ranking tells which.
