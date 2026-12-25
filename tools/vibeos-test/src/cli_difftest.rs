//! `vibeos-cli difftest` in the native front door (`tests/qemu/cli/difftest.py`). The
//! decisions were already native (`difftest.rs`: discovery, the per-crate cargo plan, the
//! graded-case count and verdict); this runs that plan through a native `Run`, which owns
//! the artifact dir and the stages, as the Python facade ran it through its own.
//!
//! Two invariants the harnesses depend on live in `difftest.rs` and are not restated here:
//! one cargo invocation per crate (feature unification across crates breaks the link), and
//! crates are discovered from the workspace manifest, never listed.

use std::path::Path;

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Result};

use crate::cli_run::{Run, Stage};
use crate::difftest;

/// Lines of a command's combined output for a failed drift check's salient, as Python's
/// `[ln.strip()[:200] for ln in out.splitlines() if ln.strip()][:6]`.
fn drift_salient(out: &str) -> Vec<String> {
    out.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().take(200).collect())
        .take(6)
        .collect()
}

fn combined(cp: &Value) -> String {
    format!(
        "{}{}",
        cp["stdout"].as_str().unwrap_or(""),
        cp["stderr"].as_str().unwrap_or("")
    )
}

/// `check_generated`: re-derive every generated refstub artifact BEFORE the harnesses, and
/// refuse a stale one. A stale header makes every row over its TU suspect, so "your oracle
/// is stale" is the useful failure, not forty divergences. Hard-requires this tree's
/// build-amd64; that refusal must never soften into a skip.
fn check_generated(repo: &Path, env: &Environment, run: &mut Run) -> Result<bool> {
    let mut all_ok = true;
    for (label, argv) in difftest::generated_checks(repo) {
        let stage = format!("drift:{label}");
        let cp = run.command(
            repo,
            &json!({"argv": argv, "cwd": repo, "env": env, "stage": stage}),
        )?;
        let rc = cp["returncode"].as_i64().unwrap_or(1);
        let ok = rc == 0;
        all_ok &= ok;
        let mut s = Stage::new(
            &stage,
            if ok { "ok" } else { "fail" },
            if ok { "in sync" } else { "STALE — regenerate" },
        );
        s.exit = rc;
        if !ok {
            s = s.salient(drift_salient(&combined(&cp)));
        }
        run.add(s);
    }
    Ok(all_ok)
}

fn on_path(env: &Environment, exe: &str) -> bool {
    env.get("PATH").is_some_and(|path| {
        std::env::split_paths(path).any(|d| {
            let p = d.join(exe);
            p.is_file()
                && std::fs::metadata(&p)
                    .map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0)
                    .unwrap_or(false)
        })
    })
}

/// `run_difftests`: each harness in its own cargo invocation. True iff all green.
/// For `arch == "i686"` only the harnesses ported to it run, and a stage names the rest.
fn run_difftests(
    repo: &Path,
    env: &Environment,
    run: &mut Run,
    crates: Option<&[String]>,
    cases: &[String],
    test_target: &str,
    arch: &str,
) -> Result<bool> {
    let ws = repo.join("sdk/lib/rust");
    let mut names = match crates {
        Some(c) => c.to_vec(),
        None => difftest::discover(repo),
    };
    if arch == "i686" {
        let (ready, not): (Vec<String>, Vec<String>) =
            names.into_iter().partition(|n| difftest::i686_ready(repo, n));
        names = ready;
        // Not a silent subset: the harnesses i686 does not grade are named every run.
        run.add(Stage::new(
            "i686-scope",
            "ok",
            &format!(
                "{} harness(es) on {}; not ported (no `i686 = true`): {}",
                names.len(),
                difftest::I686,
                if not.is_empty() { not.join(", ") } else { "none".into() }
            ),
        ));
    }
    if names.is_empty() {
        run.add(Stage::new(
            "discover",
            "fail",
            "no *-difftest members in the workspace",
        ));
        return Ok(false);
    }
    if !on_path(env, "cargo") {
        run.add(Stage::new("cargo", "fail", "cargo not on PATH"));
        return Ok(false);
    }
    let mut all_ok = true;
    for build in difftest::plan(repo, &names, cases, test_target, arch) {
        let name = build["name"].as_str().unwrap_or("").to_owned();
        let cp = run.command(
            repo,
            &json!({"argv": build["argv"], "cwd": ws, "env": env, "stage": name}),
        )?;
        let rc = cp["returncode"].as_i64().unwrap_or(1);
        let v = difftest::verdict(&name, &combined(&cp), rc, cases.len());
        let ok = v["ok"] == true;
        all_ok &= ok;
        let mut s = Stage::new(
            &name,
            if ok { "ok" } else { "fail" },
            v["detail"].as_str().unwrap_or(""),
        );
        s.exit = rc;
        s.salient = v["salient"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l.as_str().map(str::to_owned))
            .collect();
        run.add(s);
    }
    Ok(all_ok)
}

/// `vibeos-cli difftest [--only NAME[,NAME]] [--case NAME ... --test-target T]
/// [--arch host|i686|all]`.
pub fn difftest(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let arch = args["arch"].as_str().unwrap_or("host");
    let arches: &[&str] = match arch {
        "host" => &["host"],
        "i686" => &["i686"],
        "all" => &["host", "i686"],
        other => {
            println!("unknown --arch {other}: host, i686 or all");
            return Ok(2);
        }
    };
    let mut only: Option<Vec<String>> = None;
    if let Some(raw) = args["only"].as_str().filter(|s| !s.is_empty()) {
        let known = difftest::discover(repo);
        let wanted: Vec<String> = raw
            .split(',')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_owned)
            .collect();
        let unknown: Vec<&str> = wanted
            .iter()
            .filter(|c| !known.contains(c))
            .map(String::as_str)
            .collect();
        if !unknown.is_empty() {
            // Fail loud rather than silently grading a subset: a typo'd --only that quietly
            // ran nothing would report green over zero harnesses.
            println!("unknown difftest crate(s): {}", unknown.join(", "));
            let k = known.join(", ");
            println!("known: {}", if k.is_empty() { "(none)" } else { &k });
            return Ok(2);
        }
        if arch == "i686" {
            // `--only` names what to grade; on i686 a harness that was never ported would
            // run nothing and read as green, so refuse it instead.
            let unported: Vec<&str> = wanted
                .iter()
                .filter(|c| !difftest::i686_ready(repo, c))
                .map(String::as_str)
                .collect();
            if !unported.is_empty() {
                println!(
                    "not ported to i686 (no `i686 = true` in [package.metadata.difftest]): {}",
                    unported.join(", ")
                );
                return Ok(2);
            }
        }
        only = Some(wanted);
    }
    let cases: Vec<String> = args["case"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect();
    if !cases.is_empty() {
        let distinct: std::collections::BTreeSet<&String> = cases.iter().collect();
        if only.as_ref().is_none_or(|o| o.len() != 1) || distinct.len() != cases.len() {
            println!("--case requires exactly one --only crate and distinct exact case names");
            return Ok(2);
        }
    }
    let mut run = Run::new("difftest", "host")?;
    // The oracle's own inputs first. The harnesses still run afterwards, so one command
    // reports both facts rather than hiding the second behind the first.
    let fresh = check_generated(repo, env, &mut run)?;
    let target = args["test_target"].as_str().unwrap_or("diff");
    let mut ok = true;
    for a in arches {
        let (c, t): (&[String], &str) = if cases.is_empty() { (&[], "diff") } else { (&cases, target) };
        // Under `all`, a harness that names an i686 target (seh, kbdimage32, rpcrt4-ndr32)
        // is i686-only: grade it in the i686 pass, not twice.
        let crates: Option<Vec<String>> = if arch == "all" && *a == "host" {
            let base = only.clone().unwrap_or_else(|| difftest::discover(repo));
            Some(
                base.into_iter()
                    .filter(|n| {
                        !difftest::crate_target(repo, n).is_some_and(|t| t.starts_with("i686"))
                    })
                    .collect(),
            )
        } else {
            only.clone()
        };
        ok &= run_difftests(repo, env, &mut run, crates.as_deref(), c, t, a)?;
    }
    if !fresh {
        run.classification = "DIFFTEST_STALE_ORACLE".into();
    } else if !ok {
        run.classification = "DIFFTEST_DIVERGENCE".into();
    }
    run.finalize(repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_drift_check_keeps_six_trimmed_nonblank_lines() {
        let out = format!("\n  a  \n\nb\nc\nd\ne\nf\ng\n{}\n", "x".repeat(300));
        assert_eq!(drift_salient(&out), ["a", "b", "c", "d", "e", "f"]);
        assert_eq!(drift_salient(&"y".repeat(250))[0].len(), 200);
    }
}
