//! The reference: sdk/lib/crt's C, renamed `c_<name>` with -D so it never meets the host
//! libc. The subject: each ../libcntpr-objects/<file>.rs, its inner attributes dropped
//! (`#![no_std]`/`#![no_builtins]` are crate-level) and its `fn <name>` renamed `rs_<name>`,
//! written to OUT_DIR for tests/diff.rs to include!. A rename that matches nothing panics,
//! so the harness cannot silently grade something else.
use std::path::Path;

/// (source relative to sdk/lib/rust, exported name)
const OBJECTS: &[(&str, &str)] = &[
    ("memcmp-rust/op/memcmp.rs", "memcmp"),
    ("libcntpr-objects/nexttowardf.rs", "nexttowardf"),
];

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crt = here.join("../../crt");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    for (file, name) in OBJECTS {
        let src = here.join("..").join(file);
        println!("cargo:rerun-if-changed={}", src.display());
        let text = std::fs::read_to_string(&src).unwrap();
        let from = format!("fn {name}(");
        assert!(text.contains(&from), "{}: no `{from}` to rename", src.display());
        let body: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("#![") && !l.trim_start().starts_with("//!"))
            .map(|l| l.replace(&from, &format!("fn rs_{name}(")) + "\n")
            .collect();
        std::fs::write(out.join(format!("{name}.rs")), body).unwrap();
    }
    // libm.h asserts sizeof(long double) == 8 (gcc.cmake's -mlong-double-64), and musl-math's
    // shim math.h stands in for glibc's, whose __tan & co. clash with libm.h's.
    let mut b = cc::Build::new();
    b.opt_level(2).flag("-fno-builtin").flag("-ffp-contract=off").flag("-mlong-double-64");
    b.include(here.join("../musl-math/ref/shim")).include(crt.join("math"));
    for (k, v) in [("__cdecl", ""), ("_Check_return_", ""), ("_In_", ""),
                   ("memcmp", "c_memcmp"), ("nexttowardf", "c_nexttowardf")] {
        b.define(k, Some(v));
    }
    for f in [crt.join("mem/memcmp.c"), crt.join("math/nexttowardf.c"), here.join("ref/msvc_shim.c")] {
        println!("cargo:rerun-if-changed={}", f.display());
        b.file(f);
    }
    b.warnings(false).compile("crtref");
}
