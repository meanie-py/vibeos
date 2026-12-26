//! Both zlibs behind one table of functions, and the byte streams the tests feed them.
use core::ffi::{c_char, c_int, c_uint, c_ulong};
use libz_rs_sys as rs;
pub use libz_rs_sys::z_stream;

extern "C" {
    fn z_deflateInit2_(s: *mut z_stream, level: c_int, method: c_int, bits: c_int, mem: c_int, strategy: c_int, v: *const c_char, size: c_int) -> c_int;
    fn z_deflate(s: *mut z_stream, flush: c_int) -> c_int;
    fn z_deflateEnd(s: *mut z_stream) -> c_int;
    fn z_deflateReset(s: *mut z_stream) -> c_int;
    fn z_deflateParams(s: *mut z_stream, level: c_int, strategy: c_int) -> c_int;
    fn z_deflateSetDictionary(s: *mut z_stream, d: *const u8, len: c_uint) -> c_int;
    fn z_deflateBound(s: *mut z_stream, len: c_ulong) -> c_ulong;
    fn z_inflateInit2_(s: *mut z_stream, bits: c_int, v: *const c_char, size: c_int) -> c_int;
    fn z_inflate(s: *mut z_stream, flush: c_int) -> c_int;
    fn z_inflateEnd(s: *mut z_stream) -> c_int;
    fn z_inflateReset(s: *mut z_stream) -> c_int;
    fn z_inflateReset2(s: *mut z_stream, bits: c_int) -> c_int;
    fn z_inflateSetDictionary(s: *mut z_stream, d: *const u8, len: c_uint) -> c_int;
    fn z_crc32(crc: c_ulong, p: *const u8, len: c_uint) -> c_ulong;
    fn z_adler32(a: c_ulong, p: *const u8, len: c_uint) -> c_ulong;
    fn z_get_crc_table() -> *const u32;
    fn z_zlibVersion() -> *const c_char;
}

/// The functions our C and Rust code calls, of one zlib.
pub struct Z {
    pub name: &'static str,
    pub deflate_init2: unsafe extern "C" fn(*mut z_stream, c_int, c_int, c_int, c_int, c_int, *const c_char, c_int) -> c_int,
    pub deflate: unsafe extern "C" fn(*mut z_stream, c_int) -> c_int,
    pub deflate_end: unsafe extern "C" fn(*mut z_stream) -> c_int,
    pub deflate_reset: unsafe extern "C" fn(*mut z_stream) -> c_int,
    pub deflate_params: unsafe extern "C" fn(*mut z_stream, c_int, c_int) -> c_int,
    pub deflate_set_dictionary: unsafe extern "C" fn(*mut z_stream, *const u8, c_uint) -> c_int,
    pub deflate_bound: unsafe extern "C" fn(*mut z_stream, c_ulong) -> c_ulong,
    pub inflate_init2: unsafe extern "C" fn(*mut z_stream, c_int, *const c_char, c_int) -> c_int,
    pub inflate: unsafe extern "C" fn(*mut z_stream, c_int) -> c_int,
    pub inflate_end: unsafe extern "C" fn(*mut z_stream) -> c_int,
    pub inflate_reset: unsafe extern "C" fn(*mut z_stream) -> c_int,
    pub inflate_reset2: unsafe extern "C" fn(*mut z_stream, c_int) -> c_int,
    pub inflate_set_dictionary: unsafe extern "C" fn(*mut z_stream, *const u8, c_uint) -> c_int,
    pub crc32: unsafe extern "C" fn(c_ulong, *const u8, c_uint) -> c_ulong,
    pub adler32: unsafe extern "C" fn(c_ulong, *const u8, c_uint) -> c_ulong,
}

pub static C: Z = Z {
    name: "C",
    deflate_init2: z_deflateInit2_,
    deflate: z_deflate,
    deflate_end: z_deflateEnd,
    deflate_reset: z_deflateReset,
    deflate_params: z_deflateParams,
    deflate_set_dictionary: z_deflateSetDictionary,
    deflate_bound: z_deflateBound,
    inflate_init2: z_inflateInit2_,
    inflate: z_inflate,
    inflate_end: z_inflateEnd,
    inflate_reset: z_inflateReset,
    inflate_reset2: z_inflateReset2,
    inflate_set_dictionary: z_inflateSetDictionary,
    crc32: z_crc32,
    adler32: z_adler32,
};

pub static RUST: Z = Z {
    name: "Rust",
    deflate_init2: rs::deflateInit2_,
    deflate: rs::deflate,
    deflate_end: rs::deflateEnd,
    deflate_reset: rs::deflateReset,
    deflate_params: rs::deflateParams,
    deflate_set_dictionary: rs::deflateSetDictionary,
    deflate_bound: rs::deflateBound,
    inflate_init2: rs::inflateInit2_,
    inflate: rs::inflate,
    inflate_end: rs::inflateEnd,
    inflate_reset: rs::inflateReset,
    inflate_reset2: rs::inflateReset2,
    inflate_set_dictionary: rs::inflateSetDictionary,
    crc32: rs::crc32,
    adler32: rs::adler32,
};

pub fn crc_tables() -> [&'static [u32]; 2] {
    unsafe { [core::slice::from_raw_parts(z_get_crc_table(), 256), core::slice::from_raw_parts(rs::get_crc_table().cast(), 256)] }
}

/// What a program compiled against vendor/zlib's header passes as its version.
pub fn c_version() -> *const c_char {
    unsafe { z_zlibVersion() }
}

pub const SIZE: c_int = core::mem::size_of::<z_stream>() as c_int;

pub fn stream() -> z_stream {
    // What our callers do: every field zero, so zlib's own allocator.
    unsafe { core::mem::zeroed() }
}

/// xorshift64*: the same bytes in every run.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() >> 16) as usize % n
    }
}

pub fn corpus() -> Vec<(&'static str, Vec<u8>)> {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let noise: Vec<u8> = (0..70_000).map(|_| r.next() as u8).collect();
    let words: Vec<Vec<u8>> = (0..400).map(|_| (0..2 + r.below(9)).map(|_| b'a' + r.below(26) as u8).collect()).collect();
    let mut text = Vec::new();
    while text.len() < 300_000 {
        text.extend_from_slice(&words[r.below(20) * r.below(20)]);
        text.push(if r.below(12) == 0 { b'\n' } else { b' ' });
    }
    // Pixel rows as libpng and libtiff pass them: slow changes, and matches one row back.
    let image: Vec<u8> = (0..256 * 256 * 3).map(|i| ((i / 768) as u8).wrapping_add((i % 768 / 7) as u8) ^ (r.below(16) == 0) as u8).collect();
    let mut mixed = text[..40_000].to_vec();
    mixed.extend_from_slice(&noise[..40_000]);
    mixed.extend(std::iter::repeat(0).take(90_000));
    mixed.extend_from_slice(&text[1000..41_000]);
    vec![
        ("empty", vec![]),
        ("one byte", vec![b'x']),
        ("short", b"hello, hello, hello".to_vec()),
        ("zeros", vec![0; 200_000]),
        ("noise", noise),
        ("text", text),
        ("image", image),
        ("mixed", mixed),
    ]
}

/// Compress with the output (and input) handed over in pieces.
pub fn deflate_all(z: &Z, data: &[u8], level: i32, bits: i32, mem: i32, strategy: i32, inp: usize, out: usize) -> Vec<u8> {
    unsafe {
        let mut s = stream();
        let rc = (z.deflate_init2)(&mut s, level, 8, bits, mem, strategy, c_version(), SIZE);
        assert_eq!(rc, 0, "{} deflateInit2 level {level} bits {bits} mem {mem} strategy {strategy}", z.name);
        let r = deflate_on(z, &mut s, data, inp, out);
        assert_eq!((z.deflate_end)(&mut s), 0);
        r
    }
}

/// # Safety
/// `s` is a deflate stream of `z`.
pub unsafe fn deflate_on(z: &Z, s: &mut z_stream, data: &[u8], inp: usize, out: usize) -> Vec<u8> {
    let (mut r, mut buf, mut at) = (Vec::new(), vec![0u8; out], 0);
    // A dictionary set before counts as input, on both.
    let before = s.total_in as usize;
    loop {
        let n = inp.min(data.len() - at);
        let last = at + n == data.len();
        s.next_in = data.as_ptr().add(at);
        s.avail_in = n as u32;
        at += n;
        loop {
            s.next_out = buf.as_mut_ptr();
            s.avail_out = out as u32;
            let rc = (z.deflate)(s, if last { 4 } else { 0 });
            assert!(rc == 0 || rc == 1 || rc == -5, "{} deflate: {rc}", z.name);
            r.extend_from_slice(&buf[..out - s.avail_out as usize]);
            if rc == 1 {
                assert_eq!((s.total_in as usize, s.total_out as usize), (before + data.len(), r.len()));
                return r;
            }
            if !last && s.avail_in == 0 && s.avail_out != 0 {
                break;
            }
        }
    }
}

/// How reading a stream ended: the last return code, what came out, how much input was taken.
#[derive(PartialEq, Eq, Debug, Clone)]
pub struct End {
    pub rc: i32,
    pub out: Vec<u8>,
    pub taken: usize,
    pub adler: u64,
    /// total_in and total_out, as the stream counts them.
    pub totals: (u64, u64),
}

pub fn inflate_all(z: &Z, data: &[u8], bits: i32, inp: usize, out: usize) -> End {
    unsafe {
        let mut s = stream();
        assert_eq!((z.inflate_init2)(&mut s, bits, c_version(), SIZE), 0);
        let mut r = inflate_on(z, &mut s, data, inp, out);
        if bits < 0 || r.rc != 1 {
            // A raw stream has no checksum, and nobody reads one before the end: there the C and
            // zlib-rs leave different values in the field.
            r.adler = 0;
        }
        assert_eq!((z.inflate_end)(&mut s), 0);
        r
    }
}

/// # Safety
/// `s` is an inflate stream of `z`.
pub unsafe fn inflate_on(z: &Z, s: &mut z_stream, data: &[u8], inp: usize, out: usize) -> End {
    let (mut r, mut buf, mut at) = (Vec::new(), vec![0u8; out], 0);
    s.avail_in = 0;
    loop {
        if s.avail_in == 0 {
            let n = inp.min(data.len() - at);
            s.next_in = data.as_ptr().add(at);
            s.avail_in = n as u32;
            at += n;
        }
        s.next_out = buf.as_mut_ptr();
        s.avail_out = out as u32;
        let rc = (z.inflate)(s, 0);
        r.extend_from_slice(&buf[..out - s.avail_out as usize]);
        // Z_BUF_ERROR only ends it when there is no more input to give.
        if (rc != 0 && rc != -5) || (rc == -5 && at == data.len()) || r.len() > 1 << 24 {
            return End { rc, out: r, taken: at - s.avail_in as usize, adler: s.adler as u64, totals: (s.total_in as u64, s.total_out as u64) };
        }
    }
}
