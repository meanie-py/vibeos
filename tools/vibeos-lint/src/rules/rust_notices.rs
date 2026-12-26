//! A translated `.rs` file that lost the copyright notice of its C, or never got one.
//!
//! In 2026-12, 3,370 of 4,548 files translated from C with a notice held it nowhere, though the
//! licences of that C ask for it to be kept. `tools/codegen rust-notices` writes it from the C
//! (vibeos_codegen::rust_notices); this rule keeps it there:
//! - a file listed in tools/rust-notices.tsv holds its C's notice, unedited and up to date;
//! - a file with a `// Translated to Rust from` line is listed, and so is one of generated
//!   tables, whose first line names its C (rustconv.c_data_port);
//! - a file that looks translated is listed there or in tools/rust-notices-review.tsv. It does
//!   when tools/cohab-registry.json names it, or when it defines a function that a C file of the
//!   same module defines and at most one other C file does.
//!
//! Fix: `tools/codegen rust-notices` for the first, `tools/codegen rust-notices --add <rs> <c>...`
//! for the others.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;
use vibeos_codegen::rust_notices::{
    check_row, load, load_review, own_block, read_sources, tables_of, wanted, MAP,
};

pub struct RustNotices;

/// Generated code, tests and build scripts carry no translated bodies.
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"/target/|/\.responses/|-sys/|/bindgen_\w+\.rs$|/types_\w+\.rs$|/island_\w+\.rs$|-difftest/|/tests/|/build\.rs$|/(?:prelude|externs|glue)\.rs$").unwrap()
});
/// C that we wrote around the Rust, not what it was translated from.
static OURS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[/_])rust_|_rust|^tools/|^modules/rostests/|^sdk/lib/rust/").unwrap()
});

/// The C a file seems to be translated from.
fn origin(text: &str, path: &Path, index: &twins::CIndex) -> Option<(String, String)> {
    let functions = twins::rust_functions(&twins::blank_rust(text), path);
    functions.iter().find_map(|f| {
        let all: BTreeSet<_> = index.get(&f.name).iter().map(|t| &t.path).collect();
        let twin = index
            .get(&f.name)
            .iter()
            .find(|t| twins::same_module(path, t) && !OURS.is_match(&t.path.to_string_lossy()))?;
        (f.name.len() > 4 && all.len() <= 2)
            .then(|| (f.name.clone(), twin.path.to_string_lossy().into_owned()))
    })
}

fn registry(root: &Path) -> Result<BTreeMap<String, String>, String> {
    const PATH: &str = "tools/cohab-registry.json";
    let text = std::fs::read_to_string(root.join(PATH)).map_err(|e| format!("{PATH}: {e}"))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{PATH}: {e}"))?;
    let rows = json
        .as_object()
        .ok_or("cohab-registry.json is not a mapping")?;
    let mut out = BTreeMap::new();
    for (c, row) in rows.iter().filter(|(c, _)| !OURS.is_match(c)) {
        for rs in row["rust_files"].as_array().into_iter().flatten() {
            out.insert(rs.as_str().unwrap_or_default().to_owned(), c.clone());
        }
    }
    Ok(out)
}

impl Rule for RustNotices {
    fn name(&self) -> &'static str {
        "scan_rust_notices"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let map = load(&c.root)?;
        let review = load_review(&c.root)?;
        let names = map
            .rows
            .iter()
            .flat_map(|r| r.sources.iter().map(String::as_str))
            // A pinned C file cannot change, so its seal is the whole check.
            .filter(|s| !s.contains(':'))
            .collect();
        let sources = read_sources(&c.root, &names)?;
        let mut out: Vec<String> = map
            .rows
            .par_iter()
            .filter_map(|row| {
                let text = std::fs::read_to_string(c.root.join(&row.rs)).ok();
                check_row(row, text.as_deref(), &wanted(row, &sources))
            })
            .collect();
        let listed: BTreeSet<&str> = map.rows.iter().map(|r| r.rs.as_str()).collect();
        let registry = registry(&c.root)?;
        let index = c.c_twins();
        let files: Vec<_> = c.rust_files().collect();
        out.par_extend(files.par_iter().filter_map(|f| {
            let rs = f.path.to_string_lossy();
            if !rs.starts_with("sdk/lib/rust/") || listed.contains(&*rs) {
                return None;
            }
            let add = |c: &str| format!("`tools/codegen rust-notices --add {rs} {c}`");
            if own_block(&f.text).is_some() {
                return Some(format!("{rs}: says what it was translated from but is not in {MAP}; {}", add("<c>...")));
            }
            if let Some(from) = tables_of(&f.text) {
                return Some(format!("{rs}: holds the tables of {from}, without its copyright notice; {}", add(from)));
            }
            if review.contains(&*rs) || SKIP.is_match(&rs) {
                return None;
            }
            if let Some(from) = registry.get(&*rs) {
                return Some(format!("{rs}: translated from {from} (cohab-registry.json), without its copyright notice; {}", add(from)));
            }
            let (name, from) = origin(&f.text, &f.path, index)?;
            Some(format!("{rs}: defines {name} like {from}, without that file's copyright notice; {}", add(&from)))
        }));
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;

    #[test]
    fn a_definition_shared_with_c_of_its_module_is_a_translation() {
        let file = |p: &str, t: &str| SourceFile::new(p.into(), t.into());
        let c = [
            file(
                "drivers/processor/processr/pnp.c",
                "NTSTATUS\nNTAPI\nProcessorPnp(int a)\n{\n  return a;\n}\n",
            ),
            file(
                "drivers/x/rust_shims.c",
                "int\nOnlyShim(int a)\n{\n  return a;\n}\n",
            ),
        ];
        let index = twins::CIndex::from_files(&c);
        let at = Path::new("sdk/lib/rust/processr-rust/src/new.rs");
        let body = "pub fn ProcessorPnp(a: i32) -> i32 { a }\n";
        assert_eq!(
            origin(body, at, &index).unwrap().1,
            "drivers/processor/processr/pnp.c"
        );
        // A declaration, another module's crate and a name the C lacks are none.
        assert!(origin(
            "extern \"C\" { fn ProcessorPnp(a: i32) -> i32; }\n",
            at,
            &index
        )
        .is_none());
        assert!(origin(body, Path::new("sdk/lib/rust/disk-rust/src/a.rs"), &index).is_none());
        assert!(origin("fn Mine() {}\n", at, &index).is_none());
        assert!(
            OURS.is_match("drivers/x/rust_shims.c") && !OURS.is_match("dll/win32/wintrust/asn.c")
        );
    }
}
