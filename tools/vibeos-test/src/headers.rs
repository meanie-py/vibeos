//! The generated headers `check` and `check-tooling` read from every arch's build dir. A lane
//! builds one arch before its merge request, so the other two were never there: all 213
//! scanners refused, and 4 tooling tests failed (2026-12-20). Both commands now make them.

use serde_json::json;
use std::fs;
use std::path::Path;

use crate::cli_run::{Run, Stage};
use vibeos_build::{Error, Result};

const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];
/// What `build --headers-only` leaves and the scanners ask for first. The header comes last in
/// that build, so a half-finished one still counts as missing.
const NEEDED: [&str; 3] = ["compile_commands.json", "build.ninja", "sdk/include/psdk/winnt.h"];
/// Over the build's own 3600 s ninja budget, its disk wait and its queueing.
const TIMEOUT: u64 = 4 * 3600;

fn missing(repo: &Path) -> Vec<&'static str> {
    let has = |a: &&str| NEEDED.iter().all(|f| repo.join(format!("build-{a}")).join(f).is_file());
    ARCHES.into_iter().filter(|a| !has(a)).collect()
}

/// Run `build --headers-only` for each arch that lacks them. False when one failed: its stage
/// says so, and whatever reads those headers would only fail less clearly.
pub fn provision(run: &mut Run, repo: &Path) -> Result<bool> {
    provision_with(run, repo, &repo.join("vibeos-cli").display().to_string())
}

fn provision_with(run: &mut Run, repo: &Path, cli: &str) -> Result<bool> {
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
        let argv = [cli, "build", "--arch", arch, "--headers-only"];
        let cp = run.command(repo, &json!({"argv": argv, "cwd": repo, "stage": name, "timeout": TIMEOUT}))?;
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

/// The error a command that cannot go on without them ends with.
pub fn refused() -> Error {
    Error::new("generated headers are missing and build --headers-only failed; see the headers: stage above")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in `vibeos-cli` that logs its arguments and makes the three files, but for arm64.
    #[test]
    fn only_missing_arches_are_made_and_a_failed_one_is_named() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let cli = repo.join("cli.sh");
        fs::write(
            &cli,
            "#!/bin/sh\necho \"$@\" >> calls\n[ \"$3\" = arm64 ] && { echo no widl; exit 1; }\n\
             d=build-$3; mkdir -p $d/sdk/include/psdk\n\
             touch $d/compile_commands.json $d/build.ninja $d/sdk/include/psdk/winnt.h\n",
        )
        .unwrap();
        fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
        let i386 = repo.join("build-i386");
        fs::create_dir_all(i386.join("sdk/include/psdk")).unwrap();
        for f in NEEDED {
            fs::write(i386.join(f), "").unwrap();
        }
        // Configured but never generated: still missing.
        fs::create_dir_all(repo.join("build-amd64")).unwrap();
        fs::write(repo.join("build-amd64/build.ninja"), "").unwrap();
        assert_eq!(missing(repo), ["amd64", "arm64"]);

        let mut run = Run::new("check", "all").unwrap();
        assert!(!provision_with(&mut run, repo, cli.to_str().unwrap()).unwrap());
        let stages = run.state()["stages"].clone();
        assert_eq!((&stages[0]["name"], &stages[0]["status"]), (&json!("headers:amd64"), &json!("ok")), "{stages}");
        assert_eq!((&stages[1]["name"], &stages[1]["status"]), (&json!("headers:arm64"), &json!("fail")));
        assert!(stages[1]["salient"].to_string().contains("no widl"));
        assert_eq!(
            fs::read_to_string(repo.join("calls")).unwrap(),
            "build --arch amd64 --headers-only\nbuild --arch arm64 --headers-only\n"
        );
        assert_eq!(missing(repo), ["arm64"]);
        fs::remove_dir_all(&run.dir).unwrap();
    }
}
