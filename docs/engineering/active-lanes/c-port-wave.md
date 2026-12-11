# C-port wave: vbscript, hhctrl, dbgeng, inseng

Assigned by control-plane on 2026-12-10, with Haiku 5.5 only and at most $15 per request.
Run at most two port worktrees at once, one module per worktree. ieframe and shdocvw belong
to conformance, and d3dx10_43 belongs to upstream-sync. The survey this wave came from is
`~/vibeos-rust-staging/ctail/c-survey-2026-12-10.txt`; it counts a module only when a link
edge consumes it.

## RESUME HERE (parked 2026-12-10 evening, resume Friday 12-11 evening)

- **vbscript** (worktree `vibeos-vbscript`, branch `vbscript`): translated, flipped and
  committed. Cargo reports 0 errors on all three arches. Build ×3 and smoke ×3 were green
  at fa9802b735a. Spend was $0.79. The bison `parser.tab.c` stays generated C.
  - **NOT submitted: the Wine suite found runtime regressions that smoke cannot see.**
    The amd64 before/after evidence is in `~/vibeos-rust-staging/ctail/vbs-winetest-2026-12-10/`.
    - `createobj`: the C runs 566 tests with 0 failures and exits 0. The Rust crashes with
      an access violation (0xC0000005) before it reports a summary.
    - `run`: the C runs 4106 tests with 95 failures and exits 95. The Rust crashes with an
      access violation.
    - `caller` and `vbscript` crash on BOTH, so they are baseline.
    - New Rust-only lines: a script fails with "Out of memory" (800a0007), and
      `vbscript.c:2228 Unexpected 'me': V_VT = 0`. The second points at the `me`/this
      handling in interp or vbdisp.
    - Next: run `createobj` alone with `--winetest-only` and symbolicate the faulting PC.
      The likeliest suspects are the hand-touched paths: init_global's table fill,
      Builtin_Invoke's flag tests, and the `_builtin_prop_t.proc` cdecl change.
  - Wine's suite runs before/after as payloads `vbscriptwinetest` and `vbscriptwinetestc`,
    with the C oracle `vbscript_c` from `rustconv.c_oracle`. Build each with
    `VIBEOS_PAYLOAD=<p> ./vibeos-cli build --arch amd64 --winetests vbscript`. The
    `--winetests` flag must be on the same build: it is not sticky, and the cleandead step
    deletes the test exe otherwise. Then run `./vibeos-cli smoke --arch amd64 --payload <p>`
    and diff the `[APITEST:...]` lines.
  - Conformance's lead: mshtml's winetests drive vbscript through IActiveScript. If they
    regress after vbscript lands, look there first.
- **hhctrl** (worktree `vibeos-hhctrl`, branch `hhctrl`): translated and flipped, with
  commits 54c103ac427 and the flip on top. 0 errors on 3 arches. Spend was $0.23.
  `guid.c` is kept C with `--keep-c` until guid-port (landed in 332) retires it.
  - Build ×3 + smoke ×3 are green at the flip (i386 69s, amd64 113s, arm64 86s). Not
    submitted.
  - Next: grade it at runtime, since smoke never loads hhctrl. There is NO hhctrl Wine
    suite in modules/rostests/winetests, so build the C oracle (`rustconv.c_oracle
    dll/win32/hhctrl.ocx`) and a `tools/payloads/modrun/suites/hhctrl.yaml` that opens a
    .chm through both. Then merge origin/master, run `check` and `check-tooling`, and submit.
- **dbgeng, inseng**: not started. Run the cross-tree check first: no bank, staging, crate,
  branch or land-status entry anywhere. Then `port derive`, scaffold, island, translate
  `--dry-run`, then buy.

## Port-tool lessons from this wave (the fixes are in the vbscript commit)

- **Commit the crate before any `port replay`.** Replay rebuilds the crate from banks.
  A hand edit that is not banked, or a purchased fix whose text no longer matches, is lost.
  vbscript dropped from 0 errors to 739 that way, and was recovered at $0.
- **`port hand` cannot bank a function the C does not have.** Put a hand addition inside a
  real C function: vbscript's string-address fill lives in `init_global`.
- **A C file the flip keeps can still define GUID storage.** That happens when its header
  includes `<initguid.h>`, as vbscript.h does for parser.tab.c. Integrate now drops the Rust
  copy (`kept_c_guid_symbols`). Before that, link-guard refused the DLL on all three arches.
