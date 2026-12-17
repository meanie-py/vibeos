//! A cargo cell whose module has a `.spec` must link through it (`.spec2def(..)`): the
//! generated `.def` names every export, so an export the body lost is an `undefined symbol`
//! at link instead of a DLL that loads and then fails `GetProcAddress` at runtime. That is
//! how win32u's flip losing sys-stubs.S (all 681 NtGdi*/NtUser* stubs) stopped at link
//! (2026-12-12). A cell that links without its spec has no such check, so a new one is a
//! finding.
//!
//! A cell whose exports come another way names its reason in EXEMPT, with the measured
//! export count, so a reader can re-check it. A spec with no export lines (mshtml.tlb) has
//! nothing to enforce. A spec is the module's only when its stem is the module's output
//! stem (setuplib_probe.exe sits beside setuplib.spec and is not setuplib).
//!
//! Fix: add `.spec2def("<dir>/<name>.spec", "<output>")` to the cell (`tools/codegen
//! cargo-cell --convert <target>` writes it). Baseline EMPTY.
use crate::{Corpus, Rule};
use regex::Regex;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

pub struct CellSpecEnforced;

static ADD_CARGO_MODULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*add_cargo_module\s*\(\s*([\w.+-]+)\s+([\w.+-]+)\s+([\w.+-]+)").unwrap()
});

/// (cell, why its exports are checked without spec2def).
const EXEMPT: &[(&str, &str)] = &[(
    "libxslt-cargo",
    "vendored libxslt exports through XSLTPUBFUN dllexport; 242 exports == 242 spec lines \
     (amd64/arm64, 2026-12-12)",
)];

fn spec_exports(text: &str) -> usize {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with(';'))
        .count()
}

pub(crate) fn findings(root: &Path, cmake_files: &[String]) -> Vec<String> {
    let mut out = vec![];
    for rel in cmake_files {
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        let dir = Path::new(rel).parent().unwrap_or(Path::new(""));
        for m in ADD_CARGO_MODULE.captures_iter(&text) {
            let (cell, output) = (&m[2], &m[3]);
            if EXEMPT.iter().any(|(c, _)| *c == cell) {
                continue;
            }
            let build_rs = root.join("sdk/lib/rust").join(cell).join("build.rs");
            let Ok(build) = std::fs::read_to_string(&build_rs) else {
                continue;
            };
            let stem = output.rsplit_once('.').map_or(output, |(s, _)| s);
            let spec = dir.join(format!("{stem}.spec"));
            let Ok(spec_text) = std::fs::read_to_string(root.join(&spec)) else {
                continue;
            };
            if spec_exports(&spec_text) == 0 || build.contains(".spec2def(") {
                continue;
            }
            out.push(format!(
                "sdk/lib/rust/{cell}/build.rs: links {output} without {} -- its exports go \
                 unchecked at link; add `.spec2def(\"{}\", \"{output}\")`",
                spec.display(),
                spec.display()
            ));
        }
    }
    out.sort();
    out
}

impl Rule for CellSpecEnforced {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "cell_spec_enforced"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let ls = Command::new("git")
            .args(["ls-files", "*CMakeLists.txt", "*.cmake"])
            .current_dir(&corpus.root)
            .output()
            .map_err(|e| format!("git ls-files: {e}"))?;
        if !ls.status.success() {
            return Err(format!(
                "git ls-files failed: {}",
                String::from_utf8_lossy(&ls.stderr)
            ));
        }
        let files: Vec<String> = String::from_utf8_lossy(&ls.stdout)
            .lines()
            .map(String::from)
            .collect();
        Ok(findings(&corpus.root, &files))
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vibeos_codegen::resources::TempDir;

    #[test]
    fn a_cell_linking_without_its_spec_is_a_finding() {
        let t = TempDir::new().unwrap();
        let w = |p: &str, s: &str| {
            let p = t.path().join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        w("m/CMakeLists.txt", "add_cargo_module(m m-cargo m.dll\n  KIND win32dll)\nadd_cargo_module(p p-cargo p.exe)\n");
        w("m/m.spec", "@ stdcall F(long)\n");
        w("m/p.spec", "");
        w("sdk/lib/rust/m-cargo/build.rs", "Linker::new(t).link()");
        w("sdk/lib/rust/p-cargo/build.rs", "Linker::new(t).link()");
        let got = findings(t.path(), &["m/CMakeLists.txt".into()]);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("m-cargo") && got[0].contains("m/m.spec"));
        w(
            "sdk/lib/rust/m-cargo/build.rs",
            "Linker::new(t).spec2def(\"m/m.spec\", \"m.dll\").link()",
        );
        assert!(findings(t.path(), &["m/CMakeLists.txt".into()]).is_empty());
    }

    #[test]
    fn a_spec_that_is_not_the_modules_own_is_ignored() {
        // setuplib_probe.exe beside setuplib.spec.
        let t = TempDir::new().unwrap();
        std::fs::create_dir_all(t.path().join("s")).unwrap();
        std::fs::write(t.path().join("s/CMakeLists.txt"), "add_cargo_module(setuplib_probe sp-cargo setuplib_probe.exe)\n").unwrap();
        std::fs::write(t.path().join("s/setuplib.spec"), "@ stdcall F()\n").unwrap();
        std::fs::create_dir_all(t.path().join("sdk/lib/rust/sp-cargo")).unwrap();
        std::fs::write(t.path().join("sdk/lib/rust/sp-cargo/build.rs"), "").unwrap();
        assert!(findings(t.path(), &["s/CMakeLists.txt".into()]).is_empty());
    }
}
