//! Raw results for rules over individual Rust sources. The inventory, baseline,
//! severity and verdict still run every time. A cache entry covers a small,
//! stable bucket of paths so adding one file doesn't shift all later buckets.
use crate::{facts_store as facts, Corpus, Rule, SourceFile};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

pub type Scanner = fn(&SourceFile) -> Result<Vec<String>, String>;
type Local = (&'static str, Scanner);
type Findings = BTreeMap<&'static str, Vec<String>>;
const NS: &str = "rust-local-v1";
const BUCKETS: usize = 128;

pub fn direct(corpus: &Corpus, scan: Scanner) -> Result<Vec<String>, String> {
    let mut findings = vec![];
    for file in corpus.rust_files() {
        findings.extend(scan(file)?);
    }
    Ok(findings)
}

pub fn execute(corpus: &Corpus, selected: &[&dyn Rule]) -> Result<Findings, String> {
    let rules: Vec<Local> = selected
        .iter()
        .filter_map(|rule| rule.local_rust().map(|scan| (rule.name(), scan)))
        .collect();
    // Standalone scanners and equivalence runs use the direct rule path.
    if rules.len() < 2 || !facts::enabled() || !crate::binary::findings_cache_enabled() {
        return Ok(Findings::new());
    }
    // Hash the analyzer that is actually running. A concurrent rebuild may have
    // replaced the executable at its original path.
    let Some(analyzer) = facts::digest(Path::new("/proc/self/exe")) else {
        return Ok(Findings::new());
    };
    crate::timed("rust_file_local", || {
        run(corpus, &rules, &facts::dir(&corpus.root), &analyzer)
    })
}

fn run(corpus: &Corpus, rules: &[Local], store: &Path, analyzer: &str) -> Result<Findings, String> {
    let mut buckets = vec![Vec::new(); BUCKETS];
    for file in corpus.rust_files() {
        let slot = Sha256::digest(file.path.as_os_str().as_encoded_bytes())[0] as usize % BUCKETS;
        buckets[slot].push(file);
    }
    let mut identity = Sha256::new();
    for part in [NS, analyzer].into_iter().chain(rules.iter().map(|r| r.0)) {
        identity.update(part);
        identity.update([0]);
    }
    let groups: Vec<_> = buckets
        .par_iter()
        .filter(|files| !files.is_empty())
        .map(|files| {
            let mut state = identity.clone();
            for file in files {
                // Both path spellings are already checkout-relative for files
                // inside the checkout. Hash exactly the text read by the rules.
                for part in [
                    file.path.as_os_str().as_encoded_bytes(),
                    file.resolved_path().as_os_str().as_encoded_bytes(),
                    file.text.as_bytes(),
                ] {
                    state.update((part.len() as u64).to_le_bytes());
                    state.update(part);
                }
            }
            let key = facts::hex(state.finalize());
            if let Some(hit) = facts::get(store, NS, &key, &corpus.root) {
                if let Ok(rows) = serde_json::from_value::<Vec<Vec<String>>>(hit) {
                    if rows.len() == rules.len() {
                        return Ok(rows);
                    }
                }
            }
            let mut rows = vec![vec![]; rules.len()];
            for file in files {
                for ((name, scan), row) in rules.iter().zip(&mut rows) {
                    row.extend(scan(file).map_err(|e| format!("{name}: {e}"))?);
                }
            }
            // A failed write loses reuse only. A failed scanner returned above
            // before any results for this bucket could be published.
            let _ = facts::put(
                store,
                NS,
                &key,
                &facts::Discovered::default(),
                serde_json::json!(rows),
            );
            Ok::<_, String>(rows)
        })
        .collect();
    let mut results: Findings = rules.iter().map(|r| (r.0, vec![])).collect();
    for group in groups {
        for ((name, _), rows) in rules.iter().zip(group?) {
            results.get_mut(name).unwrap().extend(rows);
        }
    }
    // execute() sorts and deduplicates findings after splitting physical lines.
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{
        byte_step_one::ByteStepOne, loop_invariant_cond::LoopInvariantCond,
        octal_literals::OctalLiterals,
    };

    #[test]
    fn local_cold_warm_and_changed_match_direct_results() {
        let store = std::env::temp_dir().join(format!("rust-local-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&store);
        let selected: &[&dyn Rule] = &[&ByteStepOne, &LoopInvariantCond, &OctalLiterals];
        let rules: Vec<Local> = selected
            .iter()
            .map(|r| (r.name(), r.local_rust().unwrap()))
            .collect();
        let sample = "unsafe fn a(p: *mut i32) { (p as *mut u8).add(1); let x = 0444; }\n\
                      fn count(n: u32) { let mut i = 0; while i < n { g(); } }";
        let snapshot = |text: &str| {
            Corpus::new(
                "/fixture".into(),
                vec![SourceFile::new("src/lib.rs".into(), text.into())],
            )
        };
        let corpus = snapshot(sample);
        let cold = run(&corpus, &rules, &store, "v1").unwrap();
        for rule in selected {
            assert_eq!(cold[rule.name()], rule.run(&corpus).unwrap());
            assert!(!cold[rule.name()].is_empty());
        }
        let warm = snapshot(sample);
        assert_eq!(run(&warm, &rules, &store, "v1").unwrap(), cold);
        assert_eq!(warm.cache_stats()["syntax_cache"]["successful_parses"], 0);
        let changed = snapshot("fn quiet() {}");
        assert!(run(&changed, &rules, &store, "v1")
            .unwrap()
            .values()
            .all(Vec::is_empty));
        let fail: &[Local] = &[("fail", |_| Err("broken".into()))];
        assert_eq!(run(&warm, fail, &store, "v1").unwrap_err(), "fail: broken");
        assert_eq!(run(&warm, fail, &store, "v1").unwrap_err(), "fail: broken");
        std::fs::remove_dir_all(store).unwrap();
    }
}
