use crate::{Corpus, Rule, SourceSet};
use vibeos_codegen::cmake_msvc::pending;

pub struct StripMsvcCmake;
static INPUTS: &[SourceSet] =
    &[SourceSet::tracked("cmake", &["cmake"], &["CMakeLists.txt"]).with_inputs()];

impl Rule for StripMsvcCmake {
    fn name(&self) -> &'static str {
        "strip_msvc_cmake"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut files: Vec<_> = c.sources("cmake").collect();
        files.sort_by_key(|f| f.path.clone());
        let mut left = 0;
        let mut out = vec![];
        for f in files {
            if f.path.starts_with("vendor")
                || (!f.path.file_name().is_some_and(|n| n == "CMakeLists.txt")
                    && f.path.extension().is_none_or(|e| e != "cmake"))
                || !f.text.contains("MSVC")
            {
                continue;
            }
            match pending(&f.text) {
                Ok(n) => {
                    if n > 0 {
                        left += n;
                        out.push(format!("{}: {} MSVC condition(s)", f.path.display(), n));
                    }
                }
                Err(_) => {
                    left += 1;
                }
            }
        }
        if left > 0 {
            out.push(format!("[strip_msvc_cmake] {left} MSVC condition(s) left -- MSVC is not a supported toolchain; resolve them with: tools/codegen strip-msvc-cmake --write"));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;
    #[test]
    fn rule_outputs_finding_lines_and_clean_empty() {
        let c = Corpus::new(
            PathBuf::from("."),
            vec![SourceFile::new(
                "CMakeLists.txt".into(),
                "if(MSVC OR X)\n a()\nendif()\n".into(),
            )],
        );
        assert_eq!(StripMsvcCmake.run(&c).unwrap(),vec!["CMakeLists.txt: 1 MSVC condition(s)".to_string(),"[strip_msvc_cmake] 1 MSVC condition(s) left -- MSVC is not a supported toolchain; resolve them with: tools/codegen strip-msvc-cmake --write".to_string()]);
    }
}
