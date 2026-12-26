//! Compiles vendor/zlib for the host with every name prefixed, so both zlibs fit in one program.
use std::path::PathBuf;

fn main() {
    let zlib = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../../vendor/zlib");
    let mut cc = cc::Build::new();
    cc.warnings(false).define("Z_PREFIX", None).define("NO_VIZ", None);
    cc.include(zlib.join("include")).include(&zlib);
    for f in ["adler32", "compress", "crc32", "deflate", "inffast", "inflate", "inftrees", "trees", "uncompr", "zutil"] {
        cc.file(zlib.join(format!("{f}.c")));
    }
    cc.compile("z_prefixed");
    println!("cargo:rerun-if-changed={}", zlib.display());
}
