//! An unchecked downcast to a cppapp class whose `dynamic_cast` the generator renders.
//!
//! cppapp renders `X__dynamic_cast(p)` -- a vptr test, exact because nothing derives from
//! `X` -- for every class some C++ body `dynamic_cast`s to. A translation that writes the
//! cast as `p as *mut X` instead compiles, and drops the null C++ returns for an object of
//! another type: devmgr's Enable/Update/UninstallSelectedDevice cast `GetSelectedNode()`
//! that way, so a selected CLASS row was disabled as if it were a device. Once the helper
//! exists, every downcast to `X` in the crate goes through it (a cast already guarded by a
//! node-type test passes through it unchanged, and an identity cast needs no `as` at all).
//!
//! The facts are all in the crate: `cpp_classes.rs` names the helpers, and the modules
//! beside it hold the casts.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

pub struct CppUncheckedDowncast;
const INPUTS: &[SourceSet] =
    &[SourceSet::tree("cpp-unchecked-downcast", &["sdk/lib/rust"], &["rs"], &[]).with_inputs()];

fn helper_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| crate::regexes::cached(r"(?m)^pub unsafe fn (\w+)__dynamic_cast\(").unwrap())
}
fn cast_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| crate::regexes::cached(r"\bas\s+\*(?:mut|const)\s+(\w+)\b").unwrap())
}

/// The classes `cpp_classes.rs` renders a `__dynamic_cast` for.
pub fn helpers(cpp_classes: &str) -> BTreeSet<String> {
    helper_re()
        .captures_iter(cpp_classes)
        .map(|c| c[1].to_string())
        .collect()
}

/// Every finding in one module beside a `cpp_classes.rs` naming `classes`, as `(line, msg)`.
pub fn scan_code(text: &str, classes: &BTreeSet<String>) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        if line.contains("nolint: cpp_unchecked_downcast") {
            continue;
        }
        for c in cast_re().captures_iter(code) {
            let cls = &c[1];
            if classes.contains(cls) {
                out.push((
                    i + 1,
                    format!(
                        "`as *mut {cls}`: a downcast that skips C++'s dynamic_cast check -- \
                         use `{cls}__dynamic_cast(p)` (null for an object of another type)"
                    ),
                ));
            }
        }
    }
    out
}

impl Rule for CppUncheckedDowncast {
    fn name(&self) -> &'static str {
        "scan_cpp_unchecked_downcast"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let files: Vec<_> = corpus
            .sources("cpp-unchecked-downcast")
            .filter(|f| !f.path.to_string_lossy().contains("/target/"))
            .collect();
        let mut by_dir: BTreeMap<&Path, BTreeSet<String>> = BTreeMap::new();
        for f in &files {
            if f.path.file_name().is_some_and(|n| n == "cpp_classes.rs") {
                let h = helpers(&f.text);
                if !h.is_empty() {
                    by_dir.insert(f.path.parent().unwrap_or(Path::new("")), h);
                }
            }
        }
        let mut findings = Vec::new();
        let mut sorted: Vec<_> = files
            .iter()
            .filter(|f| f.path.file_name().is_some_and(|n| n != "cpp_classes.rs"))
            .collect();
        sorted.sort_by(|a, b| a.path.cmp(&b.path));
        for f in sorted {
            let Some(classes) = by_dir.get(f.path.parent().unwrap_or(Path::new(""))) else {
                continue;
            };
            for (line, msg) in scan_code(&f.text, classes) {
                findings.push(format!("{}:{}: {msg}", f.path.display(), line));
            }
        }
        Ok(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const CLASSES: &str = "\
pub unsafe fn CDeviceNode__dynamic_cast(p: *mut CNode) -> *mut CDeviceNode {
    core::ptr::null_mut()
}
";

    #[test]
    fn fires_on_the_shape_that_shipped() {
        // devmgr's EnableSelectedDevice: `dynamic_cast<CDeviceNode *>(GetSelectedNode())`.
        let text = "        let Node: *mut CDeviceNode = (*this_).GetSelectedNode() as *mut CDeviceNode;\n";
        let f = scan_code(text, &helpers(CLASSES));
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 1);
        assert!(f[0].1.contains("CDeviceNode__dynamic_cast"));
    }

    #[test]
    fn the_helper_other_classes_comments_and_nolint_are_clean() {
        let classes = helpers(CLASSES);
        for text in [
            "let n = CDeviceNode__dynamic_cast((*this_).GetSelectedNode());",
            "let c = Node as *mut CClassNode;", // no helper for CClassNode in this crate
            "// was: GetSelectedNode() as *mut CDeviceNode",
            "let d = Node as *mut CDeviceNode; // nolint: cpp_unchecked_downcast (type checked above)",
            "let x = p as *mut CDeviceNodeList;",
        ] {
            assert!(scan_code(text, &classes).is_empty(), "{text}");
        }
    }

    #[test]
    fn run_scopes_each_crate_to_its_own_helpers() {
        let corpus = Corpus::new(
            PathBuf::from("/repo"),
            vec![
                crate::SourceFile::new(
                    "sdk/lib/rust/a-rust/src/a/cpp_classes.rs".into(),
                    CLASSES.into(),
                ),
                crate::SourceFile::new(
                    "sdk/lib/rust/a-rust/src/a/view.rs".into(),
                    "let d = n as *mut CDeviceNode;\n".into(),
                ),
                // Another crate with no helper: the same cast is not this rule's business.
                crate::SourceFile::new(
                    "sdk/lib/rust/b-rust/src/b/view.rs".into(),
                    "let d = n as *mut CDeviceNode;\n".into(),
                ),
            ],
        );
        let f = CppUncheckedDowncast.run(&corpus).unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].starts_with("sdk/lib/rust/a-rust/src/a/view.rs:1: "));
    }
}
