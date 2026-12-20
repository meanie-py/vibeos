//! libcntpr's standalone Rust objects against the C they replace (see build.rs).
//! memcmp: C only promises the SIGN, so that is what is compared, over random lengths,
//! both alignments of each operand, and every first-difference position (including none,
//! and a difference in the high bit, where a signed-char compare would get the sign wrong).
//! nexttowardf: bit-exact, NaN payloads aside.
#![allow(clippy::missing_safety_doc)]
include!(concat!(env!("OUT_DIR"), "/memcmp.rs"));
include!(concat!(env!("OUT_DIR"), "/nexttowardf.rs"));

extern "C" {
    fn c_memcmp(a: *const u8, b: *const u8, n: usize) -> i32;
    fn c_nexttowardf(x: f32, y: f64) -> f32;
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn diff_memcmp(r: &mut Rng) -> (usize, usize) {
    let (mut cases, mut bad) = (0, 0);
    let mut a = vec![0u8; 300];
    let mut b = vec![0u8; 300];
    for n in (0..=70).chain([128, 255, 256]) {
        for (oa, ob) in [(0, 0), (1, 0), (0, 3), (5, 7)] {
            // first difference at each position, or none (n)
            for at in 0..=n {
                for _ in 0..4 {
                    for i in 0..a.len() {
                        a[i] = r.next() as u8;
                    }
                    let (pa, pb) = (&mut a[oa..oa + n + 1], &mut b[ob..ob + n + 1]);
                    pb[..n].copy_from_slice(&pa[..n]);
                    if at < n {
                        let mut v = r.next() as u8;
                        if v == pa[at] {
                            v ^= 0x80;
                        }
                        pb[at] = v;
                        // bytes past the first difference differ too: only the first may count
                        for i in at + 1..n {
                            pb[i] = r.next() as u8;
                        }
                    }
                    let rs = unsafe { rs_memcmp(pa.as_ptr(), pb.as_ptr(), n) };
                    let c = unsafe { c_memcmp(pa.as_ptr(), pb.as_ptr(), n) };
                    cases += 1;
                    if rs.signum() != c.signum() {
                        bad += 1;
                        if bad < 5 {
                            eprintln!("memcmp n={n} oa={oa} ob={ob} at={at}: rust {rs} c {c}");
                        }
                    }
                }
            }
        }
    }
    (cases, bad)
}

fn diff_nexttowardf(r: &mut Rng) -> (usize, usize) {
    let mut xs = vec![0.0f32, -0.0, 1.0, -1.0, f32::MAX, f32::MIN, f32::MIN_POSITIVE,
        f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::from_bits(1), f32::from_bits(0x8000_0001)];
    for _ in 0..200_000 {
        xs.push(f32::from_bits(r.next() as u32));
    }
    let fixed = [0.0f64, -0.0, 1.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 1e300, -1e-300];
    let (mut cases, mut bad) = (0, 0);
    for &x in &xs {
        let mut ys = fixed.to_vec();
        ys.push(x as f64);
        ys.push(f64::from_bits(r.next()));
        for y in ys {
            let (a, b) = (rs_nexttowardf(x, y), unsafe { c_nexttowardf(x, y) });
            cases += 1;
            if a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan()) {
                bad += 1;
                if bad < 5 {
                    eprintln!("nexttowardf({x:e}, {y:e}): rust {a:e} c {b:e}");
                }
            }
        }
    }
    (cases, bad)
}

fn main() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut failed = false;
    let mut passed = 0usize;
    for (name, (cases, bad)) in [("memcmp", diff_memcmp(&mut r)), ("nexttowardf", diff_nexttowardf(&mut r))] {
        println!("{name}: {cases} cases, {bad} mismatches");
        failed |= bad != 0 || cases == 0;
        passed += cases - bad;
    }
    if failed {
        std::process::exit(1);
    }
    // The form `vibeos-cli difftest` grades (tools/vibeos-test/src/difftest.rs `graded`):
    // without it a green run reports "graded NOTHING" and fails the stage.
    println!("difftest result: ok. {passed} passed");
}
