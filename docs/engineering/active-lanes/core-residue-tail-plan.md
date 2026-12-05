# Core residue tail

Owner: the CRT lane (msvcrt-homebrew), assigned 2026-12-04 by the user via control-plane.
Queued after the arm64 CRT float exports and the wine_vdmx `tmHeight` bug (roadmap Known
bugs). Budget: Haiku only (`-m haiku`), up to $15 per request; $199 of credit expires
2026-12-22.

**The surface** is about 37K live C/C++ lines in ~40 small pieces. Numbers are from
`python3 tools/port_audit.py --detail "<surface>"` on master 4c5b8248642. Re-run it before
starting a piece: never price from this list.

## Order of work, per piece

1. `port_audit` on current master. Is it still live, and is it already owned?
2. **Classify before translating ($0).** Data tables, compile-time asserts and test-only code
   may belong in `vendor.yaml` / `excluded`, not in the translation queue.
3. `profile_derive` (blocking ERRORs), then `rustconv estimate` with the Haiku row, then
   `translate --seal-facts --seal-calls --seal-wide -m haiku`, then `crate-repair` x3 arches.
   Read the UNVERIFIED CONSTANTS findings.
4. Cohab flip -> cargo cell -> `vibeos-cli gate`; difftest/c_oracle where a host harness reaches.

## The pieces

1. **Leftovers in modules that already flipped:**
   - print UI: localmon/ui 694, printui 258, ntprint 158;
   - CTF/IME: msctf 251, msctfime 197, msutb 65;
   - consrv 188, usersrv 165, ntgdi 170;
   - dxapi 59, dxgthk 26;
   - bthprops 67, normaliz 47;
   - ntdll etw/rtl 38, shimlib 33, win32u 31, csrlib 17;
   - shell extensions, ~40-76 each: acppage, cryptext, netshell, zipfldr, sendmail, stobject;
   - winlogon, services.
2. **Small apps:** tftpd (2.7K .cpp), rshell (653 .cpp), explorer (413 .cpp), filebrowser 51,
   svchost (229 .cxx), dhcpcsvc 63. The .cpp pieces need the C++ substrate lane's tooling.
3. **Test and boot-time C:** freeldr fdebug 761 and its installer 328, sehtest 314.
   `sdk/include/ndk/tests` (2.6K of compile-time layout asserts) is a CLASSIFICATION
   question (`excluded`, like Tests) before it is a translation one.
4. **Support libraries:** cmlib 8.8K, plus the crt math/string/misc pieces.
   - The GUID data libraries (strmiids, dxguid, uuid) are tables: classification versus
     translation, decided first.
   - **NOT ours: strmbase.** It goes with quartz, which upstream-sync translates as part of
     DirectX (control-plane, 2026-12-04).

## Decisions

- **`sdk/include/ndk/tests`: EXCLUDED (2026-12-05).** Every line is a `C_ASSERT_FIELD`
  (NDK struct offsets against each Windows release); `ndk_tests` links into nothing and emits
  no code. Rust gets these layouts by bindgen from the same headers. `port_audit.py` now has a
  "Header layout asserts" excluded rule (2,624 lines out of the core count).
- **GUID data libraries: TRANSLATE AS DATA, by generator, $0 (2026-12-05).** uuid (186 cargo
  cells link `engine:uuid`), dxguid, strmiids, mfuuid, dmoguids are `DEFINE_GUID`/WIDL `_i.c`
  tables with no code. The precedent is `guids-rust` (8e61fee3e68: wdmguid/poguid/ioevent ->
  217 `#[no_mangle]` statics "from the built archives"), but the tool that generated it was
  never committed. So: a `tools/codegen` command that reads the GUID symbols and bytes from a
  built archive and emits the Rust statics, applied to the five libraries; no LLM involved.
  Measured on libuuid.a (2026-12-05): 2,837 GUID symbols, byte-identical across i386/amd64/
  arm64. Most sit in their own 16-byte `.rdata$<NAME>` section, but 142 (`FOLDERID_*` and
  similar) share one `.rdata` at offsets, so the generator must read symbol section+value, not
  section names. Duplicates across objects are expected (COMDAT), so dedupe by name; but a name
  with TWO VALUES must be refused, not picked. There is one today: `IID_ITfLMLattice`. The
  hand-written `sdk/lib/uuid/ctffunc_g.c:28` copied `IID_ITfFnAdviseText`'s bytes
  (`3527268B-7D53-...`), while `ctffunc.idl:443` and the WIDL object both say
  `d4236675-a5bf-4570-9d42-5d6d7b02d59b`. Which one a consumer gets depends on archive member
  order. The IDL value is right, and Microsoft's metadata agrees (windows-rs: ITfLMLattice
  `0xd4236675_...`, ITfFnAdviseText `0x3527268b_...`). The `_g.c` line is fixed (72e176949ce);
  the generator must still refuse any name with two values.
- **cmlib: NOTHING TO TRANSLATE, retired the dead target (2026-12-05, b9a8fedb59e).** cmlib-rust
  has covered the kernel for a while, and every loader links it with `--features bldr`. The
  8.8K "live" lines were the cmake `blcmlib` target, which nothing linked and which compiled
  only because its directory's `all` listed it. Support libraries 81% -> 87%. $0.

## Status

2026-12-05: ndk/tests excluded, GUID decision made, cmlib retired, ITfLMLattice fixed. Next:
the GUID generator, then the per-piece queue. Spend so far: $0.
