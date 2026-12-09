use crate::{Corpus, Rule, SourceSet};
// The census model (pattern, key, file format, report) is shared with
// `tools/codegen cohab-census --write`, which records the snapshot this diffs against.
#[cfg(test)]
use vibeos_codegen::cohab_census::normalized;
use vibeos_codegen::cohab_census::{load, report, scan_text, Census};

pub struct CohabCensus;
const CMAKE_SET: SourceSet = SourceSet::tree("cmake-files", &[""], &["cmake"], &["CMakeLists.txt"])
    .with_pruning(&[
        ".git",
        ".cache",
        "build",
        "output",
        "target",
        "__pycache__",
        ".claude",
        "build-*",
    ]);
const BASE_SET: SourceSet = SourceSet::tree(
    "census-baseline",
    &["tools"],
    &["txt"],
    &["cohab-census.txt"],
)
.with_inputs();
const SETS: &[SourceSet] = &[CMAKE_SET, BASE_SET];
fn scan(c: &Corpus) -> Census {
    let mut out = Census::new();
    for f in c.sources("cmake-files") {
        if !(f.path.file_name().is_some_and(|n| n == "CMakeLists.txt")
            || f.path.extension().is_some_and(|e| e == "cmake"))
        {
            continue;
        }
        scan_text(
            &f.path.to_string_lossy().replace('\\', "/"),
            &f.text,
            &mut out,
        );
    }
    out
}
impl Rule for CohabCensus {
    fn name(&self) -> &'static str {
        "cohab_census"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let Some(b) = c
            .sources("census-baseline")
            .find(|f| f.path.ends_with("tools/cohab-census.txt"))
        else {
            return Ok(vec![format!(
                "[CENSUS-MISSING] {} absent -- run --write to seed it",
                c.root.join("tools/cohab-census.txt").display()
            )]);
        };
        let was = load(&b.text)?;
        Ok(report(&was, &scan(c)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Corpus, SourceFile};
    use std::path::PathBuf;
    fn f(p: &str, s: &str) -> SourceFile {
        SourceFile::new(PathBuf::from(p), s.into())
    }
    const FLIP: &str = "    #${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c\n";
    #[test]
    fn source_inventory_excludes_cached_cmake_fixtures() {
        let temp = vibeos_codegen::resources::TempDir::new().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join(".cache/fixture")).unwrap();
        std::fs::create_dir(root.join("ntoskrnl")).unwrap();
        std::fs::write(root.join(".cache/fixture/CMakeLists.txt"), "# ghost.c\n").unwrap();
        std::fs::write(root.join("ntoskrnl/ntos.cmake"), FLIP).unwrap();
        let corpus = Corpus::load_scopes_with_sets(
            root,
            &[],
            crate::SourceNeeds {
                workspace_rust: false,
                ..crate::SourceNeeds::default()
            },
            &[],
            SETS,
        )
        .unwrap();
        assert_eq!(corpus.sources("cmake-files").count(), 1);
        assert_eq!(scan(&corpus).len(), 1);
    }
    #[test]
    fn comment_line_addition_and_removal_are_counted() {
        let before = Census::new();
        let mut now = Census::new();
        now.insert(("ntoskrnl/ntos.cmake".into(), normalized(FLIP)), 1);
        let o = report(&before, &now);
        assert!(o[0].starts_with("[CENSUS-ADDED] ntoskrnl/ntos.cmake: 0 -> 1:"));
        assert!(o.join("\n").contains("Routine"));
        let r = report(&now, &before);
        assert!(r[0].starts_with("[CENSUS-REMOVED]"));
        assert!(r.join("\n").contains("dangerous direction"));
    }
    #[test]
    fn duplicate_comments_retain_count_and_normalized_key() {
        let c=Corpus::new(PathBuf::from("."),vec![f("ntoskrnl/ntos.cmake","# ${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c\n#  ${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c\n"),f("tools/cohab-census.txt","")]);
        let got = scan(&c);
        assert_eq!(got.values().copied().sum::<usize>(), 2);
    }
    #[test]
    fn exact_shape_and_nonmatching_comments() {
        let c = Corpus::new(
            PathBuf::from("."),
            vec![
                f(
                    "x/CMakeLists.txt",
                    "# source.c\n# no filename\n# file.txt\n",
                ),
                f("tools/cohab-census.txt", ""),
            ],
        );
        let got = scan(&c);
        assert_eq!(got.len(), 1);
    }
}
