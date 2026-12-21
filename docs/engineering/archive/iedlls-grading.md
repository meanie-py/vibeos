> **Archived 2026-12-20** because ieframe and shdocvw are ported, graded equal to their C and on master (904e391c9db). Leftovers are in the roadmap ledger.

# iedlls — ieframe / shdocvw port + cohab-flip grading

Lane `iedlls` (worktree `vibeos-iedlls`, from master 3adaa8281bf) ports ieframe.dll (19 TUs,
~13.5K C lines) and shdocvw.dll's two C TUs (shdocvw_main.c, shlinstobj.c; its `.cpp` sublib
stays C++) to Rust with `rustconv port` (Haiku, `--seal-facts --seal-calls --seal-wide`),
flips both cargo cells to their body crates, and grades each flip against Wine's winetest run
on the module's own pre-flip C (`<m>_c`, c_oracle). Grading record (run ids, rvc tables,
trace comparisons): `~/vibeos-rust-staging/iedlls-grades/` (`runs.txt` is the index).

## RESUME HERE

2026-12-13. Tip: see `git log -1 iedlls` (merged origin/master ebf6d31716f at 17880aa43c1).
State: DONE for the brief. Both modules flipped; at tip 904e391c9db all three arches built,
smoke x3 green, and graded Rust == C 5/5 against both C variants, failing assertions identical
line-for-line (i386/amd64 43 lines, arm64 34). Full `check` 20261212-211244-N0dCj0 (WARN:
manifests not judgeable without this tree's build), `check-tooling` 20261213-003355-qZwlCq OK.
Next: OWED list at the bottom; no paid work pending. Not landed (coordinator lands).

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
| ie | 0/2/1 = C | 0/2/1 = C | TIMEOUT = C (after the create_ie fix) |
| intshcut | 60/11 = C | 60/11 = C | 60/11 = C |
| webbrowser | NO-END = C | NO-END = C | NO-END = C |
| shdocvw | 47/8 = C | 47/8 = C | 55/0 = C |
| shortcut | 1/2 = C | 1/2 = C | 1/2 = C |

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
| arm64 (tip f7d0e54de2a) | 20261210-193057-wKV3r0 | — | — | — |
| arm64 (merge 5d1d9070e30) | 20261212-074938-kRs4Hz | 20261212-075924-1kCCNC | 20261212-080933-NGO2lw | 20261212-082239-suOwaf |
| amd64 (merge 5d1d9070e30) | 20261212-030925-7yTU77 | 20261212-031757-XBChqn | 20261212-032426-LDXZNZ | 20261212-033253-CdtRBn |
| **arm64 (fix 904e391c9db)** | 20261212-084653-izdIJ9 | 20261212-085904-Uhy8Ay | 20261212-091329-r3fNo6 | 20261212-092447-BwR80z |
| **amd64 (fix 904e391c9db)** | 20261212-133150-kN15s8 | 20261212-134129-3yRynA | 20261212-135116-wvXhBw | 20261212-140011-3J0Ch7 |
| **i386 (fix 904e391c9db)** | 20261212-203529-BMke1n | 20261212-204458-fxSEW6 | 20261212-205419-8cJIfi | 20261212-210824-hRIlHc |

Builds at the fix tip: arm64 20261212-083508-cVqCOx, amd64 20261212-093042-H8PpSL, i386
20261212-140427-zva4K2 (all WARN = warm build). arm64 is the only arch where
CLSID_InternetExplorer is registered, so its `ie` subtest exercises the iexplore -embedding
server; it TIMEOUTs on the C too (ie.c:199 unexpected Invoke_NAVIGATEERROR), and the Rust
payload's FAIL verdict is that shared timeout (the C payloads declare `allow_timeouts`).
arm64 shdocvw is 55/0 on both sides (x86's 8 failures are ParseURLFromOutsideSource there).

## Fixes grading/review found (Rust)

- iexplore `create_ie`: `calloc(1, 1)` where the C says `calloc(1, sizeof(InternetExplorer))`
  (the seal's count token landed in the size slot; every token present once, so the
  closed-set check passed). Found only by arm64 grading: the iexplore server corrupted its
  heap (RtlFreeHeap under ole32 RPC_ExecuteCall) and `ie` failed 800706be under Rust only.
  Fixed in 904e391c9db; mechanized: `fact_seal` rejects a body whose C takes `sizeof(T)`
  while the Rust uses T but never measures it (tests/test_fact_seal_dropped_sizeof.py). A
  sweep of every ieframe/shdocvw allocation found no other.
- After the master merge: 11 new Rust-format trace sites (advpack, amstream, bcrypt,
  inetcomm, scrrun) fixed to the C's format/level; ieframe/shdocvw UNIMPLEMENTED now print.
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
- shdocvw's 7 C++ TUs (`shdocvw_sublib`: CExplorerBand, CFavBand, CNSCBand, mrulist,
  objects, utility, winlist; 4,242 lines) are still C++ by brief (the brief named only the
  two `.c` TUs): ATL band objects; port with `port cppapp` like shellbars. Unstarted.
- browseui (27 TUs) + browseui/shellfind (2 TUs): no Rust; not in this brief. browseui's
  object map is also what keeps shellbars' C++ compiled for browseui.dll (shellbars-rust is
  live in rshell.dll, intentional, see rust-port-status.md). Unstarted follow-up.
- Infra: `vibeos-cli` can exit 1 with "native operation after its run was finalized" after a
  WARN build (i386 20261212-033652-GxNRBT), leaving no build stamp; and a cargo-cell
  `reactos_link` rlib race failed i386 20261211-220831-uRFxZN once.
