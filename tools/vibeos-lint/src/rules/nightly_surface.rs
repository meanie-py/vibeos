//! Pinned-stable source ratchet: what only a nightly compiler takes, and the `-sse` target
//! feature, which rustc 1.100 refuses on the builtin i686 triple.
use crate::{Corpus, Rule, SourceSet};
pub struct NightlySurface;
/// A nightly feature gate. Shared with `diff_check`, the integrator's pre-merge scan.
pub const FEATURE: &str = r"^\s*#!\[feature\(";
/// The env var that unlocks nightly on stable rustc. Shared with `diff_check`.
pub const BOOTSTRAP: &str = "RUSTC_BOOTSTRAP";
/// Build settings no cell may bring back. A `+sse` or clang's `-mno-sse` is not one.
const REMOVED: &str = r"target-feature=[^\s']*-sse|\bbuild-std=|-Z\s*build-std";
static INPUTS: &[SourceSet] = &[
    SourceSet::tree("nightly_rust", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".git", ".build-tools", "build-*"])
        .with_inputs(),
    SourceSet::tree("nightly_cmake", &[""], &["cmake"], &["CMakeLists.txt"]).with_pruning(&[
        "target",
        ".git",
        ".build-tools",
        "build-*",
    ]),
    SourceSet::tree(
        "nightly_cargo",
        &["sdk/lib/rust/.cargo", "sdk/lib/rust/cells"],
        &["toml", "jsonl"],
        &[],
    ),
];
impl Rule for NightlySurface {
    fn name(&self) -> &'static str {
        "scan_nightly_surface"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let feature = crate::regexes::cached(FEATURE).unwrap();
        let boot = crate::regexes::cached(BOOTSTRAP).unwrap();
        let removed = crate::regexes::cached(REMOVED).unwrap();
        let mut out = Vec::new();
        for f in c.sources("nightly_rust").filter(|f| {
            f.path.extension().is_some_and(|e| e == "rs") && f.path.starts_with("sdk/lib/rust")
        }) {
            for (i, line) in f.text.lines().enumerate() {
                if feature.is_match(line) {
                    out.push(format!(
                        "{}:{}: [NIGHTLY] {} — the tree is on pinned stable",
                        f.path.display(),
                        i + 1,
                        line.trim()
                    ));
                }
                if !line.trim_start().starts_with("//") && removed.is_match(line) {
                    out.push(removed_finding(&f.path, i));
                }
            }
        }
        // CMake snapshots are centrally added to Corpus by the parent; don't silently read disk.
        for f in c.sources("nightly_cmake").filter(|f| {
            f.path.file_name().is_some_and(|n| n == "CMakeLists.txt")
                || f.path.extension().is_some_and(|e| e == "cmake")
        }) {
            let p = f.path.to_string_lossy();
            for (i, line) in f.text.lines().enumerate() {
                if line.trim_start().starts_with('#') {
                    continue;
                }
                if boot.is_match(line) {
                    out.push(format!(
                        "{}:{}: [NIGHTLY] RUSTC_BOOTSTRAP — stable-rustc escape hatch",
                        p,
                        i + 1
                    ));
                }
                if removed.is_match(line) {
                    out.push(removed_finding(&f.path, i));
                }
            }
        }
        for f in c.sources("nightly_cargo").filter(|f| {
            (f.path.starts_with("sdk/lib/rust/.cargo") || f.path.starts_with("sdk/lib/rust/cells"))
                && f.path
                    .extension()
                    .is_some_and(|e| e == "toml" || e == "jsonl")
        }) {
            for (i, line) in f.text.lines().enumerate() {
                if !line.trim_start().starts_with('#') && removed.is_match(line) {
                    out.push(removed_finding(&f.path, i));
                }
            }
        }
        Ok(out)
    }
}
fn removed_finding(path: &std::path::Path, i: usize) -> String {
    format!(
        "{}:{}: [NIGHTLY] turns SSE off or builds its own core; i386 user mode uses the builtin \
         triple as it is",
        path.display(),
        i + 1
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Corpus, SourceFile};
    use std::path::PathBuf;
    #[test]
    fn rust_feature_reports_line() {
        let c = Corpus::new(
            PathBuf::from("."),
            vec![SourceFile::new(
                "sdk/lib/rust/x.rs".into(),
                "// #![feature(foo)]\n#![feature(c_variadic)]\n".into(),
            )],
        );
        let x = NightlySurface.run(&c).unwrap();
        assert_eq!(x.len(), 1);
        assert!(x[0].contains(":2: [NIGHTLY]"));
    }
    #[test]
    fn no_sse_and_build_std_are_findings_outside_comments() {
        let file = |p: &str, t: &str| SourceFile::new(p.into(), t.into());
        let c = Corpus::new(
            PathBuf::from("."),
            vec![
                file(
                    "sdk/lib/rust/x-cargo/build.rs",
                    "// -C target-feature=-sse\nf(\"-C target-feature=-sse,-sse2\");\n\
                     f(\"-C target-feature=+sse,+sse2\");\nf(\"-mno-sse\");\n",
                ),
                file(
                    "x/CMakeLists.txt",
                    "# -Z build-std\nset(S -Z build-std=core)\n",
                ),
                file(
                    "sdk/lib/rust/.cargo/config.toml",
                    "rustflags = [\"-C\", \"target-feature=+x,-sse\"]\n",
                ),
                file("sdk/lib/rust/cells/i386.jsonl", "{\"build_std\": false}\n"),
            ],
        );
        let x = NightlySurface.run(&c).unwrap();
        let at: Vec<_> = x.iter().map(|l| l.split(": [").next().unwrap()).collect();
        assert_eq!(
            at,
            [
                "sdk/lib/rust/x-cargo/build.rs:2",
                "x/CMakeLists.txt:2",
                "sdk/lib/rust/.cargo/config.toml:1",
            ]
        );
    }
    #[test]
    fn cmake_comment_is_ignored() {
        let c = Corpus::new(
            PathBuf::from("."),
            vec![SourceFile::new(
                "x/CMakeLists.txt".into(),
                "# RUSTC_BOOTSTRAP=1\nset(RUSTC_BOOTSTRAP 1)\n".into(),
            )],
        );
        assert_eq!(NightlySurface.run(&c).unwrap().len(), 1);
    }
}
