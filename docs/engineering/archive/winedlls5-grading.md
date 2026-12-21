> **Archived 2026-12-20** because rsaenh, cryptui, qmgr and odbccp32 are ported, graded equal to their C and on master (e8715d79d2e). Leftovers are in the roadmap ledger.

# winedlls5 — rsaenh / cryptui / qmgr / odbccp32 port + cohab-flip grading

Lane `winedlls5` (worktree `vibeos-winedlls5`, from master 24134300dd7) ports rsaenh.dll,
cryptui.dll, qmgr.dll and odbccp32.dll to Rust (`sdk/lib/rust/<m>-rust`) with `rustconv port`
(Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and grades every flip
against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle) — the ieflip /
winedlls4 shape. Grading record: `~/vibeos-rust-staging/winedlls5-grades/`.

## RESUME HERE — grading COMPLETE (2026-12-12)

All 12 module×arch runs graded after the merge (tip of origin/master merged 2026-12-11). **Each
one is identical to the C**: the same per-test pass/fail counts and the same failing-assertion
set (`rvc.py`). Records: `~/vibeos-rust-staging/winedlls5-grades/`, including `runs/<run id>/`
(summary + serial), `tables-run2-arm64.txt`, `tables-run3.txt` and `runs.txt`.

| module | arch | Rust = C (pass/fail) | runs (Rust / C) |
|---|---|---|---|
| rsaenh | arm64 | 4433/10 | 20261212-004337-vHPMvc / 20261212-005256-dNGeGo |
| rsaenh | amd64 | 4433/10 | 20261212-023311-279ATA / 20261212-023954-EKLLJt |
| rsaenh | i386 | 4433/10 | 20261212-090408-UOLwB8 / 20261212-075114-qfPrkc |
| cryptui | arm64 | 30/0 | 20261212-010232-cPbXj3 / 20261212-010830-C6TkYo |
| cryptui | amd64 | 30/0 | 20261212-025039-IWcFIv / 20261212-025934-R5EYm4 |
| cryptui | i386 | 30/0 | 20261212-080010-cJEM9K / 20261212-080722-xT9uuf |
| qmgr | arm64 | 4 subtests clean + `job` 152/32 | 20261212-011155-8lGDnn / 20261212-011608-pHCDy5 |
| qmgr | amd64 | 4 subtests clean + `job` 362/25 | 20261212-031122-hQ0Aap / 20261212-032520-VywH94 |
| qmgr | i386 | 4 subtests clean + `job` 363/25 | 20261212-081826-QMTyZY / 20261212-083155-5z4Qfx |
| odbccp32 | arm64 | 283/8 | 20261212-012050-NuKyYo / 20261212-012716-Mb2RZP |
| odbccp32 | amd64 | 283/8 | 20261212-033416-8CqHbx / 20261212-033908-HbQf5U |
| odbccp32 | i386 | 283/8 | 20261212-084453-yIFD1E / 20261212-085257-hwEcjd |

How the shared failures classify:
- **rsaenh 10:** C-shared.
- **odbccp32 8:** C-shared. These are the registry/driver-install assertions misc.c:859-1026.
- **qmgr `job`:** environment, and C-shared. BITS downloads `http://test.winehq.org/`; the
  timeouts, "unexpected state", and local copy/compare failures follow from that. The count
  varies by arch with timing, and on every arch Rust = C.

Lessons for the next grading lane:
- Grade the arches ONE AT A TIME, one build in the worktree at a time. Each queued build pins a
  12G disk reservation; two of mine starved the integrator (2026-12-11).
- Never edit a tracked file while a build runs. Doing so cost two builds with
  BUILD_INPUTS_MOVED.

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

## Rust bugs found by grading (fixed in place)

- rsaenh `aProvEnumAlgsEx` 2-D table decay (`[[PROV_ENUMALGS_EX; 25]; 5]`). C's
  `aProvEnumAlgsEx[personality]` is a ROW. The Rust cast the table to an ELEMENT pointer and
  then offset by personality, landing inside row 0.
  - Effect: every non-Base provider searched the wrong algorithm list. Enhanced CryptGenKey
    failed with NTE_BAD_ALGID, and the arm64 winetest cascaded into 369 failures (C: 10).
  - Fixed in two places: `get_algid_info` and the CALG_RC2 default-key-length read.
  - A tree-wide scan found no other instance. The other `as *const [T; N]` casts offset the
    row first; arabic/msi/wininet scale the index by the row width.
  - OWED: a vibeos-lint rule for "element-pointer cast of a 2-D array, then
    `.offset/.add(i)` with an unscaled index".

- rsaenh `delete_container_key`: C `if (!RegDeleteKeyA(..))` became `!= 0`. A real delete
  reported NTE_BAD_KEYSET, and deleting a missing container reported success (winetest
  rsaenh.c:3268 and :3475 on amd64). A sweep of all four crates for C `!Call(` versus Rust
  `Call(..) != 0` found no other site; cryptui's 21 CertGet* sites match the C in order.
- rsaenh `create/open/delete_container_key`: `CHAR buf[sizeof(RSAENH_REGKEY) + MAX_PATH]` became
  `[CHAR; MAX_PATH]`, a 27-byte stack overrun for a long container name. OWED: a lint for an
  array length that drops a `sizeof(..) +` term.
- cryptui `show_cert_stores`, qmgr `BackgroundCopyJob_Release`: see check, above.

## Tables read by hand against the C (all clean)

rsaenh `aProvEnumAlgsEx` (125 rows incl. zero padding, script-diffed), `build_hash_signature`'s
9 OID descriptors (byte-diffed); cryptui `defaultStoreList`, `publisherStoreList`
(its `IDS_WARN_REMOVE_PLURAL_DEFAULT` slot is the C's own), `v1_fields`, `prop_id_map`,
`listItems`.
