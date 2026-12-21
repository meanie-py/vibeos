//! Detect spec exports whose only implementation is in a C/C++ file flipped out of CMake.
use crate::{Corpus, Rule, SourceFile, SourceSet};
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub struct VerifyLostExports;
const INPUTS: &[SourceSet] = &[
    SourceSet::tree("lost-crates", &["sdk/lib/rust"], &["rs"], &["Cargo.toml"]).with_directories(),
    SourceSet::tree(
        "lost-dll",
        &["dll"],
        &["c", "cpp", "spec", "S", "s", "asm"],
        &["CMakeLists.txt"],
    )
    .with_directories()
    .with_pruning(&[]),
];
static ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^\s*(?:@|\d+)\s+(?:stdcall|cdecl|varargs|thiscall|fastcall)\s+((?:-\S+[ \t]+)*)([A-Za-z_]\w*)[ \t]*\([^)]*\)(?:[ \t]+(\S+))?[ \t]*(?:#.*)?$").unwrap()
});
static BODY_CRATES: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bBODY_CRATES((?:\s+[\w-]+)+)").unwrap());
static COMMENTED: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^\s*#\s*(?:\$\{\w+\}/)?([\w./-]+\.c(?:pp)?)\b").unwrap()
});
static LIVE: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^[^#\n]*?(?:\$\{\w+\}/)?([\w./-]+\.c(?:pp)?)\b").unwrap()
});
static RUST_FN: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"#\[no_mangle\](?:[ \t]*(?://[^\n]*)?\n(?:[ \t]*(?://[^\n]*|#\[[^\n]*\])?\n)*)?[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:unsafe[ \t]+)?(?:extern[ \t]+(?:\"\w+\"|\$\w+)[ \t]+)?fn[ \t]+(\w+)"#).unwrap()
});
// varargs-rust `va_entry!(Name => |a| ..)` defines the C-variadic export `Name` itself (a
// `#[no_mangle]` naked thunk the macro writes), so it is a definition RUST_FN cannot see.
static VA_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^[ \t]*(?:(?:\$crate|varargs_rust)::)?va_entry!\(\s*(\w+)\s*=>").unwrap()
});
static IDENT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\b([A-Za-z_]\w*)\b").unwrap());

fn dead_regions(text: &str) -> Vec<(usize, usize)> {
    let re =
        crate::regexes::cached(r"(?m)^\s*#\s*(if\s+0\b|if\b|ifdef\b|ifndef\b|endif\b)").unwrap();
    let mut out = vec![];
    let mut stack: Vec<isize> = vec![];
    for m in re.captures_iter(text) {
        let x = m.get(1).unwrap();
        let k = x.as_str();
        if k.starts_with("if 0") {
            stack.push(x.start() as isize)
        } else if k.starts_with("if") && !k.starts_with("endif") {
            if !stack.is_empty() {
                stack.push(-1)
            }
        } else if k.starts_with("endif") && !stack.is_empty() {
            let begin = stack.pop().unwrap();
            if stack.is_empty() && begin >= 0 {
                out.push((begin as usize, m.get(0).unwrap().end()))
            }
        }
    }
    out
}
fn defined_live(text: &str, sym: &str) -> bool {
    let pat = format!(
        r"(?m)^(?:[A-Za-z_][^;()\n]*?[\s*])?{}\s*\(",
        regex::escape(sym)
    );
    let Ok(re) = crate::regexes::cached(&pat) else {
        return false;
    };
    let dead = dead_regions(text);
    for m in re.find_iter(text) {
        let mut i = m.end() - 1;
        let mut depth = 0i32;
        let b = text.as_bytes();
        while i < b.len() {
            if b[i] == b'(' {
                depth += 1
            } else if b[i] == b')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            i += 1;
        }
        let rest: String = text.get(i + 1..).unwrap_or("").chars().take(199).collect();
        let rest = rest.trim_start();
        if rest.starts_with('{') && !dead.iter().any(|(a, z)| *a <= m.start() && m.start() <= *z) {
            return true;
        }
    }
    false
}
fn relpath(c: &Corpus, p: &Path) -> String {
    p.strip_prefix(&c.root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}
fn children<'a>(c: &'a Corpus, group: &'a str, p: &Path) -> Vec<&'a SourceFile> {
    c.ordered_sources(group)
        .into_iter()
        .filter(|f| !f.is_directory() && f.path.starts_with(p))
        .collect()
}
static BODY_CRATE_ANY: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bBODY_CRATES?((?:\s+[\w-]+)+)").unwrap());
/// The dll dir crate `<name>-rust` serves, among the same-named dirs holding `<name>.spec`. Two
/// modules can share a basename: odbccp32-rust is dll/win32/odbccp32, while dll/cpl/odbccp32
/// is odbccp32i.cpl with BODY_CRATE odbccp32i-rust. Pairing the crate with the cpl reported
/// the cpl's flipped CPlApplet as an export odbccp32 LOST. A dir whose cmake names
/// `<name>-rust` as a body crate wins; a dir naming only OTHER body crates is never ours.
fn pick_dll_dir<'a>(name: &str, candidates: &[(&'a Path, &str)]) -> Option<&'a Path> {
    let ours = format!("{name}-rust");
    let bodies = |cm: &str| -> Vec<String> {
        BODY_CRATE_ANY
            .captures_iter(cm)
            .flat_map(|m| {
                m[1].split_whitespace()
                    .take_while(|t| t.ends_with("-rust"))
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    candidates
        .iter()
        .find(|(_, cm)| bodies(cm).contains(&ours))
        .or_else(|| candidates.iter().find(|(_, cm)| bodies(cm).is_empty()))
        .map(|(d, _)| *d)
}
fn basename(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn audit(c: &Corpus, name: &str, ddir: &Path, crate_dir: &Path) -> Vec<(String, String)> {
    let files = children(c, "lost-dll", ddir);
    let spec = files.iter().find(|f| {
        f.path
            .file_name()
            .is_some_and(|n| n.to_string_lossy() == format!("{name}.spec"))
    });
    let Some(spec) = spec else { return vec![] };
    let exports: BTreeSet<String> = ENTRY
        .captures_iter(&spec.text)
        .filter_map(|m| {
            // A `-stub` export's body is generated by spec2def, never by a source file:
            // advpack's `-stub DoInfInstallW` shares its name with install.c's static helper,
            // which the C never exported.
            if m[1].split_whitespace().any(|flag| flag == "-stub") {
                return None;
            }
            let f = m.get(3).map_or("", |x| x.as_str());
            if !f.is_empty() && !f.starts_with(['#', '-']) {
                None
            } else {
                Some(m[2].to_owned())
            }
        })
        .collect();
    let mut defined: BTreeSet<String> = BTreeSet::new();
    let mut rust_files = children(c, "lost-crates", &crate_dir.join("src"));
    // A module's bodies can span several crates: shlwapi's C++ tail is shlwapi_shims-rust and
    // shlwapi_autocomp-rust beside shlwapi-rust, all named in the cargo module's BODY_CRATES.
    // Reading only `<name>-rust` reported every export the tail defines as LOST.
    let crates_root = crate_dir.parent().unwrap_or(Path::new(""));
    let mut extra: BTreeSet<String> = BTreeSet::new();
    for cml in files
        .iter()
        .filter(|f| f.path.file_name().is_some_and(|n| n == "CMakeLists.txt"))
    {
        for m in BODY_CRATES.captures_iter(&cml.text) {
            extra.extend(
                m[1].split_whitespace()
                    .take_while(|t| t.ends_with("-rust"))
                    .map(str::to_owned),
            );
        }
    }
    for cr in extra {
        let src = crates_root.join(&cr).join("src");
        if src != crate_dir.join("src") {
            rust_files.extend(children(c, "lost-crates", &src));
        }
    }
    rust_files.sort_by(|a, b| a.path.cmp(&b.path));
    for rf in rust_files {
        if rf.path.extension().is_some_and(|e| e == "rs") {
            defined.extend(RUST_FN.captures_iter(&rf.text).map(|x| x[1].to_owned()));
            defined.extend(VA_ENTRY.captures_iter(&rf.text).map(|x| x[1].to_owned()));
        }
    }
    for af in files.iter().filter(|f| {
        matches!(
            f.path.extension().and_then(|x| x.to_str()),
            Some("S" | "s" | "asm")
        )
    }) {
        defined.extend(IDENT.captures_iter(&af.text).map(|x| x[1].to_owned()));
    }
    let cm = files
        .iter()
        .find(|f| f.path.file_name().is_some_and(|n| n == "CMakeLists.txt"))
        .map_or("", |f| f.text.as_str());
    let comments: BTreeSet<_> = COMMENTED
        .captures_iter(cm)
        .map(|m| {
            Path::new(&m[1])
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let live_names: BTreeSet<_> = cm
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .flat_map(|line| {
            LIVE.captures_iter(line).map(|m| {
                Path::new(&m[1])
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            })
        })
        .collect();
    let flipped_names: BTreeSet<_> = comments.difference(&live_names).cloned().collect();
    let cfiles: Vec<_> = files
        .iter()
        .copied()
        .filter(|f| {
            matches!(
                f.path.extension().and_then(|x| x.to_str()),
                Some("c" | "cpp")
            )
        })
        .collect();
    let flipped: Vec<_> = cfiles
        .iter()
        .filter(|f| flipped_names.contains(&basename(&f.path)))
        .copied()
        .collect();
    let live: Vec<_> = cfiles
        .iter()
        .filter(|f| !flipped_names.contains(&basename(&f.path)))
        .copied()
        .collect();
    let mut out = vec![];
    for sym in exports.difference(&defined) {
        if live.iter().any(|f| defined_live(&f.text, sym)) {
            continue;
        }
        if let Some(f) = flipped.iter().find(|f| defined_live(&f.text, sym)) {
            out.push((
                sym.clone(),
                f.path
                    .strip_prefix(ddir)
                    .unwrap_or(&f.path)
                    .to_string_lossy()
                    .replace('\\', "/"),
            ));
        }
    }
    out
}
impl Rule for VerifyLostExports {
    fn name(&self) -> &'static str {
        "verify_lost_exports"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut crates: BTreeMap<String, PathBuf> = BTreeMap::new();
        for d in c
            .files
            .iter()
            .filter(|f| f.is_directory() && f.path.starts_with("sdk/lib/rust"))
        {
            let n = basename(&d.path);
            if let Some(name) = n.strip_suffix("-rust") {
                crates.insert(name.into(), d.path.clone());
            }
        }
        let dll_dirs: Vec<_> = c
            .ordered_sources("lost-dll")
            .into_iter()
            .filter(|f| f.is_directory())
            .collect();
        let mut out = vec![];
        for (name, crdir) in crates {
            // Every same-named dll dir holding `<name>.spec`, with its CMakeLists text.
            let candidates: Vec<(&Path, &str)> = dll_dirs
                .iter()
                .filter(|d| basename(&d.path) == name)
                .filter(|d| {
                    children(c, "lost-dll", &d.path).iter().any(|f| {
                        f.path
                            .file_name()
                            .is_some_and(|x| x.to_string_lossy() == format!("{name}.spec"))
                    })
                })
                .map(|d| {
                    let cm = children(c, "lost-dll", &d.path)
                        .into_iter()
                        .find(|f| {
                            f.path.parent() == Some(d.path.as_path())
                                && f.path.ends_with("CMakeLists.txt")
                        })
                        .map_or("", |f| f.text.as_str());
                    (d.path.as_path(), cm)
                })
                .collect();
            let Some(dir) = pick_dll_dir(&name, &candidates) else {
                continue;
            };
            for (sym, cf) in audit(c, &name, dir, &crdir) {
                out.push(format!("{name}: LOST export {sym} — implemented in {cf}, which is commented out; no Rust fn"));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(
        spec: &str,
        cmake: &str,
        sources: &[(&str, &str)],
        rust: &[(&str, &str)],
    ) -> (Corpus, PathBuf, PathBuf) {
        let root = PathBuf::from("/fixture");
        let dll = PathBuf::from("dll/win32/m");
        let cr = PathBuf::from("sdk/lib/rust/m-rust");
        let mut fs = vec![
            SourceFile::new(dll.join("m.spec"), spec.into()),
            SourceFile::new(dll.join("CMakeLists.txt"), cmake.into()),
        ];
        fs.extend(
            sources
                .iter()
                .map(|(p, t)| SourceFile::new(dll.join(p), (*t).into())),
        );
        fs.extend(
            rust.iter()
                .map(|(p, t)| SourceFile::new(cr.join("src").join(p), (*t).into())),
        );
        (Corpus::new(root, fs), dll, cr)
    }
    #[test]
    fn a_same_named_dir_serving_another_crate_is_not_ours() {
        let cpl = Path::new("dll/cpl/odbccp32");
        let dll = Path::new("dll/win32/odbccp32");
        let cpl_cm = "# odbccp32.c\nadd_cargo_module(odbccp32i\n    BODY_CRATE odbccp32i-rust)";
        let dll_cm = "# odbccp32.c\nadd_cargo_module(odbccp32\n    BODY_CRATE odbccp32-rust)";
        // Inventory order puts dll/cpl first; the crate still pairs with dll/win32.
        assert_eq!(
            pick_dll_dir("odbccp32", &[(cpl, cpl_cm), (dll, dll_cm)]),
            Some(dll)
        );
        // Only the cpl exists: it serves another crate, so nothing is audited.
        assert_eq!(pick_dll_dir("odbccp32", &[(cpl, cpl_cm)]), None);
        // An unflipped module (no BODY_CRATE yet) is still audited.
        assert_eq!(
            pick_dll_dir("m", &[(dll, "list(APPEND SOURCE m.c)")]),
            Some(dll)
        );
    }
    #[test]
    fn a_body_crate_named_in_cmake_counts() {
        // shlwapi: the C++ tail's exports live in shlwapi_shims-rust, not shlwapi-rust.
        let cm = "list(APPEND SOURCE\n# impl.cpp\n other.c)\nadd_cargo_module(m\n    BODY_CRATES m-rust m_shims-rust\n    KIND win32dll)";
        let corpus = |shim: &str| {
            let dll = PathBuf::from("dll/win32/m");
            Corpus::new(
                PathBuf::from("/fixture"),
                vec![
                    SourceFile::new(dll.join("m.spec"), "@ stdcall Gone()\n".into()),
                    SourceFile::new(dll.join("CMakeLists.txt"), cm.into()),
                    SourceFile::new(dll.join("impl.cpp"), "VOID\nGone(void)\n{\n}\n".into()),
                    SourceFile::new(dll.join("other.c"), "int x;\n".into()),
                    SourceFile::new(
                        "sdk/lib/rust/m-rust/src/lib.rs".into(),
                        "// nothing\n".into(),
                    ),
                    SourceFile::new(
                        "sdk/lib/rust/m_shims-rust/src/m_shims/impl_cpp_h.rs".into(),
                        shim.into(),
                    ),
                ],
            )
        };
        let (d, r) = (
            PathBuf::from("dll/win32/m"),
            PathBuf::from("sdk/lib/rust/m-rust"),
        );
        assert_eq!(
            audit(&corpus("// nothing\n"), "m", &d, &r),
            vec![("Gone".into(), "impl.cpp".into())]
        );
        let shim = "#[no_mangle]\npub unsafe extern \"system\" fn Gone() {}\n";
        assert!(audit(&corpus(shim), "m", &d, &r).is_empty());
        // A C-variadic export defined by varargs-rust's va_entry! is not lost either.
        let thunk = "// int Gone(void * p, ...)\nva_entry!(Gone => |a| -> i32 {\n    0\n});\n";
        assert!(audit(&corpus(thunk), "m", &d, &r).is_empty());
        assert!(!audit(&corpus("// va_entry!(Gone => ..) is a comment\n"), "m", &d, &r).is_empty());
    }
    #[test]
    fn stub_export_sharing_a_static_helpers_name_is_not_lost() {
        let cm = "list(APPEND SOURCE\n# impl.c\n other.c)";
        let (c, d, r) = fixture(
            "@ stdcall -stub -version=0x600+ Gone(ptr)\n",
            cm,
            &[("impl.c", "static HRESULT Gone(const void *p)\n{\n}\n")],
            &[("lib.rs", "// nothing\n")],
        );
        assert!(audit(&c, "m", &d, &r).is_empty());
    }
    #[test]
    fn genuine_drop_and_forwarder() {
        let cm = "list(APPEND SOURCE\n# impl.c\n other.c)";
        let (c, d, r) = fixture(
            "@ stdcall Gone()\n",
            cm,
            &[
                ("impl.c", "VOID\nGone(void)\n{\n}\n"),
                ("other.c", "int x;\n"),
            ],
            &[("lib.rs", "// nothing\n")],
        );
        assert_eq!(
            audit(&c, "m", &d, &r),
            vec![("Gone".into(), "impl.c".into())]
        );
        let (c, d, r) = fixture(
            "@ stdcall Gone() Real\n",
            cm,
            &[("impl.c", "VOID\nGone(void)\n{\n}\n")],
            &[],
        );
        assert!(audit(&c, "m", &d, &r).is_empty());
    }
    #[test]
    fn prototype_call_and_dead_code_are_not_definitions() {
        assert!(!defined_live("VOID\nGone(void);\n", "Gone"));
        assert!(!defined_live("void caller(void)\n{\n Gone();\n}\n", "Gone"));
        assert!(!defined_live(
            "#if 0\nVOID\nGone(void)\n{\n}\n#endif\n",
            "Gone"
        ));
    }
    #[test]
    fn no_mangle_shapes_and_comment_live_cancel() {
        assert!(RUST_FN.is_match("#[no_mangle] pub unsafe extern \"system\" fn Gone() {}"));
        assert!(RUST_FN
            .is_match("#[no_mangle]\n// note\n// note2\npub unsafe extern \"C\" fn Gone() {}"));
        let cm = "# shim.c explains why\nlist(APPEND SOURCE\n# impl.c\n shim.c)";
        let comments: BTreeSet<_> = COMMENTED
            .captures_iter(cm)
            .map(|m| basename(Path::new(&m[1])))
            .collect();
        let lives: BTreeSet<_> = LIVE
            .captures_iter(cm)
            .map(|m| basename(Path::new(&m[1])))
            .collect();
        assert!(comments.difference(&lives).all(|x| x != "shim.c"));
    }
    #[test]
    fn all_original_served_export_controls() {
        let cm = "list(APPEND SOURCE\n# impl.c\n other.c)";
        let cbody = "VOID\nGone(void)\n{\n}\n";
        let served=[
            ("no_mangle_separated",cm,&[("impl.c",cbody)][..],&[("lib.rs","#[no_mangle]\n// note\n// note2\npub unsafe extern \"C\" fn Gone() {}\n")][..]),
            ("live_c", "list(APPEND SOURCE\n# impl.c\n rust_varargs_shim.c)",&[("impl.c",cbody),("rust_varargs_shim.c","void CDECL Gone(int a, ...)\n{\n}\n")][..],&[][..]),
            ("comment_live", "# rust_varargs_shim.c is NOT a translation reverted to C.\nlist(APPEND SOURCE\n# impl.c\n rust_varargs_shim.c)",&[("impl.c",cbody),("rust_varargs_shim.c","void CDECL Gone(int a, ...)\n{\n}\n")][..],&[][..]),
            ("cpp", "list(APPEND SOURCE\n# impl.cpp\n live.cpp)",&[("impl.cpp",cbody),("live.cpp","HRESULT WINAPI Gone(void)\n{\n return 0;\n}\n")][..],&[][..]),
            ("prototype",cm,&[("impl.c","VOID\nGone(void);\n")][..],&[][..]),
            ("dead",cm,&[("impl.c","#if 0\nVOID\nGone(void)\n{\n}\n#endif\n")][..],&[][..]),
            ("call",cm,&[("impl.c",cbody),("other.c","void caller(void)\n{\n Gone();\n}\n")][..],&[][..]),
            ("same_line",cm,&[("impl.c",cbody)][..],&[("lib.rs","#[no_mangle] pub unsafe extern \"system\" fn Gone() {}\n")][..]),
            ("trailing_comment",cm,&[("impl.c",cbody)][..],&[("lib.rs","#[no_mangle] // SHELL32.235\npub unsafe extern \"system\" fn Gone() {}\n")][..]),
        ];
        for (name, cm, sources, rust) in served {
            let (c, d, r) = fixture("@ varargs Gone(long str)\n", cm, sources, rust);
            let got = audit(&c, "m", &d, &r);
            if name == "call" {
                assert_eq!(got.len(), 1, "call control");
            } else {
                assert!(got.is_empty(), "case {name}: {got:?}");
            }
        }
        let (c, d, r) = fixture(
            "@ stdcall Gone()\n",
            cm,
            &[("impl.c", cbody), ("other.c", "int x;\n")],
            &[("lib.rs", "#[no_mangle]\npub static Gone: u32 = 0;\n")],
        );
        assert_eq!(audit(&c, "m", &d, &r).len(), 1);
    }
}
