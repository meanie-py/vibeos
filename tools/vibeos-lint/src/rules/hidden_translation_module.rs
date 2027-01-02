//! hidden_translation_module: a commented-out `mod X;` whose `X.rs` still exists.
//!
//! Commenting out `pub mod X;` is how a translation gets hidden from the build so a smoke goes
//! green while the C version runs instead. That hides the bug from the smoke harness, which is
//! the diagnostic tool, and leaves the file dead on disk with nothing saying so. Either fix
//! the module and re-enable it, delete it if nothing uses it (AGENTS.md says how), or say why
//! it is off with `// nolint(hidden_translation_module): <reason>` on the same line.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub struct HiddenTranslationModule;

const INPUTS: &[SourceSet] =
    &[
        SourceSet::tree("hidden-translation-rust", &["sdk/lib/rust"], &["rs"], &[])
            .with_pruning(&["target", ".responses"]),
    ];

static COMMENTED_MOD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*//+\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;",
    )
    .unwrap()
});

/// Findings for one file. `exists` answers whether a repo-relative path is a file.
pub fn findings(path: &Path, text: &str, exists: &dyn Fn(&Path) -> bool) -> Vec<String> {
    let Some(dir) = path.parent() else {
        return vec![];
    };
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let base = if matches!(stem, "lib" | "main" | "mod") {
        dir.to_path_buf()
    } else {
        dir.join(stem)
    };
    text.lines()
        .filter(|l| !l.contains("nolint(hidden_translation_module)"))
        .filter_map(|l| COMMENTED_MOD.captures(l))
        .filter_map(|c| {
            let name = &c[1];
            let file = base.join(format!("{name}.rs"));
            let nested = base.join(name).join("mod.rs");
            let found = if exists(&file) { file } else if exists(&nested) { nested } else { return None };
            Some(format!(
                "{}: `mod {name};` is commented out while {} exists (re-enable and fix it, or say why with nolint)",
                path.display(),
                found.display()
            ))
        })
        .collect()
}

impl Rule for HiddenTranslationModule {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "hidden_translation_module"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let root = c.root.clone();
        let exists = move |p: &Path| root.join(p).is_file();
        let mut out: Vec<String> = c
            .sources("hidden-translation-rust")
            .flat_map(|f| findings(&f.path, &f.text, &exists))
            .collect();
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(path: &str, text: &str, files: &[&str]) -> Vec<String> {
        let files: Vec<String> = files.iter().map(|s| s.to_string()).collect();
        findings(Path::new(path), text, &|p: &Path| {
            files.iter().any(|f| Path::new(f) == p)
        })
    }

    #[test]
    fn flags_a_commented_mod_whose_file_exists() {
        let hits = run(
            "c/src/lib.rs",
            "pub mod a;\n// pub mod b;\n//mod c;\n",
            &["c/src/b.rs", "c/src/c/mod.rs"],
        );
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert!(hits[0].contains("c/src/b.rs"));
        assert!(hits[1].contains("c/src/c/mod.rs"));
    }

    #[test]
    fn ignores_missing_files_nolint_and_live_mods() {
        assert!(run(
            "c/src/lib.rs",
            "// pub mod gone;\npub mod b;\n",
            &["c/src/b.rs"]
        )
        .is_empty());
        let nolint = "// pub mod b; // nolint(hidden_translation_module): superseded by b2\n";
        assert!(run("c/src/lib.rs", nolint, &["c/src/b.rs"]).is_empty());
    }

    #[test]
    fn a_child_module_resolves_beside_its_own_stem() {
        let hits = run(
            "c/src/ke.rs",
            "// pub(crate) mod timer;\n",
            &["c/src/ke/timer.rs"],
        );
        assert_eq!(hits.len(), 1, "{hits:?}");
    }
}
