//! Reply builder, seed replies and a deterministic mutator, shared by this crate's tests and
//! by `dns-wire-difftest` (feature `testkit`), so the corpus the parser is graded on and the
//! corpus it is difftested on are the same bytes.

extern crate std;
use crate::*;
use std::vec::Vec;

pub fn name(t: &str) -> Name {
    match Name::from_text(t.as_bytes()) {
        Ok((n, _)) => n,
        Err(e) => panic!("test name {t:?} is invalid: {e:?}"),
    }
}

/// A reply builder: header + one question + answer records, written by hand so the tests
/// control every byte (compression included).
pub struct B {
    pub m: Vec<u8>,
}

impl B {
    pub fn new(id: u16, flags1: u8, rcode: u8, an: u16) -> B {
        let mut m = Vec::new();
        m.extend_from_slice(&id.to_be_bytes());
        m.push(flags1);
        m.push(0x80 | rcode); // RA
        m.extend_from_slice(&1u16.to_be_bytes());
        m.extend_from_slice(&an.to_be_bytes());
        m.extend_from_slice(&[0, 0, 0, 0]);
        B { m }
    }
    /// Standard response: QR=1 RD=1.
    pub fn resp(id: u16, rcode: u8, an: u16) -> B {
        B::new(id, 0x81, rcode, an)
    }
    pub fn raw(mut self, b: &[u8]) -> B {
        self.m.extend_from_slice(b);
        self
    }
    pub fn wire(self, n: &str) -> B {
        let w = name(n);
        self.raw(w.wire())
    }
    pub fn question(self, n: &str, t: u16) -> B {
        self.wire(n).raw(&t.to_be_bytes()).raw(&CLASS_IN.to_be_bytes())
    }
    /// RR header after an owner already written: type, class IN, ttl, rdlength.
    pub fn rrhead(self, t: u16, ttl: u32, rdlen: u16) -> B {
        self.raw(&t.to_be_bytes()).raw(&CLASS_IN.to_be_bytes()).raw(&ttl.to_be_bytes()).raw(&rdlen.to_be_bytes())
    }
    pub fn a(self, owner_ptr: u16, ip: [u8; 4]) -> B {
        self.raw(&(0xC000 | owner_ptr).to_be_bytes()).rrhead(TYPE_A, 300, 4).raw(&ip)
    }
    pub fn done(self) -> Vec<u8> {
        self.m
    }
}

pub const QOFF: u16 = HEADER_LEN as u16; // the question name sits right after the header

pub fn simple_a() -> Vec<u8> {
    B::resp(0x1234, 0, 2).question("www.example.com", TYPE_A).a(QOFF, [192, 0, 2, 1]).a(QOFF, [192, 0, 2, 2]).done()
}

/// www -> CNAME b.example (target written inline) -> CNAME c.example -> A; records out of order.
pub fn chain_reply() -> Vec<u8> {
    let b = B::resp(0x1234, 0, 3).question("www.example.com", TYPE_A);
    // A for c.example.com first (owner written out), at offset after question
    let b = b.wire("c.example.com").rrhead(TYPE_A, 60, 4).raw(&[198, 51, 100, 7]);
    // CNAME b -> c
    let cb = name("b.example.com");
    let cc = name("c.example.com");
    let b = b.raw(cb.wire()).rrhead(TYPE_CNAME, 60, cc.wire().len() as u16).raw(cc.wire());
    // CNAME www -> b (owner by pointer to question)
    b.raw(&(0xC000 | QOFF).to_be_bytes()).rrhead(TYPE_CNAME, 60, cb.wire().len() as u16).raw(cb.wire()).done()
}

/// xorshift64*, deterministic, so a failing mutant reproduces from its seed.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}


/// One mutant of `seed`: 1-4 byte changes biased towards the octets that steer the parser
/// (label-type bits, pointer prefixes, 0x00/0xFF), sometimes with trailing junk appended.
pub fn mutate(seed: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut m = seed.to_vec();
    let flips = 1 + (rng.next() % 4) as usize;
    for _ in 0..flips {
        let i = (rng.next() % m.len() as u64) as usize;
        m[i] = match rng.next() % 4 {
            0 => m[i] ^ (1 << (rng.next() % 8)),
            1 => [0x00, 0x3F, 0x40, 0x80, 0xC0, 0xFF][(rng.next() % 6) as usize],
            2 => 0xC0 | (rng.next() % 4) as u8,
            _ => rng.next() as u8,
        };
    }
    if rng.next() % 8 == 0 {
        let extra = (rng.next() % 16) as usize;
        for _ in 0..extra {
            m.push(rng.next() as u8);
        }
    }
    m
}
