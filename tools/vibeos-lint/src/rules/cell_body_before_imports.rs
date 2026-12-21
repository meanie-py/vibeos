//! A cargo cell links its Rust body ahead of every import library (`body` before the first
//! `import:` in each arch's `link_order`). lld takes the first definition it meets, so an
//! import library ahead of the body supplies its thunk for any name the body also defines:
//! the PE then IMPORTS a function the module was supposed to provide. windowscodecs'
//! `DllGetClassObject` went to ole32's thunk that way and the link failed with
//! `DllGetClassObject was replaced` (2026-12-05); a name that does not collide that loudly
//! links quietly to the wrong body. `tools/vibeos-codegen` has emitted body-first orders
//! since then (`cells::graph::body_before_imports`); cells generated earlier keep the old
//! order until they are regenerated.
//!
//! The binary form of the same bug (an import the linked PE takes that the body defines)
//! needs built cells; this rule reads only `build.rs`, so it runs on every `check`.
//!
//! A cell that must keep an import library first names its reason in EXEMPT. Fix: regenerate
//! the cell (`tools/codegen cargo-cell --convert <target>`).
use crate::{Corpus, Rule};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub struct CellBodyBeforeImports;

/// One `"<rust arch>" => &[ ... ]` arm of a `link_order` match.
static ARM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""(x86|x86_64|aarch64)"\s*=>\s*&\[([^\]]*)\]"#).unwrap());
static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"]+)""#).unwrap());

/// (cell, why an import library links ahead of its body). Every entry needs a reason a
/// reader can re-check; `exempt_entries_carry_reasons` enforces that it is not empty.
const EXEMPT: &[(&str, &str)] = &[];

/// The first import library that precedes `body` in `order`, if any.
fn import_before_body(order: &[&str]) -> Option<String> {
    let body = order.iter().position(|t| *t == "body")?;
    order[..body]
        .iter()
        .find(|t| t.starts_with("import:"))
        .map(|t| t.to_string())
}

/// `shown` is how the finding names the file (repo-relative on the tree walk).
pub(crate) fn findings_for(cell: &str, shown: &str, build_rs: &str) -> Vec<String> {
    if EXEMPT.iter().any(|(c, _)| *c == cell) {
        return vec![];
    }
    let mut arches = vec![];
    let mut first = None;
    for m in ARM.captures_iter(build_rs) {
        let order: Vec<&str> = ITEM
            .captures_iter(&m[2])
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        if let Some(imp) = import_before_body(&order) {
            arches.push(m[1].to_string());
            first.get_or_insert(imp);
        }
    }
    match first {
        None => vec![],
        Some(imp) => vec![format!(
            "{shown}: `{imp}` links ahead of the body ({}) -- the import \
             thunk wins any name the body also defines; regenerate with `tools/codegen \
             cargo-cell --convert <target>`",
            arches.join(", ")
        )],
    }
}

pub(crate) fn findings(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("sdk/lib/rust");
    let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out = vec![];
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with("-cargo") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(e.path().join("build.rs")) else {
            continue;
        };
        out.extend(findings_for(&name, &format!("sdk/lib/rust/{name}/build.rs"), &text));
    }
    out.sort();
    Ok(out)
}

/// Every `<cell>-cargo/build.rs` at or under `p` (the scanner controls' `--path` fixtures).
fn collect(p: &Path, out: &mut Vec<String>) -> Result<(), String> {
    if p.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(p)
            .map_err(|e| format!("{}: {e}", p.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for e in entries {
            collect(&e, out)?;
        }
    } else if p.file_name().is_some_and(|n| n == "build.rs") {
        let cell = p.parent().and_then(|d| d.file_name()).map(|n| n.to_string_lossy());
        if let Some(cell) = cell.filter(|c| c.ends_with("-cargo")) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            out.extend(findings_for(&cell, &p.display().to_string(), &text));
        }
    }
    Ok(())
}

impl Rule for CellBodyBeforeImports {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "cell_body_before_imports"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        // `--path` (the scanner controls' fixtures) replaces the tree walk.
        if corpus.explicit_paths().is_empty() {
            return findings(&corpus.root);
        }
        let mut out = vec![];
        for p in corpus.explicit_paths() {
            collect(&corpus.root.join(p), &mut out)?;
        }
        out.sort();
        Ok(out)
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vibeos_codegen::resources::TempDir;

    const BAD: &str = r#"let link_order: &[&str] = match arch.as_str() {
        "x86" => &["engine:wine", "import:ole32", "body", "import:kernel32"],
        "x86_64" => &["engine:wine", "body", "import:ole32", "import:kernel32"],
        "aarch64" => &["engine:wine", "import:ole32", "body", "import:kernel32"],
        _ => unreachable!(),
    };"#;

    #[test]
    fn an_import_library_ahead_of_the_body_is_a_finding() {
        let got = findings_for("m-cargo", "sdk/lib/rust/m-cargo/build.rs", BAD);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("m-cargo") && got[0].contains("`import:ole32`"));
        assert!(got[0].contains("(x86, aarch64)"), "{got:?}");
    }

    #[test]
    fn body_first_orders_and_cells_without_a_body_are_clean() {
        let good = BAD.replace(r#""import:ole32", "body""#, r#""body", "import:ole32""#);
        assert!(findings_for("m-cargo", "m", &good).is_empty());
        // Engine libraries ahead of the body are cmake's order and fine.
        assert!(findings_for("m-cargo", "m", r#""x86" => &["engine:wine", "engine:uuid", "body"]"#).is_empty());
        // No `body` token: nothing to order against.
        assert!(findings_for("m-cargo", "m", r#""x86" => &["import:ntdll", "engine:x"]"#).is_empty());
    }

    #[test]
    fn the_tree_walk_reads_only_cargo_cells() {
        let t = TempDir::new().unwrap();
        for (cell, text) in [("m-cargo", BAD), ("m-rust", BAD)] {
            let d = t.path().join("sdk/lib/rust").join(cell);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("build.rs"), text).unwrap();
        }
        let got = findings(t.path()).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].starts_with("sdk/lib/rust/m-cargo/"));
    }

    #[test]
    fn exempt_entries_carry_reasons() {
        for (cell, why) in EXEMPT {
            assert!(cell.ends_with("-cargo"), "{cell}: EXEMPT names a cargo cell");
            assert!(why.trim().len() >= 20, "{cell}: EXEMPT needs a reason a reader can check");
        }
    }
}
