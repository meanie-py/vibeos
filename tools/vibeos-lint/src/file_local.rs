//! Raw results for rules over individual Rust sources. The inventory, baseline,
//! severity and verdict still run every time. A cache entry covers a small,
//! stable bucket of paths so adding one file doesn't shift all later buckets.
use crate::{facts_store as facts, Corpus, Rule, SourceFile};
use rayon::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

pub type Scanner = fn(&SourceFile) -> Result<Vec<String>, String>;
/// A rule and how to run it on one file of a corpus of its own.
type Local<'a> = (
    &'static str,
    Box<dyn Fn(&Corpus) -> Result<Vec<String>, String> + Sync + 'a>,
);
type Findings = BTreeMap<&'static str, Vec<String>>;
const NS: &str = "rust-local-v2";
const BUCKETS: usize = 128;

pub fn direct(corpus: &Corpus, scan: Scanner) -> Result<Vec<String>, String> {
    let mut findings = vec![];
    for file in corpus.rust_files() {
        findings.extend(scan(file)?);
    }
    Ok(findings)
}

pub fn execute(corpus: &Corpus, selected: &[&dyn Rule]) -> Result<Findings, String> {
    // Standalone scanners and equivalence runs use the direct rule path.
    if selected.len() < 2 || !facts::enabled() || !crate::binary::findings_cache_enabled() {
        return Ok(Findings::new());
    }
    // Hash the analyzer that is actually running. A concurrent rebuild may have
    // replaced the executable at its original path.
    let Some(analyzer) = facts::digest(Path::new("/proc/self/exe")) else {
        return Ok(Findings::new());
    };
    let dir = facts::dir(&corpus.root);
    let note = note(&dir, &analyzer, corpus, selected);
    let store = Store {
        verify: match std::env::var("VIBEOS_LINT_FACTS_VERIFY").as_deref() {
            Ok("daily") => is_due(note.as_deref()),
            Ok(v) => !matches!(v, "" | "0"),
            Err(_) => false,
        },
        note,
        dir,
        analyzer,
    };
    let store = corpus.file_facts.get_or_init(|| store);
    crate::timed("rust_file_local", || {
        run(corpus, &local_rules(selected), store)
    })
}

/// Where this run keeps what it computed from single files, and which program computes it.
pub(crate) struct Store {
    dir: PathBuf,
    analyzer: String,
    /// Compute what the store holds as well, and fail where the two differ. The gate sets
    /// `VIBEOS_LINT_FACTS_VERIFY=daily`, which does it in one run a day; `1` does it always.
    verify: bool,
    /// Where it says so afterwards.
    note: Option<PathBuf>,
}

const DAY: Duration = Duration::from_secs(24 * 3600);
/// What a run that compared the store with fresh results leaves in it. The date says when.
const VERIFIED: &str = ".verified-";

/// The note of one linter, tree and set of rules. A run vouches for no more than what it
/// compared: the gate runs its rules in two parts, and one note for both let the three
/// one-file rules of the first part answer for the 48 of the second. None for a run that was
/// given paths, which compares only those.
fn note(dir: &Path, analyzer: &str, corpus: &Corpus, selected: &[&dyn Rule]) -> Option<PathBuf> {
    let mut names: Vec<_> = selected.iter().map(|rule| rule.name()).collect();
    names.sort_unstable();
    let root = std::fs::canonicalize(&corpus.root).unwrap_or_else(|_| corpus.root.clone());
    let of = format!("{analyzer}\0{}\0{}", root.display(), names.join("\0"));
    let whole = corpus.explicit_paths.is_empty();
    whole.then(|| {
        dir.join(format!(
            "{VERIFIED}{}",
            &facts::hex(Sha256::digest(of))[..16]
        ))
    })
}

fn is_due(note: Option<&Path>) -> bool {
    let written = note.and_then(|n| std::fs::metadata(n).ok()?.modified().ok());
    let age = written.and_then(|at| at.elapsed().ok());
    age.is_none_or(|age| age > DAY)
}

/// The run went through. If it compared the store, that holds for a day.
pub(crate) fn finished(corpus: &Corpus) {
    let store = corpus.file_facts.get().filter(|s| s.verify);
    if let Some((store, note)) = store.and_then(|s| Some((s, s.note.as_ref()?))) {
        // Without the note the next run compares again.
        let _ = std::fs::create_dir_all(&store.dir);
        let _ = std::fs::write(note, "");
    }
}

/// How often this thread has read from anywhere (`syscr` in /proc(5)).
fn reads() -> Option<u64> {
    // One read each time: how many `read_to_string` takes depends on the length of the text.
    let mut text = [0; 1024];
    let mut io = std::fs::File::open("/proc/thread-self/io").ok()?;
    let len = std::io::Read::read(&mut io, &mut text).ok()?;
    let io = std::str::from_utf8(&text[..len]).ok()?;
    let line = io.lines().find_map(|l| l.strip_prefix("syscr: "))?;
    line.trim().parse().ok()
}

/// `scan`, which must read nothing: whatever it reads is missing from the store's key.
fn reading_nothing<T>(
    name: &str,
    file: &SourceFile,
    scan: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    // The first pattern of a process asks for the number of processors, which reads files.
    static PATTERNS: OnceLock<()> = OnceLock::new();
    PATTERNS.get_or_init(|| drop(regex::Regex::new("a")));
    // Asking reads too, once each time.
    let (first, before) = (reads(), reads());
    let got = scan()?;
    let after = reads();
    let (Some(first), Some(before), Some(after)) = (first, before, after) else {
        return Err("/proc/thread-self/io doesn't tell what a rule reads".into());
    };
    if after - before != before - first {
        return Err(format!(
            "reads something besides {}: {name} must not be a one-file rule",
            file.path.display()
        ));
    }
    Ok(got)
}

/// `compute` for each of `files`, in their order; taken from `store` where the same analyzer
/// has seen the same file. The key of a file is its path, its text and the string beside it,
/// so `compute` must depend on nothing else, and `input` must name whatever else it reads.
/// `ns` names what is computed; `pack` and `unpack` turn it into its record and back.
pub(crate) fn each<T: Send>(
    store: Option<&Store>,
    ns: &str,
    files: &[(&SourceFile, String)],
    compute: impl Fn(&SourceFile, &str) -> Result<T, String> + Sync,
    pack: impl Fn(&T) -> Value + Sync,
    unpack: impl Fn(Value) -> Option<T> + Sync,
) -> Result<Vec<T>, String> {
    let Some(store) = store else {
        return files
            .par_iter()
            .map(|(f, input)| compute(f, input))
            .collect();
    };
    let mut buckets = vec![Vec::new(); BUCKETS];
    for (at, (file, _)) in files.iter().enumerate() {
        let slot = Sha256::digest(file.path.as_os_str().as_encoded_bytes())[0] as usize % BUCKETS;
        buckets[slot].push(at);
    }
    let groups: Result<Vec<Vec<(usize, T)>>, String> = buckets
        .into_par_iter()
        .map(|bucket| {
            let mut state = Sha256::new();
            let mut part = |part: &[u8]| {
                state.update((part.len() as u64).to_le_bytes());
                state.update(part);
            };
            part(store.analyzer.as_bytes());
            for (file, input) in bucket.iter().map(|&at| &files[at]) {
                // Both path spellings are already checkout-relative for files
                // inside the checkout. Hash exactly the text read by the rules.
                part(file.path.as_os_str().as_encoded_bytes());
                part(file.resolved_path().as_os_str().as_encoded_bytes());
                part(input.as_bytes());
                part(file.text.as_bytes());
            }
            let key = facts::hex(state.finalize());
            if let Some(Value::Array(rows)) = facts::get(&store.dir, ns, &key, Path::new("")) {
                if store.verify && rows.len() == bucket.len() {
                    bucket.par_iter().zip(&rows).try_for_each(|(&at, stored)| {
                        let (file, input) = &files[at];
                        let fresh = pack(&compute(file, input)?);
                        if fresh == *stored {
                            return Ok(());
                        }
                        Err(format!(
                            "{ns}: the store's result for {} is wrong (record {key}): stored {stored}, fresh {fresh}",
                            file.path.display()
                        ))
                    })?;
                }
                let rows: Option<Vec<T>> = rows.into_iter().map(&unpack).collect();
                if let Some(rows) = rows.filter(|r| r.len() == bucket.len()) {
                    return Ok(bucket.into_iter().zip(rows).collect());
                }
            }
            let rows: Vec<T> = bucket
                .par_iter()
                .map(|&at| compute(files[at].0, &files[at].1))
                .collect::<Result<_, _>>()?;
            // A failed write loses reuse only. A failed scanner returned above
            // before any results for this bucket could be published.
            let _ = facts::put(
                &store.dir,
                ns,
                &key,
                &facts::Discovered::default(),
                rows.iter().map(&pack).collect(),
            );
            Ok(bucket.into_iter().zip(rows).collect())
        })
        .collect();
    let mut all: Vec<_> = groups?.into_iter().flatten().collect();
    all.sort_by_key(|(at, _)| *at);
    Ok(all.into_iter().map(|(_, row)| row).collect())
}

fn local_rules<'a>(selected: &[&'a dyn Rule]) -> Vec<Local<'a>> {
    let local = selected.iter().filter_map(|&rule| {
        let run: Local<'a> = match rule.local_rust() {
            Some(scan) => (rule.name(), Box::new(move |one| direct(one, scan))),
            None if rule.one_rust_file() => (rule.name(), Box::new(|one| rule.run(one))),
            None => return None,
        };
        Some(run)
    });
    local.collect()
}

fn run(corpus: &Corpus, rules: &[Local], store: &Store) -> Result<Findings, String> {
    if rules.is_empty() {
        return Ok(Findings::new());
    }
    let names: Vec<&str> = rules.iter().map(|r| r.0).collect();
    let names = names.join(",");
    let files: Vec<_> = corpus.rust_files().map(|f| (f, names.clone())).collect();
    let found = each(
        Some(store),
        NS,
        &files,
        |file, _| {
            let one = file.alone(&corpus.root);
            let rows = rules.iter().map(|(name, scan)| {
                let rows = match store.verify {
                    true => reading_nothing(name, file, || scan(&one)),
                    false => scan(&one),
                };
                rows.map_err(|e| format!("{name}: {e}"))
            });
            rows.collect::<Result<Vec<_>, _>>()
        },
        |rows| serde_json::json!(rows),
        |v| {
            serde_json::from_value(v)
                .ok()
                .filter(|r: &Vec<_>| r.len() == rules.len())
        },
    )?;
    let mut results: Findings = rules.iter().map(|r| (r.0, vec![])).collect();
    for file in found {
        for ((name, _), rows) in rules.iter().zip(file) {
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
        octal_literals::OctalLiterals, silent_unimplemented::SilentUnimplemented,
    };
    use regex::Regex;

    #[test]
    fn local_cold_warm_and_changed_match_direct_results() {
        let dir = std::env::temp_dir().join(format!("rust-local-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = Store {
            dir: dir.clone(),
            analyzer: "v1".into(),
            verify: false,
            note: None,
        };
        let selected: &[&dyn Rule] = &[
            &ByteStepOne,
            &LoopInvariantCond,
            &OctalLiterals,
            &SilentUnimplemented,
        ];
        let rules = local_rules(selected);
        assert_eq!(rules.len(), selected.len());
        let sample = "unsafe fn a(p: *mut i32) { (p as *mut u8).add(1); let x = 0444; }\n\
                      fn count(n: u32) { let mut i = 0; while i < n { g(); } }\n\
                      fn later() {\n    unimplemented!();\n}";
        let snapshot = |text: &str| {
            Corpus::new(
                "/fixture".into(),
                vec![SourceFile::new("src/lib.rs".into(), text.into())],
            )
        };
        let corpus = snapshot(sample);
        let cold = run(&corpus, &rules, &store).unwrap();
        for rule in selected {
            assert_eq!(cold[rule.name()], rule.run(&corpus).unwrap());
            assert!(!cold[rule.name()].is_empty());
        }
        let warm = snapshot(sample);
        assert_eq!(run(&warm, &rules, &store).unwrap(), cold);
        assert_eq!(warm.cache_stats()["syntax_cache"]["successful_parses"], 0);
        let changed = snapshot("fn quiet() {}");
        assert!(run(&changed, &rules, &store)
            .unwrap()
            .values()
            .all(Vec::is_empty));
        let fail: &[Local] = &[("fail", Box::new(|_| Err("broken".into())))];
        assert_eq!(run(&warm, fail, &store).unwrap_err(), "fail: broken");
        assert_eq!(run(&warm, fail, &store).unwrap_err(), "fail: broken");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn verifying_finds_a_wrong_record_and_a_rule_that_reads_another_file() {
        let dir = std::env::temp_dir().join(format!("rust-local-verify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = |verify| Store {
            dir: dir.clone(),
            analyzer: "v1".into(),
            verify,
            note: None,
        };
        let file = SourceFile::new("src/lib.rs".into(), "fn f() {}".into());
        let corpus = Corpus::new("/fixture".into(), vec![file]);
        let says =
            |what: &'static str| -> Local { ("rule", Box::new(move |_| Ok(vec![what.into()]))) };
        let got = |rule: Local, verify| {
            run(&corpus, &[rule], &store(verify)).map(|mut f| f.remove("rule").unwrap())
        };
        assert_eq!(got(says("one"), false).unwrap(), ["one"]);
        assert_eq!(got(says("one"), true).unwrap(), ["one"]);
        // The same program finds something else: whatever changed isn't in the key.
        assert_eq!(got(says("two"), false).unwrap(), ["one"]);
        let wrong = got(says("two"), true).unwrap_err();
        assert!(wrong.contains("result for src/lib.rs is wrong"), "{wrong}");
        let reader = || -> Local {
            let read = |_: &Corpus| {
                let manifest = std::fs::read_to_string("Cargo.toml").map_err(|e| e.to_string())?;
                Ok(vec![manifest.len().to_string()])
            };
            ("rule", Box::new(read))
        };
        let wrong = got(reader(), true).unwrap_err();
        assert!(
            wrong.contains("rule: reads something besides src/lib.rs"),
            "{wrong}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_comparison_counts_for_its_linter_rules_and_tree_and_for_a_day() {
        let dir = std::env::temp_dir().join(format!("rust-local-note-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let early: &[&dyn Rule] = &[&ByteStepOne, &OctalLiterals];
        let late: &[&dyn Rule] = &[&LoopInvariantCond, &SilentUnimplemented];
        let corpus = |root: &str| Corpus::new(root.into(), vec![]);
        let at = |analyzer: &str, root: &str, rules| note(&dir, analyzer, &corpus(root), rules);
        let done = at("v1", "/fixture", early);
        assert!(is_due(done.as_deref()));
        let compared = corpus("/fixture");
        let store = |verify| Store {
            dir: dir.clone(),
            analyzer: "v1".into(),
            verify,
            note: done.clone(),
        };
        // A run that only used the store has nothing to say about it.
        let used = corpus("/fixture");
        used.file_facts.get_or_init(|| store(false));
        finished(&used);
        assert!(is_due(done.as_deref()));
        compared.file_facts.get_or_init(|| store(true));
        finished(&compared);
        assert!(!is_due(at("v1", "/fixture", early).as_deref()));
        let turned: &[&dyn Rule] = &[&OctalLiterals, &ByteStepOne];
        assert!(!is_due(at("v1", "/fixture", turned).as_deref()));
        assert!(is_due(at("v1", "/fixture", late).as_deref()), "other rules");
        assert!(
            is_due(at("v1", "/fixture", &early[..1]).as_deref()),
            "fewer rules"
        );
        assert!(
            is_due(at("v2", "/fixture", early).as_deref()),
            "another linter"
        );
        assert!(is_due(at("v1", "/other", early).as_deref()), "another tree");
        let mut part = corpus("/fixture");
        part.explicit_paths.push("src".into());
        assert_eq!(note(&dir, "v1", &part, early), None);
        let old = std::time::SystemTime::now() - DAY - Duration::from_secs(60);
        let file = std::fs::File::options()
            .write(true)
            .open(done.clone().unwrap());
        file.unwrap().set_modified(old).unwrap();
        assert!(is_due(done.as_deref()), "a day has gone by");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_file_rules_take_only_the_rust_files_and_no_environment() {
        let rules = std::env::var("CARGO_MANIFEST_DIR").unwrap() + "/src/rules";
        let mut seen = 0;
        for entry in std::fs::read_dir(rules).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let code = text.split("\nmod tests {").next().unwrap();
            if !code.contains("fn one_rust_file(") && !code.contains("fn local_rust(") {
                continue;
            }
            seen += 1;
            for other in ["env::", "include_str!", ".exists()", ".is_file()"] {
                assert!(!code.contains(other), "{}: {other}", path.display());
            }
            let at = code.find("fn run(&self, ").unwrap() + "fn run(&self, ".len();
            let (corpus, rest) = code[at..].split_once(':').unwrap();
            let body = &rest[..rest.find("\n    }\n").unwrap()];
            let uses = Regex::new(&format!(r"\b{corpus}\b(\.\w+)?")).unwrap();
            for used in uses.captures_iter(body) {
                let how = used.get(1).map_or("", |m| m.as_str());
                let direct = body.contains("file_local::direct(corpus, ");
                assert!(
                    how == ".rust_files" || direct,
                    "{}: {}",
                    path.display(),
                    &used[0]
                );
            }
        }
        assert_eq!(seen, crate::rules::one_file_rules().len());
    }
}
