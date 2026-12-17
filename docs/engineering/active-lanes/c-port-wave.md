# C-port wave: vbscript, hhctrl, dbgeng, inseng

Assigned by control-plane on 2026-12-10, with Haiku 5.5 only and at most $15 per request.
Run at most two port worktrees at once, one module per worktree. ieframe and shdocvw belong
to conformance, and d3dx10_43 belongs to upstream-sync. The survey this wave came from is
`~/vibeos-rust-staging/ctail/c-survey-2026-12-10.txt`; it counts a module only when a link
edge consumes it.

## RESUME HERE (parked 2026-12-14 ~03:00; resume Friday)

- **cdfs RETURN NARROWED: LANDED** in 380 (master 59496779a9a; gate
  `/tmp/vibeos-cli/20261214-040815-cwNpYb-gate-i386+amd64+arm64` all PASS).
  `CdIsLegalName` / `CdIs8dot3Name` now return `BOOLEAN`. (CRT's findings turned out to be
  shell32/shlwapi `IDS_ANY_FILE`, not cdfs.)
- **TOP (Friday): reconcile mscms with master by hand, $0** (control-plane's call, 2026-12-17).
  `git merge origin/master` in `vibeos-mscms` conflicts in profile.rs, transform.rs, stub.rs
  and gen_driver_types.sh; it was aborted, and the branch is still at eea52792a4b. The merge
  is still undone, and mscms stays unbuilt until then. Take the sealed re-bought bodies as the
  base, then check each of master's three 12-13 hand fixes against the C and the new body.
  Drop a fix the new body already makes, and port one it lacks. Never revert a file wholesale
  to either side, and never re-buy:
  - e3ea464a210: EnumColorProfilesW's staged failures go through cleanup, and the final
    WCHAR counts in bytes (profile.rs).
  - 2f218fde304: CreateMultiProfileTransform completed (it was truncated), releasing the
    profiles on every exit (transform.rs).
  - 961022793d4: color-transform diagnostics, and the Windows profile and transform handle
    types (transform.rs).
  Where a fix and the C disagree, follow what the C means and comment it. Add a test for the
  byte count and the profile release if either can be tested. The merge request lists the
  outcome for each of the three fixes. gen_driver_types.sh's conflict is two adjacent case
  blocks: keep both.
- **TOP: the ledger refresh after CRT's win32k-no-C (gating as 381) lands.** See OWED below.
- **Unsubmitted on `rustconv-speedrun`:** a4e4a42785a, bank-audit counts a `va_entry!(Name =>`
  export (and a `<mod>_static_<Name>` one) as defining `Name`. usetup's ten C-variadics had
  read as 20 unintegrated. With it, this worktree audits 0. Run check-tooling and submit.
- **Landed:** shimgvw (376, master 97aaa781a9b, $0.1236; worktree removed, `.responses`
  parked in `~/vibeos-rust-staging/parked-responses/shimgvw-20261214/`), the ledger refresh
  (375), vbscript/hhctrl (357), dbgeng/inseng, fleet9.
- **OWED: ledger refresh after CRT's 841a6fad5de lands.** Run
  `tools/codegen port-audit --write-doc` in `vibeos-pa` on DEFAULT-config build dirs (CRT's
  own regeneration had kmtests on), then submit docs-only.
- **framedyn** (worktree `vibeos-framedyn`, branch `framedyn`, pushed): C-free. CHString and
  Provider come via cppapp, DllMain is hand-ported. $0.0924 Haiku. cargo 0 errors x3. i386
  framedyn.dll links, its 80/80 exports match the .def, and the stdcall `operator+` shim
  ends `ret 0xc`. bank-audit is 0. The nine pre-rename operator bodies are allowlisted, and
  copies are parked in `~/vibeos-rust-staging/parked-responses/framedyn-superseded-opnames-20261214/`.
  Next: build + smoke x3, check, check-tooling, submit. Full builds hit the 3 h
  BUILD_TIMEOUT on the congested host, and control-plane cancelled the 6 h reruns for the
  night. Rerun once the broker queue-time budget bug is fixed, or with
  `VIBEOS_BUILD_TIMEOUT=21600`, one arch at a time, i386 first.
- **schannel / mscms** (worktrees `vibeos-schannel`, `vibeos-mscms`, pushed): integrated and
  flipped, cargo 0 errors x3 ($0.1296 / $0.0835), bank-audit 0. Same build timeouts. amd64
  refuses until i386 finishes, because the WOW64 closure needs it. Same rerun recipe.
  schannel also owes `schannel-tls-difftest` before submit.
- **stdunk** (cppapp residue, `sdk/lib/drivers/sound/stdunk`, claimed) is next for C++.
- **OWED: runtime oracles for hhctrl, dbgeng, inseng and the fleet9 modules.** Smoke loads
  none of them, so their Rust has never executed. For each: `python -m rustconv.c_oracle
  <module dir>`, then a `tools/payloads/modrun/suites/<module>.yaml` that drives both and
  diffs them (hhctrl: open a .chm and `doWinMain`'s argument parsing; dbgeng: DebugCreate +
  attach to a child; inseng: the InstallEngine COM surface).
- **OWED:** tapi32's `lineGetTranslateCapsA` hand-write (truncated at 32768 tokens), the
  DECLARE_HANDLE resolve gap, and rust-port-status rows for framedyn/schannel/mscms when they land.

## Port-tool lessons from this wave (the fixes are in the vbscript commit)

- **Commit the crate before any `port replay`.** Replay rebuilds the crate from banks.
  A hand edit that is not banked, or a purchased fix whose text no longer matches, is lost.
  vbscript dropped from 0 errors to 739 that way, and was recovered at $0.
- **`port hand` cannot bank a function the C does not have.** Put a hand addition inside a
  real C function: vbscript's string-address fill lives in `init_global`.
- **A C file the flip keeps can still define GUID storage.** That happens when its header
  includes `<initguid.h>`, as vbscript.h does for parser.tab.c. Integrate now drops the Rust
  copy (`kept_c_guid_symbols`). Before that, link-guard refused the DLL on all three arches.
