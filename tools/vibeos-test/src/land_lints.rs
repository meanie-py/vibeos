//! What `vibeos-cli land` says about the lints on built files (the post-link rules). Plain
//! `check` does not run them and a build only warns, so a lane sent a finding that its own build
//! had printed, and gate 522 went red on it (scan_flex_array_panic, 2026-12-24).
//!
//! It reads the records of builds and `check --strict --scope arch` runs. A finding in the
//! newest run that judged the rule is open, on whichever of the branch's commits, until a run
//! is clean. A clean result counts only for exactly this commit: a rule's source and its
//! exceptions are part of the commit, so that is the same rule set too.
use crate::cli_check::{BINARY_RULES, STRICT_BINARY_RULES};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use vibeos_build::Result;

/// `check --strict --scope arch` runs all of these; a build only the first group.
fn rules() -> impl Iterator<Item = &'static str> {
    BINARY_RULES
        .iter()
        .chain(&STRICT_BINARY_RULES)
        .copied()
        .chain(["committed_drift"])
}

pub fn command(arch: &str) -> String {
    format!("./vibeos-cli check --strict --scope arch --arch {arch}")
}

/// One rule's result in one run.
#[derive(Clone, Debug, PartialEq)]
enum Verdict {
    /// Nothing found, and what it says about input that it did not read (or nothing).
    Clean(String),
    Found(String),
    /// It could not judge: what it said.
    Unjudged(String),
}

fn verdict(stage: &Value) -> Option<Verdict> {
    let text = |v: &Value| v.as_str().unwrap_or("").to_owned();
    let said = || match text(&stage["salient"][0]) {
        s if s.is_empty() => text(&stage["detail"]),
        s => s,
    };
    match (
        stage["status"].as_str()?,
        stage["exit"].as_i64().unwrap_or(0),
    ) {
        // Any other detail is a count that says all is well (committed_drift).
        ("ok", _) => Some(Verdict::Clean(match text(&stage["detail"]) {
            part if part.starts_with("judged only ") => part,
            _ => String::new(),
        })),
        // No such rule for this arch, or no kernel.
        ("skip", _) => None,
        (_, 1) => Some(Verdict::Found(said())),
        _ => Some(Verdict::Unjudged(said())),
    }
}

struct LintRun {
    id: String,
    arch: String,
    build: bool,
    commit: String,
    dirty: bool,
    results: BTreeMap<String, Verdict>,
}

fn lint_run(d: &Value) -> Option<LintRun> {
    let build = match d["command"].as_str()? {
        "build" => true,
        "check-arch" => false,
        _ => return None,
    };
    let results = d["stages"].as_array()?.iter().filter_map(|s| {
        let name = rules().find(|r| s["name"] == *r)?;
        Some((name.to_owned(), verdict(s)?))
    });
    Some(LintRun {
        id: d["run_id"].as_str()?.into(),
        arch: d["arch"].as_str()?.into(),
        build,
        commit: d["commit"].as_str()?.into(),
        dirty: d["dirty"] != false,
        results: results.collect(),
    })
}

/// This tree's runs on one of `commits`, newest first. With `gates`, also the lints that a gate
/// of this tree ran, which keep their records inside the gate's.
fn find_runs(runs: &Path, repo: &Path, commits: &[String], gates: bool) -> Vec<LintRun> {
    let list = |dir: &Path| -> Vec<PathBuf> {
        fs::read_dir(dir)
            .map(|e| e.flatten().map(|e| e.path()).collect())
            .unwrap_or_default()
    };
    let named = |p: &Path, part: &str| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().contains(part))
    };
    let mut dirs = list(runs);
    if gates {
        let inner: Vec<PathBuf> = dirs
            .iter()
            .filter(|d| named(d, "-gate-"))
            .flat_map(|d| list(d))
            .filter(|d| named(d, "lint-"))
            .flat_map(|d| list(&d))
            .collect();
        dirs.extend(inner);
    }
    dirs.retain(|d| named(d, "-build-") || named(d, "-check-arch-"));
    // A run dir's name starts with its time.
    dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    let repo = repo.to_string_lossy();
    dirs.iter()
        .filter_map(|d| fs::read_to_string(d.join("summary.json")).ok())
        .filter(|text| commits.iter().any(|c| text.contains(c.as_str())))
        .filter_map(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|d| d["worktree"] == *repo)
        .filter_map(|d| lint_run(&d))
        .filter(|r| commits.contains(&r.commit))
        .collect()
}

/// The findings that no later run has cleared: (arch, rule, what it said, run).
fn open(runs: &[LintRun]) -> Vec<(String, String, String, String)> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for run in runs {
        for (rule, v) in &run.results {
            // A run that could not judge the rule clears nothing.
            if matches!(v, Verdict::Unjudged(_)) || !seen.insert((run.arch.clone(), rule.clone())) {
                continue;
            }
            if let Verdict::Found(said) = v {
                out.push((run.arch.clone(), rule.clone(), said.clone(), run.id.clone()));
            }
        }
    }
    out.sort();
    out
}

/// Why this must not be sent or landed: the open findings, or None.
fn refusal(runs: &[LintRun]) -> Option<String> {
    let open = open(runs);
    let arch = &open.first()?.0;
    let mut out = "a lint on built files has an open finding; the gate fails on it:\n".to_owned();
    for (arch, rule, said, run) in &open {
        out += &format!("    [{arch}] {rule}: {said}\n        ({run})\n");
    }
    out += &format!("  Fix it, build again, then `{}`.", command(arch));
    Some(out)
}

/// What is known about exactly `head`: one arch's results, and every rule nobody has judged.
fn known(runs: &[LintRun], head: &str) -> String {
    let here = || runs.iter().filter(|r| r.commit == head && !r.dirty);
    let gate = "The gate will be the first to judge";
    // Without a build of this commit, a check read older images.
    let Some(built) = here().find(|r| r.build && !r.results.is_empty()) else {
        return format!(
            "\n\nLints on built files: NOT JUDGED for this commit, there is no build of it from a clean tree.\n    \
             {gate} them. To do it here (one arch is enough): ./vibeos-cli build --arch <arch>,\n    \
             then {}\n",
            command("<arch>")
        );
    };
    let arch = &built.arch;
    let mut clean = 0;
    let mut missing = Vec::new();
    for rule in rules() {
        // Newest first: a check after the build, then the build.
        let mut said = here()
            .filter(|r| r.arch == *arch && r.id >= built.id)
            .filter_map(|r| r.results.get(rule));
        match said.next() {
            Some(Verdict::Clean(part)) if part.is_empty() => clean += 1,
            Some(Verdict::Clean(part)) => missing.push(format!("{rule}: found nothing, but {part}")),
            Some(Verdict::Unjudged(why) | Verdict::Found(why)) => {
                missing.push(format!("{rule}: {why}"))
            }
            None if matches!(
                (rule, arch.as_str()),
                ("scan_export_thunks", "i386" | "arm64")
                    | ("scan_xchg_ebx_deref", "amd64" | "arm64")
            ) => {}
            None => missing.push(format!("{rule}: a build does not run it")),
        }
    }
    let mut out = format!(
        "\n\nLints on built files, {arch}, this commit ({}): {clean} clean.\n",
        built.id
    );
    if !missing.is_empty() {
        out += &format!(
            "    NOT JUDGED HERE. {gate} these (or `{}`):\n",
            command(arch)
        );
        for m in missing {
            out += &format!("        {m}\n");
        }
    }
    out
}

type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String>;

/// For a lane's `land`: Err is the reason to refuse, Ok the note for the request.
pub fn lane(repo: &Path, runs: &Path, git: Git) -> Result<std::result::Result<String, String>> {
    let head = git(&["rev-parse", "HEAD"])?;
    let commits: Vec<String> = git(&["rev-list", "origin/master..HEAD"])?
        .lines()
        .map(str::to_owned)
        .collect();
    let runs = find_runs(runs, repo, &commits, false);
    Ok(match refusal(&runs) {
        Some(why) => Err(why),
        None => Ok(known(&runs, head.trim())),
    })
}

/// Crates that this branch touches and that have no row in the unsafe-surface counts. The rule
/// admits them with one INFO line somewhere in a log of thousands, so a lane's request left one
/// out and the integrator found it (small-workspace, 2026-12-25). `paths` are the branch's files.
pub fn unrecorded(repo: &Path, runs: &Path, head: &str, paths: &[&str]) -> String {
    let touched = |krate: &str| {
        paths
            .iter()
            .any(|p| p.starts_with(&format!("sdk/lib/rust/{krate}/")))
    };
    if !paths
        .iter()
        .any(|p| p.starts_with("sdk/lib/rust/") && p.ends_with(".rs"))
    {
        return String::new();
    }
    let mut dirs: Vec<PathBuf> = fs::read_dir(runs)
        .map(|e| e.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.retain(|d| {
        d.file_name()
            .is_some_and(|n| n.to_string_lossy().ends_with("-check-all"))
    });
    dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    let repo = repo.to_string_lossy();
    let log = dirs.iter().find_map(|d| {
        let j: Value =
            serde_json::from_str(&fs::read_to_string(d.join("summary.json")).ok()?).ok()?;
        (j["command"] == "check"
            && j["commit"] == *head
            && j["dirty"] == false
            && j["worktree"] == *repo
            && j["verdict"] != "RUNNING")
            .then(|| fs::read(d.join("full.log")).ok())?
    });
    let Some(log) = log else {
        return "\n\nNo finished `./vibeos-cli check` of this commit: crates without an unsafe-surface row are not listed.\n".into();
    };
    let log = String::from_utf8_lossy(&log);
    let rows: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("scan_unsafe_surface") && l.contains("crate(s) with no row in"))
        .filter_map(|l| l.split_once("records them: "))
        .flat_map(|(_, list)| list.trim().split(", "))
        .filter(|r| r.split_once(' ').is_some_and(|(krate, _)| touched(krate)))
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "\n\nCrates this branch touches that have no unsafe-surface row yet (crate, count), so nothing\n\
         guards their unsafe code: {}\n\
         Record them with `vibeos-lint --root . --update-unsafe-counts` and commit, or name them in the message.\n",
        rows.join(", ")
    )
}

/// For `land --direct`, before anything else runs: an open finding on exactly this commit.
pub fn direct(repo: &Path, runs: &Path, head: &str) -> Option<String> {
    refusal(&find_runs(runs, repo, &[head.to_owned()], true))
}

/// The last line of a build whose lints found something the build itself lets pass.
pub fn after_build(stages: &Value) -> Option<String> {
    let found: Vec<&str> = stages
        .as_array()?
        .iter()
        .filter(|s| s["status"] == "warn" && matches!(verdict(s), Some(Verdict::Found(_))))
        .filter_map(|s| rules().find(|r| s["name"] == *r))
        .collect();
    (!found.is_empty()).then(|| format!("THE GATE WILL FAIL on this build: {} (findings above; `land` refuses until a run is clean)", found.join(", ")))
}

/// The last line of a plain `check`, which runs none of them.
pub fn after_check() -> String {
    let names: Vec<&str> = rules().collect();
    format!(
        "not run: the lints on built files ({}). After a build: {}",
        names.join(", "),
        command("<arch>")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const REPO: &str = "/r";

    fn stage(name: &str, exit: i64) -> Value {
        json!({"name": name, "exit": exit, "status": if exit == 0 { "ok" } else { "warn" }, "detail": format!("exit {exit}"),
            "salient": if exit == 0 { json!([]) } else { json!([format!("said {exit}")]) }})
    }
    fn run(id: &str, command: &str, commit: &str, stages: Vec<Value>) -> Value {
        json!({"run_id": format!("{id}-{command}-amd64"), "command": command, "arch": "amd64", "commit": commit.repeat(40),
            "dirty": false, "worktree": REPO, "stages": stages})
    }
    fn put(root: &Path, d: &Value) {
        let dir = root.join(d["run_id"].as_str().unwrap());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("summary.json"), d.to_string()).unwrap();
    }
    /// `land` on a branch with commits c (the tip), b and a.
    fn land(summaries: &[Value]) -> std::result::Result<String, String> {
        let dir = tempfile::tempdir().unwrap();
        summaries.iter().for_each(|d| put(dir.path(), d));
        lane(Path::new(REPO), dir.path(), &|args| {
            Ok(if args[0] == "rev-parse" {
                "c".repeat(40)
            } else {
                ["c", "b", "a"].map(|c| c.repeat(40)).join("\n")
            })
        })
        .unwrap()
    }
    fn flex(exit: i64) -> Vec<Value> {
        vec![
            stage("scan_ud2", 0),
            stage("scan_flex_array_panic", exit),
            stage("build-index", 1),
        ]
    }

    #[test]
    fn touched_crates_without_an_unsafe_row_are_named() {
        let dir = tempfile::tempdir().unwrap();
        let info = |list: &str| {
            format!("noise\nINFO\tscan_unsafe_surface\t2 crate(s) with no row in x, admitted unguarded until `y` records them: {list}\nnoise\n")
        };
        let check = |id: &str, commit: &str, verdict: &str, log: &str| {
            let run = format!("{id}-check-all");
            put(
                dir.path(),
                &json!({"run_id": run, "command": "check", "commit": commit, "dirty": false, "worktree": REPO, "verdict": verdict}),
            );
            fs::write(dir.path().join(run).join("full.log"), log).unwrap();
        };
        let ask = |paths: &[&str]| unrecorded(Path::new(REPO), dir.path(), "c", paths);
        let mine = ["sdk/lib/rust/new-rust/src/lib.rs"];
        assert!(ask(&mine).contains("No finished"), "no check yet");
        assert_eq!(ask(&["tools/x.rs"]), "", "no crate touched");
        check("1", "c", "OK", &info("new-rust 2, new 7"));
        let said = ask(&mine);
        assert!(
            said.contains("new-rust 2\n") && !said.contains("new 7"),
            "only touched crates: {said}"
        );
        // Neither another commit's check nor one still running counts.
        check("2", "b", "OK", "");
        check("3", "c", "RUNNING", "");
        assert!(ask(&mine).contains("new-rust 2"));
        check("4", "c", "WARN", "all recorded\n");
        assert_eq!(ask(&mine), "");
    }

    #[test]
    fn a_finding_is_open_until_a_run_is_clean() {
        let why = land(&[run("1", "build", "c", flex(1))]).unwrap_err();
        assert!(
            why.contains("[amd64] scan_flex_array_panic: said 1") && !why.contains("build-index"),
            "{why}"
        );
        // A commit on top does not close it, nor does a run that could not judge the rule.
        assert!(land(&[run("1", "build", "a", flex(1))]).is_err());
        assert!(land(&[
            run("1", "build", "a", flex(1)),
            run("2", "build", "c", flex(2))
        ])
        .is_err());
        // A clean build does, or a check: an entry in the rule's exceptions needs no build.
        assert!(land(&[
            run("1", "build", "a", flex(1)),
            run("2", "build", "c", flex(0))
        ])
        .is_ok());
        assert!(land(&[
            run("1", "build", "a", flex(1)),
            run("2", "check-arch", "b", flex(0))
        ])
        .is_ok());
        assert!(land(&[
            run("1", "build", "c", flex(0)),
            run("2", "check-arch", "c", flex(1))
        ])
        .is_err());
        // So does no other arch's, and another branch's or tree's is not ours.
        let mut other = run("2", "build", "c", flex(0));
        other["arch"] = json!("arm64");
        assert!(land(&[run("1", "build", "c", flex(1)), other]).is_err());
        assert!(land(&[run("1", "build", "d", flex(1))]).is_ok());
        let mut tree = run("1", "build", "c", flex(1));
        tree["worktree"] = json!("/other");
        assert!(land(&[tree]).is_ok());
    }

    #[test]
    fn only_a_clean_build_of_this_commit_counts_as_judged() {
        for runs in [
            vec![],
            vec![run("1", "build", "b", flex(0))],
            vec![run("1", "check-arch", "c", flex(0))],
        ] {
            assert!(land(&runs).unwrap().contains("NOT JUDGED for this commit"));
        }
        let mut dirty = run("1", "build", "c", flex(0));
        dirty["dirty"] = json!(true);
        assert!(land(&[dirty])
            .unwrap()
            .contains("NOT JUDGED for this commit"));
        let note = land(&[run("1", "build", "c", flex(2))]).unwrap();
        assert!(
            note.contains("1 clean") && note.contains("scan_flex_array_panic: said 2"),
            "{note}"
        );
        assert!(
            note.contains("scan_import_shadows: a build does not run it")
                && !note.contains("scan_xchg_ebx_deref"),
            "{note}"
        );
        // One that read only part of its input is not counted as clean.
        let mut part = stage("scan_import_shadows", 0);
        part["detail"] = json!("judged only 487 of 709 cells");
        let note = land(&[run("1", "build", "c", flex(0)), run("2", "check-arch", "c", vec![part])]).unwrap();
        assert!(note.contains("2 clean") && note.contains("found nothing, but judged only 487 of 709 cells"), "{note}");
        // The check that follows the build judges what the build could not.
        let all = rules().map(|r| stage(r, 0)).collect();
        let note = land(&[
            run("1", "build", "c", flex(2)),
            run("2", "check-arch", "c", all),
        ])
        .unwrap();
        assert!(!note.contains("NOT JUDGED"), "{note}");
    }

    #[test]
    fn a_direct_landing_reads_its_gates_lints_too() {
        let dir = tempfile::tempdir().unwrap();
        let head = "c".repeat(40);
        let ask = || direct(Path::new(REPO), dir.path(), &head);
        put(dir.path(), &run("1", "build", "b", flex(1)));
        assert_eq!(ask(), None, "an earlier batch");
        put(
            &dir.path().join("2-gate-amd64/lint-amd64"),
            &run("3", "check-arch", "c", flex(1)),
        );
        assert!(ask().unwrap().contains("scan_flex_array_panic"));
        put(dir.path(), &run("4", "check-arch", "c", flex(0)));
        assert_eq!(ask(), None);
    }

    #[test]
    fn a_build_names_what_the_gate_will_fail_on() {
        assert_eq!(after_build(&json!(flex(0))), None);
        assert_eq!(after_build(&json!(flex(2))), None);
        let line = after_build(&json!(flex(1))).unwrap();
        assert!(
            line.contains("scan_flex_array_panic") && !line.contains("build-index"),
            "{line}"
        );
    }
}
