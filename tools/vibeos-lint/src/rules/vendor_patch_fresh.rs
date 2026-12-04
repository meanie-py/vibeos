//! A vendored tree's `patch:` (vendor.yaml) must still describe the tree.
//!
//! The patch is our delta from pristine upstream, and pristine is not checked in, so the
//! full round trip (pristine + patch == tree) needs a download. Half of it does not: every
//! `+` side of the patch must still be in the tree, so reverse-applying it must succeed.
//! An edit inside a patched region that never regenerated the patch fails that, which is
//! what happened twice in a day: an upstream ReactOS merge (f10c6e53844) brought
//! upstream's `autofit/afmodule.c` edit into vendor/freetype, and a msvcrt-homebrew merge
//! moved a `__REACTOS__` region in `raster/ftraster.c`, neither touching freetype.patch.
//!
//! The patch is applied from the directory its own header names (`Apply from <dir> with:`),
//! the instruction a human re-deriving it follows, else from the tree's path. A header
//! naming a directory that no longer exists is a finding too: the tree moved and the
//! patch's instructions did not.
use crate::{Corpus, Rule};
use serde_json::Value;
use std::{path::Path, process::Command};

pub struct VendorPatchFresh;

/// `Apply from <dir> with:` in the patch's comment header, without its trailing slash.
pub(crate) fn apply_root(patch: &str) -> Option<String> {
    patch
        .lines()
        .take_while(|l| l.starts_with('#') || l.trim().is_empty())
        .find_map(|l| {
            let rest = l.split("Apply from ").nth(1)?;
            let dir = rest.split_whitespace().next()?;
            Some(dir.trim_end_matches('/').to_owned())
        })
}

/// The files whose hunks no longer reverse-apply, from `git apply`'s complaints.
fn failing_files(stderr: &str) -> Vec<String> {
    let mut out: Vec<String> = stderr
        .lines()
        .filter_map(|l| {
            let l = l.strip_prefix("error: ")?;
            let (file, why) = l.rsplit_once(": ")?;
            (why == "patch does not apply" || why == "No such file or directory")
                .then(|| format!("{file} ({why})"))
        })
        .collect();
    out.dedup();
    out
}

pub(crate) fn check(root: &Path, tree: &str, patch_rel: &str) -> Result<Vec<String>, String> {
    // Only the comment header is read; vendored sources are not all UTF-8 (libtirpc).
    let bytes = std::fs::read(root.join(patch_rel)).map_err(|e| format!("{patch_rel}: {e}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let dir = apply_root(&text).unwrap_or_else(|| tree.trim_end_matches('/').to_owned());
    if !root.join(&dir).is_dir() {
        return Ok(vec![format!(
            "{patch_rel}: its header says `Apply from {dir}/`, which does not exist — the tree \
             moved and the patch's instructions did not (vendor.yaml path: {tree})"
        )]);
    }
    let out = Command::new("git")
        .current_dir(root)
        .args(["apply", "-R", "--check", "-p1"])
        .arg(format!("--directory={dir}"))
        .arg(patch_rel)
        .output()
        .map_err(|e| format!("git apply: {e}"))?;
    if out.status.success() {
        return Ok(vec![]);
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let files = failing_files(&stderr);
    if files.is_empty() {
        return Err(format!(
            "git apply -R --check {patch_rel} failed without naming a file: {}",
            stderr.trim()
        ));
    }
    Ok(files
        .into_iter()
        .map(|f| {
            format!(
                "{patch_rel}: no longer describes {f} — the tree was edited without \
                 regenerating the patch (fix: regenerate it against the pristine upstream its \
                 header names)"
            )
        })
        .collect())
}

impl Rule for VendorPatchFresh {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "vendor_patch_fresh"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let text = std::fs::read_to_string(c.root.join("vendor.yaml"))
            .map_err(|e| format!("vendor.yaml: {e}"))?;
        let registry = crate::yaml::parse(&text)?;
        let mut out = Vec::new();
        for tree in registry["trees"].as_array().into_iter().flatten() {
            let (Some(path), Some(patch)) = (
                tree["path"].as_str(),
                tree.get("patch").and_then(Value::as_str),
            ) else {
                continue;
            };
            out.extend(check(&c.root, path, patch)?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(std::path::PathBuf);
    impl Dir {
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn tree(patch: &str, file: &str) -> Dir {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = Dir(std::env::temp_dir().join(format!(
            "vendor-patch-fresh-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        )));
        std::fs::create_dir_all(d.path().join("vendor/lib")).unwrap();
        std::fs::write(d.path().join("vendor/lib/a.c"), file).unwrap();
        std::fs::create_dir_all(d.path().join("vendor-patches")).unwrap();
        std::fs::write(d.path().join("vendor-patches/lib.patch"), patch).unwrap();
        d
    }
    const PATCH: &str = "# lib — our delta.\n# Apply from vendor/lib/ with: patch -p1 < x\n\
        --- a/a.c\n+++ b/a.c\n@@ -1,3 +1,3 @@\n one\n-two\n+TWO /* __REACTOS__ */\n three\n";

    #[test]
    fn a_tree_still_carrying_the_patch_is_fresh() {
        let d = tree(PATCH, "one\nTWO /* __REACTOS__ */\nthree\n");
        assert_eq!(
            check(d.path(), "vendor/lib", "vendor-patches/lib.patch").unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_edit_inside_a_patched_region_is_stale() {
        let d = tree(PATCH, "one\nthree\nTWO /* __REACTOS__ */\n");
        let f = check(d.path(), "vendor/lib", "vendor-patches/lib.patch").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(
            f[0].contains("vendor/lib/a.c (patch does not apply)")
                && !f[0].contains("vendor/lib/vendor/lib"),
            "{f:?}"
        );
    }

    #[test]
    fn a_header_naming_a_moved_directory_is_stale() {
        let moved = PATCH.replace("vendor/lib/", "sdk/lib/3rdparty/lib/");
        let d = tree(&moved, "one\nTWO /* __REACTOS__ */\nthree\n");
        let f = check(d.path(), "vendor/lib", "vendor-patches/lib.patch").unwrap();
        assert!(
            f[0].contains("sdk/lib/3rdparty/lib/") && f[0].contains("does not exist"),
            "{f:?}"
        );
    }

    #[test]
    fn the_header_root_wins_over_the_tree_path() {
        assert_eq!(apply_root(PATCH).as_deref(), Some("vendor/lib"));
        assert_eq!(
            apply_root("--- a/x\n+++ b/x\n# Apply from nowhere/ with\n"),
            None
        );
    }
}
