//! Host tests for ksecdd's system DRBG (sdk/lib/rust/ksecdd-rust/src/drbg.rs), compiled
//! from the shipping file. Run through tools/test_ksec_drbg.py.
//!
//! The ChaCha20 known answers are RFC 8439's, cross-checked against OpenSSL when they
//! were added:
//!   head -c 128 /dev/zero | openssl enc -chacha20 -K <key hex> -iv <LE counter || nonce> | xxd -p
#![allow(dead_code)]

#[path = "../../sdk/lib/rust/ksecdd-rust/src/drbg.rs"]
mod drbg;
use drbg::{chacha20_block, may_generate, must_reseed, ChaChaDrbg, Reseed};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

#[test]
fn chacha20_block_matches_rfc8439_2_3_2() {
    let key: [u32; 8] = words(&(0u8..32).collect::<Vec<_>>()).try_into().unwrap();
    let nonce: [u32; 3] = words(&hex("000000090000004a00000000")).try_into().unwrap();
    let mut out = [0u8; 64];
    chacha20_block(&key, 1, &nonce, &mut out);
    assert_eq!(
        out.to_vec(),
        hex("10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4e\
             d2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e")
    );
}

#[test]
fn chacha20_blocks_match_rfc8439_a1_zero_key_counters_0_and_1() {
    let mut out = [0u8; 64];
    chacha20_block(&[0; 8], 0, &[0; 3], &mut out);
    assert_eq!(
        out.to_vec(),
        hex("76b8e0ada0f13d90405d6ae55386bd28bdd219b8a08ded1aa836efcc8b770dc7\
             da41597c5157488d7724e03fb8d84a376a43b8f41518a11cc387b669b2ee6586")
    );
    chacha20_block(&[0; 8], 1, &[0; 3], &mut out);
    assert_eq!(
        out.to_vec(),
        hex("9f07e7be5551387a98ba977c732d080dcb0f29a048e3656912c6533e32ee7aed\
             29b721769ce64e43d57133b074d839d531ed1f28510afb45ace10a1f4b794d6f")
    );
}

fn seeded(material: &[u8]) -> ChaChaDrbg {
    let mut d = ChaChaDrbg::new();
    d.reseed(material);
    d
}

#[test]
fn an_empty_reseed_does_not_count_as_seeded() {
    let mut d = ChaChaDrbg::new();
    d.reseed(&[]);
    assert!(!d.seeded);
}

#[test]
fn same_seed_same_stream_and_any_seed_byte_changes_it() {
    let seed: Vec<u8> = (0..100u8).collect();
    let (mut a, mut b) = (seeded(&seed), seeded(&seed));
    let (mut x, mut y) = ([0u8; 200], [0u8; 200]);
    a.generate(&mut x);
    b.generate(&mut y);
    assert_eq!(x, y);
    // Every chunk of the material reaches the key, the last one included.
    for flip in [0usize, 31, 32, 99] {
        let mut s2 = seed.clone();
        s2[flip] ^= 1;
        let mut z = [0u8; 200];
        seeded(&s2).generate(&mut z);
        assert_ne!(x, z, "flipping seed byte {flip} did not change the output");
    }
}

#[test]
fn successive_requests_differ_and_the_key_is_replaced() {
    let mut d = seeded(b"some seed material");
    let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
    d.generate(&mut a);
    d.generate(&mut b);
    assert_ne!(a, b);
    // Fast key erasure: the second request's bytes are not the first request's
    // keystream continued (block 1 under the first key).
    let mut d2 = seeded(b"some seed material");
    let mut long = [0u8; 128];
    d2.generate(&mut long);
    assert_eq!(&long[..64], &a[..]);
    assert_ne!(&long[64..], &b[..]);
}

#[test]
fn a_reseed_changes_the_stream() {
    let (mut a, mut b) = (seeded(b"seed"), seeded(b"seed"));
    b.reseed(b"more entropy");
    let (mut x, mut y) = ([0u8; 64], [0u8; 64]);
    a.generate(&mut x);
    b.generate(&mut y);
    assert_ne!(x, y);
    assert_eq!(b.since_reseed, 64);
}

#[test]
fn odd_lengths_fill_exactly() {
    let mut d = seeded(b"x");
    for len in [1usize, 3, 63, 64, 65, 127, 1000] {
        let mut buf = vec![0u8; len + 1];
        d.generate(&mut buf[..len]);
        assert_eq!(buf[len], 0, "wrote past {len}");
        assert!(len < 8 || buf[..len].iter().any(|&b| b != 0));
    }
}

/// ReactOS's RtlRandom: the generator the system used to hand out as "random".
fn rtl_random(seed: &mut u32) -> u32 {
    let rand = (*seed).wrapping_mul(0x7fff_ffed).wrapping_add(0x7fff_ffc3) % 0x7fff_ffff;
    *seed = rand;
    rand
}

#[test]
fn output_is_not_an_lcg_sequence_and_bits_are_balanced() {
    let mut d = seeded(b"seed");
    let mut out = [0u8; 4096];
    d.generate(&mut out);
    // A 31-bit LCG never sets bit 31 of a 32-bit word.
    let ws = words(&out);
    assert!(ws.iter().any(|w| w & 0x8000_0000 != 0));
    // No word is the LCG successor of the previous one.
    for pair in ws.windows(2) {
        let mut s = pair[0];
        assert_ne!(rtl_random(&mut s), pair[1]);
    }
    let ones: u32 = out.iter().map(|b| b.count_ones()).sum();
    let bits = (out.len() * 8) as u32;
    assert!(ones > bits / 2 - bits / 50 && ones < bits / 2 + bits / 50, "{ones} of {bits}");
}

#[test]
fn user_mode_reseed_policy_table() {
    use Reseed::*;
    let (pid, t) = (40, 1_000_000);
    // (seeded, seeded_pid, now, since_reseed) -> decision
    for (seeded, spid, now, vol, want) in [
        (false, 0, t, 0, Required),                // never seeded
        (true, 40, t, 0, No),                      // fresh
        (true, 41, t, 0, Required),                // cloned: parent's pid
        (true, 40, t, 1 << 20, Yes),               // volume
        (true, 40, t + 5 * 60 * 1000, 0, Yes),     // age
        (true, 40, t + 5 * 60 * 1000 - 1, (1 << 20) - 1, No),
    ] {
        assert_eq!(must_reseed(seeded, spid, pid, t, now, vol), want, "{seeded} {spid} {now} {vol}");
    }
    // The guard that matters: a failed reseed after Required yields nothing (a clone must not
    // repeat its parent); after Yes it keeps serving from the erased-forward key.
    assert!(!may_generate(Required, false));
    assert!(may_generate(Required, true));
    assert!(may_generate(Yes, false));
    assert!(may_generate(No, false));
}

#[test]
fn a_cloned_state_repeats_until_the_clone_reseeds() {
    let mut parent = ChaChaDrbg::new();
    parent.reseed(&[7u8; 48]);
    let mut child = ChaChaDrbg::new();
    child.reseed(&[7u8; 48]); // byte-for-byte copy, as RtlCloneUserProcess leaves it
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    parent.generate(&mut a);
    child.generate(&mut b);
    assert_eq!(a, b, "a cloned state is a duplicate stream: this is what the pid guard is for");
    child.reseed(&[9u8; 48]);
    parent.generate(&mut a);
    child.generate(&mut b);
    assert_ne!(a, b);
}
