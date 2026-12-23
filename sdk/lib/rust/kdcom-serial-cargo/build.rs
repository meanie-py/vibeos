//! Cargo-driven kdcom.dll link for the classic serial KD transport. Mirrors
//! kdgdb-cargo (same cportlib + CRT leaf set, ntoskrnl+hal imports). i386 +
//! amd64. Run `ninja` in build-<arch>/ first so the leaf libs exist.

use reactos_link::{Linker, ModuleKind};
use std::env;

fn main() {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH");

    // The module's part of cmake's windres command; reactos-link adds what every
    // module shares from reactos-link/cflags/rc.<arch>.flags (Linker::rc).
    let rc_includes: &[&str] = &[
        "@build/drivers/base/kdcom",
        "drivers/base/kdcom",
        "@std",
        "sdk/lib/pseh/include",
        "vendor/opengl-headers/include",
        "vendor/libdxg/include",
    ];
    let rc_flags: &[&str] = &[];
    let rc_defines: &[&str] = &["WINVER=0x502", "_WIN32_WINNT=0x502"];

    let (target_json, entry, image_base): (&str, &str, u64) = match arch.as_str() {
        "x86" => ("i686-kernel.json", "___ImageBase", 0x0001_0000),
        "x86_64" => ("x86_64-pc-windows-gnu", "__ImageBase", 0x0001_0000),
        other => panic!("kdcom-serial-cargo: unsupported arch {other} (i386/amd64 only)"),
    };

    // cnt-rust-lib float feature: i386's softfloat kernel target omits it,
    // amd64 enables it (mirrors libcntpr.cmake CNT_RUST_FEATURES + uefildr).
    let cnt_feats: &[&str] = if arch == "x86" { &[] } else { &["float"] };

    Linker::new(target_json)
        .rust_staticlib("kdcom-serial-rust")
        .spec2def("drivers/base/kdcom/kdcom.spec", "kdcom.dll")
        // Cp* serial port → `cport-rust` cargo sibling (.rust_lib), subsuming the
        // C cohab stub libcportlib.a + the cmake-copied libcport_rust.a (uefildr
        // precedent). cntpr_rust → `cnt-rust-lib` cargo sibling. libmemcmp →
        // compiler-builtins-mem.
        .rust_lib("cport-rust", &[], true)
        .rust_lib("cnt-rust-lib", cnt_feats, true)
        // No C and no cmake .a.
        .import_lib("ntoskrnl/ntoskrnl.spec", "ntoskrnl.exe", "ntoskrnl")
        .import_lib("hal/hal.spec", "hal.dll", "hal")
        .rc("drivers/base/kdcom/kdcom.rc", rc_includes, rc_flags, rc_defines)
        // cmake's kernel-mode links keep every section.
        .keep_all_sections()
        .link(ModuleKind::KernelDll {
            entry: entry.into(),
            image_base,
        });
}
