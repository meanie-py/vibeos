//! The generated headers `check` and `check-tooling` read from every arch's build dir. A lane
//! builds one arch before its merge request, so the other two were never there: all 213
//! scanners refused, and 4 tooling tests failed (2026-12-20). Both commands now make them.

use serde_json::{json, Value};
use std::fs;
use std::path::Path;

use crate::cli_run::{Run, Stage};
use vibeos_build::{Error, Result};

const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];
/// Marks that `build --headers-only` ran here: its configure, an SDK header, and an RPC client
/// header, which it did not make before 2026-12-20. A full build makes them all too.
const NEEDED: [&str; 4] = [
    "compile_commands.json",
    "build.ninja",
    "sdk/include/psdk/winnt.h",
    "dll/win32/advapi32/winreg_c.h",
];
/// Over the build's own 3600 s ninja budget, its disk wait and its queueing.
const TIMEOUT: u64 = 4 * 3600;

fn missing(repo: &Path) -> Vec<&'static str> {
    let has = |a: &&str| NEEDED.iter().all(|f| repo.join(format!("build-{a}")).join(f).is_file());
    ARCHES.into_iter().filter(|a| !has(a)).collect()
}

/// Run `build --headers-only` for each arch that lacks them. False when one failed: its stage
/// says so, and whatever reads those headers would only fail less clearly.
fn provision(run: &mut Run, repo: &Path) -> Result<bool> {
    let cli = repo.join("vibeos-cli").display().to_string();
    provision_with(run, repo, |run, arch| {
        let argv = [&cli, "build", "--arch", arch, "--headers-only"];
        run.command(repo, &json!({"argv": argv, "cwd": repo, "stage": format!("headers:{arch}"), "timeout": TIMEOUT}))
    })
}

fn provision_with(run: &mut Run, repo: &Path, mut build: impl FnMut(&mut Run, &str) -> Result<Value>) -> Result<bool> {
    if missing(repo).is_empty() {
        return Ok(true);
    }
    // `check` and `check-tooling` often run side by side: the second waits, then finds them.
    let dir = repo.join(".cache/vibeos-build");
    fs::create_dir_all(&dir)?;
    let lock = fs::File::create(dir.join("headers.lock"))?;
    lock.lock()?;
    let todo = missing(repo);
    if !todo.is_empty() {
        println!(
            "[headers] no generated headers for {}: running build --headers-only (once per worktree, minutes each)",
            todo.join(", ")
        );
    }
    let mut ok = true;
    for arch in todo {
        let name = format!("headers:{arch}");
        let cp = build(run, arch)?;
        let made = cp["returncode"] == 0 && !missing(repo).contains(&arch);
        let mut stage = if made {
            Stage::new(&name, "ok", "made by build --headers-only")
        } else {
            let text = format!("{}{}", cp["stdout"].as_str().unwrap_or(""), cp["stderr"].as_str().unwrap_or(""));
            let lines: Vec<String> = text.lines().filter(|l| !l.trim().is_empty()).map(str::to_owned).collect();
            Stage::new(&name, "fail", format!("./vibeos-cli build --arch {arch} --headers-only failed"))
                .salient(lines[lines.len().saturating_sub(6)..].to_vec())
        };
        stage.exit = cp["returncode"].as_i64().unwrap_or(1);
        run.add(stage);
        ok &= made;
    }
    let _ = lock.unlock();
    Ok(ok)
}

/// Headers for every arch, and the seed lock shared for as long as the caller reads them: a
/// seed redates the sources and discards headers-only output. None when a build failed.
/// `provision` runs without the lock, since it can wait for a build that waits for it.
pub fn ready(run: &mut Run, repo: &Path) -> Result<Option<fs::File>> {
    loop {
        let held = crate::cli_seed::worktree_lock(repo, true).map_err(Error::new)?;
        if missing(repo).is_empty() {
            return Ok(Some(held));
        }
        drop(held);
        if !provision(run, repo)? {
            return Ok(None);
        }
    }
}

/// The error a command that cannot go on without them ends with.
pub fn refused() -> Error {
    Error::new("generated headers are missing and build --headers-only failed; see the headers: stage above")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(repo: &Path, arch: &str) {
        let build = repo.join(format!("build-{arch}"));
        for f in NEEDED {
            fs::create_dir_all(build.join(f).parent().unwrap()).unwrap();
            fs::write(build.join(f), "").unwrap();
        }
    }

    #[test]
    fn only_missing_arches_are_made_and_a_failed_one_is_named() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        make(repo, "i386");
        // Configured but never generated: still missing.
        fs::create_dir_all(repo.join("build-amd64")).unwrap();
        fs::write(repo.join("build-amd64/build.ninja"), "").unwrap();
        assert_eq!(missing(repo), ["amd64", "arm64"]);

        let mut run = Run::new("check", "all").unwrap();
        let dir = run.dir.clone();
        let mut asked = Vec::new();
        let ok = provision_with(&mut run, repo, |_, arch| {
            asked.push(arch.to_owned());
            if arch == "arm64" {
                return Ok(json!({"returncode": 1, "stdout": "no widl\n", "stderr": ""}));
            }
            make(repo, arch);
            Ok(json!({"returncode": 0, "stdout": "", "stderr": ""}))
        })
        .unwrap();
        assert!(!ok);
        assert_eq!(asked, ["amd64", "arm64"]);
        let stages = run.state()["stages"].clone();
        assert_eq!((&stages[0]["name"], &stages[0]["status"]), (&json!("headers:amd64"), &json!("ok")), "{stages}");
        assert_eq!((&stages[1]["name"], &stages[1]["status"]), (&json!("headers:arm64"), &json!("fail")), "{stages}");
        assert!(stages[1]["salient"].to_string().contains("no widl"));
        // A build that says 0 without making them is a failure too; nothing missing asks nothing.
        assert!(!provision_with(&mut run, repo, |_, _| Ok(json!({"returncode": 0}))).unwrap());
        make(repo, "arm64");
        assert!(provision_with(&mut run, repo, |_, _| panic!("nothing is missing")).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }
}
