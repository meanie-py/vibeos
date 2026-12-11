//! Port of sdk/lib/rust/ntkrnl-sys/verify_sizes.py and tools/verify_offsets.py: generate
//! ntkrnl-sys's compile-time layout assertions (`src/size_check_<arch>.rs`,
//! `src/offset_check_<arch>.rs`) from the C headers.
//!
//! Each generator cross-compiles a C file of `volatile unsigned int x_N = sizeof(...)` /
//! `__builtin_offsetof(...)` lines to LLVM IR with the in-repo clang, reads the constants
//! back, and emits Rust `const _: () = assert!(...)` lines. rustc is the authority on the
//! Rust side; nothing here models Rust layout. A line clang rejects (a type or field missing
//! on this arch) is blanked and the compile retried; a failure outside the generated file is
//! a header failure no retry can clear, and fails the arch.
//!
//! The output was byte-identical to the two Python scripts' for all three arches (checked
//! 2026-12-08 against a built tree, ~33K asserts) apart from the provenance lines, which now
//! name this port; `verify_layout` and `committed_drift` compare it to the committed files. Headers come only from THIS tree's build-<arch>: a sibling's generated
//! headers would check this tree's Rust against another commit's C.
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

type R<T> = Result<T, String>;

pub struct Arch {
    pub name: &'static str,
    pub clang_target: &'static str,
    pub defs: &'static [&'static str],
}

pub const ARCHES: &[Arch] = &[
    Arch {
        name: "arm64",
        clang_target: "aarch64-pc-windows-gnu",
        defs: &[
            "-D_WIN64",
            "-D_M_ARM64",
            "-D__aarch64__",
            "-D__arm64__",
            "-D_ARM64_",
        ],
    },
    Arch {
        name: "amd64",
        clang_target: "x86_64-pc-windows-gnu",
        defs: &[
            "-D_WIN64",
            "-D_M_AMD64",
            "-D__x86_64__",
            "-D_AMD64_",
            "-mxsave",
        ],
    },
    Arch {
        name: "i386",
        clang_target: "i686-pc-windows-gnu",
        defs: &["-D_M_IX86", "-D__i386__", "-D_X86_"],
    },
];

pub fn arch(name: &str) -> R<&'static Arch> {
    ARCHES
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| format!("unknown arch {name}"))
}

/// Hand-written FFI structs: (Rust name, C typedef, ntkrnl-sys module).
const HAND_WRITTEN: &[(&str, &str, &str)] = &[
    ("POOL_HEADER", "POOL_HEADER", "mm"),
    ("POOL_DESCRIPTOR", "POOL_DESCRIPTOR", "mm"),
    ("POOL_TRACKER_TABLE", "POOL_TRACKER_TABLE", "mm"),
    ("POOL_TRACKER_BIG_PAGES", "POOL_TRACKER_BIG_PAGES", "mm"),
    ("MMFREE_POOL_ENTRY", "MMFREE_POOL_ENTRY", "mm"),
    ("MM_PAGED_POOL_INFO", "MM_PAGED_POOL_INFO", "mm"),
    ("RTL_BITMAP", "RTL_BITMAP", "mm"),
    ("MMPTE", "MMPTE", "mm"),
    ("MMPFN", "MMPFN", "mm"),
    ("KGUARDED_MUTEX", "KGUARDED_MUTEX", "ke"),
    ("KDPC", "KDPC", "ke"),
    ("KLOCK_QUEUE_HANDLE", "KLOCK_QUEUE_HANDLE", "ke"),
    ("PP_LOOKASIDE_LIST", "PP_LOOKASIDE_LIST", "ke"),
    ("GENERAL_LOOKASIDE", "GENERAL_LOOKASIDE", "ke"),
    ("LIST_ENTRY", "LIST_ENTRY", "base"),
    ("SINGLE_LIST_ENTRY", "SINGLE_LIST_ENTRY", "base"),
    ("SLIST_HEADER", "SLIST_HEADER", "base"),
    ("UNICODE_STRING", "UNICODE_STRING", "base"),
    ("SYSTEM_POOLTAG", "SYSTEM_POOLTAG", "ex"),
];

/// bindgen types whose layout bindgen gets wrong against the C.
const SKIP_TYPES: &[&str] = &[
    "_GENERAL_LOOKASIDE_POOL", // complex union
    "_LONGDOUBLE",             // x87 long double, platform padding
];

pub(crate) fn re(p: &str) -> Regex {
    Regex::new(p).expect("static layout_checks pattern")
}

fn src_dir(root: &Path) -> PathBuf {
    root.join("sdk/lib/rust/ntkrnl-sys/src")
}

fn toolchain(root: &Path) -> PathBuf {
    root.join(".build-tools/llvm-mingw")
}

pub(crate) fn read(path: &Path) -> R<String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn skippable(name: &str) -> bool {
    name.starts_with("__Bindgen")
        || name.starts_with("__Incomplete")
        || name.contains("__bindgen_ty_")
        || SKIP_TYPES.contains(&name)
}

/// Each selected struct → its shortest non-pointer typedef alias (the C name to use).
fn alias_map(content: &str, selected: &BTreeSet<String>) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    for m in re(r"(?m)^pub type (\w+)\s*=\s*(\w+)\s*;").captures_iter(content) {
        let (alias, target) = (&m[1], &m[2]);
        if !selected.contains(target) || content.contains(&format!("pub type {alias} = *")) {
            continue;
        }
        if map.get(target).is_none_or(|old| alias.len() < old.len()) {
            map.insert(target.to_owned(), alias.to_owned());
        }
    }
    map
}

fn include_flags(root: &Path, arch: &str, clang_include: &str) -> Vec<String> {
    let b = root.join(format!("build-{arch}"));
    let s = |p: &str| root.join(p).to_string_lossy().into_owned();
    let bd = |p: &str| b.join(p).to_string_lossy().into_owned();
    let mut out = vec![];
    for (flag, path) in [
        ("-I", bd("ntoskrnl")),
        ("-I", s("ntoskrnl")),
        ("-I", s("sdk/include")),
        ("-I", s("sdk/include/ddk")),
        ("-I", s("sdk/include/ndk")),
        ("-I", s("sdk/include/psdk")),
        ("-I", s("sdk/include/xdk")),
        ("-I", s("sdk/include/reactos")),
        ("-I", s("sdk/include/reactos/libs")),
        ("-I", s("sdk/include/reactos/drivers")),
        ("-I", s("sdk/include/vcruntime")),
        ("-I", s("sdk/include/winrt")),
        ("-I", s("sdk/lib/pseh/include")),
        ("-I", root.to_string_lossy().into_owned()),
        ("-I", s("sdk/lib/drivers/arbiter")),
        ("-I", s("sdk/lib/cmlib")),
        ("-I", s("ntoskrnl/include")),
        ("-I", bd("ntoskrnl/include")),
        ("-I", bd("ntoskrnl/include/internal")),
        ("-I", bd("sdk/include")),
        ("-I", bd("sdk/include/psdk")),
        ("-I", bd("sdk/include/ddk")),
        ("-I", bd("sdk/include/dxsdk")),
        ("-I", bd("sdk/include/reactos")),
        ("-I", bd("sdk/include/reactos/mc")),
        ("-I", s("sdk/include/dxsdk")),
        ("-isystem", s("sdk/include/crt")),
        ("-isystem", clang_include.to_owned()),
    ] {
        out.push(flag.to_owned());
        out.push(path);
    }
    out
}

pub(crate) struct Compile<'a> {
    pub root: &'a Path,
    pub arch: &'a Arch,
    pub stem: &'a str,
    pub nostdlibinc: bool,
    pub clang_include: String,
    pub attempts: usize,
    /// Which generated lines may be blanked on error (the Python's scripts differed).
    pub blankable: fn(&str) -> bool,
}

/// Compile to LLVM IR, blanking generated lines clang rejects. `log` gets the Python's
/// progress lines.
pub(crate) fn compile_to_ir(c: &Compile, source: &str, log: &mut Vec<String>) -> R<String> {
    let dir = TempDir::new()?;
    let c_path = dir.0.join(format!("{}_{}.c", c.stem, c.arch.name));
    let ll_path = dir.0.join(format!("{}_{}.ll", c.stem, c.arch.name));
    fs::write(&c_path, source).map_err(|e| e.to_string())?;
    let c_name = c_path.file_name().unwrap().to_string_lossy().into_owned();
    let error_line = re(&format!(r"{}:(\d+):\d+: error:", regex::escape(&c_name)));
    let clang = toolchain(c.root).join("bin/clang");
    for _ in 0..c.attempts {
        let mut cmd = Command::new(&clang);
        cmd.args(["-emit-llvm", "-S", "-O0", "-std=gnu89"]);
        if c.nostdlibinc {
            cmd.arg("-nostdlibinc");
        }
        cmd.args(["-target", c.arch.clang_target])
            .args(c.arch.defs)
            .args(["-DDBG=1", "-DWINVER=0x502", "-D_WIN32_WINNT=0x502"])
            .args(include_flags(c.root, c.arch.name, &c.clang_include))
            .args(["-ferror-limit=0", "-Wno-everything"])
            .arg(&c_path)
            .arg("-o")
            .arg(&ll_path);
        let out = cmd
            .output()
            .map_err(|e| format!("{}: {e}", clang.display()))?;
        if out.status.success() {
            return read(&ll_path);
        }
        let stderr = String::from_utf8_lossy(&out.stderr);
        let lines: BTreeSet<usize> = stderr
            .split('\n')
            .filter_map(|l| error_line.captures(l))
            .filter_map(|m| m[1].parse().ok())
            .collect();
        if lines.is_empty() {
            let diags: Vec<&str> = stderr
                .split('\n')
                .filter(|l| l.contains(": error:") || l.contains(": fatal error:"))
                .collect();
            let shown: Vec<&str> = if diags.is_empty() {
                stderr.split('\n').collect()
            } else {
                diags
            };
            return Err(format!(
                "unrecoverable clang failure for {} (an error outside the generated file):\n  {}",
                c.arch.name,
                shown
                    .iter()
                    .take(15)
                    .copied()
                    .collect::<Vec<_>>()
                    .join("\n  ")
            ));
        }
        let mut src: Vec<String> = read(&c_path)?.split('\n').map(str::to_owned).collect();
        let mut removed = 0usize;
        for n in lines.iter().rev() {
            if let Some(line) = n.checked_sub(1).and_then(|i| src.get_mut(i)) {
                if (c.blankable)(line) {
                    *line = String::new();
                    removed += 1;
                }
            }
        }
        log.push(format!("  blanked {removed} line(s) clang rejected"));
        fs::write(&c_path, src.join("\n")).map_err(|e| e.to_string())?;
    }
    Err(format!(
        "failed after max clang retries for {}",
        c.arch.name
    ))
}

/// A private scratch directory, removed on drop (std only: codegen builds `--offline`).
struct TempDir(PathBuf);
impl TempDir {
    fn new() -> R<Self> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "vibeos-layout-{}-{nanos}-{seq}",
            std::process::id()
        ));
        fs::create_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(path))
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The newest `lib/clang/*/include` of the in-repo toolchain.
pub(crate) fn clang_include(root: &Path) -> R<String> {
    let mut versions: Vec<PathBuf> = fs::read_dir(toolchain(root).join("lib/clang"))
        .map_err(|e| format!("{}/lib/clang: {e}", toolchain(root).display()))?
        .filter_map(|e| e.ok().map(|e| e.path().join("include")))
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    Ok(versions
        .last()
        .ok_or("no clang builtin include dir under lib/clang/*/include")?
        .to_string_lossy()
        .into_owned())
}

pub(crate) fn ir_values(ir: &str, pattern: &str) -> BTreeMap<String, u64> {
    re(pattern)
        .captures_iter(ir)
        .filter_map(|m| Some((m[1].to_owned(), m[2].parse().ok()?)))
        .collect()
}

/// `size_check_<arch>.rs` (verify_sizes.py).
pub fn size_checks(root: &Path, arch: &Arch, log: &mut Vec<String>) -> R<String> {
    let rs_path = src_dir(root).join(format!("bindgen_{}.rs", arch.name));
    let content = read(&rs_path)?;
    let structs: BTreeSet<String> = re(r"(?m)^pub struct (\w+)")
        .captures_iter(&content)
        .map(|m| m[1].to_owned())
        .filter(|n| !skippable(n))
        .collect();
    let aliases = alias_map(&content, &structs);
    // (Rust path, C expression): bindgen types, then the hand-written list.
    let mut types: Vec<(String, String)> = structs
        .iter()
        .map(|n| {
            (
                format!("super::ddk::{n}"),
                aliases.get(n).cloned().unwrap_or_else(|| n.clone()),
            )
        })
        .collect();
    let rust_names: Vec<String> = structs
        .iter()
        .cloned()
        .chain(HAND_WRITTEN.iter().map(|h| h.0.to_owned()))
        .collect();
    types.extend(
        HAND_WRITTEN
            .iter()
            .map(|(name, c, module)| (format!("super::{module}::{name}"), (*c).to_owned())),
    );
    log.push(format!(
        "  {} bindgen struct types + {} hand-written",
        structs.len(),
        HAND_WRITTEN.len()
    ));

    let mut c = vec![
        "/* Auto-generated by verify_sizes.py */".to_owned(),
        "#define _NTOSKRNL_".into(),
        "#define _NTSYSTEM_".into(),
        "#define _USE_DUMMY_PSEH 1".into(),
        "#define __REACTOS__".into(),
        "#define _INTRIN_H_".into(),
        "#define _INTRIN_X86_H_".into(),
        "#ifndef __int64".into(),
        "#define __int64 long long".into(),
        "#endif".into(),
        // NOT the bindgen wrapper's __wfi()/__yield() stubs: a zero-arg function-like
        // __yield() turns intrin_arm64.h's declaration into a bad macro invocation.
        "#undef FORCEINLINE".into(),
        "#define FORCEINLINE".into(),
        "/* Full ntoskrnl master header (DDK + NDK + internal) */".into(),
        "#include <ntoskrnl.h>".into(),
        "/* ARM3 memory manager internals */".into(),
        "#include \"mm/ARM3/miarm.h\"".into(),
        String::new(),
    ];
    for (i, ((_, expr), name)) in types.iter().zip(&rust_names).enumerate() {
        c.push(format!(
            "volatile unsigned int size_{i} = sizeof({expr}); /* {name} */"
        ));
    }
    c.push(String::new());
    let compile = Compile {
        root,
        arch,
        stem: "sizeof",
        nostdlibinc: false,
        clang_include: toolchain(root)
            .join("lib/clang/19/include")
            .to_string_lossy()
            .into_owned(),
        attempts: 15,
        blankable: |l| l.starts_with("volatile"),
    };
    let ir = compile_to_ir(&compile, &c.join("\n"), log)?;
    let sizes = ir_values(&ir, r"@size_(\d+)\s*=\s*.*?\bi32\s+(\d+)");

    let mut out = vec![
        format!("//! Compile-time struct size assertions for {}.", arch.name),
        "//!".into(),
        "//! Auto-generated by `tools/codegen layout-checks` — do not edit manually.".into(),
        "//! Regenerate: `tools/codegen layout-checks` (needs this tree's build-<arch>)".into(),
        String::new(),
        "#![allow(dead_code)]".into(),
        String::new(),
        "use core::mem::size_of;".into(),
        String::new(),
    ];
    let mut count = 0;
    for (i, (path, _)) in types.iter().enumerate() {
        if let Some(size) = sizes.get(&i.to_string()) {
            out.push(format!(
                "const _: () = assert!(size_of::<{path}>() == {size});"
            ));
            count += 1;
        }
    }
    out.push(String::new());
    log.push(format!("  {count} size assertions"));
    Ok(out.join("\n"))
}

type Field = (String, String, Vec<String>); // name, type, cfgs

fn parse_rust_structs(content: &str) -> BTreeMap<String, Vec<Field>> {
    let start = re(r"^pub struct (\w+)\s*\{");
    let cfg = re(r"^#\[cfg\((.+)\)\]");
    let field = re(r"^\s*pub\s+(\w+)\s*:\s*(.+?)\s*,?\s*$");
    let lines: Vec<&str> = content.split('\n').collect();
    let mut structs = BTreeMap::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(m) = start.captures(lines[i]) else {
            i += 1;
            continue;
        };
        let name = m[1].to_owned();
        let (mut fields, mut pending) = (vec![], vec![]);
        i += 1;
        let mut depth = 1i64;
        while i < lines.len() && depth > 0 {
            let line = lines[i];
            depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
            if depth <= 0 {
                break;
            }
            let stripped = line.trim();
            if let Some(cm) = cfg.captures(stripped) {
                pending.push(cm[1].to_owned());
            } else if stripped.starts_with("#[") {
            } else if let Some(fm) = field.captures(line) {
                fields.push((
                    fm[1].to_owned(),
                    fm[2].to_owned(),
                    std::mem::take(&mut pending),
                ));
            } else if !stripped.is_empty() && !stripped.starts_with("//") {
                pending.clear();
            }
            i += 1;
        }
        structs.insert(name, fields);
    }
    structs
}

/// (C leaf field, Rust offset_of! path, cfgs, is_array), recursing through bindgen anon
/// members; bitfield units and padding are not C fields.
fn collect_fields(
    name: &str,
    structs: &BTreeMap<String, Vec<Field>>,
    prefix: &str,
    cfg_acc: &[String],
    seen: &BTreeSet<String>,
) -> Vec<(String, String, Vec<String>, bool)> {
    if seen.contains(name) {
        return vec![];
    }
    let mut seen = seen.clone();
    seen.insert(name.to_owned());
    let generics = re(r"<.*");
    let mut out = vec![];
    for (fname, ftype, cfgs) in structs.get(name).map(Vec::as_slice).unwrap_or(&[]) {
        let merged: Vec<String> = cfg_acc.iter().chain(cfgs).cloned().collect();
        if fname.starts_with("_bitfield_") {
            continue;
        }
        if fname.starts_with("__bindgen_anon_") || fname.starts_with("__bindgen_padding") {
            let base = generics
                .replace(ftype, "")
                .trim()
                .trim_start_matches('*')
                .replace("mut ", "")
                .replace("const ", "");
            let base = base.split_whitespace().next().unwrap_or("");
            if structs.contains_key(base) {
                out.extend(collect_fields(
                    base,
                    structs,
                    &format!("{prefix}{fname}."),
                    &merged,
                    &seen,
                ));
            }
            continue;
        }
        out.push((
            fname.clone(),
            format!("{prefix}{fname}"),
            merged,
            ftype.trim().starts_with('['),
        ));
    }
    out
}

/// `offset_check_<arch>.rs` (verify_offsets.py).
pub fn offset_checks(root: &Path, arch: &Arch, log: &mut Vec<String>) -> R<String> {
    let rs_path = src_dir(root).join(format!("bindgen_{}.rs", arch.name));
    let content = read(&rs_path)?;
    let bindgen = parse_rust_structs(&content);
    let selected: BTreeSet<String> = bindgen.keys().filter(|n| !skippable(n)).cloned().collect();
    let aliases = alias_map(&content, &selected);
    let mut modules: HashMap<&str, BTreeMap<String, Vec<Field>>> = HashMap::new();
    for (_, _, module) in HAND_WRITTEN {
        if !modules.contains_key(module) {
            let path = src_dir(root).join(format!("{module}.rs"));
            let parsed = if path.exists() {
                parse_rust_structs(&read(&path)?)
            } else {
                BTreeMap::new()
            };
            modules.insert(module, parsed);
        }
    }
    // (C type, Rust type path, fields)
    let mut work = vec![];
    for name in &selected {
        let fields = collect_fields(name, &bindgen, "", &[], &BTreeSet::new());
        if !fields.is_empty() {
            work.push((
                aliases.get(name).cloned().unwrap_or_else(|| name.clone()),
                format!("super::ddk::{name}"),
                fields,
            ));
        }
    }
    for (rust, c, module) in HAND_WRITTEN {
        let fields = collect_fields(rust, &modules[module], "", &[], &BTreeSet::new());
        if !fields.is_empty() {
            work.push(((*c).to_owned(), format!("super::{module}::{rust}"), fields));
        }
    }

    let mut c = [
        "/* Auto-generated by tools/verify_offsets.py */",
        "#define _NTOSKRNL_",
        "#define _NTSYSTEM_",
        "#define _USE_DUMMY_PSEH 1",
        "#define __REACTOS__",
        "#define _INTRIN_H_",
        "#define _INTRIN_X86_H_",
        "#ifndef __int64",
        "#define __int64 long long",
        "#endif",
        "#undef FORCEINLINE",
        "#define FORCEINLINE",
        "#include <ntoskrnl.h>",
        "#include \"mm/ARM3/miarm.h\"",
        "",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut entries = vec![]; // (tag, work index, field index)
    let mut tag = 0usize;
    for (wi, (ct, _, fields)) in work.iter().enumerate() {
        for (fi, (field, _, _, is_array)) in fields.iter().enumerate() {
            c.push(format!(
                "volatile unsigned int off_{tag} = __builtin_offsetof({ct}, {field}); /* {ct}.{field} */"
            ));
            entries.push((tag, wi, fi));
            tag += 1;
            if *is_array {
                c.push(format!(
                    "volatile unsigned int asz_{tag} = (unsigned int)sizeof((({ct}*)0)->{field}); /* {ct}.{field} arrsz */"
                ));
                tag += 1;
            }
        }
    }
    c.push(String::new());
    let clang_include = clang_include(root)?;
    let compile = Compile {
        root,
        arch,
        stem: "offsets",
        nostdlibinc: true,
        clang_include,
        attempts: 20,
        blankable: |l| l.trim_start().starts_with("volatile"),
    };
    let ir = compile_to_ir(&compile, &c.join("\n"), log)?;
    let offsets = ir_values(&ir, r"@off_(\d+)\s*=\s*.*?\bi32\s+(\d+)");

    let mut out = [
        format!(
            "//! Compile-time struct FIELD-OFFSET assertions for {}.",
            arch.name
        ),
        "//!".into(),
        "//! Auto-generated by `tools/codegen layout-checks` — do not edit manually.".into(),
        "//! Complements size_check_<arch>.rs (sizeof) with per-field offsets,".into(),
        "//! catching right-size/wrong-offset layout drift.".into(),
        "//!".into(),
        "//! Regenerate: `tools/codegen layout-checks` (needs this tree's build-<arch>)".into(),
        String::new(),
        "#![allow(dead_code)]".into(),
        String::new(),
        "use core::mem::offset_of;".into(),
        String::new(),
    ]
    .to_vec();
    let (mut structs, mut fields) = (BTreeSet::new(), 0);
    for (tg, wi, fi) in entries {
        let Some(offset) = offsets.get(&tg.to_string()) else {
            continue; // the field does not exist on this arch
        };
        let (ct, rust_type, item_fields) = &work[wi];
        let (field, path, cfgs, _) = &item_fields[fi];
        for cfg in cfgs {
            out.push(format!("#[cfg({cfg})]"));
        }
        out.push(format!(
            "const _: () = assert!(offset_of!({rust_type}, {path}) == {offset}); // {ct}.{field}"
        ));
        fields += 1;
        structs.insert(wi);
    }
    out.push(String::new());
    log.push(format!(
        "  {} structs, {fields} field-offset asserts",
        structs.len()
    ));
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_parsing_keeps_cfgs_and_recurses_into_anon_members() {
        let src = "pub struct _A {\n    #[cfg(target_pointer_width = \"64\")]\n    pub X: u64,\n    pub __bindgen_anon_1: _A__bindgen_ty_1,\n    pub _bitfield_1: u8,\n    pub Arr: [u16; 4usize],\n}\npub struct _A__bindgen_ty_1 {\n    pub Y: *mut u32,\n}\n";
        let s = parse_rust_structs(src);
        let f = collect_fields("_A", &s, "", &[], &BTreeSet::new());
        assert_eq!(
            f,
            vec![
                (
                    "X".to_owned(),
                    "X".to_owned(),
                    vec!["target_pointer_width = \"64\"".to_owned()],
                    false
                ),
                (
                    "Y".to_owned(),
                    "__bindgen_anon_1.Y".to_owned(),
                    vec![],
                    false
                ),
                ("Arr".to_owned(), "Arr".to_owned(), vec![], true),
            ]
        );
    }

    #[test]
    fn aliases_prefer_the_shortest_non_pointer_typedef() {
        let content = "pub type FOO = _FOO;\npub type PFOO = *mut _FOO;\npub type FOOBAR = _FOO;\npub type LPX = *mut _FOO;\n";
        let selected: BTreeSet<String> = ["_FOO".to_owned()].into();
        assert_eq!(alias_map(content, &selected)["_FOO"], "FOO");
    }

    #[test]
    fn bindgen_helpers_are_skipped() {
        assert!(skippable("__BindgenBitfieldUnit"));
        assert!(skippable("_X__bindgen_ty_1"));
        assert!(skippable("_LONGDOUBLE"));
        assert!(!skippable("_KDPC"));
    }
}
