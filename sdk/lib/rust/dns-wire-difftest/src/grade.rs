//! dns-wire vs adns 1.0 on the same reply bytes.

use dns_wire::testkit::*;
use dns_wire::*;
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uchar};

extern "C" {
    fn ref_adns10_a_outcome(qname: *const c_char, reply: *const c_uchar, len: c_int, out: *mut c_char, outlen: c_int) -> c_int;
}

/// What adns 1.0 concluded, in the shared normalized text.
pub fn c_outcome(qname: &str, reply: &[u8]) -> String {
    let q = CString::new(qname).unwrap();
    let mut out = vec![0u8; 4096];
    let r = unsafe { ref_adns10_a_outcome(q.as_ptr(), reply.as_ptr(), reply.len() as c_int, out.as_mut_ptr() as *mut c_char, out.len() as c_int) };
    assert_eq!(r, 0, "oracle harness failed on {qname}");
    let n = out.iter().position(|&b| b == 0).unwrap();
    String::from_utf8_lossy(&out[..n]).into_owned()
}

fn text(n: &Name) -> String {
    let mut b = [0u8; 4 * MAX_NAME_OCTETS];
    let l = n.to_text(&mut b).unwrap();
    String::from_utf8_lossy(&b[..l]).to_ascii_lowercase()
}

/// What dns-wire concludes, in the same text. The ID check is the resolver's, graded in
/// dns-wire's own tests; here the reply's ID is taken as ours, as the oracle patches it.
pub fn rust_outcome(qname: &str, reply: &[u8]) -> String {
    let (q, _) = match Name::from_text(qname.as_bytes()) {
        Ok(v) => v,
        Err(_) => return "BADQUERY".into(),
    };
    let id = if reply.len() >= 2 { u16::from_be_bytes([reply[0], reply[1]]) } else { 0 };
    let r = match accept_reply(reply, id, &q, TYPE_A).and_then(|r| r.a_answer(&q)) {
        Ok(a) => a,
        Err(_) => return "REJECT".into(),
    };
    match r {
        Answer::Addrs { addrs, count, canonical, .. } => {
            let ips: Vec<String> = addrs[..count].iter().map(|a| format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3])).collect();
            let mut s = format!("A {}", ips.join(","));
            if !canonical.eq_ignore_case(&q) {
                s += &format!(" CN={}", text(&canonical));
            }
            s
        }
        Answer::Alias { target, .. } => format!("ALIAS {}", text(&target)),
        Answer::NxDomain => "NX".into(),
        Answer::NoData => "NODATA".into(),
        Answer::Truncated => "TC".into(),
        Answer::ServerError { .. } => "SERVFAIL".into(),
    }
}

/// (owner, type) of every IN record in the answer section, read with dns-wire. It is used only
/// to check a divergence claim, never to produce an outcome.
fn owners(reply: &[u8], qname: &str) -> Vec<(String, u16)> {
    let (q, _) = Name::from_text(qname.as_bytes()).unwrap();
    let id = u16::from_be_bytes([reply[0], reply[1]]);
    let Ok(r) = accept_reply(reply, id, &q, TYPE_A) else { return vec![] };
    let Ok((_, after_q)) = read_name(reply, HEADER_LEN) else { return vec![] };
    let mut p = after_q + 4;
    let mut out = vec![];
    for _ in 0..r.header.ancount {
        let Ok((rr, next)) = read_record(reply, p) else { break };
        if rr.class == CLASS_IN {
            out.push((text(&rr.owner), rr.rtype));
        }
        p = next;
    }
    out
}

/// An independent second opinion on whether a message violates RFC 1035, written
/// unlike dns-wire on purpose: it follows pointers in either direction under a hop cap,
/// and reports what it saw instead of stopping. It is used only to back a claim that the
/// Rust was right to reject; it never produces an outcome.
#[derive(Default, Debug)]
pub struct Defects {
    pub non_prior_pointer: bool, // RFC 1035 §4.1.4: a pointer must be to a PRIOR occurrence
    pub bad_label_type: bool,
    pub overrun: bool, // a count, label or rdlength claims more than the message holds
    pub name_too_long: bool,
    pub a_len: bool,       // A rdata != 4
    pub cname_len: bool,   // CNAME target does not fill its rdlength exactly
    pub loop_or_deep: bool,
}

impl Defects {
    pub fn any(&self) -> bool {
        self.non_prior_pointer || self.bad_label_type || self.overrun || self.name_too_long || self.a_len || self.cname_len || self.loop_or_deep
    }
}

/// Walk one name; returns the offset after its in-place encoding, if it could be found.
fn audit_name(m: &[u8], at: usize, d: &mut Defects, depth: u32, total: &mut usize) -> Option<usize> {
    if depth > 200 {
        d.loop_or_deep = true;
        return None;
    }
    let Some(&b) = m.get(at) else { d.overrun = true; return None };
    match b >> 6 {
        0 if b == 0 => {
            *total += 1;
            if *total > 255 { d.name_too_long = true; }
            Some(at + 1)
        }
        0 => {
            let l = b as usize;
            if at + 1 + l > m.len() { d.overrun = true; return None; }
            *total += 1 + l;
            if *total > 255 { d.name_too_long = true; }
            audit_name(m, at + 1 + l, d, depth + 1, total)
        }
        3 => {
            let Some(&lo) = m.get(at + 1) else { d.overrun = true; return None };
            let target = (((b & 0x3F) as usize) << 8) | lo as usize;
            if target >= at { d.non_prior_pointer = true; }
            audit_name(m, target, d, depth + 1, total);
            Some(at + 2)
        }
        _ => { d.bad_label_type = true; None }
    }
}

pub fn audit(m: &[u8]) -> Defects {
    let mut d = Defects::default();
    if m.len() < 12 { d.overrun = true; return d; }
    let cnt = |i: usize| u16::from_be_bytes([m[i], m[i + 1]]) as usize;
    let (qd, records) = (cnt(4), cnt(6) + cnt(8) + cnt(10));
    let mut p = 12;
    for _ in 0..qd {
        let mut total = 0;
        let Some(n) = audit_name(m, p, &mut d, 0, &mut total) else { return d };
        p = n + 4;
        if p > m.len() { d.overrun = true; return d; }
    }
    for _ in 0..records {
        let mut total = 0;
        let Some(n) = audit_name(m, p, &mut d, 0, &mut total) else { return d };
        if n + 10 > m.len() { d.overrun = true; return d; }
        let ty = u16::from_be_bytes([m[n], m[n + 1]]);
        let rdlen = u16::from_be_bytes([m[n + 8], m[n + 9]]) as usize;
        let rd = n + 10;
        if rd + rdlen > m.len() { d.overrun = true; return d; }
        if ty == 1 && rdlen != 4 { d.a_len = true; }
        if ty == 5 {
            let mut total = 0;
            match audit_name(m, rd, &mut d, 0, &mut total) {
                Some(e) if e == rd + rdlen => {}
                _ => d.cname_len = true,
            }
        }
        p = rd + rdlen;
    }
    d
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
pub enum Verdict {
    Same,
    /// The Rust follows the CNAME chain further than 1.0. 1.0 stops at the first link, and
    /// ignores records written before the link it is on, so it stopped at a name that owns
    /// a CNAME or an A in this reply.
    ChainFollowed,
    /// The chain ends without data: 1.0 reports NODATA at the target, while the Rust says
    /// "ask again for the target" (RFC 1034 §5.2.2), which dnsapi then does.
    AliasRequeried,
    /// The same name, but 1.0 wrote its \DDD escapes in octal. RFC 1035 §5.1 defines them as
    /// decimal, and 1.0 reads them back as decimal, so its re-query of such a CNAME target
    /// asks for a different name. A 1.0 bug.
    EscapeRadix,
    /// 1.0 compares the echoed question with case (it ignored the reply); the Rust compares
    /// it without case, per RFC 4343.
    QuestionCase,
    /// The reply's RCODE is NXDOMAIN but it carries addresses for the name. The Rust
    /// believes the RCODE (RFC 6604 §3: it describes the end of the chain, which then has no
    /// data); 1.0 returns the addresses here, but NX when the same thing comes after a CNAME.
    NxWithData,
    /// The Rust rejected a message that the independent audit finds in violation of RFC
    /// 1035, and that 1.0 partly or wholly accepted.
    RustStricter,
}

/// Decode 1.0's presentation of a name, by 1.0's own rules (parse.c
/// `vbuf__append_quoted1035`): `\\ooo` is an OCTAL octet value and `\\c` is the literal c.
/// Re-render it the way dns-wire does. Also reports whether any escape reads differently
/// as decimal, which is how RFC 1035 §5.1 and 1.0's own query parser read it back.
fn canon_c_name(s: &str) -> Option<(String, bool)> {
    let b = s.as_bytes();
    let mut labels: Vec<Vec<u8>> = vec![vec![]];
    let mut misread = false;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) => {
                let d = |k: usize| (b[i + k] - b'0') as u32;
                let oct = d(1) * 64 + d(2) * 8 + d(3);
                if oct != d(1) * 100 + d(2) * 10 + d(3) {
                    misread = true;
                }
                labels.last_mut()?.push(oct as u8);
                i += 4;
            }
            b'\\' => {
                labels.last_mut()?.push(*b.get(i + 1)?);
                i += 2;
            }
            b'.' => {
                labels.push(vec![]);
                i += 1;
            }
            c => {
                labels.last_mut()?.push(c);
                i += 1;
            }
        }
    }
    // Rebuild through dns-wire's own text form: every octet as decimal \\DDD.
    let mut txt = String::new();
    for (k, l) in labels.iter().enumerate() {
        if k > 0 {
            txt.push('.');
        }
        for &o in l {
            txt += &format!("\\{o:03}");
        }
    }
    let (n, _) = Name::from_text(txt.as_bytes()).ok()?;
    Some((text(&n), misread))
}

/// Outcomes compare by their verb, and their name only where the name is the outcome.
fn kind(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn owns(reply: &[u8], qname: &str, name: &str) -> bool {
    owners(reply, qname).iter().any(|(o, t)| o == name && (*t == TYPE_CNAME || *t == TYPE_A))
}

pub fn classify(q: &str, reply: &[u8], c: &str, r: &str) -> Result<Verdict, String> {
    let rejected = |s: &str| matches!(kind(s), "REJECT" | "PENDING");
    if c == r || (rejected(c) && rejected(r)) {
        return Ok(Verdict::Same);
    }
    // NX and SERVFAIL are the whole outcome; 1.0 appends the CNAME it saw on the way.
    if matches!(kind(c), "NX" | "SERVFAIL") && kind(c) == r {
        return Ok(Verdict::Same);
    }
    // Put 1.0's CNAME text into dns-wire's form once, so the comparisons below are about
    // names, not about how each side escapes them.
    if let Some((verb, cn)) = c.split_once(" CN=") {
        if let Some((canon, misread)) = canon_c_name(cn) {
            let c2 = format!("{verb} CN={canon}");
            if c2 != c {
                let v = classify_canon(q, reply, &c2, r)?;
                return Ok(if misread { Verdict::EscapeRadix } else { v });
            }
        }
    }
    classify_canon(q, reply, c, r)
}

fn classify_canon(q: &str, reply: &[u8], c: &str, r: &str) -> Result<Verdict, String> {
    let rejected = |s: &str| matches!(kind(s), "REJECT" | "PENDING");
    if c == r || (rejected(c) && rejected(r)) {
        return Ok(Verdict::Same);
    }
    if matches!(kind(c), "NX" | "SERVFAIL") && kind(c) == r {
        return Ok(Verdict::Same);
    }
    if let Some(alias) = r.strip_prefix("ALIAS ") {
        if c == format!("NODATA CN={alias}") {
            return Ok(Verdict::AliasRequeried);
        }
    }
    if matches!(kind(r), "A" | "ALIAS") && matches!(kind(c), "NODATA" | "PROHIBITEDCNAME") {
        if let Some(stop) = c.split(" CN=").nth(1) {
            if owns(reply, q, stop) {
                return Ok(Verdict::ChainFollowed);
            }
        }
    }
    if kind(c) == "PENDING" && question_differs_only_in_case(q, reply) {
        return Ok(Verdict::QuestionCase);
    }
    if r == "NX" && kind(c) == "A" && reply.len() > 3 && reply[3] & 0x0F == RCODE_NXDOMAIN {
        return Ok(Verdict::NxWithData);
    }
    if kind(r) == "REJECT" && audit(reply).any() {
        return Ok(Verdict::RustStricter);
    }
    Err(format!("unexplained: C=[{c}] R=[{r}] audit={:?}", audit(reply)))
}

fn question_differs_only_in_case(q: &str, reply: &[u8]) -> bool {
    let (qn, _) = Name::from_text(q.as_bytes()).unwrap();
    match read_name(reply, HEADER_LEN) {
        Ok((n, _)) => n.eq_ignore_case(&qn) && n.wire() != qn.wire(),
        Err(_) => false,
    }
}

/// The seeds: well-formed replies covering every outcome kind.
fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    let t = name("elsewhere.example.net");
    let c = name("c.example.com");
    vec![
        ("www.example.com", simple_a()),
        ("www.example.com", chain_reply()),
        ("www.example.com", B::resp(0x1234, 0, 2).question("www.example.com", TYPE_A)
            .raw(&(0xC000 | QOFF).to_be_bytes()).rrhead(TYPE_CNAME, 60, c.wire().len() as u16).raw(c.wire())
            .raw(c.wire()).rrhead(TYPE_A, 60, 4).raw(&[203, 0, 113, 9]).done()),
        ("www.example.com", B::resp(0x1234, 0, 1).question("www.example.com", TYPE_A)
            .raw(&(0xC000 | QOFF).to_be_bytes()).rrhead(TYPE_CNAME, 60, t.wire().len() as u16).raw(t.wire()).done()),
        ("nope.example", B::resp(0x1234, RCODE_NXDOMAIN, 0).question("nope.example", TYPE_A).done()),
        ("x.example", B::resp(0x1234, 0, 0).question("x.example", TYPE_A).done()),
        ("x.example", B::resp(0x1234, RCODE_SERVFAIL, 0).question("x.example", TYPE_A).done()),
        ("x.example", B::new(0x1234, 0x83, 0, 0).question("x.example", TYPE_A).done()),
    ]
}

/// dns-wire against adns 1.0 on every truncation and 6,000 mutants of each seed. Every
/// case must agree or fall into a named divergence class whose claim is checked against
/// the bytes; anything else fails with the case printed, so it reproduces.
#[test]
fn grade_against_adns10() {
    use std::collections::BTreeMap;
    let mut rng = Rng(0x5DEE_CE66_D1CE_4E5B);
    let mut tally: BTreeMap<Verdict, usize> = BTreeMap::new();
    let mut unexplained = vec![];
    for (q, seed) in seeds() {
        for i in 0..seed.len() + 6_000 {
            let m = if i < seed.len() { seed[..i].to_vec() } else { mutate(&seed, &mut rng) };
            let (c, r) = (c_outcome(q, &m), rust_outcome(q, &m));
            match classify(q, &m, &c, &r) {
                Ok(v) => *tally.entry(v).or_default() += 1,
                Err(e) => unexplained.push(format!("{q} {} :: {e}", m.iter().map(|b| format!("{b:02x}")).collect::<String>())),
            }
        }
    }
    eprintln!("dns-wire vs adns 1.0: {tally:?}");
    let mut shapes: Vec<String> = unexplained.iter().map(|u| u.split(" audit").next().unwrap().split(" :: ").nth(1).unwrap().to_string()).collect();
    shapes.sort();
    shapes.dedup_by(|a, b| a.split("] R=").next() == b.split("] R=").next());
    for s in shapes.iter().take(15) { eprintln!("  shape: {s}"); }
    assert!(unexplained.is_empty(), "{} unexplained, first: {}", unexplained.len(), unexplained[0]);
    // A grader that agrees with nothing, or never sees a divergence, is not grading.
    assert!(tally.get(&Verdict::Same).copied().unwrap_or(0) > 20_000, "{tally:?}");
    assert!(tally.len() >= 4, "{tally:?}");
}
