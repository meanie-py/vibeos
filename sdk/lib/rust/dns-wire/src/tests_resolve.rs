//! The resolver policy against a scripted transport.

extern crate std;
use crate::resolve::*;
use crate::*;
use std::string::String;
use std::vec::Vec;
use std::{format, vec};

fn txt(n: &Name) -> String {
    format!("{n:?}").to_ascii_lowercase()
}

#[derive(Clone, Copy)]
enum S {
    A(u8),
    Alias(&'static str),
    Nx,
    NoData,
    ServFail,
    Refused,
    Tc,
    Timeout,
    Net,
}

fn ex(s: S, qname: &Name) -> Exchange {
    match s {
        S::A(last) => {
            let mut addrs = [[0u8; 4]; MAX_ADDRS];
            addrs[0] = [10, 0, 0, last];
            Exchange::Answer(Answer::Addrs { addrs, count: 1, canonical: *qname, ttl: 60, chain: Chain::new() })
        }
        S::Alias(t) => {
            let target = crate::testkit::name(t);
            let mut chain = Chain::new();
            chain.push(qname, target, 30);
            Exchange::Answer(Answer::Alias { target, chain })
        }
        S::Nx => Exchange::Answer(Answer::NxDomain),
        S::NoData => Exchange::Answer(Answer::NoData),
        S::ServFail => Exchange::Answer(Answer::ServerError { rcode: 2 }),
        S::Refused => Exchange::Answer(Answer::ServerError {
            rcode: RCODE_REFUSED,
        }),
        S::Tc => Exchange::Answer(Answer::Truncated),
        S::Timeout => Exchange::Timeout,
        S::Net => Exchange::NetError,
    }
}

/// Scripted answers by (protocol, server, qname); anything unscripted times out.
struct Fake {
    udp: Vec<(usize, &'static str, S)>,
    tcp: Vec<(usize, &'static str, S)>,
    log: Vec<String>,
    ids: Vec<u16>,
    next_id: u32,
    rng_ok: bool,
}

impl Fake {
    fn new() -> Fake {
        Fake { udp: vec![], tcp: vec![], log: vec![], ids: vec![], next_id: 0x4000, rng_ok: true }
    }
    fn look(table: &[(usize, &'static str, S)], s: usize, q: &Name) -> S {
        table.iter().find(|(srv, n, _)| *srv == s && *n == txt(q)).map(|e| e.2).unwrap_or(S::Timeout)
    }
}

impl Transport for Fake {
    fn udp(&mut self, server: usize, query: &[u8], id: u16, qname: &Name) -> Exchange {
        assert_eq!(&query[..2], &id.to_be_bytes(), "the query must carry the id the reply is matched on");
        self.ids.push(id);
        self.log.push(format!("udp{server} {}", txt(qname)));
        ex(Self::look(&self.udp, server, qname), qname)
    }
    fn tcp(&mut self, server: usize, _query: &[u8], _id: u16, qname: &Name) -> Exchange {
        self.log.push(format!("tcp{server} {}", txt(qname)));
        ex(Self::look(&self.tcp, server, qname), qname)
    }
    fn random_id(&mut self) -> Option<u16> {
        self.next_id += 0x1357;
        self.rng_ok.then_some(self.next_id as u16)
    }
}

fn cfg<'a>(servers: usize, search: Option<&'a Name>) -> Config<'a> {
    Config { servers, search, recursion: true, rounds: 2 }
}

fn first_octet(r: Result<Found, Error>) -> Result<u8, Error> {
    r.map(|f| f.addrs[0][3])
}

#[test]
fn search_order_follows_ndots() {
    let dom = Name::from_text(b"corp.example").unwrap().0;
    // No dot: the joined name first.
    let mut f = Fake::new();
    f.udp.push((0, "host.corp.example", S::Nx));
    f.udp.push((0, "host", S::A(1)));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, Some(&dom)), b"host")), Ok(1));
    assert_eq!(f.log, ["udp0 host.corp.example", "udp0 host"]);
    // A dot: the bare name first.
    let mut f = Fake::new();
    f.udp.push((0, "a.b", S::A(2)));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, Some(&dom)), b"a.b")), Ok(2));
    assert_eq!(f.log, ["udp0 a.b"]);
    // Trailing dot: absolute, never joined.
    let mut f = Fake::new();
    f.udp.push((0, "host", S::Nx));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, Some(&dom)), b"host.")), Err(Error::NxDomain));
    assert_eq!(f.log, ["udp0 host"]);
}

#[test]
fn only_negative_answers_move_the_search_on() {
    let dom = Name::from_text(b"corp.example").unwrap().0;
    let mut f = Fake::new();
    f.udp.push((0, "host.corp.example", S::ServFail));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, Some(&dom)), b"host")), Err(Error::ServerFailure));
    assert!(!f.log.iter().any(|l| l == "udp0 host"), "{:?}", f.log);
    // NODATA then NXDOMAIN: one of the names exists, and Windows 11 says so (adns returned the last
    // negative answer).
    for (name, first, second) in [
        ("host", "host.corp.example", "host"),
        ("a.b", "a.b", "a.b.corp.example"),
    ] {
        let mut f = Fake::new();
        f.udp.push((0, first, S::NoData));
        f.udp.push((0, second, S::Nx));
        assert_eq!(
            first_octet(resolve_a(&mut f, &cfg(1, Some(&dom)), name.as_bytes())),
            Err(Error::NoData)
        );
        assert_eq!(f.log.len(), 2);
    }
}

#[test]
fn failover_rounds_and_dead_servers() {
    // Server 0 times out, server 1 answers.
    let mut f = Fake::new();
    f.udp.push((1, "x.example", S::A(3)));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(2, None), b"x.example")), Ok(3));
    assert_eq!(f.log, ["udp0 x.example", "udp1 x.example"]);
    // Server 0 SERVFAILs and is not asked again; server 1 times out both rounds.
    let mut f = Fake::new();
    f.udp.push((0, "x.example", S::ServFail));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(2, None), b"x.example")), Err(Error::Timeout));
    assert_eq!(f.log, ["udp0 x.example", "udp1 x.example", "udp1 x.example"]);
    // Every server failing hard ends early, as a server failure.
    let mut f = Fake::new();
    f.udp.push((0, "x.example", S::ServFail));
    f.udp.push((1, "x.example", S::ServFail));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(2, None), b"x.example")), Err(Error::ServerFailure));
    assert_eq!(f.log.len(), 2);
    // "Refused" is an answer of its own only if every server says so.
    for (first, second, error) in [
        (S::Refused, S::Refused, Error::Refused),
        (S::Refused, S::ServFail, Error::ServerFailure),
        (S::Refused, S::Timeout, Error::Timeout),
    ] {
        let mut f = Fake::new();
        f.udp.push((0, "x.example", first));
        f.udp.push((1, "x.example", second));
        assert_eq!(
            first_octet(resolve_a(&mut f, &cfg(2, None), b"x.example")),
            Err(error)
        );
    }
    // An unusable socket is dropped and reports as no answer.
    let mut f = Fake::new();
    f.udp.push((0, "x.example", S::Net));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"x.example")), Err(Error::Timeout));
    assert_eq!(f.log.len(), 1);
}

#[test]
fn truncation_goes_to_tcp_on_the_same_server() {
    let mut f = Fake::new();
    f.udp.push((1, "big.example", S::Tc));
    f.tcp.push((1, "big.example", S::A(4)));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(2, None), b"big.example")), Ok(4));
    assert_eq!(f.log, ["udp0 big.example", "udp1 big.example", "tcp1 big.example"]);
    // Truncated over TCP too: that server is finished.
    let mut f = Fake::new();
    f.udp.push((0, "big.example", S::Tc));
    f.tcp.push((0, "big.example", S::Tc));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"big.example")), Err(Error::ServerFailure));
}

#[test]
fn aliases_are_requeried_and_bounded() {
    let mut f = Fake::new();
    f.udp.push((0, "www.example", S::Alias("cdn.example.net")));
    f.udp.push((0, "cdn.example.net", S::A(5)));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"www.example")), Ok(5));
    let mut f = Fake::new();
    f.udp.push((0, "a.example", S::Alias("b.example")));
    f.udp.push((0, "b.example", S::Alias("a.example")));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"a.example")), Err(Error::AliasLoop));
    assert_eq!(f.log.len(), MAX_REQUERY);
}

/// Measured on Windows 11 (winref 20261205-083529-K73DX1): an alias whose target has no A
/// records is a success carrying the CNAME, and the target asked directly is NODATA.
#[test]
fn nodata_behind_an_alias_is_the_alias() {
    let mut f = Fake::new();
    f.udp.push((0, "ipv6.example", S::Alias("ipv6.l.example")));
    f.udp.push((0, "ipv6.l.example", S::NoData));
    let found = resolve_a(&mut f, &cfg(1, None), b"ipv6.example").unwrap();
    assert_eq!(found.count, 0);
    assert_eq!(found.chain.len(), 1);
    assert_eq!(txt(found.chain.owner(0)), "ipv6.example");
    assert_eq!(txt(found.chain.target(0)), "ipv6.l.example");
    assert_eq!(found.chain.ttl(0), 30);
    assert_eq!(txt(&found.canonical), "ipv6.l.example");
    let mut f = Fake::new();
    f.udp.push((0, "ipv6.l.example", S::NoData));
    assert!(matches!(resolve_a(&mut f, &cfg(1, None), b"ipv6.l.example"), Err(Error::NoData)));
    // A found alias ends the search: the second candidate is never asked.
    let dom = Name::from_text(b"corp.example").unwrap().0;
    let mut f = Fake::new();
    f.udp.push((0, "host.corp.example", S::Alias("gone.example")));
    f.udp.push((0, "gone.example", S::NoData));
    assert_eq!(resolve_a(&mut f, &cfg(1, Some(&dom)), b"host").unwrap().count, 0);
    assert_eq!(f.log, ["udp0 host.corp.example", "udp0 gone.example"]);
}

#[test]
fn the_chain_spans_requeries_in_order() {
    let mut f = Fake::new();
    f.udp.push((0, "www.example", S::Alias("cdn.example.net")));
    f.udp.push((0, "cdn.example.net", S::Alias("edge.example.org")));
    f.udp.push((0, "edge.example.org", S::A(9)));
    let found = resolve_a(&mut f, &cfg(1, None), b"www.example").unwrap();
    assert_eq!(found.addrs[0][3], 9);
    let links: Vec<_> = (0..found.chain.len())
        .map(|i| format!("{}>{}", txt(found.chain.owner(i)), txt(found.chain.target(i))))
        .collect();
    assert_eq!(links, ["www.example>cdn.example.net", "cdn.example.net>edge.example.org"]);
}

#[test]
fn ids_are_fresh_and_rng_failure_is_fatal() {
    let mut f = Fake::new();
    let _ = resolve_a(&mut f, &cfg(3, None), b"x.example");
    assert_eq!(f.ids.len(), 6);
    let mut sorted = f.ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 6, "every send needs its own id: {:?}", f.ids);
    let mut f = Fake::new();
    f.rng_ok = false;
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"x.example")), Err(Error::Random));
    assert!(f.log.is_empty(), "nothing may be sent without a random id");
}

#[test]
fn edge_inputs() {
    let mut f = Fake::new();
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(0, None), b"x.example")), Err(Error::NoServers));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"")), Err(Error::BadName));
    assert_eq!(first_octet(resolve_a(&mut f, &cfg(1, None), b"a..b")), Err(Error::BadName));
    // A search join that would exceed 255 octets is skipped, not an error: the bare name is
    // still asked.
    let long = [b'q'; 63];
    let mut big = Vec::new();
    for i in 0..3 {
        if i > 0 {
            big.push(b'.');
        }
        big.extend_from_slice(&long);
    }
    let dom = Name::from_text(&big).unwrap().0;
    let mut f = Fake::new();
    let mut host = Vec::new();
    host.extend_from_slice(&long);
    let _ = resolve_a(&mut f, &cfg(1, Some(&dom)), &host);
    assert_eq!(f.log.len(), 2, "only the bare name, both rounds: {:?}", f.log);
}
