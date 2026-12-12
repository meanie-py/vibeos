# C-port wave: vbscript, hhctrl, dbgeng, inseng

Assigned by control-plane on 2026-12-10, with Haiku 5.5 only and at most $15 per request.
Run at most two port worktrees at once, one module per worktree. ieframe and shdocvw belong
to conformance, and d3dx10_43 belongs to upstream-sync. The survey this wave came from is
`~/vibeos-rust-staging/ctail/c-survey-2026-12-10.txt`; it counts a module only when a link
edge consumes it.

## RESUME HERE (updated 2026-12-11 night)

- **vbscript** (worktree `vibeos-vbscript`, branch `vbscript`): translated, flipped, 0 cargo
  errors on 3 arches, spend $0.79. The bison `parser.tab.c` stays generated C.
  - **Wine-suite parity with the C on amd64** (evidence: `rust3-amd64*` in
    `~/vibeos-rust-staging/ctail/vbs-winetest-2026-12-10/`): `createobj` 566/0 and `run`
    4106 tests / 95 failures, the SAME failure lines as `vbscript_c`. `caller` and `vbscript`
    crash at the same function on both (a NULL `global_obj` in `get_builtin_id`): baseline.
  - The four Rust-only bugs it found, all fixed and banked:
    - `Global_CreateObject` passed `V_DISPATCH(res)`'s value (NULL) as the out-pointer.
    - lex.rs: crate-repair cast the signed side of `x > INT_MAX / 100` to u32 (rejected
      every negative exponent). Fix: `c_constant_operand` casts constant expressions.
    - `SubMatches_get_Item` and `interp_string` tested a BSTR's first WCHAR instead of the
      pointer, so `""` and empty submatches were "Out of memory". Crate-repair's integer-
      handle `is_null` rule produced that `== 0`; it now refuses 8/16-bit types.
  - Next: merge origin/master, `check` + `check-tooling`, submit.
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
