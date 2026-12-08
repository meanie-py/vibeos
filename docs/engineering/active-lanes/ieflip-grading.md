# ieflip — wininet / urlmon / jscript cohab-flip grading

Lane `ieflip` flips wininet.dll, urlmon.dll and jscript.dll to their Rust bodies
(`sdk/lib/rust/{wininet,urlmon,jscript}-rust`; urlmon_main.c is hand-ported too, so DllMain, TLS
and every export are Rust) and grades each flip against Wine's winetest. Each winetest suite runs
twice: once against the shipping Rust and once against a C oracle (`<m>_c`, from
`python -m rustconv.c_oracle`). The C oracle is shipped as `system32/<m>.dll`, because urlmon and
wininet are KnownDlls and urlmon and jscript are COM-activated, so a renamed copy would never load.
The `[APITEST:...]` lines of the two runs are then diffed per subtest.

## RESUME HERE

The grading record is in `~/vibeos-rust-staging/ieflip-grades/`. Run dirs named below are under
`/tmp/vibeos-cli/` and will not survive a reboot; the tables hold what was read from them.

- `grade.sh ARCH PAYLOAD...` builds with each payload, then smokes it.
- `rvc.py <rust>/payload/<arch>_serial.log <c>/payload/<arch>_serial.log` prints the per-subtest
  table and the failing-assertion set diff.
- Payloads: `tools/payloads/{wininet,urlmon,jscript}winetest` (Rust) and `...winetestc` (C).
- Run the arches one at a time; amd64 media stages SysWOW64 from build-i386, so the amd64 build
  waits on i386.

Owed:
- wininet Rust re-grade on all 3 arches after the urlcache hash fix.
- urlmon and jscript, Rust and C, on all 3 arches.
- wininet C on i386 and amd64.

## i386: the URL cache fails in the C as well (C-shared)

On i386, `wininet_winetest urlcache` fails `CommitUrlCacheEntry` with error 5 (urlcache.c:419)
and reaches NO-END. It does so under the Rust wininet (`20261208-151801-BK7tKk-smoke-i386`) and
under the genuine C oracle (`20261208-131843-s9egCl-smoke-i386`). Every later check reads a buffer
the failed calls never filled, so the values printed differ from run to run. On arm64 the Rust
passes 389/0/0. This is registered in vibeos-roadmap.md under "Known bugs & flakes".

**The urlmon `url` residue on i386 follows from it.** The Rust run
`20261208-141350-CQym83-smoke-i386` reached the network. It then logged "Could not get cache file"
(protocol.rs:89, the C's protocol.c:93 FIXME), and `ProtocolStream_Seek` returned E_FAIL
(url.c:1937/1938/1943) on the stream that has no cache file. protocol.rs, wininet's
`create_cache_entry` and the `INTERNET_OPTION_DATAFILE_NAME` handler all match the C. The C urlmon
run on i386 (`20261208-142844-txmJhN-smoke-i386`) never reached the network, so it never reached
this path. The remaining `url` differences come from whether each run's DNS query was answered:
800c0008 download failures on one side and a completed download on the other.

## wininet

### arm64

Rust run `20261208-071042-piw3V8-smoke-arm64`; C run `20261208-072744-YP6B8Y-smoke-arm64`.
Both sweeps finished and neither run bugchecked. "Same" in the last column means the
failing-assertion sets are identical too.

| subtest | Rust (status pass/fail/skip) | C | verdict |
|---|---|---|---|
| ftp | OK 1/0/1 | OK 1/0/1 | same |
| generated | OK 0/0/0 | OK 0/0/0 | same |
| http | NO-END, AV | NO-END, AV | same; a test bug, see below |
| internet | FAIL-EXIT 1558/13/2 | FAIL-EXIT 1558/13/2 | same |
| url | FAIL-EXIT 1464/6/0 | FAIL-EXIT 1464/6/0 | same |
| urlcache | NO-END, exit 0xE0525354 | OK 389/0/0 | **Rust panic, fixed** |

**http AV is C-shared and is the test's own bug.** Both runs fault at PC 0x140013144, reading
0x10012DB36. That PC is in `wininet_winetest.exe` (`InternetReadFile_test`, http.c:1021). The guest
has no network, so the request fails with 12007 and `HttpQueryInfoA(HTTP_QUERY_RAW_HEADERS)` leaves
`length` at 0. The test then reads `buffer[length-2]` with a DWORD length.

**urlcache panic is Rust-only; the fix exceeds the C.** `urlcache_hash_key` indexed
`lookupTable[(*lpszKey as i32 ^ key) as usize]`. The C (urlcache.c:1497) uses a signed `char` there,
so a URL byte of 0x80 or above reads up to 256 bytes before the table. That is UB, but it hashes
consistently, so the C passes. The Rust index wrapped to a huge usize and the bounds check
panicked. The trigger is test_urlcacheW's `www.Test\xc5\x9b...`. The fix indexes with
`*lpszKey as u8`, the same masking the C's own first loop (:1493) applies.

Consequence of the fix: for a high-byte URL the Rust hash differs from the C's out-of-bounds one,
so an index.dat written by the old C wininet will not find those entries.

The panic printed no location because the cell linked panic-lean. The wininet and urlmon cells now
take panic-common, and `rustconv port flip` makes that switch whenever it links a body into a
panic-lean cell.
