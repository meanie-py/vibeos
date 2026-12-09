# winedlls4 — advpack / mpr / mapi32 port + cohab-flip grading

Lane `winedlls4` (worktree `vibeos-winedlls4`, from master a5aac116bce) ports advpack.dll,
mpr.dll and mapi32.dll to Rust (`sdk/lib/rust/{advpack,mpr,mapi32}-rust`) with
`rustconv port` (Haiku, sealed), flips each cargo cell to its body crate, and grades every
flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle), the
ieflip shape (`ieflip-grading.md`). Grading record: `~/vibeos-rust-staging/winedlls4-grades/`.

## RESUME HERE

- [ ] profile_derive ×3 (needs a configured build dir: generated IDL headers)
- [ ] estimate (Haiku) ×3; budget $15 total
- [ ] port translate ×3
- [ ] crate-repair + residual fixes
- [ ] flip + build + smoke ×3 arches
- [ ] grade (Rust vs C winetest, per subtest per arch)
