# winedlls6 — bcrypt / wbemdisp / hnetcfg / inetcomm port + cohab-flip grading

Lane `winedlls6` (worktree `vibeos-winedlls6`, from master 3122f4e7722) ports bcrypt.dll,
wbemdisp.dll, hnetcfg.dll and inetcomm.dll to Rust (`sdk/lib/rust/<m>-rust`) with
`rustconv port` (Haiku, sealed facts/calls/wide), flips each cargo cell to its body crate, and
grades every flip against Wine's winetest run on the module's own pre-flip C (`<m>_c`,
c_oracle), the winedlls4/winedlls5 shape. Grading record: `~/vibeos-rust-staging/winedlls6-grades/`.

The branch merges `winedlls4` (finished: cmp-polarity / list-walk lints, fix_exports, trace_restore)
and carries winedlls5's rustconv Python fixes (SYMCRYPT_CALL cdecl, fact-seal sizeof recovery).

## RESUME HERE

All four crates translated, compiled clean on i386/amd64/arm64, FLIPPED (cargo cells link the
body crate; only `rust_cohab_stub.c` is C) and c_oracle'd (`<m>_c`). Next: build x3 with
`--winetests`, smoke x3, then `chain.sh <arch>` in `~/vibeos-rust-staging/winedlls6-grades/`
(build + smoke + grade.sh over the eight payloads). Fill the grading table below.

bcrypt is a KnownDLL; every `<m>winetestc` payload ships `<m>_c.dll` AS `system32\<m>.dll`
(qmgr's shape), so the C is the only copy on that boot.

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

## Owed

- A rustconv fix for the model naming a C ANONYMOUS union member (bcrypt's preamble said `u`;
  renamed by hand to `__bindgen_anon_1` so crate-repair's anon_union_field routes).
- inetcomm `MimeOleObjectFromMoniker`: banked body fails the current wide-seal audit
  ("does not parse ... 0x006Du16", the `size_of_val(&L"mhtml:")` slot) though the shipped
  body is right; banked with `port hand`. Reproduce and fix the checker.
- trace_restore emits uncast variadic args (E0617, fixed by crate-repair's
  variadic_promotion afterwards); it should promote itself.
