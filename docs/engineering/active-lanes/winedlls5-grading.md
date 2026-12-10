# winedlls5 — rsaenh / cryptui / qmgr / odbccp32 port + cohab-flip grading

Lane `winedlls5` (worktree `vibeos-winedlls5`, from master 24134300dd7) ports rsaenh.dll,
cryptui.dll, qmgr.dll and odbccp32.dll to Rust (`sdk/lib/rust/<m>-rust`) with `rustconv port`
(Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and grades every flip
against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle) — the ieflip /
winedlls4 shape. Grading record: `~/vibeos-rust-staging/winedlls5-grades/`.

## RESUME HERE

Done: profile_derive (no ERROR findings, all four), estimate, derive/scaffold/island,
`port translate --escalate` (all TUs have bodies), table review, macros, integrate/resolve,
crate-repair + hand fixes: **all four crates `cargo check` clean on i386/amd64/arm64**, and
the pre-flip body audit (`~/vibeos-rust-staging/winedlls5-grades/bodyaudit.py`) is clean
apart from two reviewed lows.
Next: `port flip` x4 + `port oracle`, build + smoke x3, then `grade.sh` / `chain.sh`.
Static libs resolve needs (`ninja wine symcrypt wine_dll_register wine_dll_canunload
uuid_c`) are built in all three build dirs.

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

- `conventions.KW_TO_CONV["SYMCRYPT_CALL"] = "cdecl"`. An earlier commit on this branch had
  it `fastcall`, read off the header's i386 branch; but without `__WINE_PE_BUILD`
  symcrypt_internal.h defines SYMCRYPT_IGNORE_PLATFORM and SYMCRYPT_CALL is EMPTY on every arch
  (`clang -E` of implglue.c; libsymcrypt.a's i386 imports are `_SymCryptCallbackAlloc`, not
  `@..@4`). Caught before the flip; the callbacks are cdecl everywhere.
- `fact_seal`: a sealed fact used as a return TYPE is refused (qmgr's
  `-> __RUSTCONV_FACT_0000__` unsealed to `-> S_OK`, and resolve then classified S_OK as a
  type and never defined it). Test `test_fact_seal_return_type.py`.
- `sdk_macros`: an untyped operand of a `(SIZE_T)`-cast side is cast to bindgen's SIZE_T, not
  usize (SYMCRYPT_ASYM_ALIGN_UP was `u64 & usize`). Test in `test_sdk_macros.py`.
- `prelude_resolve`: a cargo cell's `.delay_import_lib(..)` specs count as import libraries
  (cryptui delay-imports wintrust/urlmon: WinVerifyTrust & co. were refused). Test
  `test_resolve_cell_delay_imports.py`.
- `body_audit`: new `revived` finding -- a callee the C reaches ONLY on never-compiled lines
  (`#ifndef __REACTOS__`) that the Rust runs live (`if false {..}` renderings excepted).
  Test in `test_body_audit.py`.

- `conventions.KW_TO_CONV["SYMCRYPT_CALL"] = "fastcall"` (i386 `__fastcall`, empty elsewhere):
  the scanner dropped `void SYMCRYPT_CALL SymCryptRsaSelftest(void)` and the SymCrypt callbacks
  the vendored library calls as fastcall would have been cdecl. Test `test_scanner_symcrypt_call.py`.
- fact_seal sizeof recovery (above).

## Rust bugs found before the flip (all fixed in place)

- cryptui: five dialog procs ran Wine's `#ifndef __REACTOS__` cleanup (`ImageList_Destroy`,
  `free(data)`) AND ReactOS's WM_DESTROY `HeapFree` of the same data -- a double free per
  dialog; one also passed `data` itself to ImageList_Destroy. Two more rendered the arm as
  `if false {..}` (faithful, kept).
- rsaenh: `SYMCRYPT_ENVIRONMENT_DEFS(..)` (implglue.c:35) was left as a comment, but it DEFINES
  SymCryptInit/SymCryptFatal/SymCryptCpuFeaturesNeverPresent/SymCryptInjectError, which
  libsymcrypt.a imports -- hand-ported from the `clang -E` expansion.
- rsaenh `rsa_encrypt`: `buf[SYMCRYPT_SIZEOF_INT_FROM_BITS(64) + ..]` became `[BYTE; 64 + ..]`;
  the macro is 1 digit (16 B) + sizeof(SYMCRYPT_INT). Fixed to the expansion.
- odbccp32 `SQLConfigDataSourceW`: TRACE loop swapped its two calls (`TRACE(lstrlenW(p))`,
  `p += debugstr_w(p) + 1`); rustc caught it (E0369). qmgr `SetRemoteName`: FIXME argument
  `impl_from_IBackgroundCopyFile2(Val)` for `debugstr_w(Val)`. Both call-token permutations
  the call seal cannot see by design.
- rsaenh `rsa_decrypt`: `SymCryptCrtSolve` got the prime/inverse arrays at the wrong
  indirection (`*const MODULUS` for `**`); cryptui: `.u.` for anonymous unions, a
  `let SetLastError = 0;` shadowing the API, `match` arms missing `_ =>`, a callback typed
  `INT_PTR` where PFNPROPSHEETCALLBACK returns int.

## Tables read by hand against the C (all clean)

rsaenh `aProvEnumAlgsEx` (125 rows incl. zero padding, script-diffed), `build_hash_signature`'s
9 OID descriptors (byte-diffed); cryptui `defaultStoreList`, `publisherStoreList`
(its `IDS_WARN_REMOVE_PLURAL_DEFAULT` slot is the C's own), `v1_fields`, `prop_id_map`,
`listItems`.
