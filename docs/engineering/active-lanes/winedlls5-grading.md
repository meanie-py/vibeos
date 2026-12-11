# winedlls5 — rsaenh / cryptui / qmgr / odbccp32 port + cohab-flip grading

Lane `winedlls5` (worktree `vibeos-winedlls5`, from master 24134300dd7) ports rsaenh.dll,
cryptui.dll, qmgr.dll and odbccp32.dll to Rust (`sdk/lib/rust/<m>-rust`) with `rustconv port`
(Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and grades every flip
against Wine's winetest run on the module's own pre-flip C (`<m>_c`, c_oracle) — the ieflip /
winedlls4 shape. Grading record: `~/vibeos-rust-staging/winedlls5-grades/`.

## RESUME HERE (parked 2026-12-10 for the fleet park until 12-11 evening)

**State.** Grading is PARTIAL. Nothing is running. `~/vibeos-rust-staging/winedlls5-grades/PAUSE`
exists, and runs.txt logs the stop of every runner script.

**The newest Rust fixes are not graded yet.** They came from the full check and from grading
(rsaenh delete_container_key, cryptui show_cert_stores, qmgr Release). No run has used a build
that contains them.

Grading so far. Rust = `<m>winetest`, C = `<m>winetestc` (the c_oracle `<m>_c.dll`). The run dirs
are copied to `~/vibeos-rust-staging/winedlls5-grades/runs/<run id>/`, and the tables to
`tables.txt` there.

| module | arch | Rust (pass/fail) | C (pass/fail) | runs (Rust / C) | verdict |
|---|---|---|---|---|---|
| rsaenh | arm64 | NO-END, 369 fail | 4433/10 | 20261209-233150-qDPMfv / 20261209-233606-zPEeW6 | Rust bug: 2-D table decay, fixed 3fd242a3a7b. Re-grade owed |
| rsaenh | amd64 | 4431/12 | 4433/10 | 20261210-035307-Tu0GxO / 20261210-040119-Pmt90h | Row fix confirmed. The 2 extra failures (rsaenh.c:3268, :3475) are the inverted RegDeleteKeyA test, fixed in the park commit. Re-grade owed |
| cryptui | arm64 | 30/0 | 30/0 | 20261209-234008-gpk4RJ / 20261210-035547-Csm43c | identical |
| qmgr | arm64 | 4 subtests clean; `job` 152/32 | build failed (BUILD_INPUTS_MOVED, my lint edit mid-build) | 20261210-040056-bmowwe / none | **C comparison owed.** `job` failures are 29x job.c:783 "unexpected state: 4" plus time-outs; most likely BITS without network |
| odbccp32 | all | none yet | none yet | | owed |
| all | i386 | none yet | none yet | | owed |
| cryptui/qmgr/odbccp32 | amd64 | none yet | none yet | | owed. The amd64 cryptuiwinetest build failed BUILD_INPUTS_MOVED |

Plain smokes, all green: arm64 20261209-232534-vvS0VN, i386 20261209-232858-wAg14J, amd64
20261210-014843-UisWCC.

**Exact next step.**
1. `rm ~/vibeos-rust-staging/winedlls5-grades/PAUSE`.
2. Run arm64 and amd64 in parallel:
   ```
   bash ~/vibeos-rust-staging/winedlls5-grades/grade.sh <arch> rsaenhwinetest rsaenhwinetestc cryptuiwinetest cryptuiwinetestc qmgrwinetest qmgrwinetestc odbccp32winetest odbccp32winetestc >> runs.txt
   ```
   Re-run all eight payloads, since the Rust changed.
3. AFTER amd64 finishes, never alongside it, run `bash tools/payloads/apitest/build.sh i386`,
   then grade.sh i386 with the same eight payloads.
4. Compare with `rvc.py <rust serial> <c serial>`. The serial log is `payload/*_serial.log`;
   rvc.py globs it.
5. Then run `./vibeos-cli check`. The last full check found the 6 new findings fixed below and
   has not been re-run since.

**Never run i386 and amd64 grading at once.** amd64 stages WOW64 from build-i386, and the two
chains deadlock on the build-i386 dir lock (BUILD_POLICY_REFUSED after 60m). **Never edit ANY
tracked file while a build runs.** A tools/ edit fails the build with BUILD_INPUTS_MOVED.

**check / check-tooling.**
- check-tooling: OK, 128/128 (20261209-212443-qrJUG5).
- Full check 20261210-034751-4jPygC: FAIL with 6 new findings, all handled in the park commit
  (lint unit tests pass):
  - Rust bugs fixed: cryptui show_cert_stores loop with no `i += 1` (an infinite loop when the
    cert manager opens); qmgr `BackgroundCopyJob_Release` `!ref_ == 0` (bitwise NOT, so jobs
    were never freed).
  - Lint false positives, with the rules fixed and tested: `compare_const_vs_c` counted a match
    guard `x if x == NM_CLICK` as a comparison; `verify_lost_exports` paired odbccp32-rust with
    dll/cpl/odbccp32 (odbccp32i's CPlApplet).
  - cryptui `show_import_ui` sizeof: spelled `size_of::<PROPSHEETPAGEW>()` as the C's
    `sizeof(pages[0])` resolves.
  - `scan_const_contradictions` MAX_STRING_LEN: cryptui 0x200 and wininet 0x400 are each their
    own C's value, a cross-module coincidence. Still open: a baseline row or a rule exemption is
    owed.
- Neither re-check (full check, and `--only` on the touched rules) has been run.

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
