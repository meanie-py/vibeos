//! A binding generator (`sdk/lib/rust/*-sys/`) that names an input the tree no longer has.
//!
//! ntdll-sys, winlogon-sys and winsrv-sys took their compiler flags from the ninja rule of a C
//! file; twice the file went to Rust and the generator could not run any more, which nobody
//! saw until a header had changed (2026-12-25). So a `NINJA_RULE` must name a C file that is
//! there and that a CMake file compiles, and each `${SRC}/...` path must exist.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub struct GeneratorInputs;

static NINJA_RULE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^NINJA_RULE\s*=\s*['"]([^'"]*)['"]"#).unwrap());
static SRC_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\$(?:SRC|\{SRC\})/([\w./+-]+)([$*{]?)"#).unwrap());

/// The end of the source path in a ninja object name: what follows CMake's `X.dir/__/__/`.
fn source_tail(rule: &str) -> Option<&str> {
    let object = rule.trim_end_matches(':').strip_suffix(".obj")?;
    let tail = object.rsplit_once(".dir/").map_or(object, |(_, t)| t);
    Some(tail.trim_start_matches("__/"))
}

/// Does an uncommented line of `cmake` name the file `tail`?
fn compiles(cmake: &str, tail: &str) -> bool {
    cmake.lines().map(|l| l.split('#').next().unwrap_or("")).any(|l| {
        l.split(|c: char| c.is_whitespace() || "()\"".contains(c))
            .any(|word| word == tail || word.strip_suffix(tail).is_some_and(|w| w.ends_with('/')))
    })
}

impl Rule for GeneratorInputs {
    fn name(&self) -> &'static str {
        "scan_generator_inputs"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[
            SourceSet::tree("generator-scripts", &["sdk/lib/rust"], &["sh", "py"], &[])
                .with_pruning(&["target", ".*", "src"]),
            SourceSet::tree("generator-cmake", &[""], &["cmake"], &["CMakeLists.txt"])
                .with_pruning(&["target", ".*", "build-*", "output-*"]),
        ];
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in c.sources("generator-scripts") {
            let dir = f.path.parent().and_then(Path::file_name);
            if !dir.is_some_and(|d| d.to_string_lossy().ends_with("-sys")) {
                continue;
            }
            let at = f.path.display();
            for rule in NINJA_RULE.captures_iter(&f.text) {
                let compiled = source_tail(&rule[1]).is_some_and(|tail| {
                    c.sources("generator-cmake").any(|m| {
                        compiles(&m.text, tail)
                            && [Path::new(""), Path::new("sdk/lib/rust"), m.path.parent().unwrap()]
                                .iter()
                                .any(|d| c.root.join(d).join(tail).is_file())
                    })
                });
                if !compiled {
                    out.push(format!("{at}: generator-input {}: no CMake file compiles this C file", &rule[1]));
                }
            }
            for line in f.text.lines().filter(|l| !l.trim_start().starts_with('#')) {
                for p in SRC_PATH.captures_iter(line) {
                    let path = p[1].trim_end_matches('/');
                    let made = path.starts_with("build-") || path.starts_with(".build-tools");
                    if !made && p[2].is_empty() && !c.root.join(path).exists() {
                        out.push(format!("{at}: generator-input {path}: not in the tree"));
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

    fn rows(script: &str, cmake: &str) -> Vec<String> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("vibeos-lint-generator-{}-{n}", std::process::id()));
        for f in ["sdk/lib/rust/x-sys/flags_probe.c", "sdk/include/a.h", "dll/x/left.c"] {
            let f = root.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "").unwrap();
        }
        let files = vec![
            SourceFile::new("sdk/lib/rust/x-sys/generate_bindings.sh".into(), script.into()),
            SourceFile::new("dll/x/CMakeLists.txt".into(), cmake.into()),
        ];
        let rows = GeneratorInputs.run(&Corpus::new(root.clone(), files)).unwrap();
        std::fs::remove_dir_all(root).unwrap();
        rows
    }

    #[test]
    fn a_rule_whose_c_file_nobody_compiles_is_found() {
        let probe = "NINJA_RULE='x-sys/flags_probe.c.obj:'\n";
        let cmake = "add_library(f OBJECT\n    ${REACTOS_SOURCE_DIR}/sdk/lib/rust/x-sys/flags_probe.c)";
        assert!(rows(probe, cmake).is_empty());
        assert_eq!(
            rows(probe, "#    x-sys/flags_probe.c)"),
            ["sdk/lib/rust/x-sys/generate_bindings.sh: generator-input x-sys/flags_probe.c.obj:: no CMake file compiles this C file"]
        );
        // As win32k-sys writes it, and as a module's own C file, there and gone.
        assert!(rows("NINJA_RULE='f.dir/__/__/sdk/lib/rust/x-sys/flags_probe.c.obj:'\n", cmake).is_empty());
        let own = "NINJA_RULE = \"dll/x/CMakeFiles/x.dir/left.c.obj:\"\n";
        assert!(rows(own, "add_library(x left.c)").is_empty());
        assert_eq!(rows(own, "add_library(x # left.c\n more_left.c)").len(), 1);
        assert_eq!(rows("NINJA_RULE='x.dir/gone.c.obj:'\n", "add_library(x gone.c)").len(), 1);
        assert_eq!(rows("NINJA_RULE='anything'\n", cmake).len(), 1);
    }

    #[test]
    fn a_named_path_must_exist() {
        let script = "bindgen -I\"${SRC}/sdk/include\" -I$SRC/sdk/gone/ -I\"${SRC}/build-i386/sdk\" \"$SRC/.build-tools/x\" \"${SRC}/lib/${A}\"\n# $SRC/old\n";
        assert_eq!(rows(script, ""), ["sdk/lib/rust/x-sys/generate_bindings.sh: generator-input sdk/gone: not in the tree"]);
    }
}
