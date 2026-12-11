//! A Rust resource load naming an ID that the module's C no longer uses.
//!
//! Upstream moves resources between modules: msgina and syssetup gave their banner bitmaps to
//! rosbrand.dll (6ae2d5ab43f, 9ac0265bf4e) and dropped them from their .rc files. Our flipped
//! Rust kept `LoadImageW(hDllInstance, MAKEINTRESOURCEW!(IDI_ROSLOGO), ..)`, which now returns
//! NULL, and the logon dialog drew no banner: no build error, no crash, no smoke signal. The C
//! side's evidence is that its .c/.cpp stopped naming the ID (resource.h may keep the
//! `#define`, as syssetup's does), so that is what this checks: every
//! `MAKEINTRESOURCE[W|A](ID*_..)` in a flipped crate must name an ID that some .c/.cpp of the
//! module it replaces still names. A rename (shell32's IDI_SHELL_DOCUMENT -> IDI_SHELL_FILE)
//! is reported too: follow it, so the next real removal is not hidden among stale names.
//! A crate belongs to the C directories whose CMakeLists.txt names it (`<crate>-rust`).
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub struct ResIdVsC;
const INPUTS: &[SourceSet] = &[
    SourceSet::tree("res-id-rust", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", "tests", "examples", "benches"]),
    SourceSet::tree("res-id-c", &["base", "dll", "win32ss", "modules"], &["c", "cpp"], &["CMakeLists.txt"])
        .with_pruning(&["target", "build-*", ".git"]),
];
static CRATE_REF: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\b([A-Za-z0-9_.]+(?:-[A-Za-z0-9_.]+)*-rust)\b").unwrap());
static RES_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"MAKEINTRESOURCE[WA]?!?\s*\(\s*(ID[A-Z]*_\w+)\s*\)").unwrap()
});
// `LoadIconW(NULL, MAKEINTRESOURCEW(32512))`: a NULL instance names a SYSTEM resource
// (IDI_APPLICATION, IDC_ARROW), which no module's C needs to mention.
static NULL_INSTANCE: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?:null_mut\(\)|null\(\)|\b0)\s*(?:as\s+\w+\s*)?,\s*$").unwrap()
});
static ID_WORD: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"\bID[A-Z]*_\w+").unwrap());

impl Rule for ResIdVsC {
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn name(&self) -> &'static str {
        "scan_res_id_vs_c"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let c: Vec<(PathBuf, &str)> =
            corpus.sources("res-id-c").map(|f| (rel(&f.path), f.text.as_str())).collect();
        let rust: Vec<(PathBuf, &str)> =
            corpus.sources("res-id-rust").map(|f| (rel(&f.path), f.text.as_str())).collect();
        Ok(scan(&c, &rust))
    }
}
fn rel(path: &Path) -> PathBuf {
    path.strip_prefix(".").unwrap_or(path).to_path_buf()
}
/// `c`: CMakeLists.txt and .c/.cpp under the C roots; `rust`: .rs under sdk/lib/rust.
pub fn scan(c: &[(PathBuf, &str)], rust: &[(PathBuf, &str)]) -> Vec<String> {
    let mut dirs: BTreeMap<String, BTreeSet<PathBuf>> = BTreeMap::new();
    for (path, text) in c.iter().filter(|(p, _)| p.file_name().is_some_and(|n| n == "CMakeLists.txt")) {
        let dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
        for m in CRATE_REF.captures_iter(text) {
            dirs.entry(m[1].to_string()).or_default().insert(dir.clone());
        }
    }
    let mapped: HashSet<&PathBuf> = dirs.values().flatten().collect();
    let mut words: BTreeMap<&Path, HashSet<&str>> = BTreeMap::new();
    for (path, text) in c.iter().filter(|(p, _)| p.extension().is_some_and(|e| e == "c" || e == "cpp")) {
        for dir in path.ancestors().skip(1) {
            if mapped.contains(&dir.to_path_buf()) {
                words.entry(dir).or_default().extend(ID_WORD.find_iter(text).map(|m| m.as_str()));
            }
        }
    }
    let mut out = Vec::new();
    for (path, text) in rust {
        let mut parts = path.strip_prefix("sdk/lib/rust").ok().into_iter().flat_map(|p| p.components());
        let Some(krate) = parts.next().map(|c| c.as_os_str().to_string_lossy().into_owned()) else {
            continue;
        };
        let Some(c_dirs) = dirs.get(&krate) else { continue };
        let known = |id: &str| c_dirs.iter().any(|d| words.get(d.as_path()).is_some_and(|w| w.contains(id)));
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || line.contains("nolint: res-id-vs-c") {
                continue;
            }
            for m in RES_LOAD.captures_iter(line) {
                if NULL_INSTANCE.is_match(&line[..m.get(0).unwrap().start()]) {
                    continue;
                }
                if !known(&m[1]) {
                    let at: Vec<_> = c_dirs.iter().map(|d| d.display().to_string()).collect();
                    out.push(format!(
                        "{}:{}: [RES_ID_NOT_IN_C] MAKEINTRESOURCE({}): no .c/.cpp of {} names this id any more -- upstream moved or renamed the resource; port that change",
                        path.display(), n + 1, &m[1], at.join(" ")
                    ));
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }
    #[test]
    fn flags_ids_the_c_dropped_and_keeps_the_rest() {
        let cmake = "# gui.c  # replaced by Rust (msgina-rust)\n";
        let gui = "LoadImageW(h, MAKEINTRESOURCEW(IDB_BRAND_BANNER), ..); SetDlgItemText(h, IDC_LOGON_USERNAME, x);";
        let c = vec![(p("dll/win32/msgina/CMakeLists.txt"), cmake), (p("dll/win32/msgina/gui.c"), gui)];
        let rs = "a = LoadImageW(h, MAKEINTRESOURCEW!(IDI_ROSLOGO), ..);\n\
                  // LoadImageW(h, MAKEINTRESOURCEW!(IDI_BAR), ..);\n\
                  b = LoadImageW(h, MAKEINTRESOURCEW!(IDB_BRAND_BANNER), ..);\n\
                  c = LoadImageW(h, MAKEINTRESOURCEW!(IDI_OLD), ..); // nolint: res-id-vs-c (test)\n";
        let rs = format!("{rs}ret = LoadIconW(core::ptr::null_mut(), MAKEINTRESOURCEW(IDI_APPLICATION_ID));\n");
        let rs = rs.as_str();
        let other = "x = MAKEINTRESOURCEW!(IDI_ROSLOGO);"; // a crate no CMakeLists names
        let rust = vec![(p("sdk/lib/rust/msgina-rust/src/gui.rs"), rs), (p("sdk/lib/rust/other-rust/src/a.rs"), other)];
        let hits = scan(&c, &rust);
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].starts_with("sdk/lib/rust/msgina-rust/src/gui.rs:1: [RES_ID_NOT_IN_C] MAKEINTRESOURCE(IDI_ROSLOGO)"));
    }
    #[test]
    fn a_c_file_in_a_subdirectory_counts_for_its_module() {
        let c = vec![
            (p("dll/win32/shell32/CMakeLists.txt"), "shell32-rust"),
            (p("dll/win32/shell32/shelldesktop/x.cpp"), "MAKEINTRESOURCEW(IDI_SHELL_FILE)"),
        ];
        let rust = vec![(p("sdk/lib/rust/shell32-rust/src/a.rs"), "MAKEINTRESOURCEW(IDI_SHELL_FILE)")];
        assert!(scan(&c, &rust).is_empty());
    }
}
