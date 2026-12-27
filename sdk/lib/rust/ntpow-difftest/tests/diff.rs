//! Every special case to the bit, every other result within one last digit, in all four x87
//! rounding modes and both precisions a process is likely to run at.
#[cfg(target_arch = "x86")]
fn main() {
    use core::arch::asm;
    use ntpow_difftest::pow_win32::pow;

    #[repr(C)]
    struct Call {
        x: u64,
        y: u64,
        got: u64,
        old: u16,
        cw: u16,
        after: u16,
        status: u16,
        mxcsr: u32,
    }

    const MAGN: u64 = 0x7fff_ffff_ffff_ffff;
    const F64_INF: u64 = 0x7ff0_0000_0000_0000;
    let hex = |s: &str| u64::from_str_radix(s.trim().trim_start_matches("0x").trim_end_matches("ull"), 16).unwrap();
    let rows: Vec<[u64; 4]> = include_str!("../../../../../tools/payloads/ntpow/win11_pow.inc")
        .lines()
        .filter_map(|l| l.strip_prefix('{')?.strip_suffix("},"))
        .map(|l| {
            let v: Vec<u64> = l.split(',').map(hex).collect();
            [v[0], v[1], v[2], v[3]]
        })
        .collect();
    assert!(rows.len() > 1500, "the Windows table did not parse: {} rows", rows.len());

    let (mut bad, mut off, mut graded) = (0, 0, 0);
    for cw in [0x027fu16, 0x067f, 0x0a7f, 0x0e7f, 0x037f, 0x007f] {
        for &[x, y, near, flags] in &rows {
            let mut want = near;
            let neg = near >> 63 != 0;
            let mode = cw >> 10 & 3;
            // Overflow (0x08) of a finite result stops at the largest finite value when the
            // caller's mode rounds toward it.
            if near & MAGN == F64_INF && flags & 8 != 0 && (mode == 3 || (mode == 1 && !neg) || (mode == 2 && neg)) {
                want -= 1;
            }
            // By hand: passing or returning a signalling NaN as an f64 may quiet it, and the
            // control word must be the row's only across the call.
            let mut c = Call {
                x,
                y,
                got: 0,
                old: 0,
                cw,
                after: 0,
                status: 0,
                mxcsr: 0x7f80,
            };
            unsafe {
                asm!(
                    "fnclex",
                    "fnstcw word ptr [edi + 24]",
                    // A caller's own MXCSR, rounding toward zero, must not reach the result.
                    "push 0x7f80",
                    "ldmxcsr dword ptr [esp]",
                    "add esp, 4",
                    "fldcw word ptr [edi + 26]",
                    "push dword ptr [edi + 12]",
                    "push dword ptr [edi + 8]",
                    "push dword ptr [edi + 4]",
                    "push dword ptr [edi]",
                    "call {pow}",
                    "add esp, 16",
                    "fstp qword ptr [edi + 16]",
                    "fnstcw word ptr [edi + 28]",
                    "fnstsw word ptr [edi + 30]",
                    "stmxcsr dword ptr [edi + 32]",
                    "push 0x1f80",
                    "ldmxcsr dword ptr [esp]",
                    "add esp, 4",
                    "fnclex",
                    "fldcw word ptr [edi + 24]",
                    in("edi") &raw mut c,
                    pow = sym pow,
                    clobber_abi("C"),
                );
            }
            let (got, after) = (c.got, c.after);
            graded += 1;
            // An underflow (0x10) to zero is an ordinary rounding; any other zero is exact.
            let special = (want & MAGN == 0 && flags & 0x10 == 0) || want & MAGN >= F64_INF;
            let d = if (got ^ want) >> 63 != 0 { (got & MAGN) + (want & MAGN) } else { got.abs_diff(want) };
            off += usize::from(d == 1);
            // As ntpow.c: none that Windows does not raise, and all it raises but Inexact.
            let raised = u64::from(c.status);
            let flags_differ = raised & !flags & 0x3d != 0 || flags & !raised & 0x1d != 0;
            if d > u64::from(!special) || after != cw || flags_differ || c.mxcsr != 0x7f80 {
                bad += 1;
                if bad <= 20 {
                    eprintln!(
                        "cw {cw:#05x}->{after:#05x} pow({x:#018x}, {y:#018x}) = {got:#018x}, Windows {want:#018x}; \
                         flags {:#04x}, Windows {flags:#04x}; mxcsr {:#06x}",
                        raised & 0x3d, c.mxcsr
                    );
                }
            }
        }
    }
    assert_eq!(bad, 0, "{bad} of {graded} rows differ from Windows");
    println!("{off} of {graded} rows one last digit from Windows'");
    println!("difftest result: ok. {graded} passed; 0 failed");
}

#[cfg(not(target_arch = "x86"))]
fn main() {}
