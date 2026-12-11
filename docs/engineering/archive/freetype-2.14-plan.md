> **ARCHIVED 2026-12-10** — FreeType 2.14.3 port LANDED 2026-12-04 (batch 263, gate all OK on all three arches); the source of truth now is vendor.yaml and the vendored tree.

# FreeType 2.10.4 -> 2.14.3

Owner: the CRT lane (msvcrt-homebrew), from 2026-12-04. Registry: `vendor.yaml`
`vendor/freetype`; delta: `vendor-patches/freetype.patch`.

## Why

2.10.4 is from 2020-10. Upstream is 2.14.3, about a dozen CVEs later, in the sfnt, cff
and type1 parsers we build. FreeType parses untrusted font files in win32k (kernel
mode). CVE-2020-15999 (sbix PNG) is NOT one of them: it was fixed in 2.10.4, and
`FT_CONFIG_OPTION_USE_PNG` is off anyway.

## Where it stands (measured 2026-12-04)

- **The base was mis-recorded.** The registry said 2.10.0 and its patch was cut against
  2.10.0, but `freetype.h` says 2.10.4. The tree is pristine 2.10.4 plus **15** files,
  all `__REACTOS__`-guarded. The patch is regenerated against 2.10.4 and round-trips
  byte-for-byte (pristine tarball + patch == every file under `include/` and `src/`).
- **Upstream tarballs:** freetype-2.10.4.tar.xz sha256 `86a854d8...f75784`,
  freetype-2.14.3.tar.xz sha256 `36bc4f1c...785a5f`, from download.savannah.gnu.org.
  Cross-check before treating the drop as provenance-clean.

## The patch against 2.14.3

`patch -p1 --dry-run -F3` of the 2.10.4 delta on pristine 2.14.3:

| File | Result | Work |
|---|---|---|
| config/ftoption.h, ftbitmap.h, base/ftbitmap.c, sfnt/ttcmap.c, sfnt/ttsbit.c, cid/cidgload.c, psaux/psintrp.c, type1/t1gload.c | applies (offsets) | read each hunk in place |
| builds/windows/ftdebug.c | (outside the dry-run) | FT_Message/FT_Panic guard; rosglue.c defines them |
| autofit/aflatin2.c | file DELETED in 2.14 (with AUTOFIT2) | drop the patch; nothing to carry |
| autofit/{afcjk,aflatin,afmodule}.c | applies with fuzz 2-3 | re-derive by hand: fuzz on a malloc/free pair is how a free lands on the wrong exit path |
| raster/ftraster.c | 2/2 hunks FAIL | re-port stack->heap onto the rewritten worker |
| smooth/ftgrays.c | 3 of 8 hunks FAIL | same; 2.11-2.13 restructured `gray_TWorker` use |

**The rule for every stack->heap hunk:** count the function's exits in 2.14.3. Each one
must free, and none may free twice. The diff cannot show either; the function can.
**The module set stays 2.10.4's.** 2.14's default `config/ftmodule.h` adds three
renderers: `ft_sdf_renderer_class`, `ft_bitmap_sdf_renderer_class` and
`ft_svg_renderer_class`. win32k never asks for SDF or SVG rendering, so those modules
would be kernel-mode code reachable only from a font that asks for them. Guard the three
lines `#ifndef __REACTOS__`, which makes a 15th patched file in 2.14 terms (aflatin2.c
leaves). Do not vendor `src/sdf` or `src/svg`. `CMakeLists.txt` keeps upstream's
`BASE_SRCS` minus `sdf.c` and `svg.c`, exactly as it does today. Keep
`FT_CONFIG_OPTION_SVG` and `USE_PNG` off. `src/gzip` moved to zlib 1.3's layout
(`infblock`/`infcodes` gone): take upstream's directory whole. Vendoring policy is
unchanged: no `gxvalid`, `otvalid`, `tools`, `src/base/ftdebug.c`, `ftver.rc` or build
chaff.

## ABI: bindgen of the public headers, 2.10.4 vs 2.14.3

Done on all three targets; identical result on each. Struct SIZES are unchanged. SIX
structs changed field TYPES, and two were removed from the public headers:

- `FT_Outline`: `n_contours`, `n_points` and `contours` go `short` -> `ushort`, and
  `tags` goes `char` -> `uchar`. 2.14 raised the point limit to 65535.
- `FT_Span.x` goes `short` -> `ushort`. `FT_Data.length` goes `FT_Int` -> `FT_UInt`.
- `PS_FontInfoRec.italic_angle` goes `FT_Long` -> `FT_Fixed` (same width). The two
  CID records change only by embedding it.
- `PS_DesignMap` and `PS_BlendRec` are removed.

**Consumer exposure** is win32k-rust's `freetype.rs` (the GetGlyphOutline walk, about
20 sites) and ftfd-rust. Neither uses `FT_Span`, `FT_Data`, `italic_angle`, the CID
records or the removed pair. The outline walk casts every changed field `as i32`, which
is value-identical below 32768 and correct above it. **Regenerate the committed
islands** (`win32k-sys/src/bindgen_*.rs`, `ftfd-rust/src/types_*.rs`) from the new
headers, then `cargo check` all three targets. A type mismatch there is a compile error,
which is the point. `FT_Bitmap_Convert_ReactOS_Hack` has one caller and is carried by
the ftbitmap patch.

**The outline-walk sites (re-check each after the port):** `win32k-rust/src/freetype.rs`,
23 reads in the two GetGlyphOutline walkers (ftfd-rust has none).
- `n_contours` at 4683 and 4775.
- `contours[c]` at 4684, 4702, 4719, 4726, 4736, 4789, 4815, 4851 and 4859.
- `tags[p]` at 4704, 4720, 4721, 4727, 4737, 4791, 4809, 4819, 4852, 4853 and 4860.

Every one is `<field> as i32`, compared against `i32` loop counters (`contour`, `point`).
`ushort as i32` zero-extends, so a count of 32768 or more stays positive. None of the
sites assumed sign-extension, because 2.10's `short` capped the counts at 32767. Every
`tags` read is masked with `& FT_Curve_Tag_On` (bit 0), so `char` -> `uchar` cannot
change a result. After regenerating the islands, re-grep these lines. A NEW cast to
`i16` or `c_short` is the regression to look for.

## Grading (beyond the smoke marker)

Font rendering regresses silently, and the marker cannot see it. Do each step on i386,
amd64 and arm64, with `VIBEOS_TRIM=0`, BEFORE and AFTER the bump:

1. **Screenshots.** Take `qemu/<arch>_smoke.png` at the marker, plus a later one once
   the taskbar has rendered. Compare title bars, desktop icon labels and taskbar text.
   Pixel-diff them, and treat any change in a glyph region as a finding to explain.
2. **apitests** (`modules/rostests/apitests`): gdi32 (CreateFontIndirect,
   GetGlyphOutline, GetTextExtentPoint, GetKerningPairs, AddFontResource), fontext,
   uxtheme.
3. **winetests** (`modules/rostests/winetests`): gdi32 `font`, uxtheme.
   Steps 2 and 3 are one payload, `tools/payloads/fontgrade` (the apitest sweep runner
   over those five suites): `VIBEOS_TRIM=0 VIBEOS_PAYLOAD=fontgrade ./vibeos-cli build
   --arch A --apitests --winetests "gdi32 uxtheme"`, then `./vibeos-cli smoke --arch A
   --payload fontgrade`. Diff the `[APITEST:...]` lines of the two runs.
4. Pass counts must not drop. A new failure is a regression until a 2.14 behaviour
   change explains it.

## Port status (2026-12-04)

**DONE: LANDED 2026-12-04 in batch 263 (master 94e6b5661b6), gate all OK on all three arches,
screenshots eye-checked against 262 by the integrator.** The source port is DONE, in its own git repo at
`~/vibeos-rust-staging/freetype-2.14.3/`. Its first commit is pristine 2.14.3 (the
vendored file set), and there is one commit per re-derived file. The tarballs are beside
it, along with `ft-perfile/` (the 2.10.4 patch split per file) and `ft-tools/`:
- `exits.py` lists every return/goto of each malloc'ing function.
- `unros.py` strips the `__REACTOS__` regions. With `__REACTOS__` undefined, **every
  patched file is byte-identical to pristine 2.14.3**; re-run it after any touch.

| File | How it came over |
|---|---|
| ftoption.h, ftbitmap.h, base/ftbitmap.c, cid/cidgload.c, psaux/psintrp.c, sfnt/ttsbit.c, type1/t1gload.c | applied with no fuzz; every exit read |
| sfnt/ttcmap.c, builds/windows/ftdebug.c | re-placed by hand (context changed) |
| config/ftmodule.h | NEW guard: the SDF and SVG renderers are kept out |
| autofit/{afcjk,aflatin}.c | re-derived; `Exit:` touches only `metrics` |
| autofit/afmodule.c | re-derived. The 2.10.4 port freed both pointers on a failed malloc and again at `Exit:` (a pool double free). Upstream ReactOS had already fixed that in 2.10.4, arriving with our sync f10c6e53844; the 2.14 port matches it |
| raster/ftraster.c | re-derived for 2.14's split (the pool moved into `Render_Glyph`). **Fixes a live 2.10.4 leak:** `ft_black_render` mallocs about 16 KB before nine early returns that never free it, two of which are success paths (empty outline, zero-size target). So a monochrome render of an empty glyph leaks pool today. |
| smooth/ftgrays.c | re-derived; one `Exit:` each for the pool and the worker |
| autofit/aflatin2.c | gone in 2.14; nothing to carry |

**Done since:** the ftraster leak is hotfixed on 2.10.4 (0c0c9c13130). The first BEFORE runs
are in `ft-baseline/before{.try1,.try2,}/`. They are NOT a noise floor: each was a different
tree, and the five gdi32 subtests that ran first changed the font state (see the wine_vdmx
entry in the roadmap's Known bugs). The real BEFORE is `ft-baseline/before2/`: one build per
arch at its `HEAD` file, smoked twice (`run-<arch>-A`, `run-<arch>-B`). A vs B is the noise
floor; take AFTER the same way and diff with `tools/payloads/fontgrade/summarize.py --diff`.

**The file set (measured against the staging tree):** 2.14.3 drops 15 files we vendor
(afangles, aflatin2, afwarp, afwrtsys.h, ttsubpix, and gzip's infblock/infcodes/infutil). It
adds 33 (dlg, the HarfBuzz glue in autofit, ttgpos, ttsvg, the zlib 1.3 gzip files, ...).
Every file `CMakeLists.txt` names exists in 2.14.3. HarfBuzz and `FT_DEBUG_LOGGING` stay
off, so the new autofit and dlg files are compiled out.

**The noise floor (before2, 7c5f8889098, measured):** A vs B is identical on i386 and arm64.
amd64 moves only at gdi32 winetest `font.c:1328`, `:1331` and `:3319` (glyph-origin and ABC
width checks), by a few occurrences each, so an AFTER change at those three amd64 sites is
noise unless it exceeds that spread. wine_vdmx reads 0 in all six runs. Totals per run: i386
fail 6114, amd64 6231-6232, arm64 6143, over 101 subtest rows, 0 timeouts, 0 bugchecks.

**SWAPPED (d82b724a354).** The tree is 2.14.3, the islands are regenerated (cargo check 0
errors x3 targets, both crates), freetype.patch round-trips against pristine 2.14.3, and
vendor.yaml is current. The win32k-sys generator needed a fix to run at all (canonical-path
flags), and the islands' unrelated post-sync drift landed first, separately (780414ff18b), so
the bump's island diff is FreeType only.

**GRADED (2026-12-04) — no regression on any arch.** AFTER is `ft-baseline/after/` (d82b724a354).
`ft-baseline/after.STALE-OBJECTS/` is an invalid first attempt: rsync -a kept the staging
mtimes, so ninja did not recompile FreeType (field manual, "A vendor drop copied with
`rsync -a`"). The valid run's shipped ftfd.dll carries 2.14.3 code on all three arches (its
tricky-font table has 2.14's `DFMing`).
- **Test counts (summarize.py --diff, before2 vs after, A and B):** arm64 identical; i386 run A
  identical, run B +1 each at `font.c:1328/1331` (also after A vs after B: noise); amd64 moves
  only at the three noise sites. No new failing site anywhere; 0 timeouts, 0 bugchecks.
- **Screenshots:** every difference is the taskbar clock, the size grip, or capture timing
  (i386 before2-A caught the desktop before its icons drew). Glyph regions are pixel-identical.
- **wine_vdmx:** 0 after as before, so the wrong height is ours, not FreeType's (roadmap
  Known bugs).

**Owed:** nothing for the bump itself once it lands. The wine_vdmx fill is in Known bugs.

## Order

1. ~~Correct the registry and regenerate the 2.10.4 patch~~ (2026-12-04).
2. Take the BEFORE baselines (screenshots + test counts) on the current tree.
3. Drop in pristine 2.14.3 (same file set; new modules excluded) and re-port the 15
   files: offsets first, then fuzz, then the two rasterizers.
4. Regenerate the islands, `cargo check` all three arches, then build each.
5. Smoke x3 per arch, then the AFTER baselines. Diff them.
6. Regenerate `freetype.patch` against 2.14.3 (round-trip check), and update `vendor.yaml`
   (version probe, staleness, review) and the roadmap's stale-vendored entry.
