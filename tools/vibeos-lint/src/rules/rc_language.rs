//! A resource script that includes a translation under a language the build never defines.
//!
//! Each `.rc` includes its translations with `#ifdef LANGUAGE_DE_DE`, and sdk/cmake/localization.cmake
//! defines those names. A wrong name is no error anywhere: the texts are just not in the image. Four
//! scripts had `LANGAUGE_SQ_AL` and `LANGAUGE_TR_TR`, one `LANGUAGE_ET-EE`, and all 128 Norwegian
//! translations ask for names that the build does not have (2026-12-27).
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

pub struct RcLanguage;

const DEFINES: &str = "sdk/cmake/localization.cmake";
static DEFINED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-D(LANGUAGE_\w+)").unwrap());
static CONDITION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*#\s*(?:if|ifdef|ifndef|elif)\b(.*)").unwrap());
/// Any spelling of LANGUAGE, and a hyphen, which ends the name for the preprocessor.
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bLANG[A-Z]*_[A-Z]\w*(?:-\w+)?").unwrap());

impl Rule for RcLanguage {
    fn name(&self) -> &'static str {
        "scan_rc_language"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[
            SourceSet::tree("rc-language-scripts", &[""], &["rc", "rc2"], &[])
                .with_pruning(&["target", ".*", "build-*", "output-*"]),
            SourceSet::tree("rc-language-cmake", &["sdk/cmake"], &[], &["localization.cmake"]),
        ];
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let defined: BTreeSet<&str> = c
            .sources("rc-language-cmake")
            .flat_map(|f| DEFINED.captures_iter(&f.text).map(|m| m.get(1).unwrap().as_str()))
            .collect();
        if defined.is_empty() {
            return Err(format!("scan_rc_language: {DEFINES} defines no LANGUAGE_ name"));
        }
        let mut out = Vec::new();
        for f in c.sources("rc-language-scripts") {
            for (n, line) in f.text.lines().enumerate() {
                let Some(condition) = CONDITION.captures(line) else { continue };
                for name in NAME.find_iter(condition.get(1).unwrap().as_str()) {
                    if !defined.contains(name.as_str()) {
                        out.push(format!(
                            "{}:{}: rc-language {}: {DEFINES} never defines it, so what it includes is not built",
                            f.path.display(),
                            n + 1,
                            name.as_str()
                        ));
                    }
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;

    fn rows(rc: SourceFile, cmake: &str) -> Result<Vec<String>, String> {
        RcLanguage.run(&Corpus::new("/none".into(), vec![rc, SourceFile::new(DEFINES.into(), cmake.into())]))
    }
    const CMAKE: &str = "set(I18N_DEFS -DLANGUAGE_SQ_AL PARENT_SCOPE)\nset(I18N_DEFS \"-DLANGUAGE_SQ_AL -DLANGUAGE_ET_EE\")\n";

    #[test]
    fn a_language_that_the_build_does_not_define_is_found() {
        let rc = "#ifdef LANGUAGE_SQ_AL\n#include \"lang/sq.rc\"\n#endif\n#ifdef LANGAUGE_SQ_AL\n#endif\n\
                  # if defined(LANGUAGE_ET_EE) || defined(LANGUAGE_NB_NO)\n#endif\n#ifdef LANGUAGE_ET-EE\n#endif\n\
                  LANGUAGE LANG_NORWEGIAN, SUBLANG_NEUTRAL\n// #ifdef LANGUAGE_XX_XX\n";
        let got = rows(SourceFile::new("a/a.rc".into(), rc.into()), CMAKE).unwrap();
        let short: Vec<&str> = got.iter().map(|r| r.split(": sdk").next().unwrap()).collect();
        assert_eq!(
            short,
            ["a/a.rc:4: rc-language LANGAUGE_SQ_AL", "a/a.rc:6: rc-language LANGUAGE_NB_NO", "a/a.rc:8: rc-language LANGUAGE_ET-EE"]
        );
    }

    #[test]
    fn without_the_definitions_it_fails_and_passes_nothing() {
        assert!(rows(SourceFile::new("a.rc".into(), String::new()), "").is_err());
    }
}
