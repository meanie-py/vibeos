//! Cargo-driven `tzres.dll` link: the time zone names of dll/win32/tzres/tzres.rc, which
//! `tools/codegen timezones` writes. No body and no exports.

use reactos_link::{Linker, ModuleKind};
use std::env;

fn main() {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH");
    // The entry is the image base, so AddressOfEntryPoint is 0: the loader calls nothing.
    let (target_json, entry) = match arch.as_str() {
        "x86" => ("i686-pc-windows-gnu", "___ImageBase"),
        "x86_64" => ("x86_64-pc-windows-gnu", "__ImageBase"),
        "aarch64" => ("aarch64-pc-windows-gnullvm", "__ImageBase"),
        o => panic!("tzres-cargo: unsupported arch {o}"),
    };
    Linker::new(target_json)
        .rc(
            "dll/win32/tzres/tzres.rc",
            &["@build/dll/win32/tzres", "dll/win32/tzres", "@std"],
            &[],
            &["WINVER=0x502", "_WIN32_WINNT=0x502"],
        )
        // The bin shell's panic handler reports through ntdll; nothing here can reach it.
        .import_lib("dll/ntdll/def/ntdll.spec", "ntdll.dll", "ntdll")
        .link(ModuleKind::Win32Dll {
            entry: entry.into(),
            image_base: None,
            subsystem: None,
        });
}
