//! build_event_on_custom_target: no PRE_BUILD/PRE_LINK/POST_BUILD command on a custom target.
//!
//! `add_custom_command(TARGET t POST_BUILD ...)` runs after t's link step on a real
//! executable or library. On a custom target (every `add_cargo_module` is one) it becomes
//! a ninja utility edge with no output, so it runs on EVERY build. rshell's and browseui's
//! "copy beside explorer/filebrowser" did that: each build re-copied the DLLs, bumped their
//! mtimes, and livecd restaged after them (the amd64 reaffirm's last "relinked 2", found by
//! noop-check 2026-12-06). Write the step as `add_custom_command(OUTPUT ... DEPENDS ...)`
//! plus an `add_custom_target(... DEPENDS <outputs>)`, which ninja can see is up to date.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

pub struct BuildEventOnCustomTarget;

static INPUTS: &[SourceSet] =
    &[
        SourceSet::tree("build_event_cmake", &[""], &["cmake"], &["CMakeLists.txt"])
            .with_pruning(&["target", ".git", ".build-tools", "build-*", "output-*"]),
    ];

/// CMake text with `#` comments blanked (bracket comments are not used in this tree).
pub(super) fn uncommented(text: &str) -> String {
    text.lines()
        .map(|l| match l.find('#') {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Custom-target names a file creates: `add_cargo_module(<name> ...)` and
/// `add_custom_target(<name> ...)`. A `${var}` name is a variable, not a target.
pub fn custom_targets(text: &str) -> BTreeSet<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:add_cargo_module|add_custom_target)\s*\(\s*([A-Za-z0-9_.+-]+)")
            .unwrap()
    });
    re.captures_iter(&uncommented(text))
        .map(|c| c[1].to_owned())
        .collect()
}

/// Real (linked) target names a file creates: `add_library(<name>` / `add_executable(<name>`.
pub fn linked_targets(text: &str) -> BTreeSet<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:add_library|add_executable)\s*\(\s*([A-Za-z0-9_.+-]+)").unwrap()
    });
    re.captures_iter(&uncommented(text))
        .map(|c| c[1].to_owned())
        .collect()
}

/// `(line, target, event)` for each `add_custom_command(TARGET <t> <event>` in a file.
pub fn build_events(text: &str) -> Vec<(usize, String, String)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(
            r"(?i)\badd_custom_command\s*\(\s*TARGET\s+([A-Za-z0-9_.+-]+)\s+(PRE_BUILD|PRE_LINK|POST_BUILD)\b",
        )
        .unwrap()
    });
    let text = uncommented(text);
    re.captures_iter(&text)
        .map(|c| {
            let at = c.get(0).unwrap().start();
            let line = text[..at].matches('\n').count() + 1;
            (line, c[1].to_owned(), c[2].to_uppercase())
        })
        .collect()
}

impl Rule for BuildEventOnCustomTarget {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "build_event_on_custom_target"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let files = cmake_files(c, "build_event_cmake")?;
        Ok(scan(&files))
    }
}

/// The CMake files a rule reads, as (path, text): its source set `set`, or what `--path` (the
/// scanner controls' fixtures) names instead.
pub(super) fn cmake_files(c: &Corpus, set: &str) -> Result<Vec<(String, String)>, String> {
    if c.explicit_paths().is_empty() {
        return Ok(c
            .sources(set)
            .filter(|f| is_cmake(&f.path))
            .map(|f| (f.path.display().to_string(), f.text.clone()))
            .collect());
    }
    let mut found = Vec::new();
    for p in c.explicit_paths() {
        collect(&c.root.join(p), &mut found)?;
    }
    Ok(found)
}

fn is_cmake(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n == "CMakeLists.txt")
        || p.extension().is_some_and(|e| e == "cmake")
}

/// Every CMake file at or under `p`, as (path, text).
fn collect(p: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    if p.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(p)
            .map_err(|e| format!("{}: {e}", p.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for e in entries {
            collect(&e, out)?;
        }
    } else if is_cmake(p) {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        out.push((p.display().to_string(), text));
    }
    Ok(())
}

/// The findings over a set of (path, CMake text).
pub fn scan(files: &[(String, String)]) -> Vec<String> {
    // Tree-wide: the command need not sit in the file that made the target.
    let custom: BTreeSet<String> = files.iter().flat_map(|(_, t)| custom_targets(t)).collect();
    let mut out = Vec::new();
    for (path, text) in files {
        // The file's own definition decides; the tree-wide set only when it has none. An
        // unincluded cohab reference file defines legide as a real MODULE, while the
        // built legide is a cargo module elsewhere: that file's POST_BUILD is not this bug.
        let (own_custom, own_linked) = (custom_targets(text), linked_targets(text));
        for (line, target, event) in build_events(text) {
            let is_custom = own_custom.contains(&target)
                || (!own_linked.contains(&target) && custom.contains(&target));
            if is_custom {
                out.push(format!(
                    "{path}:{line}: {event} command on custom target `{target}` runs on every \
                     build (a utility edge with no output); make it add_custom_command(OUTPUT \
                     ... DEPENDS ...) plus a target that DEPENDS on the outputs"
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{build_events, custom_targets, linked_targets};

    #[test]
    fn custom_targets_are_cargo_modules_and_add_custom_target_names() {
        let t = "add_cargo_module(rshell rshell-cargo rshell.dll\n    KIND win32dll)\n\
                 add_custom_target(rust_legide DEPENDS x)\nadd_custom_target(${_target} ALL)\n\
                 # add_cargo_module(ghost g g.dll)\nadd_library(legide MODULE a.c)\n";
        let got: Vec<String> = custom_targets(t).into_iter().collect();
        assert_eq!(got, ["rshell", "rust_legide"]);
        let linked: Vec<String> = linked_targets(t).into_iter().collect();
        assert_eq!(linked, ["legide"]);
    }

    #[test]
    fn build_events_span_lines_and_skip_comments() {
        let t = "x\nadd_custom_command(\n    TARGET legide POST_BUILD\n    COMMAND p)\n\
                 # add_custom_command(TARGET rshell POST_BUILD\n\
                 add_custom_command(TARGET rshell pre_link COMMAND q)\n\
                 add_custom_command(OUTPUT a COMMAND c DEPENDS rshell)\n";
        assert_eq!(
            build_events(t),
            [
                (2, "legide".to_owned(), "POST_BUILD".to_owned()),
                (6, "rshell".to_owned(), "PRE_LINK".to_owned())
            ]
        );
    }
}
