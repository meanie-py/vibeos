# winedlls6 — bcrypt / wbemdisp / hnetcfg / inetcomm port + cohab-flip grading

Lane `winedlls6` (worktree `vibeos-winedlls6`, from master 3122f4e7722) ports bcrypt.dll,
wbemdisp.dll, hnetcfg.dll and inetcomm.dll to Rust (`sdk/lib/rust/<m>-rust`) with
`rustconv port` (Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and
grades every flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`,
c_oracle), the winedlls4/winedlls5 shape. Grading record: `~/vibeos-rust-staging/winedlls6-grades/`.

The branch merges `winedlls4` (finished: cmp-polarity / list-walk lints, fix_exports, trace_restore)
and carries winedlls5's rustconv Python fixes (SYMCRYPT_CALL cdecl, fact-seal sizeof recovery).

## RESUME HERE

In progress: base builds i386/arm64 done, amd64 headers-only. profile_derive clean (inetcomm's
VT_LPSTR/VT_LPWSTR ERROR is resolved by scaffold's clang facts). `port translate --escalate`
running for all four.

bcrypt is a KnownDLL; every `<m>winetestc` payload ships `<m>_c.dll` AS `system32\<m>.dll`
(qmgr's shape), so the C is the only copy on that boot.

## Spend (Haiku 5.5)

| module | floor (estimate) | cap | pass 1 | re-buy | total |
|---|---|---|---|---|---|
| bcrypt | $0.02 | $1.50 | | | |
| wbemdisp | $0.02 | $1.00 | | | |
| hnetcfg | $0.04 | $2.00 | | | |
| inetcomm | $0.06 | $3.00 | | | |
