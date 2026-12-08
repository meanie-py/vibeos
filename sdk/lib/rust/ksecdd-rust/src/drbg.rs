//! The system DRBG behind `KsecGenRandom` (IOCTL_KSEC_RANDOM_FILL_BUFFER), and so behind
//! advapi32's RtlGenRandom (SystemFunction036), bcrypt's BCryptGenRandom, CryptGenRandom
//! and the CRT's rand_s.
//!
//! DIVERGES from ksecdd's random.c, deliberately: that one is RtlRandomEx, a 31-bit LCG
//! seeded from the tick count, so every key and nonce in the system was predictable from
//! a handful of outputs. This is a ChaCha20 keystream generator with fast key erasure:
//! each request is served from a fresh key, and the key is replaced before the call
//! returns, so a later state compromise reveals nothing already handed out.
//!
//! Pure and dependency-free on purpose: `tests/host/ksec_drbg.rs` compiles this exact
//! file and checks it against RFC 8439 known answers. Entropy gathering and locking live
//! in random.rs.

/// One ChaCha20 block (RFC 8439 2.3): 32-byte key, 32-bit block counter, 96-bit nonce.
pub fn chacha20_block(key: &[u32; 8], counter: u32, nonce: &[u32; 3], out: &mut [u8; 64]) {
    let mut s: [u32; 16] = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574, // "expand 32-byte k"
        key[0], key[1], key[2], key[3], key[4], key[5], key[6], key[7],
        counter, nonce[0], nonce[1], nonce[2],
    ];
    let input = s;
    #[inline(always)]
    fn qr(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        s[a] = s[a].wrapping_add(s[b]); s[d] ^= s[a]; s[d] = s[d].rotate_left(16);
        s[c] = s[c].wrapping_add(s[d]); s[b] ^= s[c]; s[b] = s[b].rotate_left(12);
        s[a] = s[a].wrapping_add(s[b]); s[d] ^= s[a]; s[d] = s[d].rotate_left(8);
        s[c] = s[c].wrapping_add(s[d]); s[b] ^= s[c]; s[b] = s[b].rotate_left(7);
    }
    for _ in 0..10 {
        qr(&mut s, 0, 4, 8, 12);
        qr(&mut s, 1, 5, 9, 13);
        qr(&mut s, 2, 6, 10, 14);
        qr(&mut s, 3, 7, 11, 15);
        qr(&mut s, 0, 5, 10, 15);
        qr(&mut s, 1, 6, 11, 12);
        qr(&mut s, 2, 7, 8, 13);
        qr(&mut s, 3, 4, 9, 14);
    }
    for i in 0..16 {
        let w = s[i].wrapping_add(input[i]).to_le_bytes();
        out[i * 4..i * 4 + 4].copy_from_slice(&w);
    }
}

/// Domain separation in the nonce's last word: output blocks, rekey blocks and absorb
/// blocks can never collide, whatever the generation counter is.
const DOMAIN_OUTPUT: u32 = 1;
const DOMAIN_REKEY: u32 = 2;
const DOMAIN_ABSORB: u32 = 3;

pub struct ChaChaDrbg {
    key: [u32; 8],
    /// Requests served (and absorbs done) since boot; part of every nonce.
    generation: u64,
    /// Bytes handed out since the last reseed (random.rs reseeds on volume and on age).
    pub since_reseed: u64,
    pub seeded: bool,
}

impl ChaChaDrbg {
    pub const fn new() -> Self {
        ChaChaDrbg { key: [0; 8], generation: 0, since_reseed: 0, seeded: false }
    }

    fn nonce(&self, domain: u32) -> [u32; 3] {
        [self.generation as u32, (self.generation >> 32) as u32, domain]
    }

    fn set_key_from(&mut self, block: &[u8; 64]) {
        for i in 0..8 {
            self.key[i] = u32::from_le_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
        }
    }

    /// Mix seed material into the key. Every byte of `material` reaches the new key:
    /// each 32-byte chunk is XORed into the key, which is then replaced by a ChaCha20
    /// block under that key (a chained compression, so later chunks cannot cancel
    /// earlier ones the way a plain XOR fold could). Entropy already in the key is kept.
    pub fn reseed(&mut self, material: &[u8]) {
        if material.is_empty() {
            return; // nothing absorbed: must not count as seeded
        }
        let mut block = [0u8; 64];
        for chunk in material.chunks(32) {
            for (i, b) in chunk.iter().enumerate() {
                self.key[i / 4] ^= (*b as u32) << ((i % 4) * 8);
            }
            self.generation = self.generation.wrapping_add(1);
            chacha20_block(&self.key, chunk.len() as u32, &self.nonce(DOMAIN_ABSORB), &mut block);
            self.set_key_from(&block);
        }
        block.fill(0);
        self.since_reseed = 0;
        self.seeded = true;
    }

    /// Fill `out` from the current key, then replace the key (fast key erasure).
    pub fn generate(&mut self, out: &mut [u8]) {
        let mut block = [0u8; 64];
        self.generation = self.generation.wrapping_add(1);
        let nonce = self.nonce(DOMAIN_OUTPUT);
        for (i, chunk) in out.chunks_mut(64).enumerate() {
            chacha20_block(&self.key, i as u32, &nonce, &mut block);
            chunk.copy_from_slice(&block[..chunk.len()]);
        }
        chacha20_block(&self.key, 0, &self.nonce(DOMAIN_REKEY), &mut block);
        self.set_key_from(&block);
        block.fill(0);
        self.since_reseed = self.since_reseed.wrapping_add(out.len() as u64);
    }
}

/// A user-mode instance's reseed decision (advapi32's in-process RtlGenRandom), pure so the
/// host tests pin it. `Required`: output without a fresh seed is forbidden: never seeded, or
/// the state was inherited by a clone (another process id), whose parent would emit the same
/// bytes. `Yes`: reseed for age or volume, but a failed reseed may keep serving from the
/// current key (fast key erasure still holds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reseed {
    No,
    Yes,
    Required,
}
pub const USER_RESEED_BYTES: u64 = 1 << 20;
pub const USER_RESEED_MS: u64 = 5 * 60 * 1000;
pub fn must_reseed(seeded: bool, seeded_pid: u32, pid: u32, seeded_ms: u64, now_ms: u64, since_reseed: u64) -> Reseed {
    if !seeded || seeded_pid != pid {
        Reseed::Required
    } else if since_reseed >= USER_RESEED_BYTES || now_ms.wrapping_sub(seeded_ms) >= USER_RESEED_MS {
        Reseed::Yes
    } else {
        Reseed::No
    }
}
/// May the caller produce output after a reseed attempt (`reseeded`: it succeeded)?
pub fn may_generate(decision: Reseed, reseeded: bool) -> bool {
    decision != Reseed::Required || reseeded
}
