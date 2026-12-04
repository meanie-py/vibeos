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
  2.10.0, but `freetype.h` says 2.10.4. The tree is pristine 2.10.4 plus **14** files,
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
| autofit/{afcjk,aflatin,aflatin2,afmodule}.c | applies with fuzz 2-3 | re-derive by hand: fuzz on a malloc/free pair is how a free lands on the wrong exit path |
| raster/ftraster.c | 2/2 hunks FAIL | re-port stack->heap onto the rewritten worker |
| smooth/ftgrays.c | 3 of 8 hunks FAIL | same; 2.11-2.13 restructured `gray_TWorker` use |

**The rule for every stack->heap hunk:** count the function's exits in 2.14.3. Each one
must free, and none may free twice. The diff cannot show either; the function can.
2.14 also adds `src/sdf`, `src/svg` and `src/dlg`. Leave them out of `CMakeLists.txt`
unless `ftmodule.h` needs them, and keep `FT_CONFIG_OPTION_SVG` and `USE_PNG` off.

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
4. Pass counts must not drop. A new failure is a regression until a 2.14 behaviour
   change explains it.

## Order

1. ~~Correct the registry and regenerate the 2.10.4 patch~~ (2026-12-04).
2. Take the BEFORE baselines (screenshots + test counts) on the current tree.
3. Drop in pristine 2.14.3 (same file set; new modules excluded) and re-port the 14
   files: offsets first, then fuzz, then the two rasterizers.
4. Regenerate the islands, `cargo check` all three arches, then build each.
5. Smoke x3 per arch, then the AFTER baselines. Diff them.
6. Regenerate `freetype.patch` against 2.14.3 (round-trip check), and update `vendor.yaml`
   (version probe, staleness, review) and the roadmap's stale-vendored entry.
