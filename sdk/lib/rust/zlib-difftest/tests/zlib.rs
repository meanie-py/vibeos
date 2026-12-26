use zlib_difftest::*;

/// (windowBits to write, to read): raw as in zip and cabinet, zlib as in PNG and TIFF, gzip as in HTTP.
const WRAPS: [(i32, i32); 5] = [(-15, -15), (15, 15), (31, 31), (15, 47), (9, 15)];

#[test]
fn each_reads_what_the_other_writes() {
    let mut n = 0;
    for (name, data) in corpus() {
        for level in -1..=9 {
            for (wrap, (w, r)) in WRAPS.into_iter().enumerate() {
                let strategy = (level + 1 + wrap as i32) % 5;
                let mem = [8, 9, 1, 4, 8][wrap];
                let (inp, out) = [(1 << 20, 1 << 20), (4096, 1000), (777, 65536), (32768, 258), (60000, 8192)][(level + 1) as usize % 5];
                for (from, to) in [(&C, &RUST), (&RUST, &C), (&RUST, &RUST)] {
                    let packed = deflate_all(from, &data, level, w, mem, strategy, inp, out);
                    let end = inflate_all(to, &packed, r, out, inp);
                    let what = format!("{name}, {} to {}, level {level} bits {w} strategy {strategy}", from.name, to.name);
                    assert_eq!((end.rc, end.taken), (1, packed.len()), "{what}");
                    assert!(end.out == data, "{what}: other bytes came out");
                    n += 1;
                }
            }
        }
    }
    println!("{n} streams");
}

/// The size may differ, but not so much that a file or picture grows.
#[test]
fn packs_about_as_well() {
    for (name, data) in corpus() {
        for level in [1, 6, 9] {
            let [c, r] = [&C, &RUST].map(|z| deflate_all(z, &data, level, 15, 8, 0, 1 << 20, 1 << 20).len());
            println!("{name:9} level {level}: C {c:7} Rust {r:7}");
            // zlib-rs trades size for speed at level 1 (it uses the fixed codes, as zlib-ng does).
            let slack = if level == 1 { data.len() / 5 } else { c / 10 };
            assert!(r <= c + slack + 32, "{name} level {level}: C {c}, Rust {r}");
        }
    }
}

/// A caller that asks deflateBound for its buffer can finish in one call, on both.
#[test]
fn the_bound_is_enough() {
    for (name, data) in corpus() {
        for z in [&C, &RUST] {
            for (level, (bits, _)) in (-1..=9).flat_map(|l| WRAPS.map(|w| (l, w))) {
                for (mem, strategy) in [(8, 0), (1, 0), (9, 2), (8, 4)] {
                    unsafe {
                        let mut s = stream();
                        assert_eq!((z.deflate_init2)(&mut s, level, 8, bits, mem, strategy, c_version(), SIZE), 0);
                        let mut buf = vec![0u8; (z.deflate_bound)(&mut s, data.len() as u64) as usize];
                        (s.next_in, s.avail_in) = (data.as_ptr(), data.len() as u32);
                        (s.next_out, s.avail_out) = (buf.as_mut_ptr(), buf.len() as u32);
                        assert_eq!((z.deflate)(&mut s, 4), 1, "{} {name}, level {level} bits {bits} mem {mem} strategy {strategy}", z.name);
                        assert_eq!((z.deflate_end)(&mut s), 0);
                    }
                }
            }
        }
    }
}

/// Same answer, same bytes, same input taken, whatever the buffer sizes.
#[test]
fn reads_good_streams_alike() {
    for (name, data) in corpus() {
        for (w, r) in WRAPS {
            let mut packed = deflate_all(&C, &data, 6, w, 8, 0, 1 << 20, 1 << 20);
            packed.extend_from_slice(b"what follows is not ours");
            for (inp, out) in [(1, 300), (13, 1), (512, 512), (1 << 20, 32768), (3, 1 << 20)] {
                if out == 1 && data.len() > 1000 {
                    continue;
                }
                let [c, rs] = [&C, &RUST].map(|z| inflate_all(z, &packed, r, inp, out));
                assert!(c == rs, "{name} bits {r} in {inp} out {out}: C {} {} {}, Rust {} {} {}", c.rc, c.out.len(), c.taken, rs.rc, rs.out.len(), rs.taken);
                assert_eq!(c.rc, 1);
            }
        }
    }
}

#[test]
fn reads_cut_off_streams_alike() {
    let mut rng = Rng(7);
    for (name, data) in corpus() {
        for (w, r) in WRAPS {
            let packed = deflate_all(&C, &data, 6, w, 8, 0, 1 << 20, 1 << 20);
            for i in 0..60 {
                let cut = if i < 30 { i.min(packed.len() - 1) } else { rng.below(packed.len()) };
                let [c, rs] = [&C, &RUST].map(|z| inflate_all(z, &packed[..cut], r, 4096, 4096));
                assert!(c == rs, "{name} bits {r} cut at {cut}: C {} {}, Rust {} {}", c.rc, c.out.len(), rs.rc, rs.out.len());
            }
        }
    }
}

/// One byte changed: the same streams are refused, with the same code. The bytes that came out
/// before the refusal agree as far as both got: the fast loops stop at different places.
#[test]
fn refuses_damaged_streams_alike() {
    let mut rng = Rng(99);
    let (mut refused, mut read) = (0, 0);
    for (name, data) in corpus() {
        let data = &data[..data.len().min(50_000)];
        for (w, r) in WRAPS {
            let good = deflate_all(&C, data, 6, w, 8, 0, 1 << 20, 1 << 20);
            for i in 0..400 {
                let mut bad = good.clone();
                let at = if i % 2 == 0 { rng.below(bad.len().min(120)) } else { rng.below(bad.len()) };
                bad[at] ^= 1 << rng.below(8);
                let [c, rs] = [&C, &RUST].map(|z| inflate_all(z, &bad, r, 1 << 20, 16384));
                assert_eq!(c.rc, rs.rc, "{name} bits {r}, byte {at} changed: C {} bytes, Rust {}", c.out.len(), rs.out.len());
                let n = c.out.len().min(rs.out.len());
                assert!(c.out[..n] == rs.out[..n], "{name} bits {r}, byte {at} changed: other bytes");
                if c.rc == 1 {
                    assert!(c == rs, "{name} bits {r}, byte {at} changed");
                    read += 1;
                } else {
                    refused += 1;
                }
            }
        }
    }
    println!("{refused} refused, {read} read");
    assert!(refused > 5000 && read > 100);
}

/// Bytes that never were a stream, in all four header modes.
#[test]
fn refuses_noise_alike() {
    let mut rng = Rng(5);
    for i in 0..40_000 {
        let mut b: Vec<u8> = (0..1 + rng.below(200)).map(|_| rng.next() as u8).collect();
        let bits = [-15, 15, 31, 47][i % 4];
        if i % 8 >= 4 && b.len() > 10 {
            match bits {
                15 => b[..2].copy_from_slice(&[0x78, 0x9c]),
                31 | 47 => b[..4].copy_from_slice(&[0x1f, 0x8b, 8, (i / 8) as u8 & 0x1f]),
                _ => b[0] = b[0] & !7 | 5,
            }
        }
        let [c, rs] = [&C, &RUST].map(|z| inflate_all(z, &b, bits, 64, 1 << 16));
        assert_eq!(c.rc, rs.rc, "bits {bits}: {b:02x?}");
        let n = c.out.len().min(rs.out.len());
        assert!(c.out[..n] == rs.out[..n], "bits {bits}: {b:02x?}");
    }
}

#[test]
fn checksums_are_equal() {
    let [c, r] = crc_tables();
    assert_eq!(c, r);
    let mut rng = Rng(3);
    let data: Vec<u8> = (0..100_000).map(|_| rng.next() as u8).collect();
    let ones = vec![0xffu8; 100_000];
    for d in [&data, &ones] {
        for i in 0..3000 {
            let from = rng.below(64);
            let len = if i < 300 { i } else { rng.below(d.len() - 64) };
            let start = if i % 3 == 0 { 0 } else { rng.next() & 0xffff_ffff };
            unsafe {
                let p = d.as_ptr().add(from);
                assert_eq!((C.crc32)(start, p, len as u32), (RUST.crc32)(start, p, len as u32), "crc32 of {len}");
                let start = (start & 0xffff) % 65521 | ((start >> 16) % 65521) << 16;
                assert_eq!((C.adler32)(start, p, len as u32), (RUST.adler32)(start, p, len as u32), "adler32 of {len}");
            }
        }
    }
    unsafe {
        assert_eq!((C.crc32)(5, core::ptr::null(), 0), (RUST.crc32)(5, core::ptr::null(), 0));
        assert_eq!((C.adler32)(5, core::ptr::null(), 0), (RUST.adler32)(5, core::ptr::null(), 0));
    }
}

/// libpng and libtiff keep one stream and reset it; libtiff changes the level halfway.
#[test]
fn a_stream_can_be_used_again() {
    let all = corpus();
    unsafe {
        for (from, to) in [(&C, &RUST), (&RUST, &C)] {
            let (mut d, mut i) = (stream(), stream());
            assert_eq!((from.deflate_init2)(&mut d, 6, 8, 15, 8, 0, c_version(), SIZE), 0);
            assert_eq!((to.inflate_init2)(&mut i, 15, c_version(), SIZE), 0);
            for (k, (name, data)) in all.iter().enumerate() {
                // A change of level before any input, and one after a flushed part.
                let half = data.len() / 2;
                let mut buf = vec![0u8; data.len() + data.len() / 8 + 4096];
                assert!((from.deflate_bound)(&mut d, data.len() as u64) as usize <= buf.len());
                assert_eq!((from.deflate_params)(&mut d, k as i32 % 10, 0), 0, "{name}");
                (d.next_in, d.avail_in) = (data.as_ptr(), half as u32);
                (d.next_out, d.avail_out) = (buf.as_mut_ptr(), buf.len() as u32);
                assert_eq!((from.deflate)(&mut d, 0), 0, "{name}");
                assert_eq!((from.deflate_params)(&mut d, 9 - k as i32, 1), 0, "{name}");
                d.avail_in += (data.len() - half) as u32;
                assert_eq!((from.deflate)(&mut d, 4), 1, "{name}");
                let packed = &buf[..d.total_out as usize];
                let end = inflate_on(to, &mut i, packed, 5000, 5000);
                assert!(end.rc == 1 && end.out == *data, "{name}, {} to {}", from.name, to.name);
                assert_eq!((from.deflate_reset)(&mut d), 0);
                assert_eq!(if k % 2 == 0 { (to.inflate_reset)(&mut i) } else { (to.inflate_reset2)(&mut i, 15) }, 0);
            }
            assert_eq!(((from.deflate_end)(&mut d), (to.inflate_end)(&mut i)), (0, 0));
        }
    }
}

/// cabinet's MSZIP blocks: each is read with the block before it as the dictionary.
#[test]
fn dictionaries_work_both_ways() {
    let (_, text) = corpus().swap_remove(5);
    let (dict, data) = text.split_at(32768);
    for (from, to) in [(&C, &RUST), (&RUST, &C)] {
        for bits in [-15, 15] {
            unsafe {
                let (mut d, mut i) = (stream(), stream());
                assert_eq!((from.deflate_init2)(&mut d, 6, 8, bits, 8, 0, c_version(), SIZE), 0);
                assert_eq!((from.deflate_set_dictionary)(&mut d, dict.as_ptr(), dict.len() as u32), 0);
                let packed = deflate_on(from, &mut d, &data[..32768], 1 << 20, 1 << 20);
                assert_eq!((to.inflate_init2)(&mut i, bits, c_version(), SIZE), 0);
                let mut at = 0;
                if bits > 0 {
                    let end = inflate_on(to, &mut i, &packed, 1 << 20, 4096);
                    assert_eq!((end.rc, end.adler as u32), (2, (C.adler32)(1, dict.as_ptr(), dict.len() as u32) as u32));
                    at = end.taken;
                }
                assert_eq!((to.inflate_set_dictionary)(&mut i, dict.as_ptr(), dict.len() as u32), 0);
                let end = inflate_on(to, &mut i, &packed[at..], 1 << 20, 4096);
                assert!(end.rc == 1 && end.out == data[..32768], "{} to {}, bits {bits}", from.name, to.name);
                assert_eq!(((from.deflate_end)(&mut d), (to.inflate_end)(&mut i)), (0, 0));
            }
        }
    }
}

/// Wrong arguments get the same code, and no memory is Z_MEM_ERROR, whichever allocation fails.
#[test]
fn errors_are_the_same() {
    use core::ffi::{c_uint, c_void};
    unsafe extern "C" fn zalloc(left: *mut c_void, n: c_uint, size: c_uint) -> *mut c_void {
        let left = left as *mut i32;
        *left -= 1;
        if *left < 0 {
            return core::ptr::null_mut();
        }
        extern "C" {
            fn malloc(n: usize) -> *mut c_void;
        }
        malloc(n as usize * size as usize)
    }
    unsafe extern "C" fn zfree(_: *mut c_void, p: *mut c_void) {
        extern "C" {
            fn free(p: *mut c_void);
        }
        free(p)
    }
    unsafe {
        for (level, method, bits, mem, strategy) in [(10, 8, 15, 8, 0), (6, 7, 15, 8, 0), (6, 8, 16, 8, 0), (6, 8, 7, 8, 0), (6, 8, -16, 8, 0), (6, 8, -8, 8, 0), (6, 8, 32, 8, 0), (6, 8, 15, 0, 0), (6, 8, 15, 10, 0), (6, 8, 15, 8, 5), (-2, 8, 15, 8, 0), (6, 8, 15, 8, -1)] {
            let [c, r] = [&C, &RUST].map(|z| (z.deflate_init2)(&mut stream(), level, method, bits, mem, strategy, c_version(), SIZE));
            assert_eq!(c, r, "deflateInit2({level}, {method}, {bits}, {mem}, {strategy})");
            assert_eq!(c, -2);
        }
        for bits in [-16, -7, 7, 48, 64, 100] {
            let [c, r] = [&C, &RUST].map(|z| (z.inflate_init2)(&mut stream(), bits, c_version(), SIZE));
            assert_eq!(c, r, "inflateInit2({bits})");
        }
        for z in [&C, &RUST] {
            assert_eq!((z.inflate_init2)(&mut stream(), 15, c_version(), SIZE - 1), -6, "{}", z.name);
            assert_eq!((z.inflate_init2)(&mut stream(), 15, c"0.9".as_ptr(), SIZE), -6, "{}", z.name);
            for deflate in [true, false] {
                let mut fails = 0;
                loop {
                    let (mut left, mut s) = (fails, stream());
                    s.zalloc = Some(zalloc);
                    s.zfree = Some(zfree);
                    s.opaque = &mut left as *mut i32 as *mut c_void;
                    let rc = if deflate { (z.deflate_init2)(&mut s, 6, 8, 15, 8, 0, c_version(), SIZE) } else { (z.inflate_init2)(&mut s, 15, c_version(), SIZE) };
                    if rc == 0 {
                        let end = if deflate { (z.deflate_end)(&mut s) } else { (z.inflate_end)(&mut s) };
                        assert_eq!(end, 0);
                        break;
                    }
                    assert_eq!(rc, -4, "{} allocation {fails}", z.name);
                    fails += 1;
                }
                assert!(fails > 0, "{} never asked for memory", z.name);
            }
            // Never set up: an error, not a crash.
            assert_eq!([(z.inflate)(&mut stream(), 0), (z.inflate_end)(&mut stream()), (z.deflate)(&mut stream(), 0), (z.deflate_end)(&mut stream())], [-2; 4], "{}", z.name);
        }
    }
}

/// A caller that reads a stream in steps, as setup's cabinet code does. avail_in and avail_out
/// give the lengths of each step in both; total_out does so only in the C once the caller has
/// set it to 0, because zlib-rs stores its own count of the whole stream there.
#[test]
fn steps_are_counted_from_avail() {
    let data = &corpus()[5].1;
    let packed = deflate_all(&C, data, 6, -15, 8, 0, 1 << 20, 1 << 20);
    unsafe {
        for z in [&C, &RUST] {
            let (mut i, mut out, mut used) = (stream(), Vec::new(), 0);
            assert_eq!((z.inflate_init2)(&mut i, -15, c_version(), SIZE), 0);
            for step in [512u32, 512, 100_000, 1, 4096, 1 << 20] {
                let mut part = vec![0u8; step as usize];
                (i.next_in, i.avail_in) = (packed[used..].as_ptr(), (packed.len() - used) as u32);
                (i.next_out, i.avail_out) = (part.as_mut_ptr(), step);
                (i.total_in, i.total_out) = (0, 0);
                let before = i.avail_in;
                assert!((0..=1).contains(&(z.inflate)(&mut i, 2)), "{}", z.name);
                let wrote = (step - i.avail_out) as usize;
                used += (before - i.avail_in) as usize;
                out.extend_from_slice(&part[..wrote]);
                assert_eq!(i.total_out as usize, if z.name == "C" { wrote } else { out.len() }, "{}", z.name);
            }
            assert_eq!((z.inflate_end)(&mut i), 0);
            assert!(out == *data && used == packed.len(), "{}", z.name);
        }
    }
}
