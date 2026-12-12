//! rpcrt4-rust's NDR engine vs the genuine Wine C on FC_PP / FC_VARIABLE_REPEAT: an FC_PSTRUCT
//! whose unique pointer leads to an FC_CARRAY of structs with TWO embedded pointers each
//! (LSAPR_REFERENCED_DOMAIN_LIST's shape, csrc/driver.c). Every case runs BufferSize, Marshall,
//! MemorySize, Unmarshall and Free through both engines and diffs the reports.
//!
//! Sensitivity is part of the run: each of the five FC_PP repeat loops is broken in turn
//! (`u += 8`, the shipped i386 LsaLookupNames bug at site 2), and a mutant no case tells apart
//! from the C fails the harness. Env: DIAG=1 prints every report.
use core::ffi::{c_char, c_int, c_uint, c_void};
#[cfg(ndr32)]
use rpcrt4_ndr32_difftest as ndr;
#[cfg(not(ndr32))]
use rpcrt4_ndr_difftest as ndr;
use ndr::rpcrt4::{ndr_marshall as rs, ndr_marshall_mutant as mu};

#[repr(C)]
struct NdrImpl {
    buffer_size: *const c_void,
    marshall: *const c_void,
    unmarshall: *const c_void,
    memory_size: *const c_void,
    free: *const c_void,
}

extern "C" {
    static c_impl: NdrImpl;
    fn ndr_run(imp: *const NdrImpl, is_client: c_int, must_alloc: c_int, n: c_int, nullmask: c_uint,
               elems_null: c_int, out: *mut c_char, cap: c_int) -> c_int;
}

#[derive(Clone, Copy, Debug)]
struct Case {
    is_client: i32,
    must_alloc: i32,
    n: i32,
    nullmask: u32,
    elems_null: i32,
}

fn run(imp: &NdrImpl, c: Case) -> String {
    let mut buf = vec![0 as c_char; 1 << 14];
    let len = unsafe { ndr_run(imp, c.is_client, c.must_alloc, c.n, c.nullmask, c.elems_null, buf.as_mut_ptr(), buf.len() as c_int) };
    let bytes: Vec<u8> = buf[..len as usize].iter().map(|&b| b as u8).collect();
    String::from_utf8(bytes).unwrap()
}

fn cases() -> Vec<Case> {
    let mut v = Vec::new();
    for is_client in [0, 1] {
        for must_alloc in [0, 1] {
            v.push(Case { is_client, must_alloc, n: 0, nullmask: 0, elems_null: 1 });
            for n in [0, 1, 2, 3, 7] {
                let all = if n == 0 { 0 } else { (1u32 << (2 * n)) - 1 };
                // none null, every p2 null, every p1 null, alternating, all null
                for nullmask in [0, all & 0xAAAA_AAAA, all & 0x5555_5555, all & 0x9999_9999, all] {
                    v.push(Case { is_client, must_alloc, n, nullmask, elems_null: 0 });
                }
            }
        }
    }
    v
}

fn main() {
    let diag = std::env::var_os("DIAG").is_some();
    let rust = NdrImpl {
        buffer_size: rs::NdrSimpleStructBufferSize as *const c_void,
        marshall: rs::NdrSimpleStructMarshall as *const c_void,
        unmarshall: rs::NdrSimpleStructUnmarshall as *const c_void,
        memory_size: rs::NdrSimpleStructMemorySize as *const c_void,
        free: rs::NdrSimpleStructFree as *const c_void,
    };
    let mutant = NdrImpl {
        buffer_size: mu::NdrSimpleStructBufferSize as *const c_void,
        marshall: mu::NdrSimpleStructMarshall as *const c_void,
        unmarshall: mu::NdrSimpleStructUnmarshall as *const c_void,
        memory_size: mu::NdrSimpleStructMemorySize as *const c_void,
        free: mu::NdrSimpleStructFree as *const c_void,
    };
    let cases = cases();
    let width = 8 * core::mem::size_of::<usize>();
    let mut fails = Vec::new();
    let mut golden = Vec::new();
    for &c in &cases {
        let want = run(unsafe { &c_impl }, c);
        let got = run(&rust, c);
        if diag {
            println!("--- {c:?}\nC:\n{want}Rust:\n{got}");
        }
        // A case whose C report is not a clean round trip grades nothing.
        assert!(want.contains("\nfreed "), "{c:?}: the genuine C did not complete the round trip:\n{want}");
        if want != got {
            fails.push(format!("{c:?}\n  C:\n{want}  Rust:\n{got}"));
        }
        golden.push(want);
    }
    // The unmutated copy must agree too, or the mutant verdicts below mean nothing.
    for (i, &c) in cases.iter().enumerate() {
        unsafe { ndr::mutant::SITE = 0 };
        if run(&mutant, c) != golden[i] {
            fails.push(format!("mutant engine with no site selected differs from C on {c:?}"));
        }
    }
    let names = ["EmbeddedPointerMarshall", "EmbeddedPointerUnmarshall", "EmbeddedPointerBufferSize",
                 "EmbeddedPointerMemorySize", "EmbeddedPointerFree"];
    for (k, name) in names.iter().enumerate() {
        unsafe { ndr::mutant::SITE = k as u32 + 1 };
        let killed = cases.iter().enumerate().filter(|(i, &c)| run(&mutant, c) != golden[*i]).count();
        println!("mutant {} ({name} `u += 8`): killed by {killed}/{} cases", k + 1, cases.len());
        if killed == 0 {
            fails.push(format!("mutant {} ({name} `u += 8`) SURVIVED: no case tells it from the C", k + 1));
        }
    }
    unsafe { ndr::mutant::SITE = 0 };
    println!("rpcrt4 NDR FC_PP/FC_VARIABLE_REPEAT, {width}-bit: {} cases x 5 stages, Rust vs C: {} differ",
             cases.len(), fails.len());
    if !fails.is_empty() {
        for f in &fails {
            eprintln!("FAIL {f}");
        }
        println!("difftest result: FAILED. {} failed", fails.len());
        std::process::exit(1);
    }
    // Graded: each case through Rust and the unmutated mutant copy, and each killed mutant.
    println!("difftest result: ok. {} passed; 0 failed", 2 * cases.len() + names.len());
}
