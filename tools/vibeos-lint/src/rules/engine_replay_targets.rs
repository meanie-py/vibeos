//! Every cmake target that reactos-link REPLAYS from compile_commands.json must still be one
//! with sources: an `add_library(<t> STATIC|OBJECT|SHARED|MODULE ...)` somewhere in the
//! tree, not an INTERFACE/IMPORTED/ALIAS one. The replays are `engine_lib`'s named arm
//! (`"conutils" => self.replay_target(name, ar)`), any `engine:c:<t>`, and
//! `c_from_compile_db("<t>", &[files])`, whose target must also be defined at all (literally,
//! or by a `${...}_shims`-style template in a cmake function).
//!
//! When a module's last C moves to Rust its library becomes INTERFACE (or goes), and a cell
//! or the generator's ENGINE_LIBS still naming it panics in reactos-link only on an UNCACHED
//! relink: "engine:wine: compile_commands.json has no sources for cmake target wine" and
//! pcix's "no compile_commands.json entry for .../rust_varargs_shim.c in target pcix_shims"
//! (2026-12-21) stayed hidden behind the cell cache for a day. This reads only source, so
//! `check` sees it before any build.
//!
//! Fix: point the cell or the ENGINE_LIBS entry at the library's Rust replacement
//! (`engine:crate:<crate>:...`) or drop it, and drop a retired `engine_lib` arm.
//!
//! Vendored C that a crate replaced (`REPLACED`) still builds, for host tools and as the oracle
//! of its difftest, so nothing above would stop a cell from linking it again: that is refused
//! here too.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

pub struct EngineReplayTargets;

const REACTOS_LINK: &str = "sdk/lib/rust/reactos-link/src/lib.rs";
const CONSTANTS: &str = "tools/vibeos-codegen/src/cells/constants.json";

/// Vendored C libraries no shipped binary may link again, and what to link.
const REPLACED: [(&str, &str); 2] = [
    ("zlib", "libz-rs-sys in the body crate, or `engine:crate:zlib-rust::TRUE` for a module without one"),
    ("zlib_solo", "libz-rs-sys in the body crate"),
];

/// `"a" | "b" => self.replay_target(name, ar),` in `engine_lib`.
static REPLAY_ARM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*((?:"[\w-]+"\s*\|\s*)*"[\w-]+")\s*=>\s*self\.replay_target\(name"#).unwrap()
});
static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([\w-]+)""#).unwrap());
static ENGINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""engine:((?:c:)?[\w.+-]+)""#).unwrap());
static FROM_DB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"c_from_compile_db\(\s*"([\w.+-]+)"\s*,\s*&\[([^\]]*)\]"#).unwrap()
});
static ADD_LIBRARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)\badd_library\s*\(\s*([\w.+-]+)\s+([^)]*)\)").unwrap());
static TEMPLATED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\badd_library\s*\(\s*\$\{\w+\}([\w.+-]*)\s").unwrap());
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)#[^\n]*").unwrap());

/// How the tree defines each library: true if some definition has sources.
#[derive(Default)]
pub(crate) struct Targets(BTreeMap<String, bool>, BTreeSet<String>);

impl Targets {
    pub(crate) fn add_cmake(&mut self, text: &str) {
        let text = COMMENT.replace_all(text, "");
        for m in ADD_LIBRARY.captures_iter(&text) {
            let first = m[2].split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            let sourced = !matches!(first.as_str(), "INTERFACE" | "IMPORTED" | "ALIAS" | "");
            let e = self.0.entry(m[1].to_string()).or_insert(false);
            *e |= sourced;
        }
        // `add_library(${name}_shims ...)` in a function: the literal tail names a family.
        for m in TEMPLATED.captures_iter(&text) {
            self.1.insert(m[1].to_string());
        }
    }
    /// Defined literally, or by a `${...}<suffix>` template whose suffix `target` ends with.
    fn defined(&self, target: &str) -> bool {
        self.0.contains_key(target) || self.1.iter().any(|s| !s.is_empty() && target.ends_with(s.as_str()))
    }
    /// A finding for `target` (named by `who`) if no definition of it has sources. A target
    /// the tree never spells literally (a cmake function makes it) is not judged.
    fn judge(&self, target: &str, who: &str, out: &mut Vec<String>) {
        if self.0.get(target) == Some(&false) {
            out.push(format!(
                "{who}: reactos-link replays cmake target `{target}`, which is INTERFACE-only \
                 (no sources) -- an uncached relink panics; name its Rust replacement \
                 (`engine:crate:<crate>:...`) or drop it"
            ));
        }
    }
}

/// The engine names `engine_lib` replays by name.
pub(crate) fn replay_names(reactos_link: &str) -> BTreeSet<String> {
    REPLAY_ARM
        .captures_iter(reactos_link)
        .flat_map(|m| QUOTED.captures_iter(&m[1]).map(|q| q[1].to_string()).collect::<Vec<_>>())
        .collect()
}

/// Findings for one file that names replayed targets (`who` is how they are reported).
pub(crate) fn check_refs(
    who: &str,
    text: &str,
    names: &BTreeSet<String>,
    targets: &Targets,
    out: &mut Vec<String>,
) {
    for m in ENGINE.captures_iter(text) {
        let e = &m[1];
        if let Some(t) = e.strip_prefix("c:") {
            targets.judge(t, who, out);
            if let Some((_, instead)) = REPLACED.iter().find(|(name, _)| *name == t) {
                out.push(format!("{who}: links the C library `{t}`, which a Rust crate replaced; link {instead}"));
            }
        } else if names.contains(e) {
            targets.judge(e, who, out);
        }
    }
    for m in FROM_DB.captures_iter(text) {
        if !targets.defined(&m[1]) {
            out.push(format!(
                "{who}: c_from_compile_db(\"{}\") names a cmake target no CMakeLists defines -- \
                 an uncached relink panics; drop the call (or the files whose C is gone)",
                &m[1]
            ));
        } else {
            targets.judge(&m[1], who, out);
        }
    }
}

fn cmake_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if name.starts_with('.') || name.starts_with("build-") || name == "target" || name == "node_modules" {
                continue;
            }
            cmake_files(&p, out);
        } else if name == "CMakeLists.txt" || name.ends_with(".cmake") {
            out.push(p);
        }
    }
}

pub(crate) fn findings(root: &Path) -> Result<Vec<String>, String> {
    let read = |rel: &str| {
        std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))
    };
    let names = replay_names(&read(REACTOS_LINK)?);
    if names.is_empty() {
        return Err(format!("{REACTOS_LINK}: found no `=> self.replay_target(name` arm"));
    }
    let mut targets = Targets::default();
    let mut files = vec![];
    cmake_files(root, &mut files);
    for f in &files {
        if let Ok(t) = std::fs::read_to_string(f) {
            targets.add_cmake(&t);
        }
    }
    let mut out = vec![];
    check_refs(CONSTANTS, &read(CONSTANTS)?, &names, &targets, &mut out);
    let dir = root.join("sdk/lib/rust");
    let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(e.path().join("build.rs")) else { continue };
        check_refs(&format!("sdk/lib/rust/{name}/build.rs"), &text, &names, &targets, &mut out);
    }
    // The named arms themselves: a replayed name whose target lost its sources.
    for n in &names {
        targets.judge(n, REACTOS_LINK, &mut out);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

impl Rule for EngineReplayTargets {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "engine_replay_targets"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        findings(&corpus.root)
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = r#"
        match name {
            "wine" | "conutils" => self.replay_target(name, ar),
            "uuid" => self.engine_crate("uuid-rust", &[], true),
            o if o.starts_with("c:") => self.replay_target(&o[2..], ar),
        }"#;

    fn run(cmake: &str, cell: &str) -> Vec<String> {
        let mut t = Targets::default();
        t.add_cmake(cmake);
        let mut out = vec![];
        check_refs("cell", cell, &replay_names(LINK), &t, &mut out);
        out
    }

    #[test]
    fn interface_only_targets_are_flagged_and_sourced_ones_pass() {
        let cmake = "add_library(wine INTERFACE)\nadd_library(conutils ${SOURCE})\n\
                     add_library(evtlib STATIC a.c)\n# add_library(evtlib INTERFACE)\n\
                     add_library(gone INTERFACE)\n";
        assert_eq!(replay_names(LINK).into_iter().collect::<Vec<_>>(), ["conutils", "wine"]);
        let f = run(cmake, r#"&["engine:wine", "engine:conutils", "engine:c:evtlib", "engine:c:gone", "engine:uuid", "engine:c:made_by_a_function"]"#);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f[0].contains("`wine`") && f[1].contains("`gone`"), "{f:?}");
        assert!(run(cmake, r#"&["engine:crate:wine-rust::TRUE", "engine:conutils"]"#).is_empty());
    }

    #[test]
    fn vendored_c_that_a_crate_replaced_stays_out() {
        let cmake = "add_library(zlib STATIC inflate.c)\nadd_library(minizip STATIC zip.c)\n";
        let f = run(cmake, r#"&["body", "engine:c:minizip", "engine:c:zlib"]"#);
        assert!(f.len() == 1 && f[0].contains("engine:crate:zlib-rust"), "{f:?}");
        assert!(run(cmake, r#"&["body", "engine:c:minizip", "engine:crate:zlib-rust::TRUE"]"#).is_empty());
    }

    #[test]
    fn a_compile_db_replay_needs_a_defined_sourced_target() {
        let cmake = "add_library(pcix_shims OBJECT here.c)\nadd_library(old_shims INTERFACE)\n\
                     function(f n)\n  add_library(${n}_dxshims OBJECT x.c)\nendfunction()\n";
        assert!(run(cmake, r#".c_from_compile_db("pcix_shims", &["here.c"])"#).is_empty());
        assert!(run(cmake, r#".c_from_compile_db("d3d_33_dxshims", &["x.c"])"#).is_empty());
        let f = run(cmake, r#".c_from_compile_db("gone_shims", &["drivers/bus/pcix/rust_varargs_shim.c"])"#);
        assert!(f.len() == 1 && f[0].contains("no CMakeLists defines"), "{f:?}");
        assert_eq!(run(cmake, r#".c_from_compile_db("old_shims", &["here.c"])"#).len(), 1);
    }
}
