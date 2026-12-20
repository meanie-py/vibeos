> **Archived 2026-12-20** because bcrypt, wbemdisp, hnetcfg and inetcomm are ported, graded equal to their C and on master (138e3389c09). Leftovers are in the roadmap ledger.

# winedlls6 — bcrypt / wbemdisp / hnetcfg / inetcomm port + cohab-flip grading

Lane `winedlls6` (worktree `vibeos-winedlls6`, from master 3122f4e7722) ports bcrypt.dll,
wbemdisp.dll, hnetcfg.dll and inetcomm.dll to Rust (`sdk/lib/rust/<m>-rust`) with
`rustconv port` (Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and
grades every flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`,
c_oracle), the winedlls4/winedlls5 shape. Grading record: `~/vibeos-rust-staging/winedlls6-grades/`.

The branch merges `winedlls4` (finished: cmp-polarity / list-walk lints, fix_exports, trace_restore)
and carries winedlls5's rustconv Python fixes (SYMCRYPT_CALL cdecl, fact-seal sizeof recovery).

## RESUME HERE

DONE. All four crates are flipped, and every module x arch was graded against its own C
(`<m>_c`, shipped as `system32\<m>.dll` by the `<m>winetestc` payloads). After the fixes below,
the Rust matches the C failure-for-failure on every one of the 12 cells. Full `vibeos-cli check`
is WARN only (generated_manifests_fresh: cannot judge before the gate's builds), and
`check-tooling` passes. Remaining work is the Owed list. To re-grade one cell:
`bash ~/vibeos-rust-staging/winedlls6-grades/grade.sh <arch> <m>winetest <m>winetestc`, then
`faildiff.py` / `table.py` in that directory.

bcrypt is a KnownDLL; every `<m>winetestc` payload ships `<m>_c.dll` AS `system32\<m>.dll`
(qmgr's shape), so on that boot the C is the only copy.

## Grading (winetest, Rust vs its own C; failing-line sets compared, not just counts)

| arch | module | Rust run | C run | result |
|---|---|---|---|---|
| i386 | bcrypt | 20261210-094428-UCF9Bc | 20261210-095857-4EhuiK | 23506 tests / 6 fail, identical |
| i386 | wbemdisp | 20261210-100828-lmaApr | 20261210-101638-I0uwDq | 4 fail then AV, identical (*) |
| i386 | hnetcfg | 20261210-102424-cNshtV | 20261210-103318-u7IGAa | 20 / 1, identical |
| i386 | inetcomm | 20261210-104159-M5w5eN | 20261210-105259-a0jJvV | mimeintl 52/40, mimeole 422/20; same lines (**) |
| amd64 | bcrypt | 20261210-075925-4ft4Lq | 20261210-081446-VBMY26 | 23506 / 6, identical |
| amd64 | wbemdisp | 20261210-082334-ekBCTj | 20261210-083354-MXOadR | 4 fail then AV, identical (*) |
| amd64 | hnetcfg | 20261210-083932-zlcueq | 20261210-085037-FNCiEH | 20 / 1, identical |
| amd64 | inetcomm | 20261210-091600-9YA05o | 20261210-093249-0qxale | mimeintl 52/38, mimeole 422/20, identical |
| arm64 | bcrypt | 20261210-083627-e7xMxk | 20261210-062611-54amzg | 23506 / 6, identical (was 45 before the RSA fix: 20261210-062156-CV0AK3) |
| arm64 | wbemdisp | 20261210-063601-4d2gff | 20261210-075746-Rz8ZVN | 89 / 2, identical |
| arm64 | hnetcfg | 20261210-080620-7D7Aoh | 20261210-081446-w9ofER | 20 / 1, identical |
| arm64 | inetcomm | 20261210-082114-SqzYM9 | 20261210-082818-35lYHC | mimeintl 52/40, mimeole 422/20, identical |

Run dirs are `/tmp/vibeos-cli/<id>-smoke-<arch>`. The plain smokes on the flipped tree passed
on all three arches.

(*) On x86, wbemdisp's `IEnumVARIANT_Next` returns S_FALSE at wbemdisp.c:358 (the WMI query
yields no rows), and the test calls through a null `V_DISPATCH` at :363. That is 0xC0000005
in the TEST, with the C and the Rust alike. On arm64 the query returns rows and the suite
completes.
(**) The two lines the Rust and C runs differ on, mimeintl.c:179/193, fail on both sides. Their
messages print the test's own uninitialized stack: `mlang_getcsetinfo` fails with 80040154
(mlang not registered) and `GetCharsetInfo` fails with 800cce05, so the values are stack
addresses 8 bytes apart. Most of mimeintl fails on the C as well, for the same reason.

The hnetcfg `tid_id` divergence (below) is not exercised: `policy` never asks for an
INetFwRule-or-later typeinfo.

## Spend (Haiku 5.5)

TU-line spend from the translate runs (escalate pass 2 rounds to $0); `spend.py` over
`.responses/*/meta.json` gives $0.3647 for all four. No re-buys.

| module | floor (estimate) | cap | spent |
|---|---|---|---|
| bcrypt | $0.02 | $1.50 | $0.1225 |
| wbemdisp | $0.02 | $1.00 | $0.0458 |
| hnetcfg | $0.04 | $2.00 | $0.1159 |
| inetcomm | $0.06 | $3.00 | $0.1638 |
| total | $0.14 | $7.50 | $0.448 |

## Bugs found and fixed (in the Rust, against the C)

- bcrypt `import_rsa_key` (found by grading: arm64 Rust 45 failures vs C 6): read the exponent at
  `(blob as *const UCHAR).add(1)` for the C's `(const UCHAR *)(blob + 1)`. That steps 1 BYTE
  instead of one BCRYPT_RSAKEY_BLOB, so every RSA private import, sign and verify failed
  with STATUS_INTERNAL_ERROR. New lint `scan_struct_step_vs_c` catches the shape against the
  C twin; it found no other site in the tree.
- hnetcfg `find_port_mapping`: `wcscmp(protocol, ..) != 0` for `!wcscmp` (scan_cmp_polarity_vs_c).
- inetcomm protocol.c's location search: `found = !lstrcmpW(..)` was a BITWISE not (always
  truthy), and the do/while exit beside it, `!(!found != 0)`, was inverted, so a match never
  ended the loop. Now `== 0` and `found != 0`.
- bcrypt `get_rc4_property` / `get_hkdf_property` / `get_chacha20_poly1305_property`:
  `wcscmp(prop, BCRYPT_BLOCK_LENGTH) != 0` for the C's `!wcscmp` (scan_cmp_polarity_vs_c).
- hnetcfg `tid_id`: the C table has 11 IIDs for a 13-entry `enum type_id` (no INetFwRule/
  INetFwRules), so every tid from INetFwRule_tid on maps to the wrong IID and
  IStaticPortMapping_tid reads past the end. The Rust follows the enum (a C bug, fixed in Rust).
- inetcomm smtp `szCommandFormat` arrays sized one short of the C (`RCPT TO`, `MAIL FROM`),
  and the `len` for HeapAlloc came from that size: a one-byte heap overrun by sprintf. All
  sites now `size_of_val(&szCommandFormat)`.
- inetcomm: an invented `extern "system" fn IMimeAllocator_AddRef` import shadowed the
  COBJMACROS wrapper (would not link); a local `&str __wine_dbch___default` shadowed the
  channel storage; `IID_NULL` -> `GUID_NULL`; `stricmp` linked as `_stricmp`.
- Six debug lines (hnetcfg x5, inetcomm x2) logged `impl_from_X(arg)` where the C logs
  `debugstr_w/a(arg)` -- see the call_seal fix below.

## Tool fixes on this branch

- call_seal `_extra_calls_by_name`: a sealed callee written by NAME on top of all its tokens
  is rejected (the model unsealed `impl_from_X(iface)` by hand and spent the token on the
  debug-strip's unsealed `debugstr_w(arg)`). Test: test_call_seal_token_spent_elsewhere.py.
- sdk_macros: a `void *` parameter slot casts a reference via `as *const _` first
  (`IsEqualIID(riid, &IID_X)` was E0606 through the macro at all 43 inetcomm call sites). Test in test_sdk_macros.py.
- prelude_resolve: a C++ bindgen island (`LANG_ARGS -x c++`) never outvotes a C declaration;
  tftpd's island had given strstr/strchr the C++ `const char *` return. Test:
  test_resolve_cxx_island.py.
- gen_driver_types: hnetcfg arm UNBLOCKs IStream (port.c's COBJMACROS IStream_Release).

- wide_seal: a sealed wide token in a turbofish (`size_of::<TOKEN>()`) restores as the array
  TYPE, not its value. That was the MimeOleObjectFromMoniker reject. Test in test_wide_seal.py.
- vibeos-lint `scan_struct_step_vs_c` (above), accounted in tools/test_scanner_controls.py.
- lint-baseline: STATE_DONE (inetcomm pop3 = 3, netsh = 5) are two unrelated file-local enums.

## Owed

- A rustconv fix for the model naming a C ANONYMOUS union member (bcrypt's preamble said `u`;
  renamed by hand to `__bindgen_anon_1` so crate-repair's anon_union_field routes).
- inetcomm `MimeOleObjectFromMoniker` is banked by `port hand`; the wide_seal turbofish fix
  covers its reject, but it was not re-audited by a paid re-run (none was bought).
- mlang is not registered on the image (80040154), so most of inetcomm mimeintl fails on the C
  as well. That logic is effectively ungraded until mlang is registered.
- wbemdisp past wbemdisp.c:358 is graded on arm64 only (on x86 the WMI query returns no rows
  and the test faults in itself).
- Mid-body TRACE lines that trace_restore does not restore are still dropped.
- trace_restore emits uncast variadic args (E0617, fixed by crate-repair's
  variadic_promotion afterwards); it should promote itself.
