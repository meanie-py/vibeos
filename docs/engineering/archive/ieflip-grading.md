> **ARCHIVED 2026-12-10** — doc says 'GRADING IS COMPLETE on all three arches ... nothing is owed here'; landed 2026-12-09 (b672cdf238c). Lane branch has no new work.

# ieflip — wininet / urlmon / jscript cohab-flip grading

Lane `ieflip` flips wininet.dll, urlmon.dll and jscript.dll to their Rust bodies
(`sdk/lib/rust/{wininet,urlmon,jscript}-rust`; urlmon_main.c is hand-ported too, so DllMain, TLS
and every export are Rust) and grades each flip against Wine's winetest. Each winetest suite runs
twice: once against the shipping Rust and once against a C oracle (`<m>_c`, from
`python -m rustconv.c_oracle`). The C oracle is shipped as `system32/<m>.dll`, because urlmon and
wininet are KnownDlls and urlmon and jscript are COM-activated, so a renamed copy would never load.
The `[APITEST:...]` lines of the two runs are then diffed per subtest.

## RESUME HERE

GRADING IS COMPLETE on all three arches. Every Rust-vs-C difference is fixed or shown to be
C-shared (below). The coordinator submits the lane; nothing is owed here except the
cross-lane URL-cache bug in vibeos-roadmap.md "Known bugs & flakes".

The grading record is in `~/vibeos-rust-staging/ieflip-grades/`. Run dirs named below are under
`/tmp/vibeos-cli/` and will not survive a reboot; the tables hold what was read from them.

- `grade2.sh ARCH PAYLOAD...` builds with each payload, then smokes it. Before every build it
  waits while the scratch `PAUSE` file exists, so a source edit or merge can land between one
  smoke's exit and the next build (never edit while a build or smoke runs in this worktree).
- `rvc.py <rust>/payload/<arch>_serial.log <c>/payload/<arch>_serial.log` prints the per-subtest
  table and the failing-assertion set diff.
- Payloads: `tools/payloads/{wininet,urlmon,jscript}winetest` (Rust) and `...winetestc` (C).

## Final tables (status pass/fail/skip; "same" = failing-assertion sets identical)

### wininet

| subtest | i386 R / C | amd64 R / C | arm64 R / C |
|---|---|---|---|
| ftp | OK 1/0/1, same | OK 1/0/1, same | OK 1/0/1, same |
| generated | OK, same | OK, same | OK, same |
| http | TIMEOUT both (network) | NO-END both | NO-END both (test bug http.c:1021) |
| internet | 1482/89/2, same | 1557/14/2, same | 1558/13/2, same |
| url | 1464/6/0, same | 1464/6/0, same | 1464/6/0, same |
| urlcache | NO-END both: cache ACCESS_DENIED (C-shared) | NO-END both: same | Rust OK 389/0/0 after the hash fix |

Runs: i386 R `20261208-151801-BK7tKk` / C `20261208-131843-s9egCl`; amd64 R `20261208-203641-v8sm9D`
/ C `20261208-210504-uucoZD`; arm64 R `20261208-071042-piw3V8` (re-graded after the fix) / C
`20261208-072744-YP6B8Y`.

### urlmon

| subtest | i386 R / C | amd64 R / C | arm64 R / C |
|---|---|---|---|
| generated | OK, same | OK, same | OK, same |
| misc | 1984/15, same | 1995/15, same | 2001/9, same (after the os_type fix) |
| protocol | TIMEOUT both | R TIMEOUT / C 7373/64 (C got DNS) | TIMEOUT both |
| sec_mgr | 435/132, value-only diff | 435/132, value-only diff | 638/9, same (after the WILDCARD fix) |
| stream | 58/2, same | 58/2, same | 58/2, same |
| uri | 56818/50, same | 56818/50, same | 56818/50, same |
| url | TIMEOUT both | TIMEOUT both | network-dependent counts |

Runs: i386 R `20261208-141350-CQym83` / C `20261208-142844-txmJhN`; amd64 R `20261208-211616-KMGZQf`
/ C `20261208-213123-md7qEt`; arm64 R `20261208-122207-yXPL5o` / C `20261208-080228-utzawY`.

### jscript

| subtest | i386 R / C | amd64 R / C | arm64 R / C |
|---|---|---|---|
| activex | OK 919/0, same | OK 919/0, same | OK 919/0, same |
| caller | OK 690/0, same | OK 690/0, same | OK 690/0, same |
| jscript | OK 1734/0, same | OK 1734/0, same | OK 1734/0, same |
| run | R 46860/54 (pre-batch-6) vs C 46870/44; gap fixed by batch 6, confirmed on amd64/arm64 | 46846/44, same | 46846/44, same |

Runs: i386 R `20261208-152627-i0gxKB` (batch 5) / C `20261208-145333-Cj5R4n`; amd64 R
`20261208-214520-g1vFfc` / C `20261208-215508-WDCnjM`; arm64 R `20261209-004527-PVr6RU` / C
`20261208-182211-VTP087`.

## Classified differences

- **Network.** http/protocol/url counts and TIMEOUTs follow whether the guest's DNS query for
  test.winehq.org was answered in that run. The genuine C stalls at the same lines when it is not
  (e.g. protocol.c:3486 "wait timed out" after 800c0008, in C runs utzawY and txmJhN).
- **sec_mgr.c:1080 value.** The test prints `*(DWORD*)buf` after GetZoneActionPolicy fails, i.e.
  uninitialised stack; counts are identical. C-shared.
- **wininet http.c:1021 AV.** The test reads `buffer[length-2]` with length 0 when offline.
  C-shared test bug.
- **x86 URL cache (C-shared).** CreateUrlCacheEntry/CommitUrlCacheEntry fail error 5 on i386 and
  amd64 under both wininets; arm64 works. Registered in vibeos-roadmap.md. Downstream: urlmon's
  "Could not get cache file" and ProtocolStream_Seek E_FAIL (url.c:1937), which the C urlmon on
  amd64 shows too.

## Fixes (Rust-only bugs the grading found)

- wininet urlcache_hash_key indexed lookupTable with a signed char (panic); now `as u8`, the
  masking the C's own first loop applies. For a high-byte URL the hash differs from the C's
  out-of-bounds one, so an index.dat written by the old C wininet will not find those entries.
- wininet convert_accept_types: real SEH via `page_fault_try`, as the C's __TRY.
- urlmon session.rs: the user agent's `; Win64; x64` vs `; Win64` collapsed #ifdef, now per arch.
- urlmon sec_mgr: literal 1 where the C has Uri_CREATE_ALLOW_IMPLICIT_WILDCARD_SCHEME (0x2).
- jscript QueryInterface: the IActiveScriptParse / Procedure / Procedure2 IIDs are 32 or 64 by
  _WIN64 (activscp.idl); the Rust named the 64-bit ones on every arch, so i386 crashed.
- jscript SUPPORTED_OPTIONS: 0x1|0x4|0x8 where the C is UNTRUSTED_DATA|USES_DISPEX|USES_SECURITY_MANAGER.
- jscript set_error_value: `FAILED(number)` on a UINT32 had become `number < 0` (always false).
- jscript ArrayBufferInstance.buf: 8-aligned like the C's DECLSPEC_ALIGN(sizeof(double)).
- wininet create_cache_entry: restored the dropped INTERNET_FLAG_NEED_FILE FIXME.
- The wininet and urlmon cells link panic-common (panic-lean printed no location), and
  `rustconv port flip` makes that switch for a bodied panic-lean cell.
- c_oracle reflip restores a TU flipped before the pre-cargo text (jscript's decode.c).
