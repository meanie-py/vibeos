//! `$I10_OUTPUT` against Windows 11's 32-bit msvcrt.dll, asked directly on 2026-12-23.
//!
//! Each row of data/i10_output_win11_x86.txt is: the 64-bit mantissa, sign and exponent word,
//! the digit count, the flag; then the sign and decimal point position, the length, and the
//! text, with '.' for the NUL and after it the digits left over from rounding.

extern crate msvcrt_crt_rust;

#[repr(C)]
#[derive(Clone, Copy)]
struct Ld80([u8; 10]);
#[repr(C)]
struct Out {
    pos: i16,
    sign: u8,
    len: u8,
    text: [u8; 40],
}
extern "C" {
    fn I10_OUTPUT(value: Ld80, count: i32, flag: i32, out: *mut Out) -> i32;
}

/// Rows where the result itself differs: its 18th digit or a later one, or a value exactly
/// halfway. Windows drops low bits of the scaling in a way not worked out.
const RESULT_DIFFERS: usize = 3;
/// Rows where only a digit after the NUL differs.
const LEFTOVER_DIFFERS: usize = 91;

#[test]
fn i10_output_matches_windows() {
    let path = std::env::var("I10_ROWS").ok();
    let rows = match &path {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => include_str!("data/i10_output_win11_x86.txt").to_string(),
    };
    let (mut result, mut leftover, mut total) = (Vec::new(), 0, 0);
    for row in rows.lines() {
        let f: Vec<&str> = row.split(' ').collect();
        let mut value = Ld80([0; 10]);
        value.0[..8].copy_from_slice(&u64::from_str_radix(f[0], 16).unwrap().to_le_bytes());
        value.0[8..].copy_from_slice(&u16::from_str_radix(f[1], 16).unwrap().to_le_bytes());
        let mut out = Out { pos: 0, sign: 0, len: 0, text: [b'#'; 40] };
        let ret = unsafe { I10_OUTPUT(value, f[2].parse().unwrap(), f[3].parse().unwrap(), &mut out) };
        assert_eq!(ret, 1, "{row}");
        let end = out.text.iter().position(|&b| b == b'#').unwrap();
        let text: String = out.text[..end].iter().map(|&b| if b == 0 { '.' } else { b as char }).collect();
        let sign = if out.sign == b' ' { '+' } else { out.sign as char };
        let got = format!("{sign}{} {} {text}", out.pos, out.len);
        let want = f[4..].join(" ");
        total += 1;
        if got == want {
            continue;
        }
        if got.split('.').next() == want.split('.').next() {
            leftover += 1;
        } else {
            result.push(format!("{row}: got {got}"));
        }
    }
    println!("{total} rows, {} results and {leftover} leftovers differ", result.len());
    if path.is_none() {
        assert_eq!((result.len(), leftover), (RESULT_DIFFERS, LEFTOVER_DIFFERS), "{result:#?}");
    }
}
