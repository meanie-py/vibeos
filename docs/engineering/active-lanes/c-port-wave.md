# C-port wave: vbscript, hhctrl, dbgeng, inseng

Assigned by control-plane on 2026-12-10, with Haiku 5.5 only and at most $15 per request.
Run at most two port worktrees at once, one module per worktree. ieframe and shdocvw belong
to conformance, and d3dx10_43 belongs to upstream-sync. The survey this wave came from is
`~/vibeos-rust-staging/ctail/c-survey-2026-12-10.txt`; it counts a module only when a link
edge consumes it.

## RESUME HERE (updated 2026-12-12 afternoon)

- **vbscript, hhctrl: LANDED** in batch 357 (master e8715d79d2e; gate
  `/tmp/vibeos-cli/20261212-121054-i6TiRi-gate-i386+amd64+arm64` OK, cold builds and smoke x3).
  vbscript has Wine-suite parity with its C on amd64 (`createobj` 566/0, `run` 4106 / 95, the
  same failure lines as `vbscript_c`; evidence `rust3-amd64*` in
  `~/vibeos-rust-staging/ctail/vbs-winetest-2026-12-10/`). Its paid `.responses` are archived
  in `~/vibeos-rust-staging/vbscript-responses-archive` (79 dirs, verified identical).
  - Wine's suite runs as payloads `vbscriptwinetest` / `vbscriptwinetestc` (C oracle
    `vbscript_c`): `VIBEOS_PAYLOAD=<p> ./vibeos-cli build --arch amd64 --winetests vbscript`
    (`--winetests` is not sticky; cleandead deletes the exe otherwise), then
    `./vibeos-cli smoke --arch amd64 --payload <p>` and diff the `[APITEST:...]` lines.
  - Conformance's lead: mshtml's winetests drive vbscript through IActiveScript. If they
    regress, look there first.
- **dbgeng, inseng** (worktree `vibeos-dbgeng`, branch `dbgeng`): bought $0.06 + $0.16
  (Haiku), flipped, 0 cargo errors on 3 arches; builds x3 and smoke x3 boot to the explorer
  marker (`/tmp/vibeos-cli/20261212-14{3323,3424,3618}-*-smoke-*`). Next: check +
  check-tooling, submit.
- **OWED: runtime oracles for hhctrl, dbgeng, inseng.** Smoke loads none of them and none
  has a Wine suite, so their Rust has never executed. For each: `python -m rustconv.c_oracle
  <module dir>`, then a `tools/payloads/modrun/suites/<module>.yaml` that drives both
  (hhctrl: open a .chm, `doWinMain`'s argument parsing; dbgeng: DebugCreate + attach to a
  child; inseng: the InstallEngine COM surface) and diffs them.
- **Driver-fleet batch** (worktree `vibeos-fleet9`, branch `fleet9`): odbc32, wmvcore,
  tapi32, rtworkq, mspatcha, wuapi bought $0.6254 (Haiku, all three seals, no UNVERIFIED
  CONSTANTS). Integrating: `port resolve` needs the module DLL targets built first (it reads
  the import libraries). Owed: tapi32's `lineGetTranslateCapsA` (truncated at 32768
  tokens; line.c assembled without it via `--replay-only --skip-fn`), hand-write it.
- **Held, still claimed:** schannel needs a deterministic island for `vendor/mbedtls/include`
  (66 MBEDTLS_* case labels profile_derive reports as unowned) before any buy. shimgvw's
  island fails as C++; branch `island-lang` makes a C port island only its C TUs (approved
  by control-plane), and the scaffold waits in `~/vibeos-rust-staging/port/shimgvw/`.
  framedyn is C++ (CHString) and was released.

## Port-tool lessons from this wave (the fixes are in the vbscript commit)

- **Commit the crate before any `port replay`.** Replay rebuilds the crate from banks.
  A hand edit that is not banked, or a purchased fix whose text no longer matches, is lost.
  vbscript dropped from 0 errors to 739 that way, and was recovered at $0.
- **`port hand` cannot bank a function the C does not have.** Put a hand addition inside a
  real C function: vbscript's string-address fill lives in `init_global`.
- **A C file the flip keeps can still define GUID storage.** That happens when its header
  includes `<initguid.h>`, as vbscript.h does for parser.tab.c. Integrate now drops the Rust
  copy (`kept_c_guid_symbols`). Before that, link-guard refused the DLL on all three arches.
