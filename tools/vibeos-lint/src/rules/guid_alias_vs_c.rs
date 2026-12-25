//! A Rust function naming a GUID that its C twin's TU has `#define`d to ANOTHER GUID.
//!
//! msxml2.idl carries `cpp_quote("#define CLSID_DOMDocument CLSID_DOMDocument2")`. So in
//! msxml3's main.c, which includes msxml2.h, `CLSID_DOMDocument` IS DOMDocument2. factory.c
//! `#undef`s it, so there it is not. The port named `CLSID_DOMDocument` in both, and
//! DOMDocument_version's default answered the wrong class (2026-11-29). The preprocessor did
//! that rename, so the C text the model saw still said `CLSID_DOMDocument`, and nothing but
//! the TU's include set says otherwise.
//!
//! Aliases are `#define X Y` in sdk/include headers, and `cpp_quote("#define X Y")` in IDL
//! (its header is the .idl's stem plus .h), with X and Y both GUID-style names. One is active in
//! a twin when its C file includes the header, directly or through a quoted header in the
//! same directory, and never `#undef`s X. The finding is a Rust function that names X while
//! its twin names X, the alias is active, and the Rust names Y nowhere.
//!
//! A crate can settle an alias for all its TUs with a re-export, `use ...::Y as X` (the
//! generator writes these into prelude.rs with a `// sdk alias` comment); then the Rust X IS Y
//! and the plain case is satisfied. That re-export is wrong, though, for a TU that `#undef`s X:
//! there the C means X's own GUID while the Rust name still means Y. Both directions are
//! flagged.
//! `// nolint: guid-alias (why)` on the function's `fn` line suppresses.
use crate::{twins, Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

pub struct GuidAliasVsC;
impl Rule for GuidAliasVsC {
    fn name(&self) -> &'static str {
        "scan_guid_alias_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] =
            &[SourceSet::tree("guid-alias-headers", &["sdk/include"], &["h", "idl"], &[])];
        SETS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        // alias name -> [(target, header basename)]
        let mut aliases: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for file in corpus.sources("guid-alias-headers") {
            let header = header_name(&file.path);
            for (from, to) in alias_defs(&file.text) {
                aliases.entry(from).or_default().push((to, header.clone()));
            }
        }
        if aliases.is_empty() {
            return Err("no GUID aliases found under sdk/include: the header set did not load".into());
        }
        let index = corpus.c_twins();
        let raw = RawC::new(&corpus.root);
        // crate dir -> (X, Y) for every `use ...::Y as X` in the crate.
        let mut reexports: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for f in corpus.rust_files() {
            if !f.text.contains(" as ") {
                continue;
            }
            let krate = crate_dir(&f.path);
            for (target, alias) in use_aliases(&f.text) {
                if aliases.contains_key(&alias) {
                    reexports.entry(krate.clone()).or_default().push((alias, target));
                }
            }
        }
        let mut out = Vec::new();
        for f in corpus.rust_files() {
            if SKIP.is_match(&f.path.to_string_lossy()) {
                continue;
            }
            if !aliases.keys().any(|a| f.text.contains(a.as_str())) {
                continue;
            }
            let crate_aliases = reexports.get(&crate_dir(&f.path)).cloned().unwrap_or_default();
            out.extend(scan(&f.text, &f.path, index, &aliases, &raw, &crate_aliases).into_iter().map(|x| format!("{}:{x}", f.path.display())));
        }
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
const PREFIX: &str = r"(?:CLSID|IID|DIID|LIBID|GUID|CATID|FMTID|SID|CGID|DBPROPSET|KSDATAFORMAT|KSPROPSETID|MEDIATYPE|MEDIASUBTYPE|FORMAT|PSGUID|BHID|FOLDERID)_\w+";
static HEADER_ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"(?m)^\s*#\s*define\s+({PREFIX})\s+({PREFIX})\s*$")).unwrap()
});
static IDL_ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r#"cpp_quote\s*\(\s*"\s*#\s*define\s+({PREFIX})\s+({PREFIX})\s*"\s*\)"#)).unwrap()
});
static INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^\s*#\s*include\s*([<"])([^>"]+)[>"]"#).unwrap());
/// `use a::b::Y as X;` / `pub use crate::types::Y as X;`
static USE_AS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+[\w:]*?(\w+)\s+as\s+(\w+)\s*;").unwrap());

/// `use a::{Y as X, b::Z as W}`: a braced group's renames. jscript's activscp IIDs were
/// first written this way and read as no re-export at all (2026-12-08).
static USE_GROUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+[\w:]*\{([^}]*)\}\s*;").unwrap()
});
static GROUP_AS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\w:]*?(\w+)\s+as\s+(\w+)").unwrap());

/// Every `(target, alias)` rename a file's `use` items make, single or braced.
fn use_aliases(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = USE_AS
        .captures_iter(text)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect();
    for g in USE_GROUP.captures_iter(text) {
        for c in GROUP_AS.captures_iter(&g[1]) {
            out.push((c[1].to_owned(), c[2].to_owned()));
        }
    }
    out
}

/// `sdk/lib/rust/<crate>`: the crate a Rust file belongs to.
fn crate_dir(path: &Path) -> String {
    let s = path.to_string_lossy();
    match s.find("/src/") {
        Some(i) => s[..i].to_owned(),
        None => s.into_owned(),
    }
}

static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bguid-alias\b").unwrap());

/// The name a TU includes this alias source by: `msxml2.h` for msxml2.h and for msxml2.idl.
fn header_name(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    format!("{stem}.h")
}

fn alias_defs(text: &str) -> Vec<(String, String)> {
    HEADER_ALIAS
        .captures_iter(text)
        .chain(IDL_ALIAS.captures_iter(text))
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .filter(|(a, b)| a != b)
        .collect()
}

/// Raw C sources (the twin index blanks string literals, which is where `#include "x.h"` lives).
struct RawC {
    root: PathBuf,
    cache: Mutex<HashMap<PathBuf, String>>,
}
impl RawC {
    fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), cache: Mutex::new(HashMap::new()) }
    }
    fn text(&self, path: &Path) -> String {
        let mut c = self.cache.lock().unwrap();
        c.entry(path.to_path_buf())
            .or_insert_with(|| {
                std::fs::read_to_string(crate::oracle_root::source_path(&self.root, path))
                    .unwrap_or_default()
            })
            .clone()
    }
    /// Lowercased basenames this C file includes: its own includes, plus those of every quoted
    /// header it includes from its own directory (the module's private/precompiled header).
    fn includes(&self, c_file: &Path) -> Vec<String> {
        let text = self.text(c_file);
        let mut out = Vec::new();
        for c in INCLUDE.captures_iter(&text) {
            let inc = c[2].to_owned();
            out.push(basename(&inc));
            if &c[1] == "\"" {
                if let Some(dir) = c_file.parent() {
                    let local = dir.join(&inc);
                    for d in INCLUDE.captures_iter(&self.text(&local)) {
                        out.push(basename(&d[2]));
                    }
                }
            }
        }
        out
    }
}

fn basename(inc: &str) -> String {
    inc.rsplit(['/', '\\']).next().unwrap_or(inc).to_lowercase()
}

fn word(name: &str) -> Regex {
    Regex::new(&format!(r"\b{}\b", regex::escape(name))).unwrap()
}

fn scan(
    text: &str,
    path: &Path,
    index: &twins::CIndex,
    aliases: &BTreeMap<String, Vec<(String, String)>>,
    raw: &RawC,
    crate_aliases: &[(String, String)],
) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let named: Vec<&String> = aliases.keys().filter(|a| fun.body.contains(a.as_str()) && word(a).is_match(&fun.body)).collect();
        if named.is_empty() {
            continue;
        }
        let twins_here: Vec<_> = index.get(&fun.name).iter().filter(|t| twins::same_module(path, t)).collect();
        let [twin] = twins_here.as_slice() else { continue };
        let c_body = twins::blank_c(&twin.body);
        let c_text = raw.text(&twin.path);
        let includes = raw.includes(&twin.path);
        for x in named {
            if !word(x).is_match(&c_body) {
                continue; // the C does not name it here: not this bug
            }
            let line = text[..fun.body_start].matches('\n').count() + 1;
            let fn_line = (1..=line).rev().find(|&l| lines.get(l - 1).is_some_and(|s| s.contains("fn "))).unwrap_or(line);
            if lines.get(fn_line - 1).is_some_and(|s| NOLINT.is_match(s)) {
                continue;
            }
            let reexported = crate_aliases.iter().find(|(rx, _)| rx == x).map(|(_, ry)| ry);
            if Regex::new(&format!(r"(?m)^\s*#\s*undef\s+{}\b", regex::escape(x))).unwrap().is_match(&c_text) {
                // The TU takes the alias back (msxml3's factory.c), so the C means X's own GUID:
                // wrong only if the crate re-exports X as something else.
                if let Some(ry) = reexported {
                    out.push(format!(
                        "{fn_line}: guid-alias {}: names {x}, which this crate re-exports as {ry}, but its C twin ({}:{}) #undefs {x} and means {x}'s own GUID",
                        fun.name,
                        twin.path.display(),
                        twin.line
                    ));
                }
                continue;
            }
            let active: Vec<&(String, String)> = aliases[x].iter().filter(|(_, h)| includes.contains(h)).collect();
            let Some((y, header)) = active.first() else { continue };
            if word(y).is_match(&fun.body) {
                continue;
            }
            // Settled crate-wide by a re-export to ANY of X's alias targets. activscp's
            // IID_IActiveScriptParse is 32 or 64 by #ifdef _WIN64, which the prelude mirrors with a
            // cfg'd `use`, so any target counts.
            if reexported.is_some_and(|ry| aliases[x].iter().any(|(t, _)| t == ry)) {
                continue;
            }
            out.push(format!(
                "{fn_line}: guid-alias {}: names {x}, but its C twin ({}:{}) includes {header}, whose `#define {x} {y}` makes it {y} there",
                fun.name,
                twin.path.display(),
                twin.line
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(dir: &Path, files: &[(&str, &str)]) {
        for (p, t) in files {
            let full = dir.join(p);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, t).unwrap();
        }
    }

    const MAIN_C: &str = "#include \"msxml_private.h\"\nconst CLSID *DOMDocument_version(MSXML_VERSION v)\n{\n    switch (v)\n    {\n    case MSXML3: return &CLSID_DOMDocument30;\n    default: return &CLSID_DOMDocument;\n    }\n}\n";
    const FACTORY_C: &str = "#include \"msxml_private.h\"\n#undef CLSID_DOMDocument\nstatic BOOL is_domdoc(REFCLSID rclsid)\n{\n    return IsEqualCLSID(rclsid, &CLSID_DOMDocument);\n}\n";
    const PRIVATE_H: &str = "#include <msxml2.h>\n#include <msxml6.h>\n";

    fn run(rust: &str, rust_path: &str) -> Vec<String> {
        run_with(rust, rust_path, &[])
    }

    fn run_with(rust: &str, rust_path: &str, reexports: &[(String, String)]) -> Vec<String> {
        // One dir per call: the tests run in parallel and each deletes its dir at the end.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("guid-alias-{}-{n}", std::process::id()));
        setup(&dir, &[("dll/win32/msxml3/main.c", MAIN_C), ("dll/win32/msxml3/factory.c", FACTORY_C), ("dll/win32/msxml3/msxml_private.h", PRIVATE_H)]);
        let files: Vec<crate::SourceFile> = [("dll/win32/msxml3/main.c", MAIN_C), ("dll/win32/msxml3/factory.c", FACTORY_C)]
            .iter()
            .map(|(p, t)| crate::SourceFile::new(PathBuf::from(p), (*t).into()))
            .collect();
        let index = twins::CIndex::from_files(files.iter());
        let mut aliases = BTreeMap::new();
        for (a, b) in alias_defs("cpp_quote(\"#define CLSID_DOMDocument CLSID_DOMDocument2\")\n") {
            aliases.entry(a).or_insert_with(Vec::new).push((b, "msxml2.h".to_owned()));
        }
        let got = scan(rust, Path::new(rust_path), &index, &aliases, &RawC::new(&dir), reexports);
        let _ = std::fs::remove_dir_all(&dir);
        got
    }

    #[test]
    fn the_aliased_name_in_a_tu_that_includes_the_header_is_flagged() {
        let rust = "pub unsafe extern \"C\" fn DOMDocument_version(v: MSXML_VERSION) -> *const CLSID {\n    match v {\n        MSXML3 => &raw const CLSID_DOMDocument30,\n        _ => &raw const CLSID_DOMDocument,\n    }\n}\n";
        let got = run(rust, "sdk/lib/rust/msxml3-rust/src/msxml3/main.rs");
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("names CLSID_DOMDocument, but") && got[0].contains("makes it CLSID_DOMDocument2"), "{got:?}");
    }

    #[test]
    fn the_target_name_and_an_undef_tu_pass() {
        let fixed = "pub unsafe extern \"C\" fn DOMDocument_version(v: MSXML_VERSION) -> *const CLSID {\n    match v {\n        MSXML3 => &raw const CLSID_DOMDocument30,\n        _ => &raw const CLSID_DOMDocument2,\n    }\n}\n";
        assert!(run(fixed, "sdk/lib/rust/msxml3-rust/src/msxml3/main.rs").is_empty());
        let factory = "unsafe fn is_domdoc(rclsid: REFCLSID) -> BOOL {\n    IsEqualCLSID(rclsid, &raw const CLSID_DOMDocument)\n}\n";
        assert!(run(factory, "sdk/lib/rust/msxml3-rust/src/msxml3/factory.rs").is_empty());
    }

    #[test]
    fn a_crate_reexport_settles_it_unless_the_tu_undefs() {
        let reexport = [("CLSID_DOMDocument".to_owned(), "CLSID_DOMDocument2".to_owned())];
        let main = "pub unsafe extern \"C\" fn DOMDocument_version(v: MSXML_VERSION) -> *const CLSID {\n    &raw const CLSID_DOMDocument\n}\n";
        assert!(run_with(main, "sdk/lib/rust/msxml3-rust/src/msxml3/main.rs", &reexport).is_empty());
        // factory.c #undefs it: a crate-wide re-export would make the Rust mean DOMDocument2 there.
        let factory = "unsafe fn is_domdoc(rclsid: REFCLSID) -> BOOL {\n    IsEqualCLSID(rclsid, &raw const CLSID_DOMDocument)\n}\n";
        let got = run_with(factory, "sdk/lib/rust/msxml3-rust/src/msxml3/factory.rs", &reexport);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("#undefs CLSID_DOMDocument"), "{got:?}");
        assert_eq!(crate_dir(Path::new("sdk/lib/rust/sxs-rust/src/prelude.rs")), "sdk/lib/rust/sxs-rust");
        let c = USE_AS.captures("pub use crate::types::CLSID_DOMDocument2 as CLSID_DOMDocument; // sdk alias").unwrap();
        assert_eq!((&c[1], &c[2]), ("CLSID_DOMDocument2", "CLSID_DOMDocument"));
    }

    #[test]
    fn a_braced_use_group_is_read_too() {
        let t = "#[cfg(target_pointer_width = \"32\")]\npub use crate::types::{\n    IID_IActiveScriptParse32 as IID_IActiveScriptParse,\n    x::IID_IActiveScriptParseProcedure32 as IID_IActiveScriptParseProcedure,\n};\n";
        assert_eq!(
            use_aliases(t),
            vec![
                ("IID_IActiveScriptParse32".to_owned(), "IID_IActiveScriptParse".to_owned()),
                ("IID_IActiveScriptParseProcedure32".to_owned(), "IID_IActiveScriptParseProcedure".to_owned()),
            ]
        );
    }

    #[test]
    fn header_and_idl_aliases_parse() {
        let h = "#define IID_IDirectMusicPort8 IID_IDirectMusicPort\n#define FOO 1\n";
        assert_eq!(alias_defs(h), vec![("IID_IDirectMusicPort8".to_owned(), "IID_IDirectMusicPort".to_owned())]);
        assert_eq!(header_name(Path::new("sdk/include/psdk/msxml2.idl")), "msxml2.h");
    }
}
