//! Compiles the vendored FAT checker for the host, with shim/ in place of the NT headers.
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../..");
    let checker = root.join("vendor/dosfstools");
    let glue = root.join("sdk/lib/fslib/vfatlib/dosfsck.h");
    let mut cc = cc::Build::new();
    cc.warnings(false).define("__REACTOS__", None);
    // shim/ first: vfatlib has a vfatlib.h of its own beside dosfsck.h.
    cc.include("shim")
        .include(glue.parent().unwrap())
        .include(root.join("vendor"));
    for f in ["boot", "check", "common", "fat", "file", "io", "lfn"] {
        cc.file(checker.join(format!("{f}.c")));
    }
    cc.file("shim/nt.c").compile("vfchk_c");
    for path in ["shim".into(), checker, glue] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
