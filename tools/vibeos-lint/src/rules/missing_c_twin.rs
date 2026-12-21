//! A flipped TU (a row of `tools/cohab-registry.json`) whose C is neither in the repo nor
//! under `VIBEOS_C_ORACLE_ROOT`. About 42 rules compare translated Rust with that C, and a
//! missing file used to be skipped: they passed with nothing to check. This makes the gap
//! itself the finding, so deleting flipped C cannot turn them off unseen.
//!
//! Fix: point `VIBEOS_C_ORACLE_ROOT` at a tree holding the baseline C, exported from git
//! (`tools/codegen upstream oracle`, which will make one, is planned and not built). The baseline
//! is the rows that had no C when the rule landed: generated files and registry guesses.
use crate::oracle_root::{flipped, from_env, ENV};
use crate::{Corpus, Rule};
use std::path::{Path, PathBuf};

pub struct MissingCTwin;

fn findings(root: &Path, oracle: Option<&Path>, rows: &[(PathBuf, String)]) -> Vec<String> {
    rows.iter()
        .filter(|(c, _)| {
            !root.join(c).is_file() && !oracle.is_some_and(|o| o.join(c).is_file())
        })
        .map(|(c, krate)| {
            format!(
                "{}: flipped to {krate}, but its C twin is neither in the repo nor under \
                 {ENV}, so the C-comparison rules have nothing to check it against",
                c.display()
            )
        })
        .collect()
}

impl Rule for MissingCTwin {
    fn name(&self) -> &'static str {
        "scan_missing_c_twin"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        Ok(findings(&c.root, from_env()?.as_deref(), &flipped(&c.root)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_twin_in_neither_tree_is_the_finding() {
        let temp =
            std::env::temp_dir().join(format!("missing-c-twin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let (repo, oracle) = (temp.join("repo"), temp.join("oracle"));
        for (root, name) in [(&repo, "in_repo.c"), (&oracle, "in_oracle.c")] {
            std::fs::create_dir_all(root.join("dll/x")).unwrap();
            std::fs::write(root.join("dll/x").join(name), "").unwrap();
        }
        let rows: Vec<_> = ["in_oracle.c", "in_repo.c", "nowhere.c"]
            .map(|n| (Path::new("dll/x").join(n), "x-rust".to_owned()))
            .into();
        let with = findings(&repo, Some(&oracle), &rows);
        assert_eq!(with.len(), 1, "{with:?}");
        assert!(with[0].starts_with("dll/x/nowhere.c: flipped to x-rust"));
        assert_eq!(findings(&repo, None, &rows).len(), 2);
        std::fs::remove_dir_all(&temp).unwrap();
    }
}
