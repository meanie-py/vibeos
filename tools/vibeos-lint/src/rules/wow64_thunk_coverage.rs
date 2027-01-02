//! Every WoW64 syscall table entry has a marshaller. The generated tables
//! (`wow64-rust/src/wow64/gen/wow64{,_win32k}_thunks.rs`) leave `Thunk: None` for a syscall
//! whose arguments need a hand-written marshaller, and the dispatcher then asks
//! `Wow64ManualDispatch` by name. A name with no case there fails loud at runtime
//! (`[WOW64] <name> NEEDS MANUAL MARSHALLER`, STATUS_INVALID_SYSTEM_SERVICE), so nothing
//! passes through unmarshalled, but the 32-bit caller still fails. No build, link or boot
//! notices that until a guest happens to call the syscall. This lists every such gap; the
//! baseline holds today's and ratchets, so a new table entry without a marshaller is a finding,
//! and a closed gap shows as a stale baseline row.
use crate::{Corpus, Rule, SourceSet};
use std::collections::BTreeSet;

pub struct Wow64ThunkCoverage;

const DIR: &str = "sdk/lib/rust/wow64-rust/src/wow64";
const TABLES: &[(&str, &str)] = &[
    ("nt", "sdk/lib/rust/wow64-rust/src/wow64/gen/wow64_thunks.rs"),
    ("win32k", "sdk/lib/rust/wow64-rust/src/wow64/gen/wow64_win32k_thunks.rs"),
];
const INPUTS: &[SourceSet] = &[SourceSet::tree("wow64-thunks", &[DIR], &["rs"], &[]).with_inputs()];

/// `(name, has_thunk)` for each `WOW64_THUNK_ENTRY { Name: c"X".as_ptr(), Thunk: … }` row.
fn entries(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim_start().strip_prefix("WOW64_THUNK_ENTRY { Name: c\"") else {
            continue;
        };
        let Some((name, rest)) = rest.split_once('"') else { continue };
        let Some(thunk) = rest.split_once("Thunk: ").map(|(_, t)| t) else { continue };
        out.push((name.to_string(), !thunk.starts_with("None")));
    }
    out
}

/// The names the manual dispatchers handle: each hand-written `Wow64pStrEq(Name, b"X\0" …)`
/// or `Wow64pStrEq(Name, c"X" …)` case, plus each `WowAmStrEq(Name, c"X")` case of `Wow64AutoMarshalDispatch`
/// (wow64_automarshal.rs, marshalgen's output), which `Wow64ManualDispatch` falls through to.
/// Missing the second form made every marshalgen'd call a false gap (NtGdiDdDDISetVidPnSourceOwner).
fn manual_cases(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    // rustfmt breaks a long call over several lines.
    let cases = text.split("Wow64pStrEq(").skip(1).filter_map(|call| {
        let name = call.trim_start().strip_prefix("Name,")?.trim_start();
        match name.strip_prefix("b\"") {
            Some(bytes) => bytes.split_once("\\0\""),
            None => name.strip_prefix("c\"")?.split_once('"'),
        }
    });
    for (name, _) in cases {
        out.insert(name.to_string());
    }
    for piece in text.split("WowAmStrEq(Name, c\"").skip(1) {
        if let Some((name, _)) = piece.split_once("\")") {
            out.insert(name.to_string());
        }
    }
    out
}

fn findings(tables: &[(&str, &str)], manual: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (table, text) in tables {
        let rows = entries(text);
        // A table that parses to nothing is a changed generator, not a clean bill.
        if rows.is_empty() {
            return Err(format!("wow64_thunk_coverage: no WOW64_THUNK_ENTRY rows in the {table} table; the generator's format changed"));
        }
        for (name, has_thunk) in rows {
            if !has_thunk && !manual.contains(&name) {
                out.push(format!("{table}: {name}: no generated thunk and no Wow64ManualDispatch case (fails loud at runtime)"));
            }
        }
    }
    Ok(out)
}

impl Rule for Wow64ThunkCoverage {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "wow64_thunk_coverage"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let files: Vec<_> = corpus.sources("wow64-thunks").collect();
        let mut manual = BTreeSet::new();
        for f in &files {
            manual.extend(manual_cases(&f.text));
        }
        if manual.is_empty() {
            return Err(format!("wow64_thunk_coverage: no Wow64pStrEq(Name, …) cases under {DIR}; the manual dispatcher changed shape"));
        }
        let mut tables = Vec::new();
        for (table, path) in TABLES {
            let f = files
                .iter()
                .find(|f| f.path == std::path::Path::new(path))
                .ok_or_else(|| format!("wow64_thunk_coverage: missing {path}"))?;
            tables.push((*table, f.text.as_str()));
        }
        findings(&tables, &manual)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_without_thunk_or_manual_case_is_a_finding() {
        let table = "    WOW64_THUNK_ENTRY { Name: c\"NtA\".as_ptr(), Thunk: Some(t), Slots: 1 }, // [0]\n    WOW64_THUNK_ENTRY { Name: c\"NtB\".as_ptr(), Thunk: None, Slots: 2 }, // [1] MANUAL\n    WOW64_THUNK_ENTRY { Name: c\"NtC\".as_ptr(), Thunk: None, Slots: 2 }, // [2] MANUAL\n";
        let manual = manual_cases("if Wow64pStrEq(Name, b\"NtB\\0\" as *const u8 as *const c_char) != 0 {");
        assert_eq!(manual.len(), 1);
        let wrapped = "if Wow64pStrEq(\n        Name,\n        b\"NtB\\0\" as *const u8 as *const c_char,\n    ) != 0\n";
        assert_eq!(manual_cases(wrapped), manual);
        assert_eq!(
            manual_cases("if Wow64pStrEq(Name, c\"NtB\".as_ptr()) != 0 {"),
            manual
        );
        let got = findings(&[("nt", table)], &manual).unwrap();
        assert_eq!(got, ["nt: NtC: no generated thunk and no Wow64ManualDispatch case (fails loud at runtime)"]);
    }

    #[test]
    fn a_marshalgen_case_covers_its_entry() {
        let manual = manual_cases("    if WowAmStrEq(Name, c\"NtGdiDdDDISetVidPnSourceOwner\") {\n        return WowAmThunk_X(Arguments);");
        assert!(manual.contains("NtGdiDdDDISetVidPnSourceOwner"), "{manual:?}");
        // A comment naming a stub is not a case.
        assert!(manual_cases("//   NtGdiDdDDILock: not exported by win32ss/win32u/win32u.spec").is_empty());
    }

    #[test]
    fn a_table_that_parses_to_nothing_fails_loud() {
        assert!(findings(&[("nt", "pub static X: [u8; 0] = [];")], &BTreeSet::new()).is_err());
    }
}
