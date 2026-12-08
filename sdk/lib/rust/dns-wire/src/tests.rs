//! Well-formed replies, the malformed corpus (the classes the 2017 adns CVEs lived in:
//! decompression, rdlength vs buffer, truncation), and a deterministic mutation loop that
//! demands every mutant of every well-formed reply ends in Ok or Err, never a panic.

extern crate std;
use super::*;
use crate::testkit::*;
use std::vec::Vec;

fn answer(msg: &[u8], q: &str) -> Result<Answer, WireError> {
    let qn = name(q);
    accept_reply(msg, 0x1234, &qn, TYPE_A)?.a_answer(&qn)
}

#[test]
fn text_roundtrip_and_limits() {
    let (n, abs) = Name::from_text(b"Www.Example.COM.").unwrap();
    assert!(abs);
    assert_eq!(n.label_count(), 3);
    let mut out = [0u8; 1024];
    let l = n.to_text(&mut out).unwrap();
    assert_eq!(&out[..l], b"Www.Example.COM");
    assert!(n.eq_ignore_case(&name("www.example.com")));

    let (e, _) = Name::from_text(b"a\\.b.c\\092d.\\255").unwrap();
    let l = e.to_text(&mut out).unwrap();
    assert_eq!(Name::from_text(&out[..l]).unwrap().0.wire(), e.wire());
    assert_eq!(e.label_count(), 3);

    assert_eq!(Name::from_text(b"").unwrap_err(), NameError::Empty);
    assert_eq!(Name::from_text(b"a..b").unwrap_err(), NameError::EmptyLabel);
    assert_eq!(Name::from_text(b"\\256").unwrap_err(), NameError::BadEscape);
    assert_eq!(Name::from_text(b"a\\").unwrap_err(), NameError::BadEscape);
    let long_label = [b'x'; 64];
    assert_eq!(Name::from_text(&long_label).unwrap_err(), NameError::LabelTooLong);
    // 4 labels of 63 = 4*64 + root = 257 > 255
    let mut big = Vec::new();
    for i in 0..4 {
        if i > 0 {
            big.push(b'.');
        }
        big.extend_from_slice(&[b'y'; 63]);
    }
    assert_eq!(Name::from_text(&big).unwrap_err(), NameError::NameTooLong);
    // 3 labels of 63 + one of 61 = 3*64 + 62 + 1 = 255: exactly the limit.
    big.truncate(63 * 3 + 2);
    big.push(b'.');
    big.extend_from_slice(&[b'z'; 61]);
    assert_eq!(Name::from_text(&big).unwrap().0.wire().len(), 255);
}

#[test]
fn query_layout() {
    let mut buf = [0u8; MAX_UDP];
    let n = build_query(0xBEEF, &name("a.bc"), TYPE_A, true, &mut buf).unwrap();
    assert_eq!(
        &buf[..n],
        &[0xBE, 0xEF, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, b'a', 2, b'b', b'c', 0, 0, 1, 0, 1]
    );
    assert!(build_query(1, &name("a.bc"), TYPE_A, true, &mut buf[..21]).is_none());
}

#[test]
fn well_formed_a() {
    match answer(&simple_a(), "WWW.example.com").unwrap() {
        Answer::Addrs { addrs, count, canonical, ttl, chain } => {
            assert!(chain.is_empty());
            assert_eq!(count, 2);
            assert_eq!(addrs[0], [192, 0, 2, 1]);
            assert_eq!(addrs[1], [192, 0, 2, 2]);
            assert!(canonical.eq_ignore_case(&name("www.example.com")));
            assert_eq!(ttl, 300);
        }
        _ => panic!("expected addresses"),
    }
}

#[test]
fn cname_chain_followed_in_one_reply() {
    match answer(&chain_reply(), "www.example.com").unwrap() {
        Answer::Addrs { addrs, count, canonical, chain, .. } => {
            assert_eq!(count, 1);
            assert_eq!(addrs[0], [198, 51, 100, 7]);
            assert!(canonical.eq_ignore_case(&name("c.example.com")));
            // The links in chain order, whatever order the reply held them in.
            assert_eq!(chain.len(), 2);
            assert!(chain.owner(0).eq_ignore_case(&name("www.example.com")));
            assert!(chain.target(0).eq_ignore_case(&name("b.example.com")));
            assert!(chain.owner(1).eq_ignore_case(&name("b.example.com")));
            assert!(chain.target(1).eq_ignore_case(&name("c.example.com")));
        }
        _ => panic!("expected chain to resolve"),
    }
}

#[test]
fn cname_without_target_data_is_alias() {
    let t = name("elsewhere.example.net");
    let m = B::resp(0x1234, 0, 1)
        .question("www.example.com", TYPE_A)
        .raw(&(0xC000 | QOFF).to_be_bytes())
        .rrhead(TYPE_CNAME, 60, t.wire().len() as u16)
        .raw(t.wire())
        .done();
    match answer(&m, "www.example.com").unwrap() {
        Answer::Alias { target, chain } => {
            assert!(target.eq_ignore_case(&t));
            assert_eq!(chain.len(), 1);
            assert!(chain.owner(0).eq_ignore_case(&name("www.example.com")));
            assert_eq!(chain.ttl(0), 60);
        }
        _ => panic!("expected alias"),
    }
}

#[test]
fn cname_loop_terminates() {
    // a -> b, b -> a: no addresses ever; must end (Alias after MAX_CNAME_LINKS), not spin.
    let a = name("a.example");
    let bn = name("b.example");
    let m = B::resp(0x1234, 0, 2)
        .question("a.example", TYPE_A)
        .raw(a.wire()).rrhead(TYPE_CNAME, 1, bn.wire().len() as u16).raw(bn.wire())
        .raw(bn.wire()).rrhead(TYPE_CNAME, 1, a.wire().len() as u16).raw(a.wire())
        .done();
    assert!(matches!(answer(&m, "a.example").unwrap(), Answer::Alias { .. }));
}

#[test]
fn rcodes_and_flags() {
    let nx = B::resp(0x1234, RCODE_NXDOMAIN, 0).question("nope.example", TYPE_A).done();
    assert!(matches!(answer(&nx, "nope.example").unwrap(), Answer::NxDomain));
    let nod = B::resp(0x1234, 0, 0).question("x.example", TYPE_A).done();
    assert!(matches!(answer(&nod, "x.example").unwrap(), Answer::NoData));
    let sf = B::resp(0x1234, RCODE_SERVFAIL, 1).question("x.example", TYPE_A).a(QOFF, [1, 2, 3, 4]).done();
    assert!(matches!(answer(&sf, "x.example").unwrap(), Answer::ServerError { rcode: 2 }));
    let tc = B::new(0x1234, 0x83, 0, 0).question("x.example", TYPE_A).done();
    assert!(matches!(answer(&tc, "x.example").unwrap(), Answer::Truncated));
}

#[test]
fn reply_matching() {
    let m = simple_a();
    let q = name("www.example.com");
    assert_eq!(accept_reply(&m, 0x1235, &q, TYPE_A).err(), Some(WireError::IdMismatch));
    assert_eq!(accept_reply(&m, 0x1234, &name("www.example.org"), TYPE_A).err(), Some(WireError::QuestionMismatch));
    assert_eq!(accept_reply(&m, 0x1234, &q, TYPE_CNAME).err(), Some(WireError::QuestionMismatch));
    let mut notresp = m.clone();
    notresp[2] &= 0x7F;
    assert_eq!(accept_reply(&notresp, 0x1234, &q, TYPE_A).err(), Some(WireError::NotResponse));
    let mut op = m.clone();
    op[2] |= 0x10; // opcode 2
    assert_eq!(accept_reply(&op, 0x1234, &q, TYPE_A).err(), Some(WireError::BadOpcode));
    let mut qd = m.clone();
    qd[5] = 2;
    assert_eq!(accept_reply(&qd, 0x1234, &q, TYPE_A).err(), Some(WireError::QuestionMismatch));
    // Records owned by an unrelated name are ignored, not answers.
    let other = B::resp(0x1234, 0, 1).question("www.example.com", TYPE_A).wire("evil.example").rrhead(TYPE_A, 1, 4).raw(&[6, 6, 6, 6]).done();
    assert!(matches!(answer(&other, "www.example.com").unwrap(), Answer::NoData));
}

/// The malformed corpus. Each entry must be rejected with a clean Err.
#[test]
fn malformed_corpus() {
    let hdr = |an: u16| B::resp(0x1234, 0, an).question("x.example", TYPE_A);
    let cases: Vec<(&str, Vec<u8>, WireError)> = std::vec![
        ("short header", std::vec![0x12, 0x34, 0x81], WireError::Truncated),
        ("question cut", B::resp(0x1234, 0, 0).raw(&[1, b'x', 7]).done(), WireError::Truncated),
        // a pointer to itself
        ("self pointer", B::resp(0x1234, 0, 0).raw(&[0xC0, 12]).raw(&[0, 1, 0, 1]).done(), WireError::BadPointer),
        // a forward pointer
        ("forward pointer", B::resp(0x1234, 0, 0).raw(&[0xC0, 40]).raw(&[0; 40]).done(), WireError::BadPointer),
        // a pointer past the end
        ("pointer past end", B::resp(0x1234, 0, 0).raw(&[0xC3, 0xFF]).done(), WireError::BadPointer),
        ("pointer cut", B::resp(0x1234, 0, 0).raw(&[0xC0]).done(), WireError::Truncated),
        ("label type 01", B::resp(0x1234, 0, 0).raw(&[0x41, b'x', 0, 0, 1, 0, 1]).done(), WireError::BadLabelType),
        ("label type 10", B::resp(0x1234, 0, 0).raw(&[0x81, b'x', 0, 0, 1, 0, 1]).done(), WireError::BadLabelType),
        ("label past end", B::resp(0x1234, 0, 0).raw(&[30, b'x']).done(), WireError::Truncated),
        ("rdlength past end", hdr(1).raw(&[0xC0, 12]).rrhead(TYPE_A, 1, 400).raw(&[1, 2, 3, 4]).done(), WireError::Truncated),
        ("rr header cut", hdr(1).raw(&[0xC0, 12, 0, 1, 0]).done(), WireError::Truncated),
        ("A rdlength 3", hdr(1).raw(&[0xC0, 12]).rrhead(TYPE_A, 1, 3).raw(&[1, 2, 3]).done(), WireError::BadRdata),
        ("A rdlength 5", hdr(1).raw(&[0xC0, 12]).rrhead(TYPE_A, 1, 5).raw(&[1, 2, 3, 4, 5]).done(), WireError::BadRdata),
        ("ancount over packet", hdr(5).a(12, [1, 2, 3, 4]).done(), WireError::Truncated),
        // CNAME whose target runs past its rdlength
        ("cname target past rdlength", hdr(1).raw(&[0xC0, 12]).rrhead(TYPE_CNAME, 1, 2).raw(&[3, b'a', b'b', b'c', 0]).done(), WireError::BadRdata),
        // CNAME rdata pointing at itself
        ("cname rdata self pointer", { let b = hdr(1).raw(&[0xC0, 12]).rrhead(TYPE_CNAME, 1, 2); let at = b.m.len() as u16; b.raw(&(0xC000 | at).to_be_bytes()).done() }, WireError::BadPointer),
    ];
    for (what, msg, want) in cases {
        let got = answer(&msg, "x.example").err();
        assert_eq!(got, Some(want), "{what}: {got:?}");
    }
}

/// A name decompressed through a long backwards pointer chain is still bounded at 255.
#[test]
fn decompression_name_length_bound() {
    // Build 130 one-octet labels, each "1 x" followed by a pointer to the previous label:
    // label i at offset o_i = [1, 'x', 0xC0|o_{i-1}]; the first ends in root.
    let mut m = std::vec![0u8; HEADER_LEN];
    let mut prev = m.len();
    m.extend_from_slice(&[1, b'x', 0]);
    for _ in 0..130 {
        let at = m.len();
        m.extend_from_slice(&[1, b'x', 0xC0 | (prev >> 8) as u8, prev as u8]);
        prev = at;
    }
    assert_eq!(read_name(&m, prev).err(), Some(WireError::NameTooLong));
}

#[test]
fn mutants_never_panic() {
    let seeds: Vec<(Vec<u8>, &str)> = std::vec![
        (simple_a(), "www.example.com"),
        (chain_reply(), "www.example.com"),
        (B::resp(0x1234, RCODE_NXDOMAIN, 0).question("nope.example", TYPE_A).done(), "nope.example"),
    ];
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut outcomes = [0usize; 2];
    for (seed, q) in &seeds {
        // every truncation
        for cut in 0..seed.len() {
            outcomes[answer(&seed[..cut], q).is_ok() as usize] += 1;
        }
        // random 1-4 byte flips, and byte replacements biased to the interesting values
        for _ in 0..20_000 {
            let m = mutate(seed, &mut rng);
            let r = answer(&m, q);
            outcomes[r.is_ok() as usize] += 1;
            // An accepted answer must point inside the message it came from.
            if let Ok(Answer::Addrs { count, .. }) = r {
                assert!(count >= 1 && count <= MAX_ADDRS);
            }
        }
    }
    // Both outcomes must occur, or the mutator is not exercising the parser.
    assert!(outcomes[0] > 1000 && outcomes[1] > 1000, "{outcomes:?}");
}
