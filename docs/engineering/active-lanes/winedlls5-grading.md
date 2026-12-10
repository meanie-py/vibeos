# winedlls5 — rsaenh / cryptui / qmgr / odbccp32 port + cohab-flip grading

Lane `winedlls5` (worktree `vibeos-winedlls5`, from master 24134300dd7) ports rsaenh.dll,
cryptui.dll, qmgr.dll and odbccp32.dll to Rust (`sdk/lib/rust/<m>-rust`) with `rustconv port`
(Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and grades every flip
against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle) — the ieflip /
winedlls4 shape. Grading record: `~/vibeos-rust-staging/winedlls5-grades/`.

## RESUME HERE

Done: profile_derive (no ERROR findings, all four), estimate, derive/scaffold/island,
`port translate --escalate` (all TUs have bodies), table review (below).
In progress: integrate → resolve → macros → crate-repair x3 arches.
Next: `port flip` x4 + c_oracle, build + smoke x3, then `grade.sh` / `chain.sh`.

## Spend (Haiku 5.5)

`translate: N TU(s), $X` lines, first pass + approved re-buy (cap $1 for the group):

| module | floor (estimate) | pass 1 | re-buy | total |
|---|---|---|---|---|
| rsaenh | $0.03 | $0.0922 | $0.0428 | $0.135 |
| cryptui | $0.03 | $0.1100 | $0.1508 | $0.261 |
| qmgr | $0.03 | $0.0391 | — | $0.039 |
| odbccp32 | $0.01 | $0.0654 | — | $0.065 |

`.responses/*/meta.json` totals run lower (`spend.py`): $0.116 / $0.229 / $0.046 / $0.052.
The first pass hit its 3x caps mid-TU on rsaenh.c and cryptui main.c; the coordinator approved
one capped escalate re-buy after a $0 checker-vs-C pass over the 33 rejects.

## Reject triage (first pass, 33 rejects: rsaenh 17, cryptui 16)

fact envelope missing 9 · call envelope missing 8 · does not parse 5 (+2 secondary) ·
fact envelope ignored 4 · sealed argument replaced by its real name 4 · call invented 2 ·
or-pattern 1. The in-run retry had recovered 4 before the cap.

- **Checker bug (fixed, test `test_fact_seal_sizeof_recovery.py`):** fact-seal recovery
  re-tokenized a dropped `sizeof(CRYPTKEY)` operand at the FIRST `CRYPTKEY` (a `*mut CRYPTKEY`
  type), which the sizeof restore then made `*mut core::mem::size_of::<CRYPTKEY>()`. 6 correct
  bodies rejected as unparseable; all 6 adopted at $0 after the fix.
- **Real model error:** implglue `init_hash_impl` flattened C's designated initializer
  (`[ALG_SID_SHA_256] = ...`) positionally — SHA-256 at index 5, not 12. The seal caught it;
  the re-bought body indexes by ALG_SID_*.

## Tool fixes on this branch

- `conventions.KW_TO_CONV["SYMCRYPT_CALL"] = "fastcall"` (i386 `__fastcall`, empty elsewhere):
  the scanner dropped `void SYMCRYPT_CALL SymCryptRsaSelftest(void)` and the SymCrypt callbacks
  the vendored library calls as fastcall would have been cdecl. Test `test_scanner_symcrypt_call.py`.
- fact_seal sizeof recovery (above).

## Tables read by hand against the C (all clean)

rsaenh `aProvEnumAlgsEx` (125 rows incl. zero padding, script-diffed), `build_hash_signature`'s
9 OID descriptors (byte-diffed); cryptui `defaultStoreList`, `publisherStoreList`
(its `IDS_WARN_REMOVE_PLURAL_DEFAULT` slot is the C's own), `v1_fields`, `prop_id_map`,
`listItems`.
