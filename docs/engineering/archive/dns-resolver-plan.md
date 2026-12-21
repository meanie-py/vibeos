> **Archived 2026-12-20** because dnsapi resolves in Rust and adns is out of the build (4159a251c4c). Kept whole for its clean-room record.

# dnsapi: replace adns with a Rust stub resolver

Owner: research lane. Decided 2026-12-04 by the user (option C, relayed by control-plane):
retire vendored adns 1.0 instead of bumping it, because every adns with the 2017 parser
fixes (1.5.2+) is GPLv3+, and dnsapi.dll links adns statically.

## Clean-room record (verbatim disclosure, required by control-plane)

What I told control-plane at the time, verbatim:

> Clean-room disclosure, so you can judge it: during the inventory, before your ruling, I
> read parts of 1.7.0's source: setup.c init_finish/init_begin, nextid.c, event.c's
> socket/fd_event handling, and adns.h's flag enums and adns_rr_addr. I also started a
> scratch Windows port of it. That scratch port and the 1.7.0 tarball are now deleted; only
> pristine 1.0 remains. None of it reached the tree.

That message was incomplete, and this is the full record, re-derived from the session's
commands. On 2026-12-04, between about 09:40 and 10:40 EST, before the user chose to retire
adns, I (the research lane, Claude) saw these parts of adns 1.7.0:
- read in full: setup.c `adns__setnonblock`, `init_begin`, `init_finish`, `init_files` and the
  `adns_init*` / `adns_finish` entry points (lines ~600-830); nextid.c; event.c
  `fd_event`, `adns__fdevents`, `adns_beforeselect`, `adns_afterselect`; general.c's SIGPIPE
  protect/unprotect; adns.h's licence header, `ADNS_FEATURE_*`, the `adns_if_*`/`adns_qf_*`/
  `adns__qtf_*` enums and `adns_rr_addr`/`adns_sockaddr`; internal.h's state struct
  (~lines 360-420); config.h.in; the changelog (the licence and CVE entries) and NEWS.
- single lines from grep output: transmit.c line 90 (the split `\DDD` digit statement) and
  206-269 (`writev`, `adns__udpsocket_by_af`, `sendto`); types.c line 1569 (`nrand48`);
  addrfam.c's includes and its `inet_aton`/`inet_pton`/`if_nametoindex` call lines; check.c's
  socket asserts; poll.c's `poll()` loop; and the `#include` list of every file.
- never seen: parse.c, reply.c, and every type handler in types.c (the parser).
I also began a scratch Windows port of 1.7.0 (config.h, adns.h, internal.h edits). When the
decision came, the 1.7.0 tarball, its extraction and the scratch port were deleted; only
pristine adns 1.0 (GPLv2+) was kept, for compatibility reading. None of the 1.7.0 material
reached the tree.

Conditions that follow from it: the ID generator and the socket/event layer are written
from the Win32/Winsock documentation and RFC 5452, not from memory of nextid.c or event.c.
Query IDs come from `BCryptGenRandom`, and the socket loop is our own. If any part starts
to resemble 1.7.0's structure, stop and flag it.

Control-plane's ruling on the corrected record (2026-12-04): the resolver stays with this
lane; everything seen beyond the first message was plumbing or metadata, and the parser
exclusion holds. Two further conditions: TCP framing comes from RFC 1035 §4.2.2 (the
two-octet length prefix) and Winsock's own send semantics, not shaped like adns's
`writev`; and the event loop is our own, not modelled on poll.c. As built, resolver.rs
writes the prefix and the query into one buffer and loops `send`, and waits on its
single socket with a `select` deadline.

## Sources

RFC 1035 (message format, compression, UDP 512 / TCP length prefix), RFC 1034 §3.6.2 and
§5.2.2 (CNAME chains), RFC 2181 §5.2 and §10.1 (RRset, CNAME rules), RFC 5452 (ID and port
randomisation, matching replies to queries), RFC 2308 (NXDOMAIN/NODATA). There's no AAAA:
dnsapi's `Query_Main` only resolves `DNS_TYPE_A`. RFC 3596 comes in only if dnsapi gains
AAAA. adns 1.0 is read only for observable behaviour that callers depend on.

## dnsapi's call surface (all of it)

`query.rs::Query_Main` (DNS_TYPE_A only) and `context.rs` (init/finish of an unused state):
- `adns_init(noenv|noerrprint|noserverwarn)`; then `adns_addserver` per IPv4 server from
  `GetNetworkParams`; `adns_ccf_search("LOCALDOMAIN", DomainName)`; and if
  `adns_numservers == 0`, `ERROR_FILE_NOT_FOUND`.
- `adns_synchronous(name, adns_r_addr, qf_search unless DNS_QUERY_NO_RECURSION)`; it takes
  the first A address. On `adns_s_prohibitedcname` it re-queries `answer->cname`, up to 16
  times.
- The status translation maps everything except ok to `ERROR_OUTOFMEMORY`, and the paths
  that bypass it return `ERROR_FILE_NOT_FOUND` for no servers, NXDOMAIN and NODATA alike.
  Windows 11, measured (winref `20261204-104521-Y7gWZt`, probe `dnsq`): no servers ->
  `DNS_ERROR_NO_DNS_SERVERS` (9852), an invalid name -> `ERROR_INVALID_NAME` (123),
  `NO_WIRE_QUERY` with nothing cached -> 87. Networked (`winref run --net`,
  `20261205-090127-DHlmtS`, reference `tools/payloads/hostapps/dnsq.win11.txt`): NXDOMAIN ->
  `DNS_ERROR_RCODE_NAME_ERROR` (9003); NODATA for the name asked -> `DNS_INFO_NO_RECORDS`
  (9501). But NODATA reached through an ALIAS is success with the CNAME record alone
  (`ipv6.google.com`), and every aliased answer lists its CNAMEs first, then A records owned by
  the canonical name, owners written without the trailing dot. dns-wire carries the chain
  (`Chain`, at most `MAX_ALIAS_CHAIN` = 16 links per lookup, past which it is `AliasLoop`) and
  dnsapi builds that list. Not measured: an alias whose target is NXDOMAIN (still 9003 here).

## Behaviour kept from adns 1.0 (compatibility)

- Search: a trailing dot means absolute. With fewer than 1 dot (ndots=1), try the
  name + domain first, then the bare name; otherwise bare first, then name + domain.
- Servers are tried in order. Retransmits go round-robin over the servers for up to
  ~30 s total (1.0: 2 s x 15 tries). We keep the order and the per-try 2 s but cap the
  total lower (the value is set in the plan once measured against Windows' own timeouts).
- TC=1 on UDP: retry the same question over TCP to the same server (RFC 1035 §4.2.2,
  2-byte length prefix).

## Where the Rust deliberately differs (each says so in a comment)

- It follows a CNAME chain inside one reply (RFC 1034 §5.2.2), and stops at 8 hops or
  a loop. 1.0 accepts one CNAME and fails the second with prohibitedcname, which made
  dnsapi re-query.
- It matches replies strictly: source address and port = the server queried, ID, QR=1,
  opcode, and the question echoed case-insensitively (RFC 5452 §9.1). 1.0 matched on ID only.
- IDs: 16 bits from `BCryptGenRandom` per query, and a fresh ephemeral source port per
  query (a new socket bound to port 0), per RFC 5452 §4 and §10. 1.0 used sequential IDs.
- `nrrs == 0` is never read as an address. dnsapi's old code read `rrs.addr`
  unconditionally.
- Every A record is returned as a `DNS_RECORD` list. The shipped code returned the first.
- `DNS_QUERY_NO_RECURSION` clears RD, as Windows documents. adns always sent RD=1, so the
  flag only switched the search list off.

## Shape

- `sdk/lib/rust/dns-wire/`: a new `no_std` crate with NO FFI. It builds queries and parses
  replies into a borrowed view; all bounds are checked and there is no `unsafe`. This is
  the attack surface, and it builds on the host, so it's what the difftest and fuzz grade.
  Contents:
  - Name decompression: pointers must point strictly backwards; a total-hops cap; the
    255-octet name and 63-octet label limits.
  - rdlength checked against the remaining buffer; A rdata is exactly 4.
  - Header counts never trusted as allocation sizes.
- `dnsapi-rust/src/dnsapi/resolver.rs`: Winsock I/O (socket, sendto, select, recvfrom;
  TCP connect/send/recv with timeouts), the search list, retries, BCryptGenRandom IDs.
- `query.rs` calls the resolver directly. The `adns_*` externs, the bindgen adns types,
  `vendor/adns` and its CMake target are retired at cutover.

## Grading (as built)

- **dns-wire's own tests** (18): name text and limits, query layout, the well-formed
  outcomes, the malformed corpus (self/forward/past-end pointers, reserved label types,
  rdlength and count overruns, wrong A length, a CNAME target that overruns its rdata),
  a 255-octet decompression bound, 60,000 mutants that must never panic, and the policy
  (search order, failover, dead servers, TCP on TC, alias re-query and its bound, fresh IDs,
  RNG failure is fatal) against a scripted transport.
- **dns-wire-difftest**: the adns 1.0 we ship (`vendor/adns/src`, POSIX path) is built as host
  C. `fixtures/harness.c` hands one reply to `adns__procdgram` exactly as its event loop
  would and prints the outcome; the Rust prints the same form. 48,462 cases: every
  truncation and 6,000 mutants of eight seeds. 43,616 agree; the rest must fall into a named
  class whose claim is checked against the bytes, or the run fails:
  - ChainFollowed: 1.0 follows one CNAME and ignores records before it.
  - AliasRequeried: 1.0 says NODATA at an unchased target; dnsapi now asks for it.
  - EscapeRadix: **a 1.0 bug.** It writes `\DDD` in octal (parse.c
    `vbuf__append_quoted1035`) but reads it back as decimal, so dnsapi's re-query of such a
    CNAME target asked for a different name.
  - QuestionCase: 1.0 matches the echoed question case-sensitively (RFC 4343 says not).
  - NxWithData: NXDOMAIN with addresses; the Rust believes the RCODE (1.0 does only after a
    CNAME).
  - RustStricter: a message an independent audit (in the harness, written differently
    from dns-wire) finds in violation of RFC 1035 that 1.0 partly used.
- **The difftest found five Rust bugs**, all fixed before anything landed: counts in the
  authority/additional sections were not validated; addresses were returned from an
  NXDOMAIN; TC outranked an explicit server refusal; TC skipped validation entirely; a broken
  CNAME passed on the NXDOMAIN path.
- **Mutants**: six deliberate parser weakenings. The difftest kills five. The survivor
  (allowing forward pointers) is invisible to it, because 1.0 follows forward pointers too.
  dns-wire's own corpus kills it, so that rule is guarded there.
- **Still owed:** the guest lookup through netstack (QEMU slirp DNS 10.0.2.3, probe `dnsq`
  in hostapps), and smoke x3 after the cutover.

## RESUME HERE (2026-12-04, cutover)

Cut over in fsaudit-2 (see the merge request for the sha). dns-wire and dns-wire-difftest are
in `sdk/lib/rust`; dnsapi-rust resolves through `resolver.rs`; adns is out of the build
(`translate: retired`) and stays on disk as the difftest's oracle. `adns.rs` was deleted with
user approval. The guest probe (hostapps `dnsq`, amd64 `20261204-135403-wCR7FG`) through QEMU's
DNS: NXDOMAIN 9003, NODATA 9501, real names resolve, invalid names 123.

Owed:
- ~~The empty name~~ DONE: DnsQuery_W no longer refuses it, so Query_Main answers with the
  local host, as Windows does (guest `20261204-145345-rZRmXk`: `empty ok a_records>0=1`).
- ~~NXDOMAIN and NODATA on a networked winref~~ DONE (`20261205-090127-DHlmtS`): the codes
  held, and the alias record shapes it showed are now built. dnsrslvr's cache keys on the
  first record's owner, so it now ignores a trailing dot and REPLACES an entry for the same
  name instead of appending (a search-joined query is answered for another name and never
  hits, so the C grew one copy per repeat); it also released its lock on an allocation failure.
  The guest probe then caught two older bugs the A-only resolver had never exercised: every
  name inside a record crossed dnsrslvr's RPC cut to ONE character (`www.github.com>g`),
  because windns.h's DATAW union gave WIDL a bare LPWSTR (a pointer to one wchar; now
  `[string]` for MIDL/WIDL only), and `DNS_QUERY_BYPASS_CACHE` was never read, so it was
  answered from the cache and `BYPASS_CACHE|NO_WIRE_QUERY` said 9501 where Windows says 87.
- AAAA, if dnsapi ever resolves it (RFC 3596).
- DONE: the stale vendor/adns rc include paths (dnsrslvr, mswsock, netid, wsock32 cells,
  inherited from dnsapi's old interface) are removed; the four amd64 DLLs relinked
  byte-identical.
