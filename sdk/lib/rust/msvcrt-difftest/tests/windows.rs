//! msvcrt's conversions, strings, printf and scanf against Windows 11's answers: the crtvalue
//! payload (tools/payloads/crtvalue), compiled for the host and pointed at msvcrt-crt-rust.
//!
//! The other suites here compare with ReactOS's C. Where Windows contradicts that C we follow
//! Windows; `windows_wins.rs` lists those functions, the other suites let them differ, and this
//! one grades every one of them, so none goes ungraded.
use core::ffi::{c_char, c_void, CStr};
use msvcrt_crt_rust::scanf::{vsscanf_l, vswscanf_l};
use std::collections::BTreeSet;

mod windows_wins;

static mut GRADED: BTreeSet<String> = BTreeSet::new();

extern "C" {
    fn crtvalue_host() -> i32;
}

/// `sscanf`/`swscanf` as the payload calls them, with two pointers. They are C trampolines in
/// msvcrt.dll, because stable Rust cannot define a variadic function.
unsafe extern "C" fn sscanf2(s: *const i8, f: *const i8, p: *mut c_void, q: *mut c_void) -> i32 {
    let mut args = [p, q];
    vsscanf_l(s, f, core::ptr::null_mut(), args.as_mut_ptr() as *mut u8)
}
unsafe extern "C" fn swscanf2(s: *const u16, f: *const u16, p: *mut c_void, q: *mut c_void) -> i32 {
    let mut args = [p, q];
    vswscanf_l(s, f, core::ptr::null_mut(), args.as_mut_ptr() as *mut u8)
}

macro_rules! exports {
    ($want:expr, $($name:ident)*) => {{
        extern "C" { $(fn $name();)* }
        match $want {
            $(stringify!($name) => $name as *mut c_void,)*
            _ => core::ptr::null_mut(),
        }
    }};
}

/// The functions this crate's subject has, less two groups graded elsewhere: math
/// (crtvalue-difftest) and the wide character classes, whose tables are the guest's NLS data.
#[no_mangle]
unsafe extern "C" fn host_export(name: *const c_char) -> *mut c_void {
    let name = CStr::from_ptr(name).to_str().unwrap();
    let f = match name {
        "sscanf" => sscanf2 as *mut c_void,
        "swscanf" => swscanf2 as *mut c_void,
        "_strcmpi" => return host_export(c"_stricmp".as_ptr()), // an alias in msvcrt.spec
        // rustc knows this one's signature.
        "memcmp" => {
            extern "C" {
                fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32;
            }
            memcmp as *mut c_void
        }
        _ => exports!(name,
            _errno atoi atol _wtoi _wtol _atoi64 _wtoi64 strtol strtoul wcstol wcstoul
            _strtoi64 _strtoui64 _wcstoi64 _wcstoui64 atof _wtof strtod wcstod
            _itoa _ltoa _ultoa _itow _ltow _ultow _i64toa _ui64toa _i64tow _ui64tow
            _ecvt _fcvt _gcvt
            strcmp _stricmp wcscmp _wcsicmp strncmp _strnicmp _memicmp wcsncmp _wcsnicmp
            strstr strpbrk wcsstr wcspbrk strspn strcspn wcsspn wcscspn strchr strrchr wcschr wcsrchr
            _strlwr _strupr _strrev _wcslwr _wcsupr _wcsrev strncpy strncat wcsncpy wcsncat
            strcpy_s strcat_s wcscpy_s wcscat_s strtok wcstok
            isalnum isalpha iscntrl isdigit isgraph islower isprint ispunct isspace isupper isxdigit
            tolower toupper _vsnprintf _vsnwprintf),
    };
    if !f.is_null() {
        (*core::ptr::addr_of_mut!(GRADED)).insert(name.to_string());
    }
    f
}

#[no_mangle]
unsafe extern "C" fn host_print(text: *const u8, n: usize) {
    print!("{}", String::from_utf8_lossy(core::slice::from_raw_parts(text, n)));
}

/// What the payload's table does not hold, from a separate Windows 11 run (2026-12-22).
unsafe fn extras() {
    extern "C" {
        fn _gcvt(v: f64, n: i32, b: *mut c_char) -> *mut c_char;
        fn _gcvt_s(b: *mut c_char, size: usize, v: f64, n: i32) -> i32;
        fn _ecvt_s(b: *mut c_char, size: usize, v: f64, n: i32, dec: *mut i32, sign: *mut i32) -> i32;
        fn _fcvt_s(b: *mut c_char, size: usize, v: f64, n: i32, dec: *mut i32, sign: *mut i32) -> i32;
        fn _fcvt(v: f64, n: i32, dec: *mut i32, sign: *mut i32) -> *mut c_char;
        fn _ecvt(v: f64, n: i32, dec: *mut i32, sign: *mut i32) -> *mut c_char;
        fn _wtoi(s: *const u16) -> i32;
        fn _wtoi64(s: *const u16) -> i64;
        fn _memicmp(a: *const u8, b: *const u8, n: usize) -> i32;
        fn wcscat_s(d: *mut u16, n: usize, s: *const u16) -> i32;
        fn strtod(s: *const c_char, e: *mut *mut c_char) -> f64;
        fn atof(s: *const c_char) -> f64;
        fn _errno() -> *mut i32;
    }
    let text = |p: *const c_char| CStr::from_ptr(p).to_str().unwrap().to_string();
    let mut b = [0 as c_char; 400];
    for (v, n, want) in [
        (0.0, 0, "0"), (0.0, 1, "0."), (0.5, 0, "1"), (0.5, 3, "0.5"), (0.05, 0, "e-001"), (0.05, 1, "5e-002"),
        (0.05, 3, "5.e-002"), (0.05, 20, "5.0000000000000003e-002"), (0.012345, 3, "1.23e-002"), (1.0, 0, "e+000"),
        (1.0, 1, "1"), (9.99, 0, "e+001"), (9.99, 1, "10"), (9.99, 3, "9.99"), (99999.0, 3, "1.e+005"),
        (123456.0, 6, "123456"), (123456.0, 20, "123456."), (1e22, 20, "1.e+022"), (1e22, 30, "10000000000000000000000."),
        (-0.05, 0, "-e-001"), (1e-300, 3, "1.e-300"),
    ] {
        assert_eq!(text(_gcvt(v, n, b.as_mut_ptr())), want, "_gcvt({v}, {n})");
    }
    for (size, v, want) in [(7, 0.5, None), (8, 0.5, Some("0.5")), (7, 123456.0, None), (8, 99999.0, Some("99999.")), (11, 0.05, None), (40, 0.05, Some("5.e-002"))] {
        let r = _gcvt_s(b.as_mut_ptr(), size, v, 6);
        assert_eq!((r, text(b.as_ptr())), want.map_or((34, String::new()), |w| (0, w.to_string())), "_gcvt_s({size}, {v}, 6)");
    }
    let (mut dec, mut sign) = (0, 0);
    for (f, size, v, n, want) in [
        (_ecvt_s as unsafe extern "C" fn(*mut c_char, usize, f64, i32, *mut i32, *mut i32) -> i32, 2, 9.99, 1, None),
        (_ecvt_s, 3, 9.99, 1, Some(("1", 2))), (_ecvt_s, 2, 9.99, -1, Some(("", 1))), (_ecvt_s, 2, 9.99, 0, Some(("", 2))),
        (_fcvt_s, 2, 0.05, 1, Some(("1", 0))), (_fcvt_s, 3, 0.05, 3, None), (_fcvt_s, 4, 0.05, 3, Some(("50", -1))),
        (_fcvt_s, 2, 9.99, -1, Some(("1", 2))), (_fcvt_s, 4, 9.99, 1, Some(("100", 2))), (_fcvt_s, 5, 9.99, 3, None),
    ] {
        dec = 77;
        let r = f(b.as_mut_ptr(), size, v, n, &mut dec, &mut sign);
        assert_eq!((r, text(b.as_ptr()), dec), want.map_or((34, String::new(), 77), |(s, d)| (0, s.to_string(), d)), "_[ef]cvt_s({size}, {v}, {n})");
    }
    assert_eq!((text(_fcvt(99999.0, -3, &mut dec, &mut sign)), dec), ("100".to_string(), 6));
    assert_eq!((text(_fcvt(1e300, 400, &mut dec, &mut sign)).len(), dec), (347, 301));
    assert_eq!((text(_fcvt(1e-300, 400, &mut dec, &mut sign)).len(), dec), (101, -299));
    assert_eq!((text(_ecvt(0.5, 400, &mut dec, &mut sign)).len(), dec), (347, 0));

    for (s, want) in [([0x661, 0x662, 0], 12), ([0xff11, 0xff12, 0], 12), ([b'-' as u16, 0x967, 0], -1), ([0x3000, b'7' as u16, 0], 7)] {
        assert_eq!((_wtoi(s.as_ptr()), _wtoi64(s.as_ptr())), (want, want as i64));
    }
    assert_eq!([_memicmp(b"\xe9".as_ptr(), b"\xc9".as_ptr(), 1), _memicmp(b"A\x80".as_ptr(), b"a\x01".as_ptr(), 2), _memicmp(b"[".as_ptr(), b"a".as_ptr(), 1)], [32, 127, -6]);
    for (size, src, want) in [(0, true, (22, b'a')), (8, false, (22, 0)), (2, true, (22, 0)), (4, true, (34, 0)), (5, true, (0, b'a'))] {
        let mut d = [b'a' as u16, b'b' as u16, b'c' as u16, 0, 0];
        let a = [b'a' as u16, 0];
        *_errno() = 0;
        let r = wcscat_s(d.as_mut_ptr(), size, if src { a.as_ptr() } else { core::ptr::null() });
        assert_eq!((r, d[0], *_errno()), (want.0, want.1 as u16, want.0), "wcscat_s(\"abc\", {size})");
    }
    *_errno() = 77;
    atof(c"1e999".as_ptr());
    assert_eq!(*_errno(), 77, "atof leaves errno alone");
    strtod(c"1".as_ptr(), core::ptr::null_mut());
    assert_eq!(*_errno(), 0, "strtod clears it");

    // return value, the first %d or %f's bits, and what %n (or a second %d) stored
    for (s, f, want) in [
        (c"5", c"%*d%d", (0, 0, 0)), (c"x", c"x%d", (-1, 0, 0)), (c"x", c"xy%d", (-1, 0, 0)), (c"", c"x", (-1, 0, 0)),
        (c"ab", c"ab", (0, 0, 0)), (c"ab", c"abc", (-1, 0, 0)), (c"5 ", c"%d%d", (1, 5, 0)), (c"-", c"%d", (-1, 0, 0)),
        (c"  ", c" ", (0, 0, 0)), (c"  ", c" %d", (-1, 0, 0)), (c"0x", c"%i", (-1, 0, 0)), (c"", c"%n", (0, 0, 0)), (c"%", c"%%%d", (-1, 0, 0)),
        (c"1e-", c"%f%n", (1, 0x3f80_0000, 3)), (c"1ex", c"%f%n", (1, 0x3f80_0000, 2)), (c"1d", c"%f%n", (1, 0x3f80_0000, 1)),
        (c"1dx", c"%f%n", (1, 0x3f80_0000, 1)), (c"1e5", c"%2f%n", (1, 0x3f80_0000, 2)), (c"1.", c"%f%n", (1, 0x3f80_0000, 2)),
        (c"-.", c"%f", (-1, 0, 0)), (c"-", c"%f", (-1, 0, 0)), (c"-x", c"%f", (0, 0, 0)), (c"  ", c"%[a]", (0, 0, 0)),
        (c"12.5", c"%2f%d", (1, 0x4140_0000, 0)), (c"125", c"%2f%d", (2, 0x4140_0000, 5)),
    ] {
        let (mut a, mut c) = (0i32, 0i32);
        let r = sscanf2(s.as_ptr(), f.as_ptr(), &mut a as *mut i32 as *mut c_void, &mut c as *mut i32 as *mut c_void);
        assert_eq!((r, a, c), want, "sscanf({s:?}, {f:?})");
    }
}

fn main() {
    let bad = unsafe { crtvalue_host() };
    unsafe { extras() };
    let graded = unsafe { &*core::ptr::addr_of!(GRADED) };
    for (name, _) in windows_wins::WINDOWS_WINS {
        let plain = name.trim_end_matches("_l");
        let plain = if plain == "_atoi" { "_wtoi" } else { plain };
        assert!(graded.contains(plain) || graded.contains(&plain[1..]), "{name} may differ from the C, but nothing here grades it");
    }
    println!("{} functions graded against Windows 11, {bad} answers differ", graded.len());
    std::process::exit((bad != 0) as i32);
}
