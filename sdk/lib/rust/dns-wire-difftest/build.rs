//! Builds the genuine adns 1.0 that dnsapi shipped (vendor/adns/src) as host C, on its
//! POSIX path (no ADNS_JGAA_WIN32), plus fixtures/harness.c, which drives one reply
//! datagram through it. The source list is the one vendor/adns/CMakeLists.txt compiled,
//! minus the Windows glue in adns_win32/.
use std::{env, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../..");
    // ADNS10_SRC lets the crate be built from staging, outside the tree.
    let src = env::var_os("ADNS10_SRC")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("vendor/adns/src"));
    let mut b = cc::Build::new();
    for f in ["check", "event", "general", "parse", "poll", "query", "reply", "setup", "transmit", "types"] {
        let p = src.join(format!("{f}.c"));
        println!("cargo:rerun-if-changed={}", p.display());
        b.file(p);
    }
    b.file("fixtures/harness.c")
        .include(&src)
        // jgaa's port uses windef.h's INT unguarded (reply.c); it is int there too.
        .define("INT", "int")
        .flag("-std=gnu89")
        .flag("-fno-strict-aliasing")
        .warnings(false)
        .flag_if_supported("-w")
        .compile("adns10");
    println!("cargo:rerun-if-changed=fixtures/harness.c");
}
