//! What `vibeos-cli land` says about the payload lanes a branch needs: for each lane whose
//! payload.yaml `covers:` a file the branch changes, whether it is green on this commit. A
//! reminder only. A taskbar change went to the integrator without the slow Wine lane, which
//! was the one it broke (2026-12-22): nothing had said the lane was needed.
use crate::gate_run::{PayloadLane, PAYLOAD_LANES};
use serde_json::Value;
use std::{fs, path::Path};
use vibeos_build::{Error, Result};

/// One finished run of a lane, from a clean tree.
#[derive(Clone, Debug, PartialEq)]
struct LaneRun {
    id: String,
    commit: String,
    green: bool,
}

/// `p`'s result in a run's summary.json: a smoke of its payload, or its stage in a gate.
/// None if it did not finish there, or did not test exactly the commit it names.
fn lane_run(p: &PayloadLane, d: &Value) -> Option<LaneRun> {
    let commit = d["commit"].as_str()?;
    if d["dirty"] != false {
        return None;
    }
    let media = &d["media_source"];
    if media.is_object() && (media["commit"] != commit || media["dirty"] == true) {
        return None;
    }
    let green = match d["command"].as_str()? {
        "smoke" => {
            let payloads = d["invocation"]["args"]["payload"].as_str()?;
            payloads.split(',').find(|name| *name == p.payload)?;
            match d["verdict"].as_str()? {
                "PASS" | "WARN" => true,
                "FAIL" => false,
                _ => return None,
            }
        }
        "gate" => {
            let stage = d["stages"].as_array()?.iter().find(|s| s["name"] == p.stage)?;
            match stage["status"].as_str()? {
                "ok" | "warn" => true,
                "fail" => false,
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(LaneRun { id: d["run_id"].as_str()?.to_owned(), commit: commit.to_owned(), green })
}

/// Every run of `lanes` under `runs` on one of `commits`, newest first, by lane.
fn find_runs(runs: &Path, lanes: &[&PayloadLane], commits: &[String]) -> Vec<Vec<LaneRun>> {
    let mut found = vec![Vec::new(); lanes.len()];
    let mut dirs: Vec<_> = fs::read_dir(runs)
        .map(|entries| entries.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    // A run dir's name starts with its time.
    dirs.sort_by(|a, b| b.cmp(a));
    for dir in dirs {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        if !name.contains("-smoke-") && !name.contains("-gate-") {
            continue;
        }
        let Ok(text) = fs::read_to_string(dir.join("summary.json")) else { continue };
        if !commits.iter().any(|c| text.contains(c.as_str())) {
            continue;
        }
        let Ok(summary) = serde_json::from_str::<Value>(&text) else { continue };
        for (i, p) in lanes.iter().enumerate() {
            found[i].extend(lane_run(p, &summary).filter(|r| commits.contains(&r.commit)));
        }
    }
    found
}

/// What became of the covered files between an earlier commit of the branch and its tip.
#[derive(Debug, PartialEq)]
enum Since {
    Same,
    OnlyFromMaster,
    Changed,
}

/// The lane's line, and whether it still has to run. `commits` are the branch's own, newest
/// first, the tip leading. The newest commit with a run decides, and there its newest run.
fn state(commits: &[String], runs: &[LaneRun], since: impl Fn(&str) -> Result<Since>) -> Result<(String, bool)> {
    let last = commits.iter().find_map(|c| runs.iter().find(|r| r.commit == *c));
    let Some(run) = last else {
        return Ok(("no run found on this commit".to_owned(), true));
    };
    let here = Some(&run.commit) == commits.first();
    let on = if here { "this commit".to_owned() } else { run.commit[..run.commit.len().min(12)].to_owned() };
    if !run.green {
        return Ok((format!("FAILED on {on} ({})", run.id), true));
    }
    let green = format!("green on {on} ({})", run.id);
    if here {
        return Ok((green, false));
    }
    Ok(match since(&run.commit)? {
        Since::Same => (format!("{green}, covered files unchanged since"), false),
        Since::OnlyFromMaster => (format!("{green}, covered files changed since only by merging master"), false),
        Since::Changed => (format!("{green}, covered files changed since"), true),
    })
}

/// A payload's `covers:` (path prefixes, a directory's ending in `/`), each of which must exist.
fn covers(repo: &Path, p: &PayloadLane) -> Result<Vec<String>> {
    let spec = vibeos_build::payload_spec::load(repo, p.payload)?;
    let bad = |why: String| Error::new(format!("tools/payloads/{}/payload.yaml `covers`: {why}", p.payload));
    let mut out = Vec::new();
    for item in spec["covers"].as_array().into_iter().flatten() {
        let prefix = item.as_str().ok_or_else(|| bad("not a list of paths".into()))?;
        let path = repo.join(prefix);
        let there = if prefix.ends_with('/') { path.is_dir() } else { path.is_file() };
        if !there {
            return Err(bad(format!("no such file or directory: {prefix} (a directory ends in /)")));
        }
        out.push(prefix.to_owned());
    }
    Ok(out)
}

fn command(repo: &Path, p: &PayloadLane) -> Result<String> {
    let spec = vibeos_build::payload_spec::load(repo, p.payload)?;
    let hint = spec["build_hint"].as_str().unwrap_or("true");
    Ok(format!(
        "./vibeos-cli build --arch i386 && {hint} && VIBEOS_PAYLOAD={0} ./vibeos-cli build --arch amd64 \
         && ./vibeos-cli smoke --arch amd64 --payload {0}",
        p.payload
    ))
}

/// The lines `land` adds for a branch that changes `paths`: empty unless a lane covers one.
/// `git` returns a command's output.
pub fn note(
    repo: &Path,
    runs: &Path,
    paths: &[&str],
    git: &dyn Fn(&[&str]) -> Result<String>,
) -> Result<String> {
    let mut lanes = Vec::new();
    for p in PAYLOAD_LANES {
        let covers = covers(repo, p)?;
        if paths.iter().any(|path| covers.iter().any(|c| path.starts_with(c.as_str()))) {
            lanes.push((p, covers));
        }
    }
    if lanes.is_empty() {
        return Ok(String::new());
    }
    let commits: Vec<String> =
        git(&["rev-list", "--topo-order", "origin/master..HEAD"])?.lines().map(str::to_owned).collect();
    let found = find_runs(runs, &lanes.iter().map(|(p, _)| *p).collect::<Vec<_>>(), &commits);
    let mut out = "\n\nLanes covering these files (a reminder; add it to the message):\n".to_owned();
    for ((p, covers), runs) in lanes.iter().zip(&found) {
        let ask = |args: &[&str]| -> Result<bool> {
            let args: Vec<&str> =
                args.iter().copied().chain(["--"]).chain(covers.iter().map(String::as_str)).collect();
            Ok(!git(&args)?.is_empty())
        };
        // A run says nothing about the branch if it is older than the branch's first change
        // to a covered file.
        let mut counted = Vec::new();
        for run in runs {
            if ask(&["diff", "--name-only", &format!("origin/master...{}", run.commit)])? {
                counted.push(run.clone());
            }
        }
        let (line, owed) = state(&commits, &counted, |commit| {
            Ok(if !ask(&["diff", "--name-only", commit, "HEAD"])? {
                Since::Same
            // The branch's own commits, and merges that differ from both sides.
            } else if ask(&["log", "--cc", "--name-only", "--format=", &format!("{commit}..HEAD"), "^origin/master"])? {
                Since::Changed
            } else {
                Since::OnlyFromMaster
            })
        })?;
        out += &format!("    {:16} {line}\n", p.lane);
        if owed {
            out += &format!("        {}\n", command(repo, p)?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate_run::payload_lane;
    use serde_json::json;

    fn commits(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.repeat(40)).collect()
    }
    fn smoke(id: &str, commit: &str, verdict: &str) -> Value {
        json!({"command": "smoke", "run_id": id, "commit": commit.repeat(40), "dirty": false, "verdict": verdict,
            "media_source": {"commit": commit.repeat(40), "dirty": false},
            "invocation": {"args": {"payload": "wow64winetest"}}})
    }
    fn grade(summaries: &[Value], tips: &[&str], since: Since) -> (String, bool) {
        let dir = tempfile::tempdir().unwrap();
        for d in summaries {
            let run = dir.path().join(d["run_id"].as_str().unwrap());
            fs::create_dir(&run).unwrap();
            fs::write(run.join("summary.json"), d.to_string()).unwrap();
        }
        let commits = commits(tips);
        let runs = find_runs(dir.path(), &[payload_lane("wow64-wine").unwrap()], &commits);
        let since = std::cell::Cell::new(Some(since));
        state(&commits, &runs[0], |_| Ok(since.take().unwrap())).unwrap()
    }

    #[test]
    fn the_newest_run_on_this_commit_decides() {
        let (old, new) = (smoke("1-smoke-amd64", "a", "WARN"), smoke("2-smoke-amd64", "a", "FAIL"));
        let green = |id: &str| (format!("green on this commit ({id})"), false);
        assert_eq!(grade(&[old.clone()], &["a"], Since::Changed), green("1-smoke-amd64"));
        let failed = ("FAILED on this commit (2-smoke-amd64)".to_owned(), true);
        assert_eq!(grade(&[old.clone(), new.clone()], &["a"], Since::Same), failed);
        // One still running, and another payload's, are not results.
        let mut other = smoke("4-smoke-amd64", "a", "PASS");
        other["invocation"]["args"]["payload"] = json!("wow64winetest-slow");
        assert_eq!(grade(&[new, smoke("3-smoke-amd64", "a", "RUNNING"), other], &["a"], Since::Same), failed);
        // A gate's stage counts, whatever the gate's own verdict.
        let gate = json!({"command": "gate", "run_id": "5-gate-all", "commit": "a".repeat(40), "dirty": false,
            "verdict": "FAIL", "stages": [{"name": "wow64-wine:amd64", "status": "ok"}]});
        assert_eq!(grade(&[old, gate], &["a"], Since::Same), green("5-gate-all"));
    }
    #[test]
    fn a_run_that_tested_something_else_is_no_run() {
        let none = ("no run found on this commit".to_owned(), true);
        assert_eq!(grade(&[], &["a"], Since::Same), none);
        assert_eq!(grade(&[smoke("1-smoke-amd64", "b", "PASS")], &["a"], Since::Same), none);
        let mut dirty = smoke("1-smoke-amd64", "a", "PASS");
        dirty["dirty"] = json!(true);
        let mut stale = smoke("2-smoke-amd64", "a", "PASS");
        stale["media_source"]["commit"] = json!("b".repeat(40));
        assert_eq!(grade(&[dirty, stale], &["a"], Since::Same), none);
    }
    #[test]
    fn an_earlier_commits_run_says_what_changed_since() {
        let runs = [smoke("1-smoke-amd64", "b", "PASS"), smoke("0-smoke-amd64", "c", "FAIL")];
        let at = |since| grade(&runs, &["a", "b", "c"], since);
        let green = "green on bbbbbbbbbbbb (1-smoke-amd64), covered files";
        assert_eq!(at(Since::Same), (format!("{green} unchanged since"), false));
        assert_eq!(at(Since::OnlyFromMaster), (format!("{green} changed since only by merging master"), false));
        assert_eq!(at(Since::Changed), (format!("{green} changed since"), true));
        // An older green does not hide a later failure.
        let (line, owed) = grade(&runs, &["a", "c", "b"], Since::Same);
        assert!(owed && line == "FAILED on cccccccccccc (0-smoke-amd64)", "{line}");
    }
    #[test]
    fn every_covers_prefix_exists() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        for p in PAYLOAD_LANES {
            let covers = covers(repo, p).unwrap();
            assert_eq!(covers.is_empty(), !p.lane.starts_with("wow64-wine"), "{}", p.lane);
        }
    }
    #[test]
    fn a_branch_is_told_only_about_its_own_changes() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, runs) = (dir.path().join("repo"), dir.path().join("runs"));
        let git = |args: &[&str]| -> Result<String> {
            let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args).current_dir(&repo).output().map_err(|e| Error::new(e.to_string()))?;
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
        };
        let commit = |file: &str| {
            fs::write(repo.join(file), file.to_owned() + &git(&["rev-list", "--all"]).unwrap()).unwrap();
            git(&["add", "-A"]).unwrap();
            git(&["commit", "-qm", file]).unwrap();
            git(&["rev-parse", "HEAD"]).unwrap()
        };
        let told = || {
            let paths = git(&["diff", "--name-only", "origin/master...HEAD"]).unwrap();
            note(&repo, &runs, &paths.lines().collect::<Vec<_>>(), &git).unwrap()
        };
        let ran = |id: &str, commit: &str| {
            let mut d = smoke(id, "a", "PASS");
            d["commit"] = json!(commit);
            d["media_source"]["commit"] = json!(commit);
            fs::create_dir_all(runs.join(id)).unwrap();
            fs::write(runs.join(id).join("summary.json"), d.to_string()).unwrap();
        };
        for p in PAYLOAD_LANES {
            let own = repo.join("tools/payloads").join(p.payload);
            fs::create_dir_all(&own).unwrap();
            let covers = if p.lane == "wow64-wine" { "covers: [covered/]\n" } else { "" };
            let text = format!("name: {}\nbuild_hint: hint\n{covers}binaries:\n  - {{src: a, dest: b}}\n", p.payload);
            fs::write(own.join("payload.yaml"), text).unwrap();
        }
        fs::create_dir_all(repo.join("covered")).unwrap();
        git(&["init", "-q", "-b", "lane"]).unwrap();
        git(&["config", "commit.gpgsign", "false"]).unwrap();
        commit("covered/base");
        git(&["update-ref", "refs/remotes/origin/master", "HEAD"]).unwrap();
        // Nothing covered changes: no lines, and a run from before the change is no evidence.
        let before = commit("elsewhere");
        ran("1-smoke-amd64", &before);
        assert_eq!(told(), "");
        let change = commit("covered/ours");
        let text = told();
        assert!(text.contains("wow64-wine       no run found on this commit\n        ./vibeos-cli build"), "{text}");
        assert!(!text.contains("slow") && !text.contains("appstorm32"), "{text}");
        ran("2-smoke-amd64", &change);
        assert!(told().contains("green on this commit (2-smoke-amd64)\n"), "{}", told());
        commit("elsewhere");
        assert!(told().contains("covered files unchanged since\n"), "{}", told());
        // Master changes a covered file, and the branch merges it.
        git(&["switch", "-q", "-c", "upstream", "origin/master"]).unwrap();
        commit("covered/theirs");
        git(&["update-ref", "refs/remotes/origin/master", "HEAD"]).unwrap();
        git(&["switch", "-q", "lane"]).unwrap();
        git(&["merge", "-q", "--no-edit", "origin/master"]).unwrap();
        assert!(told().contains("changed since only by merging master\n"), "{}", told());
        commit("covered/ours");
        assert!(told().contains("covered files changed since\n        ./vibeos-cli build"), "{}", told());
    }
}
