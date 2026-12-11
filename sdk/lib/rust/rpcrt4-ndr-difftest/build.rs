//! Emit the Windows types ndr_marshall.rs names, copied verbatim (with everything they name,
//! transitively) from rpcrt4-rust's own bindgen island for the target's pointer width (amd64 for
//! a 64-bit host, i386 for a 32-bit one). Only the LLP64 base widths are restated, because the
//! host's c_ulong/c_long are 64-bit on x86_64 Linux. Same mechanism as kbdimage-difftest.
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BASE: &[(&str, &str)] = &[
    ("BYTE", "u8"), ("UCHAR", "u8"), ("CHAR", "i8"), ("WORD", "u16"), ("USHORT", "u16"),
    ("WCHAR", "u16"), ("SHORT", "i16"), ("ULONG", "u32"), ("DWORD", "u32"), ("UINT", "u32"),
    ("LONG", "i32"), ("INT", "i32"), ("BOOL", "i32"), ("ULONGLONG", "u64"), ("LONGLONG", "i64"),
    ("ULONG_PTR", "usize"), ("LONG_PTR", "isize"), ("UINT_PTR", "usize"), ("INT_PTR", "isize"),
    ("SIZE_T", "usize"), ("PVOID", "*mut ::core::ffi::c_void"), ("LPVOID", "*mut ::core::ffi::c_void"),
    ("HANDLE", "*mut ::core::ffi::c_void"), ("LPCWSTR", "*const u16"), ("LPWSTR", "*mut u16"),
    ("BOOLEAN", "u8"), ("RPC_STATUS", "i32"), ("error_status_t", "u32"),
];

fn item_name(line: &str) -> Option<(&str, &str)> {
    // bindgen's enum alias: `pub use self::_IDL_CS_CONVERT as IDL_CS_CONVERT;`
    if let Some(rest) = line.strip_prefix("pub use self::") {
        if let Some(at) = rest.find(" as ") {
            let alias = rest[at + 4..].trim_end_matches(';').trim();
            return Some(("pub use", alias));
        }
    }
    for kw in ["pub struct ", "pub union ", "pub type ", "pub const "] {
        if let Some(rest) = line.strip_prefix(kw) {
            let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
            return Some((kw.trim(), &rest[..end]));
        }
    }
    None
}

fn items(isl: &str) -> BTreeMap<String, String> {
    let lines: Vec<&str> = isl.lines().collect();
    let mut out = BTreeMap::new();
    let mut i = 0;
    while i < lines.len() {
        let mut j = i;
        while j < lines.len() && lines[j].starts_with("#[") {
            j += 1;
        }
        let Some((kw, name)) = lines.get(j).and_then(|l| item_name(l)) else {
            i = j.max(i) + 1;
            continue;
        };
        let mut end = j;
        if kw == "pub type" || kw == "pub const" || kw == "pub use" || lines[j].trim_end().ends_with(';') {
            while !lines[end].trim_end().ends_with(';') {
                end += 1;
            }
        } else {
            while lines[end] != "}" {
                end += 1;
            }
            while end + 1 < lines.len() && lines[end + 1].starts_with("impl") {
                end += 1;
                while lines[end] != "}" {
                    end += 1;
                }
            }
        }
        out.entry(name.to_string()).or_insert(lines[i..=end].join("\n") + "\n");
        i = end + 1;
    }
    out
}

fn idents(s: &str) -> Vec<&str> {
    let mut v: Vec<&str> = s
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|t| t.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_'))
        .collect();
    v.sort();
    v.dedup();
    v
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(out.status.success(), "{cmd:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// The genuine C (dll/win32/rpcrt4/ndr_marshall.c, the Wine source rpcrt4-rust was translated
/// from) plus the driver, compiled with the tree's own headers under difftest-contract's host
/// profile. ndr_marshall.c's globals are renamed `c_*` so the C links beside the Rust exports.
fn genuine_c(repo: &Path, ptr64: bool, out: &Path) {
    let arch = if ptr64 { "amd64" } else { "i386" };
    let build = repo.join(format!("build-{arch}"));
    assert!(
        build.join("sdk/include/psdk/winnt.h").is_file(),
        "{}/sdk/include/psdk/winnt.h is missing (generated headers come from THIS worktree); \
         fix: ./vibeos-cli build --arch {arch}",
        build.display()
    );
    let src = repo.join("dll/win32/rpcrt4/ndr_marshall.c");
    println!("cargo:rerun-if-changed={}", src.display());
    let mut cc = cc::Build::new();
    cc.compiler("clang").warnings(false).opt_level(1).cargo_metadata(false);
    for f in ["-std=gnu11", "-fshort-wchar", "-Wno-attributes", "-U_FORTIFY_SOURCE", "-fno-strict-aliasing"] {
        cc.flag(f);
    }
    for d in ["WIN32", "_WIN32", "__REACTOS__", "_RPCRT4_", "__WINESRC__", "COM_NO_WINDOWS_H", "_USE_DUMMY_PSEH"] {
        cc.define(d, None);
    }
    for (k, v) in [
        ("_WIN32_WINNT", "0x600"), ("WINVER", "0x502"), ("__cdecl", ""), ("__stdcall", ""),
        ("__unaligned", ""), ("__ptr32", ""), ("__ptr64", ""), ("__int32", "int"), ("__int16", "short"),
        ("__int8", "char"), ("__forceinline", "static inline __attribute__((always_inline))"),
        ("__declspec(x)", "__attribute__((x))"),
    ] {
        cc.define(k, Some(v));
    }
    if ptr64 {
        // ReactOS's LP64 switch: LONG/ULONG/DWORD stay 32-bit.
        for d in ["__ROS_LONG64__", "_WIN64", "_M_AMD64", "_AMD64_"] {
            cc.define(d, None);
        }
        cc.define("__int64", Some("long"));
    } else {
        for d in ["_M_IX86", "_X86_"] {
            cc.define(d, None);
        }
        cc.define("__int64", Some("long long"));
    }
    // The tree's CRT headers first: glibc's collide with the Windows socket types.
    for inc in [
        repo.join("sdk/include/crt"), repo.join("sdk/include/psdk"), build.join("sdk/include/psdk"),
        build.join("sdk/include"), repo.join("sdk/include/reactos/wine"), repo.join("sdk/include/reactos"),
        repo.join("sdk/include"), repo.join("sdk/include/wine"),
        repo.join("tools/rustconv/data/difftest/host_profile/reactos"), repo.join("sdk/include/ddk"),
        repo.join("sdk/lib/pseh/include"), repo.join("dll/win32/rpcrt4"), build.join("dll/win32/rpcrt4"),
    ] {
        cc.include(inc);
    }
    cc.flag("-idirafter").flag(repo.join("sdk/include/vcruntime").to_str().unwrap());
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let csrc = manifest.join("csrc");
    let csrc = if csrc.is_dir() { csrc } else { manifest.parent().unwrap().join("rpcrt4-ndr-difftest/csrc") };
    println!("cargo:rerun-if-changed={}", csrc.display());

    let ndr = cc.clone().file(&src).compile_intermediates();
    let mut renames = String::new();
    for o in &ndr {
        let syms = run(Command::new("nm").args(["--defined-only", "-g", "--format=just-symbols"]).arg(o));
        for s in syms.lines().filter(|s| !s.is_empty()) {
            renames += &format!("{s} c_{s}\n");
        }
    }
    assert!(renames.contains("NdrSimpleStructUnmarshall c_"), "ndr_marshall.c lost NdrSimpleStructUnmarshall");
    let map = out.join("c_renames.txt");
    fs::write(&map, renames).unwrap();
    for o in &ndr {
        run(Command::new("objcopy").arg(format!("--redefine-syms={}", map.display())).arg(o));
    }
    let drv = cc.clone().file(csrc.join("driver.c")).compile_intermediates();
    let env_o = cc::Build::new().compiler("clang").cargo_metadata(false).file(csrc.join("env.c")).compile_intermediates();
    let lib = out.join("libndrc.a");
    let _ = fs::remove_file(&lib);
    run(Command::new("ar").arg("crs").arg(&lib).args(ndr.iter().chain(&drv).chain(&env_o)));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=ndrc");
}

/// The mutants: a second copy of ndr_marshall.rs, exports unmangled, whose five FC_PP repeat
/// loops (EmbeddedPointer{Marshall,Unmarshall,BufferSize,MemorySize,Free}, in file order) step
/// their per-element pointer counter by `crate::mutant::step(k)`: 1, or 8 for the one selected.
/// Site 2 is the shipped bug (LsaLookupNames 1783 on i386).
fn mutant(src: &str, out: &Path) {
    const SITE: &str = "u = u.wrapping_add(1);";
    let fns = ["EmbeddedPointerMarshall(", "EmbeddedPointerUnmarshall(", "EmbeddedPointerBufferSize(",
               "EmbeddedPointerMemorySize(", "EmbeddedPointerFree("];
    let mut m = src.replace("#[no_mangle]", "");
    for (k, f) in fns.iter().enumerate() {
        let at = m.find(&format!("unsafe extern \"C\" fn {f}")).unwrap_or_else(|| panic!("ndr_marshall.rs lost {f}"));
        let next = m[at + 1..].find("\nunsafe extern ").or_else(|| m[at + 1..].find("\npub unsafe extern ")).map_or(m.len(), |n| at + 1 + n);
        let body = &m[at..next];
        assert_eq!(body.matches(SITE).count(), 1, "{f}: expected exactly one `{SITE}` (the FC_PP repeat step)");
        let site = at + body.find(SITE).unwrap();
        m.replace_range(site..site + SITE.len(), &format!("u = u.wrapping_add(crate::mutant::step({}) as _);", k + 1));
    }
    fs::write(out.join("ndr_marshall_mutant.rs"), m).unwrap();
}

fn main() {
    // rpcrt4-ndr32-difftest shares this harness under its own lib name.
    println!("cargo:rustc-check-cfg=cfg(ndr32)");
    if env::var("CARGO_PKG_NAME").unwrap() == "rpcrt4-ndr32-difftest" {
        println!("cargo:rustc-cfg=ndr32");
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // sdk/lib/rust/<this crate> -> sdk/lib/rust
    let rust = manifest.parent().unwrap().to_path_buf();
    let ptr64 = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap() == "64";
    let island = rust.join(format!("rpcrt4-rust/src/types_{}.rs", if ptr64 { "amd64" } else { "i386" }));
    let src = rust.join("rpcrt4-rust/src/rpcrt4/ndr_marshall.rs");
    println!("cargo:rerun-if-changed={}", island.display());
    println!("cargo:rerun-if-changed={}", src.display());
    let isl = fs::read_to_string(&island).unwrap_or_else(|e| panic!("{}: {e}", island.display()));
    let pro_end = isl.find("\npub const ").unwrap_or(0);
    // Resolution order is the crate's own: prelude.rs's explicit `pub const`s shadow the types
    // glob, which is the rpcrt4 island and then the ntdll_sys::nt island it re-exports.
    let prelude = rust.join("rpcrt4-rust/src/prelude.rs");
    println!("cargo:rerun-if-changed={}", prelude.display());
    let pre = fs::read_to_string(&prelude).unwrap();
    let mut items: BTreeMap<String, String> = BTreeMap::new();
    for l in pre.lines() {
        if let Some((_, name)) = l.strip_prefix("pub const ").map(|_| ()).and_then(|_| item_name(l)) {
            if let Some(semi) = l.find(';') {
                items.entry(name.to_string()).or_insert(l[..=semi].to_string() + "\n");
            }
        }
    }
    for (k, v) in self::items(&isl[pro_end..]) {
        items.entry(k).or_insert(v);
    }
    let nt = rust.join(format!("ntdll-sys/src/bindgen_{}.rs", if ptr64 { "amd64" } else { "i386" }));
    println!("cargo:rerun-if-changed={}", nt.display());
    let ntisl = fs::read_to_string(&nt).unwrap_or_else(|e| panic!("{}: {e}", nt.display()));
    let nt_end = ntisl.find("\npub const ").unwrap_or(0);
    for (k, v) in self::items(&ntisl[nt_end..]) {
        items.entry(k).or_insert(v);
    }
    let base: HashSet<&str> = BASE.iter().map(|b| b.0).collect();
    let body = fs::read_to_string(&src).unwrap();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    mutant(&body, &out);
    genuine_c(&rust.join("../../..").canonicalize().unwrap(), ptr64, &out);

    let mut seen: HashSet<String> = base.iter().map(|s| s.to_string()).collect();
    let mut emitted = Vec::new();
    fn need(n: &str, items: &BTreeMap<String, String>, seen: &mut HashSet<String>, out: &mut Vec<String>) {
        if seen.contains(n) || !items.contains_key(n) {
            return;
        }
        seen.insert(n.to_string());
        let body = &items[n];
        for t in idents(body) {
            if t != n {
                need(t, items, seen, out);
            }
        }
        out.push(body.clone());
    }
    for w in idents(&body) {
        need(w, &items, &mut seen, &mut emitted);
    }
    let mut s = String::from("use core::ffi::*;\n");
    for (k, v) in BASE {
        s += &format!("pub type {k} = {v};\n");
    }
    for l in isl[..pro_end].lines() {
        if !(l.starts_with("#![") || l.starts_with("//!") || l.starts_with("use super::") || l.starts_with("pub use ")) {
            s += l;
            s.push('\n');
        }
    }
    // bindgen's bitfield helpers, shared by every ntdll_sys island.
    let common = rust.join("ntdll-sys/src/bindgen_common.rs");
    println!("cargo:rerun-if-changed={}", common.display());
    for l in fs::read_to_string(&common).unwrap().lines() {
        if !(l.starts_with("#![") || l.starts_with("//!")) {
            s += l;
            s.push('\n');
        }
    }
    for e in emitted {
        s += &e;
    }
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("types.rs"), s).unwrap();

    // ndr_marshall.c's own #defines, as rpcrt4-rust's prelude ports them: copied verbatim.
    // ndr_marshall.c's #defines and ndr_misc.h's header inlines, as rpcrt4-rust's prelude ports
    // them: copied verbatim (balanced-brace cut from the item's head).
    let cut = |head: &str| -> String {
        let at = pre.find(head).unwrap_or_else(|| panic!("prelude.rs lost `{head}`"));
        let open = at + pre[at..].find('{').unwrap();
        let mut depth = 0;
        for (i, c) in pre[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return pre[at..open + i + 1].to_string() + "\n";
                    }
                }
                _ => {}
            }
        }
        panic!("unbalanced `{head}`")
    };
    let mut m = String::new();
    for name in ["NDR_POINTER_ID", "STD_OVERFLOW_CHECK", "NDRSContextValue", "CONTAINING_RECORD"] {
        m += &cut(&format!("macro_rules! {name} {{"));
    }
    let mut f = String::new();
    for name in ["ComputeConformance", "ComputeVariance"] {
        f += &cut(&format!("pub unsafe fn {name}("));
    }
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("inlines.rs"), f).unwrap();
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("macros.rs"), m).unwrap();
}
