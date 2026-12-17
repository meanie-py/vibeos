//! Build the genuine C generator for the host and run it; compile what it emits with the
//! entry points renamed `c_DIB_*BPP_BitBlt`. Copy the shipping generated Rust next to it,
//! retargeting only its win32k_sys import at this crate's fixtures.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../..");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let gendib_c = root.join("sdk/tools/gendib/gendib.c");
    println!("cargo:rerun-if-changed={}", gendib_c.display());
    println!("cargo:rerun-if-changed=win32k.h");

    let exe = out.join("gendib");
    let status = cc::Build::new()
        .get_compiler()
        .to_command()
        .arg(&gendib_c)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("run the host C compiler");
    assert!(status.success(), "gendib.c failed to build");
    let gen_dir = out.join("c");
    fs::create_dir_all(&gen_dir).unwrap();
    let status = Command::new(&exe).arg(&gen_dir).status().expect("run gendib");
    assert!(status.success(), "gendib failed");

    let mut build = cc::Build::new();
    build
        .include(env::var("CARGO_MANIFEST_DIR").unwrap())
        .flag_if_supported("-std=c11")
        .flag_if_supported("-fno-strict-aliasing")
        .flag_if_supported("-Wno-unused-variable")
        .flag_if_supported("-Wno-unused-but-set-variable");
    for bpp in [8, 16, 32] {
        build.file(gen_dir.join(format!("dib{bpp}gen.c")));
        build.define(&format!("DIB_{bpp}BPP_BitBlt"), format!("c_DIB_{bpp}BPP_BitBlt").as_str());
    }
    build.compile("gendib_c");

    for bpp in [8, 16, 32] {
        let path = root.join(format!("sdk/lib/rust/win32k-rust/src/dib{bpp}gen.rs"));
        println!("cargo:rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path).unwrap();
        // Inner attributes cannot ride an include!; the harness puts them on the module.
        let mut body: String = text
            .lines()
            .filter(|l| !l.starts_with("#!["))
            .map(|l| format!("{l}\n"))
            .collect();
        // `crate::dib_helpers` resolves to this crate's fixture module as it stands.
        assert_eq!(body.matches("use crate::dib_helpers::").count(), 1, "dib{bpp}gen.rs: imports moved");
        let from = "use win32k_sys::win32k::*;";
        assert_eq!(body.matches(from).count(), 1, "dib{bpp}gen.rs: `{from}` moved");
        body = body.replace(from, "use crate::win32k::*;");
        fs::write(out.join(format!("dib{bpp}gen.rs")), body).unwrap();
    }
}
