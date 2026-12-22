//! Every special case to the bit and with Windows' errno, every other result within one last
//! digit. i686 grades 32-bit msvcrt; x86_64 grades 64-bit msvcrt and ucrtbase, which run the
//! same code and differ only in which reports their hook drops.
use core::ffi::c_char;
use core::sync::atomic::{AtomicI32, Ordering};

static REPORT: AtomicI32 = AtomicI32::new(0);

/// Stands in for the CRTs' hook (msvcrt's math.rs, ucrt's c99math.rs): records the report.
#[no_mangle]
extern "C" fn __cnt_math_error(type_: i32, _name: *const c_char, _x: f64, _y: f64, retval: f64) -> f64 {
    REPORT.store(type_, Ordering::Relaxed);
    retval
}

/// cnt-rust's exp2 names it; nothing graded here calls it.
#[no_mangle]
extern "C" fn _errno() -> *mut i32 {
    REPORT.as_ptr()
}

/// The errno a CRT's hook sets for a report; `0x100` marks one only msvcrt acts on.
fn errno(report: i32, msvcrt: bool) -> i32 {
    match report & 0xff {
        _ if report & 0x100 != 0 && !msvcrt => 0,
        1 => 33,     // EDOM
        2 | 3 => 34, // ERANGE
        _ => 0,
    }
}

fn main() {
    const MAGN: u64 = 0x7fff_ffff_ffff_ffff;
    const F64_INF: u64 = 0x7ff0_0000_0000_0000;
    // (name, column in the table, is msvcrt)
    let dlls: &[(&str, usize, bool)] =
        if cfg!(target_arch = "x86") { &[("msvcrt32", 0, true)] } else { &[("msvcrt64", 1, true), ("ucrtbase64", 2, false)] };
    let fns: [(&str, extern "C" fn(f64, f64) -> f64); 2] = [("pow", cnt_rust::cabi::pow), ("fmod", cnt_rust::cabi::fmod)];
    let hex = |s: &str| u64::from_str_radix(s, 16).unwrap();
    let (mut bad, mut off, mut graded, mut skipped) = (0, 0, 0, 0);
    for line in include_str!("win11_crt.txt").lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split(' ').collect();
        let (x, y) = (hex(c[0]), hex(c[1]));
        for (n, (name, f)) in fns.iter().enumerate() {
            REPORT.store(0, Ordering::Relaxed);
            let got = f(f64::from_bits(x), f64::from_bits(y)).to_bits();
            let report = REPORT.load(Ordering::Relaxed);
            for &(dll, col, msvcrt) in dlls {
                let (want, want_errno) = c[2 + n * 3 + col].split_once('/').unwrap();
                let (want, want_errno) = (hex(want), want_errno.parse::<i32>().unwrap());
                let nan = want & MAGN > F64_INF;
                // 64-bit ucrtbase alone gives NaN for pow(1, sNaN) and pow(sNaN, 0). Ours is 1
                // there, as 32-bit ucrtbase's and 64-bit msvcrt's are; known, kept.
                let snan = |b: u64| b & MAGN > F64_INF && b & 0x0008_0000_0000_0000 == 0;
                let known = dll == "ucrtbase64" && n == 0 && nan && got == 1f64.to_bits() && (snan(x) || snan(y));
                skipped += usize::from(known);
                let same = if known {
                    true
                } else if nan && dll != "msvcrt32" || nan && n == 1 {
                    // Which NaN: a rule we match only for 32-bit pow (x87_nan.rs).
                    got & MAGN > F64_INF
                } else {
                    // A zero from finite nonzero operands is an underflow, i.e. a rounding.
                    let rounds = |b: u64| (1..F64_INF).contains(&(b & MAGN));
                    let exact_zero = want & MAGN == 0 && !(rounds(x) && rounds(y));
                    let special = exact_zero || want & MAGN >= F64_INF || n == 1;
                    let d = if (got ^ want) >> 63 != 0 { (got & MAGN) + (want & MAGN) } else { got.abs_diff(want) };
                    off += usize::from(d == 1);
                    d <= u64::from(!special)
                };
                graded += 1;
                let e = errno(report, msvcrt);
                if !same || e != want_errno {
                    bad += 1;
                    if bad <= 40 {
                        eprintln!("{dll} {name}({x:#018x}, {y:#018x}) = {got:#018x} errno {e}, Windows {want:#018x} errno {want_errno}");
                    }
                }
            }
        }
    }
    assert!(graded >= 2 * 1324, "the Windows table did not parse: {graded} rows");
    assert_eq!(bad, 0, "{bad} of {graded} rows differ from Windows");
    assert_eq!(skipped, if cfg!(target_arch = "x86") { 0 } else { 3 }, "ucrtbase64's known sNaN rows");
    println!("{off} of {graded} rows one last digit from Windows'");
    println!("difftest result: ok. {graded} passed; 0 failed");
}
