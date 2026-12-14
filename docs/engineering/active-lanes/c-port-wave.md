# C-port wave: vbscript, hhctrl, dbgeng, inseng

Assigned by control-plane on 2026-12-10, with Haiku 5.5 only and at most $15 per request.
Run at most two port worktrees at once, one module per worktree. ieframe and shdocvw belong
to conformance, and d3dx10_43 belongs to upstream-sync. The survey this wave came from is
`~/vibeos-rust-staging/ctail/c-survey-2026-12-10.txt`; it counts a module only when a link
edge consumes it.

## RESUME HERE (parked 2026-12-14 ~03:00; resume Friday)

- **TOP: cdfs RETURN NARROWED** (branch `rustconv-speedrun`, 78e59515997 + 17792a6da6f):
  `CdIsLegalName` / `CdIs8dot3Name` return `BOOLEAN`, as cdprocs.h declares. The bug was latent:
  every return is 0/1, cdfs compiles no C, and all callers are Rust testing `!= 0`. cargo
  reports 0 errors on all three arches, and `scan_extern_decl_drift` no longer reports them.
  The baselined siblings `CdAcquireFcbExclusive` / `RtlEqualMemory` are deliberately u32
  (macros whose callers test the full eax) and stay. CRT's queued branch trips the same two
  findings, so this lands first. If it isn't on master, submit it (check ran in `vibeos-pa`,
  which has headers; this worktree has no build-amd64, so check here SCANNER_ERRORs).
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
