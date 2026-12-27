//! cargo_rule_toolchain_dep: a CMake rule that runs cargo or rustc depends on the toolchain pin.
//!
//! ninja reruns a rule only when an input is newer than its output. rust-toolchain.toml decides
//! which compiler `cargo` and `rustc` are, so a rule that leaves it out keeps the old compiler's
//! archive when the pin moves: after the move to Rust 1.100 (2026-12-27), 33 rules had it nowhere
//! and three trees still held libraries built by 1.92. The top CMakeLists.txt sets
//! `RUST_TOOLCHAIN_INPUTS`; the rule names it in DEPENDS, or names a list that the same file puts
//! it into. A tree without that definition is a finding too, since CMake expands an unset
//! variable to nothing and every rule would look right.
use super::build_event_on_custom_target::{cmake_files, uncommented};
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::OnceLock;

pub struct CargoRuleToolchainDep;

const PIN: &str = "${RUST_TOOLCHAIN_INPUTS}";

static INPUTS: &[SourceSet] =
    &[
        SourceSet::tree("cargo_rule_cmake", &[""], &["cmake"], &["CMakeLists.txt"])
            .with_pruning(&["target", ".git", ".build-tools", "build-*", "output-*"]),
    ];

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).unwrap())
}

/// The text up to the `)` that closes the call whose arguments start `text`.
fn arguments(text: &str) -> &str {
    let mut depth = 1;
    for (i, b) in text.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return &text[..i];
        }
    }
    text
}

/// Whether `list` holds the pin, itself or through a `${name}` that `text` sets or appends it to.
fn holds_pin(list: &str, text: &str) -> bool {
    static NAME: OnceLock<Regex> = OnceLock::new();
    static FILL: OnceLock<Regex> = OnceLock::new();
    list.contains(PIN)
        || re(&NAME, r"\$\{(\w+)\}").captures_iter(list).any(|name| {
            re(&FILL, r"(?i)\b(?:set|list)\s*\(\s*(?:APPEND\s+)?(\w+)\s")
                .captures_iter(text)
                .filter(|fill| fill[1] == name[1])
                .any(|fill| arguments(&text[fill.get(0).unwrap().end()..]).contains(PIN))
        })
}

/// `(line, output)` of each rule in a CMake file that runs cargo or rustc without the pin. The
/// step dependencies of an external project count as one: they alone decide whether the build
/// inside it runs, and spec2def there is Rust.
pub fn unpinned(text: &str) -> Vec<(usize, String)> {
    static RULE: OnceLock<Regex> = OnceLock::new();
    static RUNS: OnceLock<Regex> = OnceLock::new();
    static DEPENDS: OnceLock<Regex> = OnceLock::new();
    static STEPS: OnceLock<Regex> = OnceLock::new();
    let text = uncommented(text);
    let mut out = Vec::new();
    for m in re(&RULE, r"(?i)\badd_custom_(?:command|target)\s*\(").find_iter(&text) {
        let args = arguments(&text[m.end()..]);
        // The program itself, not a path or a variable with the word in it.
        if !re(&RUNS, r#"(?:^|[\s"/])(?:cargo|rustc)(?:["\s]|$)"#).is_match(args) {
            continue;
        }
        let depends = re(
            &DEPENDS,
            r"(?s)\bDEPENDS\b(.*?)(?:\b(?:COMMAND|COMMENT|VERBATIM|WORKING_DIRECTORY|DEPFILE|BYPRODUCTS|JOB_POOL|USES_TERMINAL|COMMAND_EXPAND_LISTS)\b|$)",
        );
        if !depends.captures_iter(args).any(|d| holds_pin(&d[1], &text)) {
            let what = args.split_whitespace().nth(1).unwrap_or("?").to_owned();
            out.push((text[..m.start()].matches('\n').count() + 1, what));
        }
    }
    for m in re(&STEPS, r"\bExternalProject_Add_StepDependencies\s*\(").find_iter(&text) {
        let args = arguments(&text[m.end()..]);
        if !holds_pin(args, &text) {
            let what = args.split_whitespace().next().unwrap_or("?").to_owned();
            out.push((text[..m.start()].matches('\n').count() + 1, what));
        }
    }
    out
}

/// Whether a file sets the variable to the pin file.
fn defines_pin(text: &str) -> bool {
    static SET: OnceLock<Regex> = OnceLock::new();
    re(
        &SET,
        r#"\bset\s*\(\s*RUST_TOOLCHAIN_INPUTS\s+"[^"]*/rust-toolchain\.toml"\s*\)"#,
    )
    .is_match(&uncommented(text))
}

impl Rule for CargoRuleToolchainDep {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "cargo_rule_toolchain_dep"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let files = cmake_files(c, "cargo_rule_cmake")?;
        let mut out: Vec<String> = files
            .iter()
            .flat_map(|(path, text)| {
                unpinned(text).into_iter().map(move |(line, what)| {
                    format!(
                        "{path}:{line}: the rule for {what} runs cargo or rustc without {PIN} in \
                         its DEPENDS: after a compiler change it keeps the old compiler's output"
                    )
                })
            })
            .collect();
        // Fixtures of the scanner controls are single files without the top CMakeLists.txt.
        if c.explicit_paths().is_empty()
            && !files
                .iter()
                .any(|(p, t)| p == "CMakeLists.txt" && defines_pin(t))
        {
            out.push(format!(
                "CMakeLists.txt: does not set RUST_TOOLCHAIN_INPUTS to rust-toolchain.toml, so \
                 {PIN} is empty in every rule"
            ));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{defines_pin, unpinned};

    fn rule(depends: &str) -> String {
        format!(
            "add_custom_command(\n    OUTPUT ${{LIB}}\n    COMMAND ${{CMAKE_COMMAND}} -E env A=b\n        \
             cargo build -p x --manifest-path a/Cargo.toml\n    {depends}\n    COMMENT \"cargo: x\"\n    VERBATIM)\n"
        )
    }

    #[test]
    fn a_rule_that_runs_the_compiler_names_the_pin() {
        assert_eq!(
            unpinned(&rule("DEPENDS ${SRCS}")),
            [(1, "${LIB}".to_owned())]
        );
        assert_eq!(unpinned(&rule("")).len(), 1);
        assert_eq!(
            unpinned(&rule("DEPENDS ${SRCS} # ${RUST_TOOLCHAIN_INPUTS}")).len(),
            1
        );
        assert_eq!(
            unpinned(&rule("DEPENDS ${RUST_TOOLCHAIN_INPUTS} ${SRCS}")),
            []
        );
        let rustc = "\nadd_custom_command(OUTPUT a.obj COMMAND rustc a.rs -o a.obj DEPENDS a.rs)\n";
        assert_eq!(unpinned(rustc), [(2, "a.obj".to_owned())]);
    }

    #[test]
    fn the_pin_may_come_through_a_list_of_the_same_file() {
        let used = rule("DEPENDS ${_srcs} ${_post}");
        let filled = "list(APPEND _srcs ${_ws}\n    \"a(b)\" ${RUST_TOOLCHAIN_INPUTS})\n";
        assert_eq!(unpinned(&format!("{filled}{used}")), []);
        // Another list has it: this rule does not.
        let other = filled.replace("_srcs", "_others");
        assert_eq!(unpinned(&format!("{other}{used}")).len(), 1);
    }

    #[test]
    fn a_build_inside_the_build_starts_for_the_pin() {
        let t = "list(APPEND _tools a/Cargo.toml)\nExternalProject_Add_StepDependencies(host-tools build ${_tools})\n";
        assert_eq!(unpinned(t), [(2, "host-tools".to_owned())]);
        assert_eq!(
            unpinned(&t.replace("a/Cargo", "${RUST_TOOLCHAIN_INPUTS} a/Cargo")),
            []
        );
    }

    #[test]
    fn paths_and_comments_that_say_cargo_are_not_the_compiler() {
        let t =
            "add_custom_command(OUTPUT a COMMAND cp ${W}/x-cargo/a sdk/cargo-out/a DEPENDS b)\n\
                 # add_custom_command(OUTPUT a COMMAND cargo build)\n\
                 add_custom_target(${T}_cargo DEPENDS ${CARGO_OUT})\n";
        assert_eq!(unpinned(t), []);
    }

    #[test]
    fn the_definition_names_the_pin_file() {
        assert!(defines_pin(
            "set(RUST_TOOLCHAIN_INPUTS \"${REACTOS_SOURCE_DIR}/rust-toolchain.toml\")\n"
        ));
        assert!(!defines_pin(
            "# set(RUST_TOOLCHAIN_INPUTS \"${R}/rust-toolchain.toml\")\n"
        ));
        assert!(!defines_pin("set(RUST_TOOLCHAIN_INPUTS \"\")\n"));
    }
}
