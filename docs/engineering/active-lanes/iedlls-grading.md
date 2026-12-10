# iedlls — ieframe / shdocvw port + cohab-flip grading

Lane `iedlls` (worktree `vibeos-iedlls`, from master 3adaa8281bf) ports ieframe.dll (19 TUs,
~13.5K C lines) and shdocvw.dll's two C TUs (shdocvw_main.c, shlinstobj.c; its `.cpp` sublib
stays C++) to Rust with `rustconv port` (Haiku, sealed facts/calls/wide), flips each cargo cell
to its body crate, and grades every flip against Wine's winetest run on the module's own
pre-flip C (`<m>_c`, c_oracle) — the winedlls4 shape. Grading record:
`~/vibeos-rust-staging/iedlls-grades/`.

## RESUME HERE

In progress: arm64 build (with `--winetests "ieframe shdocvw"`) to provision generated headers,
then `profile_derive` + `port derive` for ieframe.

- Payloads: `tools/payloads/ieframewinetest` (Rust, suites ieframe + shdocvw),
  `ieframewinetestc` (system32\ieframe.dll = ieframe_c), `shdocvwwinetestc`
  (system32\shdocvw.dll = shdocvw_c). The ieframe winetest stays OUT of the image's rostests
  list ("Gecko not installed"); `--winetests` builds it for the payload only.
- Budget: both modules together under $15 (Haiku).
