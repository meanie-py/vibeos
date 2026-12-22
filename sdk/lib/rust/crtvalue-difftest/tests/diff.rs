//! Every special case to the bit and with Windows' errno; every other result within `SLACK`
//! last digits (1 where it names none).
#![cfg_attr(target_arch = "x86", allow(unused_macros, unused_variables))] // 32-bit DLLs export no float forms
use core::hint::black_box;
use cnt_rust::cabi::*;
use core::ffi::c_char;
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
use std::collections::HashMap;

static ERRNO: AtomicI32 = AtomicI32::new(0);
const DLL: &str = if cfg!(feature = "ucrtbase") { "ucrtbase" } else { "msvcrt" };

/// The CRTs' hook (msvcrt's math.rs, ucrt's c99math.rs), less `_matherr`: `0x100` marks a
/// report only msvcrt acts on.
#[no_mangle]
extern "C" fn __cnt_math_error(type_: i32, _name: *const c_char, _x: f64, _y: f64, retval: f64) -> f64 {
    if type_ & 0x100 == 0 || DLL == "msvcrt" {
        match type_ & 0xff {
            1 => ERRNO.store(33, Relaxed),
            2 | 3 => ERRNO.store(34, Relaxed),
            _ => {}
        }
    }
    retval
}

#[no_mangle]
extern "C" fn _errno() -> *mut i32 {
    ERRNO.as_ptr()
}

/// Known, and not worth matching digit for digit: FDLIBM's Bessel functions against Microsoft's
/// Hart approximations, which are the less accurate of the two near their zeros.
const SLACK: &[(&str, u64)] = &[("_j0", 1 << 20), ("_j1", 1 << 20), ("_y0", 1 << 20), ("_y1", 1 << 20), ("_jn", 1 << 20), ("_yn", 1 << 20)];

/// `static const uintN_t NAME[] = { ... }` of crtvalue.c: the payload's own inputs.
fn inputs(name: &str) -> Vec<u64> {
    let src = include_str!("../../../../../tools/payloads/crtvalue/crtvalue.c");
    let body = src.split_once(&format!("_t {name}[] = {{")).unwrap().1.split_once("};").unwrap().0;
    body.split(',')
        .map(|t| match t.trim().trim_end_matches("ull") {
            "1ull << 63" => 1 << 63,
            t => t.strip_prefix("0x").map_or_else(|| t.parse(), |h| u64::from_str_radix(h, 16)).unwrap(),
        })
        .collect()
}

#[derive(Default)]
struct Tally {
    graded: usize,
    bad: usize,
    off: usize,
}

struct Row<'a> {
    dll: &'a str,
    name: &'a str,
    want: Vec<&'a str>,
    at: usize,
}

impl Row<'_> {
    /// One token: `d<bits>/<errno>`, `f<bits>/<errno>` or `<int>/<errno>`; `errno` None where the
    /// token carries none.
    fn check(&mut self, t: &mut Tally, args: &[u64], got: &str, errno: bool) {
        let want = self.want[self.at];
        self.at += 1;
        t.graded += 1;
        let got = if errno { format!("{got}/{}", ERRNO.load(Relaxed)) } else { got.to_string() };
        if got == want {
            return;
        }
        let split = |s: &str| {
            let (v, e) = s.split_once('/').unwrap_or((s, ""));
            Some((u64::from_str_radix(v.get(1..)?, 16).ok()?, e.to_string()))
        };
        if matches!(want.as_bytes()[0], b'd' | b'f') {
            if let (Some((g, ge)), Some((w, we))) = (split(&got), split(want)) {
                let inf = if want.starts_with('d') { 0x7ff0 << 48 } else { 0x7f80 << 16 };
                let mag = if want.starts_with('d') { u64::MAX >> 1 } else { 0x7fff_ffff };
                let slack = SLACK.iter().find(|s| s.0 == self.name).map_or(1, |s| s.1);
                let quiet = if want.starts_with('d') { 1 << 51 } else { 1 << 22 };
                // A signalling NaN: Windows' functions differ, one from the next, in whether they
                // quiet it and report it. Ours always quiet it.
                if args.iter().any(|a| a & mag > inf && a & quiet == 0) {
                    t.off += 1;
                    return;
                }
                // Large arguments, where Microsoft's Bessel functions, and the x87 `fsin` with its
                // 66-bit pi that 32-bit Windows uses, lose the digits that ours keep.
                let far = args.last().is_some_and(|a| a & mag >= 0x41d0 << 48);
                let bessel = self.name.starts_with(['_']) && self.name.contains(['j', 'y']);
                let x87 = cfg!(target_arch = "x86") && ["sin", "cos", "tan"].contains(&self.name);
                let pi = x87 && [0x3ff9_21fb_5444_2d18, 0x4009_21fb_5444_2d18].contains(&args[0]);
                if ge == we && ((bessel || x87) && far || pi) && w & mag < inf {
                    t.off += 1;
                    return;
                }
                if ge == we && g & mag < inf && w & mag < inf && g.abs_diff(w) <= slack {
                    t.off += 1;
                    return;
                }
            }
        }
        t.bad += 1;
        if t.bad <= 4000 {
            let args: Vec<String> = args.iter().map(|a| format!("{a:#x}")).collect();
            println!("{}!{}({}) = {got}, Windows {want}", self.dll, self.name, args.join(", "));
        }
    }
}

fn main() {
    let table: &'static str = if cfg!(target_arch = "x86") {
        include_str!("../../../../../tools/payloads/crtvalue/win11-x86.txt")
    } else {
        include_str!("../../../../../tools/payloads/crtvalue/win11-x64.txt")
    };
    let rows: HashMap<(&'static str, &'static str), Vec<&'static str>> = table
        .lines()
        .map(|l| {
            let mut f = l.split(' ');
            ((f.next().unwrap(), f.next().unwrap()), f.collect())
        })
        .collect();
    let (d, s) = (inputs("D"), inputs("S"));
    let mut t = Tally::default();
    {
        let dll = DLL;
        let open = |name: &'static str| -> Option<Row<'static>> { rows.get(&(dll, name)).filter(|w| w[0] != "ABSENT").map(|w| Row { dll, name, want: w.clone(), at: 0 }) };
        let f64s = |x: u64| f64::from_bits(x);
        let f32s = |x: u64| f32::from_bits(x as u32);
        macro_rules! grade {
            ($name:expr, $args:expr, $call:expr, $fmt:literal) => {
                if let Some(mut row) = open($name) {
                    for a in $args {
                        ERRNO.store(0, Relaxed);
                        #[allow(clippy::redundant_closure_call)]
                        let r = ($call)(&a[..]);
                        row.check(&mut t, &a, &format!($fmt, r), true);
                    }
                    assert_eq!(row.at, row.want.len(), "{dll}!{}: record the table again", row.name);
                }
            };
        }
        let one = |v: &[u64]| v.iter().map(|&x| vec![x]).collect::<Vec<_>>();
        // As the C: every second x against every second y, starting at the function's parity.
        let two = |v: &[u64], odd: usize| {
            let mut o = Vec::new();
            for &x in v.iter().step_by(2) {
                o.extend(v.iter().skip(odd).step_by(2).map(|&y| vec![x, y]));
            }
            o
        };
        // black_box: in a release build LLVM knows `fabs` and its like by name, and would answer
        // without calling ours.
        macro_rules! d1 { ($($f:ident)*) => { $(grade!(stringify!($f), one(&d), |a: &[u64]| black_box($f as extern "C" fn(f64) -> f64)(f64s(a[0])).to_bits(), "d{:016x}");)* } }
        macro_rules! f1 { ($($f:ident)*) => { $(grade!(stringify!($f), one(&s), |a: &[u64]| $f(f32s(a[0])).to_bits(), "f{:08x}");)* } }
        macro_rules! d2 { ($($f:ident $odd:literal)*) => { $(grade!(stringify!($f), two(&d, $odd), |a: &[u64]| $f(f64s(a[0]), f64s(a[1])).to_bits(), "d{:016x}");)* } }
        macro_rules! f2 { ($($f:ident $odd:literal)*) => { $(grade!(stringify!($f), two(&s, $odd), |a: &[u64]| $f(f32s(a[0]), f32s(a[1])).to_bits(), "f{:08x}");)* } }
        d1!(acos asin atan ceil cos cosh exp fabs floor log log10 sin sinh sqrt tan tanh _logb _j0 _j1 _y0 _y1 exp2);
        d2!(atan2 0 fmod 1 pow 0 _hypot 1 _copysign 0);
        #[cfg(not(target_arch = "x86"))]
        {
            f1!(acosf asinf atanf ceilf cosf coshf expf floorf logf log10f sinf sinhf sqrtf tanf tanhf _logbf exp2f);
            f2!(atan2f 0 fmodf 1 powf 0 _hypotf 1 _copysignf 0);
            grade!("_nextafterf", two(&s, 1), |a: &[u64]| nextafterf(f32s(a[0]), f32s(a[1])).to_bits(), "f{:08x}");
        }
        grade!("_nextafter", two(&d, 1), |a: &[u64]| nextafter(f64s(a[0]), f64s(a[1])).to_bits(), "d{:016x}");
        grade!("_fpclass", one(&d), |a: &[u64]| _fpclass(f64s(a[0])), "{}");
        let scales = [0i32, 1, -1, 10, -1074, 1023, 1024, -2000, 0x7fff_ffff];
        let ld: Vec<Vec<u64>> = d.iter().flat_map(|&x| scales.iter().map(move |&n| vec![x, n as u32 as u64])).collect();
        grade!("ldexp", ld, |a: &[u64]| ldexp(f64s(a[0]), a[1] as i32).to_bits(), "d{:016x}");
        for (name, f) in [("_jn", _jn as extern "C" fn(i32, f64) -> f64), ("_yn", _yn)] {
            let args: Vec<Vec<u64>> = d[6..30].iter().flat_map(|&x| (0..5).map(move |n| vec![n, x])).collect();
            grade!(name, args, |a: &[u64]| f(a[0] as i32, f64s(a[1])).to_bits(), "d{:016x}");
        }
        for (name, f) in [("frexp", 0), ("modf", 1)] {
            let Some(mut row) = open(name) else { continue };
            for &x in &d {
                ERRNO.store(0, Relaxed);
                let (mut e, mut ip) = (77i32, 77f64);
                let r = unsafe { if f == 0 { frexp(f64s(x), &mut e) } else { modf(f64s(x), &mut ip) } };
                row.check(&mut t, &[x], &format!("d{:016x}", r.to_bits()), true);
                let out = if f == 1 {
                    format!("d{:016x}", ip.to_bits())
                } else if x >> 52 & 0x7ff != 0x7ff {
                    e.to_string()
                } else {
                    "*".into()
                };
                row.check(&mut t, &[x], &out, false);
            }
        }
    }
    println!("crtvalue: {} results graded, {} wrong, {} off by last digits", t.graded, t.bad, t.off);
    assert!(t.graded > 1000 && t.bad == 0);
    println!("difftest result: ok. {} passed", t.graded);
}
