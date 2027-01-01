//! The stub resolver's policy, with the I/O behind a trait so it is graded on the host:
//! search-list order, rounds over the servers, failover, TCP when a UDP reply is truncated,
//! and asking again for a CNAME target the server did not chase.
//!
//! Search order is adns 1.0's (the behaviour dnsapi shipped with): a name with a trailing
//! dot is absolute. A name with fewer dots than `ndots` (1) tries name+domain first, then
//! the bare name; otherwise it tries the bare name first. Only "does not exist" and "no
//! data" move on to the next candidate. A server failure or a timeout is an answer about
//! the network, not about the name, and ends the lookup.

use crate::*;

/// What one exchange with one server produced.
pub enum Exchange {
    /// A reply that `accept_reply` accepted for this query, interpreted.
    Answer(Answer),
    /// Nothing acceptable arrived before this try's deadline.
    Timeout,
    /// The socket could not be used at all (no route, refused, ...).
    NetError,
}

/// The I/O the policy needs. The Winsock implementation lives in dnsapi-rust (resolver.rs).
pub trait Transport {
    /// Send `query` to server `server` over UDP and wait for the first datagram from that
    /// server's address and port 53 that `accept_reply(.., id, qname, TYPE_A)` accepts.
    /// Datagrams it rejects are dropped and the wait goes on: RFC 5452 §9.1. A forged
    /// datagram must not end the wait, or forging one would be a cheap way to suppress the
    /// real answer.
    fn udp(&mut self, server: usize, query: &[u8], id: u16, qname: &Name) -> Exchange;
    /// The same over TCP (RFC 1035 §4.2.2), for a truncated UDP reply.
    fn tcp(&mut self, server: usize, query: &[u8], id: u16, qname: &Name) -> Exchange;
    /// 16 bits from the system CSPRNG, or None if it failed. A failure is fatal for the
    /// lookup: falling back to a guessable ID would quietly reopen the spoofing hole this
    /// resolver exists to close.
    fn random_id(&mut self) -> Option<u16>;
}

pub struct Config<'a> {
    /// How many servers the transport knows, tried in order. 0 means none.
    pub servers: usize,
    /// The search domain (dnsapi's adapter domain), if any.
    pub search: Option<&'a Name>,
    /// Set RD (dnsapi clears it for DNS_QUERY_NO_RECURSION).
    pub recursion: bool,
    /// Rounds over the server list. Each try's timeout is the transport's.
    pub rounds: usize,
}

/// adns 1.0's default (`ndots:1`).
pub const NDOTS: usize = 1;
/// The most CNAME targets one lookup will ask about. dnsapi's own loop allowed 16.
pub const MAX_REQUERY: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The name is not valid presentation text.
    BadName,
    /// No servers are configured.
    NoServers,
    /// The system RNG failed. See `Transport::random_id`.
    Random,
    /// NXDOMAIN for every candidate.
    NxDomain,
    /// The name exists but has no A records (RFC 2308 NODATA).
    NoData,
    /// Every server that answered said SERVFAIL, REFUSED or similar, and none timed out.
    ServerFailure,
    /// The same, and all of them said REFUSED. Windows tells the two apart.
    Refused,
    /// No acceptable reply from any server.
    Timeout,
    /// The aliases did not end within MAX_REQUERY lookups, or ran past MAX_ALIAS_CHAIN links.
    AliasLoop,
}

/// A name that exists. `count` is 0 when it is an alias whose target has no A records:
/// Windows 11 answers that with success and the CNAME records alone, not with NODATA
/// (winref 20261205-083529-K73DX1: ipv6.google.com gave one type-5 record, while its
/// target ipv6.l.google.com, asked directly, gave DNS_INFO_NO_RECORDS).
pub struct Found {
    pub addrs: [[u8; 4]; MAX_ADDRS],
    pub count: usize,
    /// Where `chain` ends: the name the addresses belong to.
    pub canonical: Name,
    pub ttl: u32,
    /// Every CNAME link followed, across replies and re-queries.
    pub chain: Chain,
}

/// Resolve `name` (presentation text) to IPv4 addresses.
pub fn resolve_a<T: Transport>(t: &mut T, cfg: &Config, name: &[u8]) -> Result<Found, Error> {
    if cfg.servers == 0 {
        return Err(Error::NoServers);
    }
    let (base, absolute) = Name::from_text(name).map_err(|_| Error::BadName)?;
    let joined = match (absolute, cfg.search) {
        (false, Some(dom)) => base.join(dom).ok(),
        _ => None,
    };
    // The candidates in order; at most two.
    let dots = base.label_count().saturating_sub(1);
    let (first, second) = match joined {
        None => (base, None),
        Some(j) if dots < NDOTS => (j, Some(base)),
        Some(j) => (base, Some(j)),
    };
    let first_error = match chase(t, cfg, first) {
        Err(e @ (Error::NxDomain | Error::NoData)) => e,
        settled => return settled,
    };
    let Some(second) = second else {
        return Err(first_error);
    };
    match chase(t, cfg, second) {
        // If the first name exists without an address, this "no such name" doesn't hide that.
        Err(Error::NxDomain) => Err(first_error),
        settled => settled,
    }
}

/// Look `name` up, asking again for each CNAME target the server did not chase.
fn chase<T: Transport>(t: &mut T, cfg: &Config, mut name: Name) -> Result<Found, Error> {
    let mut all = Chain::new();
    for _ in 0..MAX_REQUERY {
        match query(t, cfg, &name)? {
            Answer::Addrs { addrs, count, canonical, ttl, chain } => {
                if !all.extend(&chain) {
                    return Err(Error::AliasLoop);
                }
                return Ok(Found { addrs, count, canonical, ttl, chain: all });
            }
            Answer::Alias { target, chain } => {
                if !all.extend(&chain) {
                    return Err(Error::AliasLoop);
                }
                name = target;
            }
            Answer::NxDomain => return Err(Error::NxDomain),
            // The name exists, as an alias: success with no addresses, as Windows does. A
            // NODATA for the name asked about is still NODATA.
            Answer::NoData if !all.is_empty() => {
                return Ok(Found { addrs: [[0; 4]; MAX_ADDRS], count: 0, canonical: name, ttl: 0, chain: all });
            }
            Answer::NoData => return Err(Error::NoData),
            // `query` resolves these itself, never returning them.
            Answer::Truncated | Answer::ServerError { .. } => return Err(Error::ServerFailure),
        }
    }
    Err(Error::AliasLoop)
}

/// One question to the servers: `rounds` passes over them in order, a fresh ID per send.
/// A truncated UDP reply is retried over TCP to the same server. A server that answers with
/// a server-error RCODE (or a truncated TCP reply) is not asked again for this question.
fn query<T: Transport>(t: &mut T, cfg: &Config, name: &Name) -> Result<Answer, Error> {
    let mut buf = [0u8; MAX_UDP];
    // Bit i set: server i has failed this question for good. At most 64 servers matter.
    let mut dead: u64 = 0;
    let mut any_timeout = false;
    let mut all_refused = true;
    for _ in 0..cfg.rounds.max(1) {
        for s in 0..cfg.servers.min(64) {
            if dead & (1 << s) != 0 {
                continue;
            }
            let id = t.random_id().ok_or(Error::Random)?;
            // A valid Name is at most 255 octets, so the query always fits 512.
            let len = build_query(id, name, TYPE_A, cfg.recursion, &mut buf).ok_or(Error::BadName)?;
            let got = match t.udp(s, &buf[..len], id, name) {
                Exchange::Answer(Answer::Truncated) => match t.tcp(s, &buf[..len], id, name) {
                    // A truncated TCP reply cannot be improved on; give up on this server.
                    Exchange::Answer(Answer::Truncated) => Exchange::Answer(Answer::ServerError { rcode: RCODE_SERVFAIL }),
                    other => other,
                },
                other => other,
            };
            match got {
                Exchange::Answer(Answer::ServerError { rcode }) => {
                    dead |= 1 << s;
                    all_refused &= rcode == RCODE_REFUSED;
                }
                Exchange::Answer(a) => return Ok(a),
                Exchange::Timeout => any_timeout = true,
                // An unusable socket got no answer, so it reports like a timeout.
                Exchange::NetError => {
                    dead |= 1 << s;
                    any_timeout = true;
                }
            }
        }
        if dead.count_ones() as usize >= cfg.servers.min(64) {
            break;
        }
    }
    Err(match (any_timeout, all_refused) {
        (true, _) => Error::Timeout,
        (_, true) if dead != 0 => Error::Refused,
        _ => Error::ServerFailure,
    })
}
