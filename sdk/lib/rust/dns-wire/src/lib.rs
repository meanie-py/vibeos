//! DNS message encoding and bounds-checked reply parsing for dnsapi's stub resolver.
//!
//! Written from RFC 1035 §3.1, §4.1 and §4.1.4 (format and compression), RFC 1034 §5.2.2 and
//! RFC 2181 §10.1 (CNAME chains), and RFC 5452 §9.1 (accepting a reply only when it answers
//! the question we asked). This crate is the part of the resolver that reads untrusted
//! network bytes, so it has no `unsafe` and no FFI, and every index is checked. A malformed
//! message is an `Err`, never a panic. It builds on the host so the difftest and the
//! malformed-packet corpus can grade it directly.
//!
//! It replaces vendored adns 1.0 (`docs/engineering/active-lanes/dns-resolver-plan.md`). Each place where it
//! deliberately differs from 1.0 says so where it happens.

#![no_std]
#![forbid(unsafe_code)]

/// Longest name in wire form, length octets and the root label included (RFC 1035 §3.1).
pub const MAX_NAME_OCTETS: usize = 255;
/// Longest label (RFC 1035 §2.3.4).
pub const MAX_LABEL: usize = 63;
/// Classic UDP message limit (RFC 1035 §4.2.1); queries always fit it.
pub const MAX_UDP: usize = 512;
/// Header size (RFC 1035 §4.1.1).
pub const HEADER_LEN: usize = 12;

pub const TYPE_A: u16 = 1;
pub const TYPE_CNAME: u16 = 5;
pub const CLASS_IN: u16 = 1;

pub const RCODE_NOERROR: u8 = 0;
pub const RCODE_FORMERR: u8 = 1;
pub const RCODE_SERVFAIL: u8 = 2;
pub const RCODE_NXDOMAIN: u8 = 3;
pub const RCODE_NOTIMP: u8 = 4;
pub const RCODE_REFUSED: u8 = 5;

/// How many CNAME links one reply may make us follow. A real chain is a few links long;
/// this bounds the work a hostile reply can buy, and a loop runs into it.
pub const MAX_CNAME_LINKS: usize = 8;
/// How many A records one answer keeps. dnsapi uses the first; more are dropped, not errors.
pub const MAX_ADDRS: usize = 16;
/// How many CNAME links one whole lookup may follow, across replies and re-queries. One reply
/// can add at most MAX_CNAME_LINKS + 1, so it always fits a fresh chain.
pub const MAX_ALIAS_CHAIN: usize = 16;
const _: () = assert!(MAX_CNAME_LINKS + 1 <= MAX_ALIAS_CHAIN);

/// A domain name in uncompressed wire form: labels, each a length octet and that many
/// octets, ending with the zero-length root label. Always valid by construction: every
/// label is 1..=63 octets and the whole is at most 255.
#[derive(Clone, Copy)]
pub struct Name {
    buf: [u8; MAX_NAME_OCTETS],
    len: u8,
}

impl Name {
    pub const fn root() -> Self {
        Name { buf: [0; MAX_NAME_OCTETS], len: 1 }
    }

    /// Wire bytes, root label included.
    pub fn wire(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }

    /// Case-insensitive equality: DNS compares ASCII letters without case (RFC 4343) and
    /// every other octet exactly.
    pub fn eq_ignore_case(&self, other: &Name) -> bool {
        self.wire().eq_ignore_ascii_case(other.wire())
    }

    /// Append a label; fails rather than produce an invalid name.
    fn push_label(&mut self, label: &[u8]) -> Result<(), NameError> {
        if label.is_empty() {
            return Err(NameError::EmptyLabel);
        }
        if label.len() > MAX_LABEL {
            return Err(NameError::LabelTooLong);
        }
        // `len` counts the root octet that terminates the name; the new label goes in its
        // place and the root follows it again.
        let at = self.len as usize - 1;
        let new_len = at + 1 + label.len() + 1;
        if new_len > MAX_NAME_OCTETS {
            return Err(NameError::NameTooLong);
        }
        self.buf[at] = label.len() as u8;
        self.buf[at + 1..at + 1 + label.len()].copy_from_slice(label);
        self.buf[new_len - 1] = 0;
        self.len = new_len as u8;
        Ok(())
    }

    /// Parse presentation form ("www.example.com", optionally with a trailing dot).
    /// Backslash escapes are honoured (`\.`, `\\`, `\DDD`), as adns 1.0 accepts them in query
    /// names. Returns the name and whether it was absolute (had a trailing, unescaped dot).
    pub fn from_text(text: &[u8]) -> Result<(Name, bool), NameError> {
        let mut name = Name::root();
        if text == b"." {
            return Ok((name, true));
        }
        if text.is_empty() {
            return Err(NameError::Empty);
        }
        let mut label = [0u8; MAX_LABEL + 1];
        let mut ll = 0usize;
        let mut i = 0usize;
        let mut absolute = false;
        while i < text.len() {
            let c = text[i];
            let octet = if c == b'\\' {
                let rest = &text[i + 1..];
                match rest {
                    [a, b, c, ..] if a.is_ascii_digit() && b.is_ascii_digit() && c.is_ascii_digit() => {
                        let v = (a - b'0') as u32 * 100 + (b - b'0') as u32 * 10 + (c - b'0') as u32;
                        if v > 255 {
                            return Err(NameError::BadEscape);
                        }
                        i += 4;
                        v as u8
                    }
                    [a, ..] if !a.is_ascii_digit() => {
                        i += 2;
                        *a
                    }
                    _ => return Err(NameError::BadEscape),
                }
            } else if c == b'.' {
                if i + 1 == text.len() {
                    absolute = true;
                    break;
                }
                name.push_label(&label[..ll])?;
                ll = 0;
                i += 1;
                continue;
            } else {
                i += 1;
                c
            };
            if ll == MAX_LABEL {
                return Err(NameError::LabelTooLong);
            }
            label[ll] = octet;
            ll += 1;
        }
        name.push_label(&label[..ll])?;
        Ok((name, absolute))
    }

    /// `self` followed by every label of `suffix` (for the search list).
    pub fn join(&self, suffix: &Name) -> Result<Name, NameError> {
        let mut out = *self;
        for label in suffix.labels() {
            out.push_label(label)?;
        }
        Ok(out)
    }

    /// The labels, root excluded.
    pub fn labels(&self) -> Labels<'_> {
        Labels { wire: self.wire(), pos: 0 }
    }

    pub fn label_count(&self) -> usize {
        self.labels().count()
    }

    /// Presentation form without a trailing dot, escaping `.`, `\` and any octet outside
    /// printable ASCII as `\DDD`, so `from_text` round-trips it exactly. Returns the length
    /// written, or `None` if `out` is too small (the longest possible name needs 4 * 255).
    pub fn to_text(&self, out: &mut [u8]) -> Option<usize> {
        let mut n = 0usize;
        let mut put = |b: u8, n: &mut usize| -> Option<()> {
            *out.get_mut(*n)? = b;
            *n += 1;
            Some(())
        };
        let mut first = true;
        for label in self.labels() {
            if !first {
                put(b'.', &mut n)?;
            }
            first = false;
            for &b in label {
                if b == b'.' || b == b'\\' {
                    put(b'\\', &mut n)?;
                    put(b, &mut n)?;
                } else if (0x21..0x7f).contains(&b) {
                    put(b, &mut n)?;
                } else {
                    put(b'\\', &mut n)?;
                    put(b'0' + b / 100, &mut n)?;
                    put(b'0' + (b / 10) % 10, &mut n)?;
                    put(b'0' + b % 10, &mut n)?;
                }
            }
        }
        if first {
            put(b'.', &mut n)?;
        }
        Some(n)
    }
}

impl core::fmt::Debug for Name {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 4 * MAX_NAME_OCTETS];
        let n = self.to_text(&mut buf).unwrap_or(0);
        // to_text only writes printable ASCII.
        f.write_str(core::str::from_utf8(&buf[..n]).unwrap_or("?"))
    }
}

pub struct Labels<'a> {
    wire: &'a [u8],
    pos: usize,
}

impl<'a> Iterator for Labels<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<&'a [u8]> {
        let l = *self.wire.get(self.pos)? as usize;
        if l == 0 {
            return None;
        }
        let label = self.wire.get(self.pos + 1..self.pos + 1 + l)?;
        self.pos += 1 + l;
        Some(label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    Empty,
    EmptyLabel,
    LabelTooLong,
    NameTooLong,
    BadEscape,
}

/// Why a received message was not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    /// Ran off the end of the message.
    Truncated,
    /// A compression pointer that does not point strictly backwards, or a chain of them
    /// longer than any honest name needs.
    BadPointer,
    /// A label type other than plain (00) or pointer (11) (RFC 1035 §4.1.4; 01 and 10 are
    /// reserved, and the EDNS0 extended label types are long dead, RFC 6891 §5).
    BadLabelType,
    /// A decompressed name over 255 octets.
    NameTooLong,
    /// rdata of the wrong size for its type (A must be exactly 4).
    BadRdata,
    /// QR clear: a query, not a response.
    NotResponse,
    /// The ID is not the one we sent.
    IdMismatch,
    /// The opcode is not QUERY.
    BadOpcode,
    /// QDCOUNT != 1, or the question is not the one we asked (RFC 5452 §9.1).
    QuestionMismatch,
}

/// Read a big-endian u16 at `at`.
fn be16(msg: &[u8], at: usize) -> Result<u16, WireError> {
    let b = msg.get(at..at + 2).ok_or(WireError::Truncated)?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}

fn be32(msg: &[u8], at: usize) -> Result<u32, WireError> {
    let b = msg.get(at..at + 4).ok_or(WireError::Truncated)?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Decompress the name starting at `start`. Returns it and the offset just past the name's
/// in-place encoding (after the first pointer, if any).
///
/// Every pointer must target an offset strictly before the octet the pointer sits at. That
/// makes a loop impossible: each jump goes somewhere earlier, so the walk terminates. The
/// hop cap is a second guard on top of it. Honest encoders only ever point backwards: they
/// point at names already written (RFC 1035 §4.1.4).
pub fn read_name(msg: &[u8], start: usize) -> Result<(Name, usize), WireError> {
    let mut name = Name::root();
    let mut pos = start;
    let mut end: Option<usize> = None;
    let mut hops = 0usize;
    loop {
        let b = *msg.get(pos).ok_or(WireError::Truncated)?;
        match b & 0xC0 {
            0x00 => {
                let l = b as usize;
                if l == 0 {
                    return Ok((name, end.unwrap_or(pos + 1)));
                }
                let label = msg.get(pos + 1..pos + 1 + l).ok_or(WireError::Truncated)?;
                name.push_label(label).map_err(|_| WireError::NameTooLong)?;
                pos += 1 + l;
            }
            0xC0 => {
                let lo = *msg.get(pos + 1).ok_or(WireError::Truncated)?;
                let target = (((b & 0x3F) as usize) << 8) | lo as usize;
                if target >= pos {
                    return Err(WireError::BadPointer);
                }
                hops += 1;
                // 127 is the most labels a 255-octet name can have; more hops than that
                // cannot be an honest name.
                if hops > 127 {
                    return Err(WireError::BadPointer);
                }
                if end.is_none() {
                    end = Some(pos + 2);
                }
                pos = target;
            }
            _ => return Err(WireError::BadLabelType),
        }
    }
}

/// Build a standard query (RFC 1035 §4.1.1-4.1.2) for `name`/`qtype`/IN into `out`.
/// `recursion` sets RD. Returns the length used. Fails only if `out` is too small.
pub fn build_query(id: u16, name: &Name, qtype: u16, recursion: bool, out: &mut [u8]) -> Option<usize> {
    let qname = name.wire();
    let len = HEADER_LEN + qname.len() + 4;
    let buf = out.get_mut(..len)?;
    buf[..HEADER_LEN].fill(0);
    buf[0..2].copy_from_slice(&id.to_be_bytes());
    // flags: QR=0 OPCODE=0 AA=0 TC=0 RD=recursion; the second octet (RA/Z/RCODE) is zero.
    buf[2] = if recursion { 0x01 } else { 0x00 };
    buf[4..6].copy_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    buf[HEADER_LEN..HEADER_LEN + qname.len()].copy_from_slice(qname);
    let q = HEADER_LEN + qname.len();
    buf[q..q + 2].copy_from_slice(&qtype.to_be_bytes());
    buf[q + 2..q + 4].copy_from_slice(&CLASS_IN.to_be_bytes());
    Some(len)
}

/// The header fields the resolver acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub id: u16,
    pub truncated: bool,
    pub authoritative: bool,
    pub rcode: u8,
    pub qdcount: u16,
    pub ancount: u16,
    pub nscount: u16,
    pub arcount: u16,
}

pub fn read_header(msg: &[u8]) -> Result<(Header, bool, u8), WireError> {
    if msg.len() < HEADER_LEN {
        return Err(WireError::Truncated);
    }
    let f1 = msg[2];
    let f2 = msg[3];
    let h = Header {
        id: be16(msg, 0)?,
        truncated: f1 & 0x02 != 0,
        authoritative: f1 & 0x04 != 0,
        rcode: f2 & 0x0F,
        qdcount: be16(msg, 4)?,
        ancount: be16(msg, 6)?,
        nscount: be16(msg, 8)?,
        arcount: be16(msg, 10)?,
    };
    let is_response = f1 & 0x80 != 0;
    let opcode = (f1 >> 3) & 0x0F;
    Ok((h, is_response, opcode))
}

/// One resource record, with its rdata located inside the message.
#[derive(Clone, Copy)]
pub struct Record {
    pub owner: Name,
    pub rtype: u16,
    pub class: u16,
    pub ttl: u32,
    pub rdata_start: usize,
    pub rdata_len: usize,
}

/// Read one RR at `at`; returns it and the offset of the next one.
pub fn read_record(msg: &[u8], at: usize) -> Result<(Record, usize), WireError> {
    let (owner, p) = read_name(msg, at)?;
    let rtype = be16(msg, p)?;
    let class = be16(msg, p + 2)?;
    let ttl = be32(msg, p + 4)?;
    let rdlen = be16(msg, p + 8)? as usize;
    let rdata_start = p + 10;
    let next = rdata_start.checked_add(rdlen).ok_or(WireError::Truncated)?;
    if next > msg.len() {
        return Err(WireError::Truncated);
    }
    Ok((Record { owner, rtype, class, ttl, rdata_start, rdata_len: rdlen }, next))
}

/// The rdata checks for the types the resolver interprets: A is exactly 4 octets, and a
/// CNAME's target is a valid name that ends exactly where rdlength says.
fn check_rdata(msg: &[u8], rr: &Record) -> Result<(), WireError> {
    match rr.rtype {
        TYPE_A if rr.rdata_len != 4 => Err(WireError::BadRdata),
        TYPE_CNAME => {
            let (_, end) = read_name(msg, rr.rdata_start)?;
            if end != rr.rdata_start + rr.rdata_len {
                return Err(WireError::BadRdata);
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A reply that answers the question we asked: header checked, question matched, and the
/// offset of the answer section found.
pub struct Reply<'a> {
    pub msg: &'a [u8],
    pub header: Header,
    answers_at: usize,
}

/// Accept `msg` as the reply to our query `id`/`qname`/`qtype`/IN, or say why not.
///
/// RFC 5452 §9.1: the ID, the question name (without case), type and class must all match.
/// adns 1.0 matched on the ID alone (and also had predictable IDs), so a spoofed reply needed
/// only the right 16-bit number. Diverging deliberately.
pub fn accept_reply<'a>(msg: &'a [u8], id: u16, qname: &Name, qtype: u16) -> Result<Reply<'a>, WireError> {
    let (header, is_response, opcode) = read_header(msg)?;
    if !is_response {
        return Err(WireError::NotResponse);
    }
    if header.id != id {
        return Err(WireError::IdMismatch);
    }
    if opcode != 0 {
        return Err(WireError::BadOpcode);
    }
    if header.qdcount != 1 {
        return Err(WireError::QuestionMismatch);
    }
    let (name, p) = read_name(msg, HEADER_LEN)?;
    let t = be16(msg, p)?;
    let c = be16(msg, p + 2)?;
    if !name.eq_ignore_case(qname) || t != qtype || c != CLASS_IN {
        return Err(WireError::QuestionMismatch);
    }
    Ok(Reply { msg, header, answers_at: p + 4 })
}

/// What one reply says about an A query.
#[derive(Clone, Copy)]
pub enum Answer {
    /// Addresses (network byte order, as `IN_ADDR.S_addr`) of `canonical`, which is the
    /// queried name or the end of the CNAME chain the reply contained. `chain` is that
    /// chain, empty when the queried name had the addresses itself.
    Addrs { addrs: [[u8; 4]; MAX_ADDRS], count: usize, canonical: Name, ttl: u32, chain: Chain },
    /// The reply led through CNAMEs to `target` but held no addresses for it: ask again for
    /// `target` (RFC 1034 §5.2.2: a recursive server should have chased it, but a reply
    /// that did not is not wrong). `chain` ends at `target`.
    Alias { target: Name, chain: Chain },
    /// RCODE 3: the name (or the end of its chain) does not exist.
    NxDomain,
    /// RCODE 0 with no addresses and no chain to follow (RFC 2308 NODATA).
    NoData,
    /// TC set: retry over TCP (RFC 1035 §4.2.1).
    Truncated,
    /// Any other RCODE (SERVFAIL, REFUSED, ...): try the next server.
    ServerError { rcode: u8 },
}

/// The CNAME links a lookup followed, in order: `owner(0)` is an alias for `target(0)`,
/// which is `owner(1)`, and so on. A link's owner is the previous link's target, so only the
/// first owner is stored. dnsapi returns these as CNAME records ahead of the addresses, as
/// Windows does.
#[derive(Clone, Copy)]
pub struct Chain {
    first: Name,
    targets: [Name; MAX_ALIAS_CHAIN],
    ttls: [u32; MAX_ALIAS_CHAIN],
    len: usize,
}

impl Chain {
    pub const fn new() -> Self {
        Chain { first: Name::root(), targets: [Name::root(); MAX_ALIAS_CHAIN], ttls: [0; MAX_ALIAS_CHAIN], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The name link `i` is an alias for. Panics if `i >= len()`.
    pub fn target(&self, i: usize) -> &Name {
        &self.targets[..self.len][i]
    }

    /// The alias of link `i`. Panics if `i >= len()`.
    pub fn owner(&self, i: usize) -> &Name {
        assert!(i < self.len);
        if i == 0 { &self.first } else { &self.targets[i - 1] }
    }

    pub fn ttl(&self, i: usize) -> u32 {
        self.ttls[..self.len][i]
    }

    /// Append `owner -> target`. `owner` must be where the chain ends (it is ignored but for
    /// the first link). False, changing nothing, when the chain is full.
    pub fn push(&mut self, owner: &Name, target: Name, ttl: u32) -> bool {
        if self.len == MAX_ALIAS_CHAIN {
            return false;
        }
        if self.len == 0 {
            self.first = *owner;
        }
        self.targets[self.len] = target;
        self.ttls[self.len] = ttl;
        self.len += 1;
        true
    }

    /// Append every link of `more`, which must start where this chain ends. False, leaving
    /// the chain unspecified, when they do not all fit.
    pub fn extend(&mut self, more: &Chain) -> bool {
        (0..more.len).all(|i| self.push(more.owner(i), more.targets[i], more.ttls[i]))
    }
}

impl Default for Chain {
    fn default() -> Self {
        Chain::new()
    }
}

impl<'a> Reply<'a> {
    /// Interpret the answer section for an A query on `qname`.
    ///
    /// CNAMEs are followed within the reply, in any order, for up to MAX_CNAME_LINKS links.
    /// adns 1.0 accepted only one CNAME per reply and failed the second with
    /// `prohibitedcname`, which made dnsapi re-query; following the chain is what RFC 1034
    /// §5.2.2 describes, so we do that instead. Diverging deliberately.
    ///
    /// Only records whose owner is the current chain name are used. Out-of-zone or
    /// unrelated records in the reply are ignored, as 1.0 ignored RRs whose owner
    /// it did not expect.
    pub fn a_answer(&self, qname: &Name) -> Result<Answer, WireError> {
        let h = self.header;
        // A server error outranks TC: a server that says SERVFAIL, NOTIMP or REFUSED will not
        // say anything better over TCP, so the next server is the right move (adns 1.0
        // agrees). Records inside such a reply are not to be believed, either.
        if h.rcode != RCODE_NOERROR && h.rcode != RCODE_NXDOMAIN {
            return Ok(Answer::ServerError { rcode: h.rcode });
        }
        // Walk every section once first, so a malformed message is an error and never a
        // partial answer. adns 1.0 took the records it could parse up to the first bad one;
        // the counts are the server's claim about the message, and if they are false the
        // message is false. Diverging deliberately.
        //
        // In the answer section the walk also checks the rdata of the two types we interpret,
        // whoever owns them, so a broken A or CNAME rejects the message on every path (the
        // NXDOMAIN return below included) and not only on the path that reads that record.
        //
        // TC excuses a message for ENDING early (RFC 1035 §4.2.1), so running off the end is
        // expected then, and means "retry over TCP". It does not excuse anything malformed
        // before the cut.
        let mut p = self.answers_at;
        for i in 0..(h.ancount as u32 + h.nscount as u32 + h.arcount as u32) {
            let (rr, next) = match read_record(self.msg, p) {
                Ok(v) => v,
                Err(WireError::Truncated) if h.truncated => return Ok(Answer::Truncated),
                Err(e) => return Err(e),
            };
            if i < h.ancount as u32 && rr.class == CLASS_IN {
                match check_rdata(self.msg, &rr) {
                    Ok(()) => {}
                    Err(WireError::Truncated) if h.truncated => return Ok(Answer::Truncated),
                    Err(e) => return Err(e),
                }
            }
            p = next;
        }
        if h.truncated {
            return Ok(Answer::Truncated);
        }

        // NXDOMAIN describes the last name of the chain (RFC 6604 §3), so a chain that
        // ends in addresses contradicts it. Believe the RCODE: never return addresses from a
        // reply that says the name does not exist (adns 1.0 agrees).
        if h.rcode == RCODE_NXDOMAIN {
            return Ok(Answer::NxDomain);
        }
        let mut current = *qname;
        let mut chain = Chain::new();
        for _ in 0..=MAX_CNAME_LINKS {
            let mut addrs = [[0u8; 4]; MAX_ADDRS];
            let mut count = 0usize;
            let mut ttl = u32::MAX;
            let mut cname: Option<(Name, u32)> = None;
            let mut p = self.answers_at;
            for _ in 0..h.ancount {
                let (rr, next) = read_record(self.msg, p)?;
                p = next;
                if rr.class != CLASS_IN || !rr.owner.eq_ignore_case(&current) {
                    continue;
                }
                match rr.rtype {
                    TYPE_A => {
                        // Length already checked by the walk (check_rdata).
                        if count < MAX_ADDRS {
                            let d = &self.msg[rr.rdata_start..rr.rdata_start + 4];
                            addrs[count] = [d[0], d[1], d[2], d[3]];
                            count += 1;
                        }
                        ttl = ttl.min(rr.ttl);
                    }
                    TYPE_CNAME => {
                        // Already proven to be exactly the rdata by the walk (check_rdata).
                        let (target, _) = read_name(self.msg, rr.rdata_start)?;
                        // RFC 2181 §10.1: a name has at most one CNAME. Keep the first; a
                        // second one is ignored, as are CNAMEs beside real data (below).
                        if cname.is_none() {
                            cname = Some((target, rr.ttl));
                        }
                    }
                    _ => {}
                }
            }
            if count > 0 {
                // Addresses beside a CNAME: use the addresses, as 1.0 ignored a CNAME that
                // coexisted with the wanted RRs.
                return Ok(Answer::Addrs { addrs, count, canonical: current, ttl, chain });
            }
            match cname {
                Some((t, cttl)) => {
                    // At most MAX_CNAME_LINKS + 1 pushes, under MAX_ALIAS_CHAIN: never refused.
                    chain.push(&current, t, cttl);
                    current = t;
                }
                None => break,
            }
        }
        // Here either the chain ended without addresses, or it hit MAX_CNAME_LINKS.
        if h.rcode == RCODE_NXDOMAIN {
            return Ok(Answer::NxDomain);
        }
        if !chain.is_empty() {
            Ok(Answer::Alias { target: current, chain })
        } else {
            Ok(Answer::NoData)
        }
    }
}

pub mod resolve;

#[cfg(any(test, feature = "testkit"))]
pub mod testkit;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_resolve;
