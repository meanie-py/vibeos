# iedlls — ieframe / shdocvw port + cohab-flip grading

Lane `iedlls` (worktree `vibeos-iedlls`, from master 3adaa8281bf) ports ieframe.dll (19 TUs,
~13.5K C lines) and shdocvw.dll's two C TUs (shdocvw_main.c, shlinstobj.c; its `.cpp` sublib
stays C++) to Rust with `rustconv port` (Haiku, `--seal-facts --seal-calls --seal-wide`),
flips both cargo cells to their body crates, and grades each flip against Wine's winetest run
on the module's own pre-flip C (`<m>_c`, c_oracle). Grading record (run ids, rvc tables,
trace comparisons): `~/vibeos-rust-staging/iedlls-grades/` (`runs.txt` is the index).

## RESUME HERE

PARKED 2026-12-10 ~19:25 (fleet park until Fri 12-11 evening). Tip: see `git log -1 iedlls`.
State: both modules FLIPPED, smoke x3 green and graded Rust == C on i386 and amd64
(identical line-for-line). Commit f7d0e54de2a (Wine-macro Rust-format guard + 24 sites in 12
crates + trace fixes) has NOT yet been smoked on any arch: at park its arm64 chain
(`bash ~/vibeos-rust-staging/iedlls-grades/chain.sh arm64 final`) was in the cold arm64
build; `~/vibeos-rust-staging/iedlls-grades/PAUSE` exists so its grading step will not start.
Exact next step:
1. Check `runs.txt` for `arm64 final plain build` / `smoke x3`; if absent, rerun
   `bash ~/vibeos-rust-staging/iedlls-grades/chain.sh arm64 final` after `rm PAUSE`.
2. With PAUSE removed, let it grade arm64 (3 payloads), then `rvc.py` the Rust vs each C
   serial log and fill the arm64 column below.
3. Re-run plain build + `smoke --repeat 3` on i386 and amd64 for tip f7d0e54de2a or later
   (win32macros touched every Wine crate).
4. `./vibeos-cli check` (run it with NO build in flight: it reconfigures build-arm64) and
   `./vibeos-cli check-tooling`; neither has a clean result for this lane yet (the one
   attempt at 18:32 timed out under my own 170s cap: SCANNER_ERROR SIGTERM, not a finding).
Spend so far: ≈$0.30 of the $15 cap (table below). No paid work pending.

- Payloads: `tools/payloads/ieframewinetest` (Rust; suites ieframe + shdocvw),
  `ieframewinetestc` (system32\ieframe.dll = ieframe_c), `shdocvwwinetestc`
  (system32\shdocvw.dll = shdocvw_c). Build with `./vibeos-cli build --arch A --winetests
  "ieframe shdocvw"` then `VIBEOS_PAYLOAD=<p>` build + `smoke --payload <p>`; the
  ieframe winetest stays OUT of the image's rostests list ("Gecko not installed").
- Proof each run loaded the intended DLL: trace paths in the payload serial log
  (`ieframe-rust/…` vs `\dll\win32\ieframe\….c`).

## Spend (Haiku 5.5)

| module | per-function records (.responses) | macros | estimate floor |
|---|---|---|---|
| ieframe | $0.2709 (889 + shelluihelper) | $0.0013 | $0.11 |
| shdocvw | $0.0230 (39) | $0.0005 | $0.05 |

Total ≈ $0.30 of the $15 cap (2.7× the floor, inside the documented 2–5×).

## Grading (Rust vs C, winetest subtests; pass/fail/skip)

| subtest | i386 | amd64 | arm64 |
|---|---|---|---|
| ie | 0/2/1 = C | 0/2/1 = C | owed |
| intshcut | 60/11 = C | 60/11 = C | owed |
| webbrowser | NO-END = C | NO-END = C | owed |
| shdocvw | 47/8 = C | 47/8 = C | owed |
| shortcut | 1/2 = C | 1/2 = C | owed |

All failing assertions are identical LINE-FOR-LINE between Rust and both C variants (43
failure lines each, `diff` of sorted `Test failed` lines). They are environmental, C-shared:
no InternetExplorer/IEManager class registered (ie.c 80040154/80040152), no Gecko so
`get_Document` returns NULL and the test exe faults (webbrowser NO-END), intshcut's
IPropertyStorage/URL-normalising failures and shdocvw's ParseURLFromOutsideSource
0x80004005 come from shlwapi/urlmon underneath, shortcut's WineTestFolder is not registered.

Runs (under /tmp/vibeos-cli/; summary.json + payload serial logs copied to `~/vibeos-rust-staging/iedlls-grades/runs/<id>/`):

| arch | smoke ×3 | Rust payload | C ieframe_c | C shdocvw_c |
|---|---|---|---|---|
| i386 (ieframe only) | 20261210-125408-tJZDDh | 20261210-130018-oEkH5Y | 20261210-130850-tj4yEL | — |
| i386 | 20261210-141822-JdakoW | 20261210-142735-opJOGI | 20261210-143321-F7wqfH | 20261210-144124-RhGgdv |
| amd64 | 20261210-175331-WSCApv | 20261210-180022-AN01Z7 | 20261210-181225-nlBl7A | 20261210-182152-CXRN0A |
| arm64 | owed | owed | owed | owed |

## Fixes grading/review found (Rust)

- intshcut `PersistFile_Save`: four `WriteFile`s wrote `(1 - 1)` = 0 bytes (sealed length
  became a self-cancelling literal) → `str_X.len() - 1`. Mechanized: `fact_seal` now rejects
  a restored `(N - N)` the C does not spell.
- inetfolder `IsUrlItem`: `size_of::<IFURLITEM>()` → `offset_of!(IFURLITEM, Url)` (C uses
  FIELD_OFFSET).
- ieframe link: a lazy Rust body let libwine's `DllCanUnloadNow` win → link-guard dup;
  `wine_dll_canunload` dropped from the cell.
- 17 trace sites where a sealed call token rode a trace argument (`impl_from_X(p)` printed
  instead of `debugstr_w`) → mechanized in `call_seal` ("token moved into a debug trace").
- Narrow varargs (VARIANT_BOOL/WORD/…) to traces: E0617 → `trace_restore` promotes them as C
  does.
- Rust-format literals (`{:p}`, `{:08x}`) in Wine debug macros print braces and drop args:
  ieframe/shdocvw sites fixed to the C's format + level, and win32macros' `__wine_dprintf`
  now const-asserts against them; it found 24 more sites in 12 crates (crypt32, d3d8, d3d9,
  d3drm, ddraw, dwrite, evr, mfplat, msi, quartz, riched20, shlwapi), all fixed to the C's
  format; msi `MsiBeginTransactionW` back to FIXME.
- shdocvw: 12 mid-body traces the seal dropped restored by hand.
- Reviewed clean: no `!strcmp` polarity flips, `VT_BSTR|VT_BYREF` is a guard compare not an
  or-pattern (the navigate or-pattern is real fallthrough), list walks read `next` before
  free, no `unwrap/expect`, no `#ifndef __REACTOS__` double free.

## OWED

- ieframe: ~208 mid-body TRACE/FIXME the C prints that the Rust drops
  (`tracecmp-ieframe-1.txt`); shdocvw's were restored by hand. Wants a `trace_restore` pass
  for non-entry traces.
- webbrowser subtest coverage needs Gecko (NO-END under C and Rust alike).
- ieframe winetest stays out of the image; graded via payloads only.
- `rustconv difftest-contract` and a modrun suite not done for either module.
- winedlls4's lint rules not backported here.
