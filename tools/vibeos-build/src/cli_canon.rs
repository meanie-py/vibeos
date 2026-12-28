//! Canonical-path configuration and shared pinned toolchain provisioning.
use crate::{Error, Result};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
type Env = BTreeMap<String, String>;
pub const CANON: &str = "/tmp/vibeos";
pub fn canon(env: &Env) -> String {
    env.get("VIBEOS_CANON")
        .cloned()
        .unwrap_or_else(|| CANON.into())
}
pub fn wrap(repo: &Path, argv: &[String]) -> Vec<String> {
    let mut cmd = vec![
        "bash".into(),
        repo.join("tools/canon-run.sh")
            .to_string_lossy()
            .into_owned(),
    ];
    cmd.extend_from_slice(argv);
    cmd
}
pub fn cmake_home(build: &Path) -> Option<String> {
    let bytes = fs::read(build.join("CMakeCache.txt")).ok()?;
    String::from_utf8_lossy(&bytes)
        .lines()
        .find(|s| s.starts_with("CMAKE_HOME_DIRECTORY:"))
        .and_then(|s| s.split_once('=').map(|(_, s)| s.trim().to_string()))
}
pub fn carried(build: &Path) -> Vec<String> {
    let mut opts = vec![];
    if let Ok(bytes) = fs::read(build.join("CMakeCache.txt")) {
        for line in String::from_utf8_lossy(&bytes).lines() {
            for var in [
                "CMAKE_BUILD_TYPE",
                "REACTOS_TEST_KERNEL",
                "SARCH",
                "OARCH",
                "TUNE",
            ] {
                if line.starts_with(&format!("{var}:")) {
                    if let Some((_, v)) = line.split_once('=') {
                        let v = v.trim();
                        if !v.is_empty() {
                            opts.push(format!("-D{var}={v}"))
                        }
                    }
                }
            }
        }
    }
    opts
}
pub fn configure(arch: &str, extra: &[String], env: &Env) -> Vec<String> {
    let canon = canon(env);
    let mut cmd = vec![
        "cmake".into(),
        "-G".into(),
        "Ninja".into(),
        format!("-DCMAKE_TOOLCHAIN_FILE={canon}/toolchain-llvm-mingw.cmake"),
        format!("-DARCH:STRING={arch}"),
        "-DENABLE_CCACHE=1".into(),
        "-DCMAKE_BUILD_TYPE=Debug".into(),
    ];
    cmd.extend_from_slice(extra);
    cmd.push(canon);
    cmd
}
/// Where an llvm-mingw-* toolchain may sit, in priority order: VIBEOS_ROOT, the worktree's
/// own parent (sibling worktrees), then the MAIN checkout's parent. The last one is what a
/// worktree nested under `.claude/worktrees/` needs: its parent holds only other agent
/// worktrees, so a sibling-only search failed and every subagent had to set VIBEOS_ROOT.
pub fn toolchain_search_dirs(repo: &Path, env: &Env) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut push = |d: PathBuf| {
        let d = d.canonicalize().unwrap_or(d);
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    };
    if let Some(root) = env.get("VIBEOS_ROOT") {
        push(PathBuf::from(root));
    }
    let repo = repo.canonicalize().unwrap_or_else(|_| repo.into());
    if let Some(p) = repo.parent() {
        push(p.to_owned());
    }
    let common = std::process::Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output();
    if let Ok(out) = common {
        if out.status.success() {
            let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
            // <main>/.git -> <main> -> the dir that holds the main checkout and its siblings.
            if let Some(main_parent) = common.parent().and_then(Path::parent) {
                push(main_parent.to_owned());
            }
        }
    }
    dirs
}
pub fn ensure_toolchain(repo: &Path, env: &Env) -> Result<bool> {
    let link = repo.join(".build-tools/llvm-mingw");
    let mut target = None;
    if link.exists() {
        if !link.is_symlink() {
            match fs::remove_dir(&link) {
                Ok(()) => {}
                Err(_) => return Ok(fs::read_dir(&link)?.next().is_some()),
            }
        } else {
            target = Some(link.canonicalize()?);
            if fs::read_link(&link)?.is_absolute() {
                return Ok(true);
            }
        }
    }
    if target.is_none() {
        let dirs = toolchain_search_dirs(repo, env);
        let mut hits = dirs
            .iter()
            .flat_map(|d| fs::read_dir(d).into_iter().flatten().filter_map(|e| e.ok()))
            .filter(|e| e.file_name().to_string_lossy().starts_with("llvm-mingw-"))
            .map(|e| e.path())
            .collect::<Vec<_>>();
        // First search dir wins, then name order within it (VIBEOS_ROOT overrides siblings).
        hits.sort_by_key(|h| (dirs.iter().position(|d| h.parent() == Some(d.as_path())), h.clone()));
        let Some(first) = hits.first() else {
            let tried = dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ");
            return Err(format!(
                "no llvm-mingw toolchain: .build-tools/llvm-mingw is missing and no llvm-mingw-* dir \
                 in any of [{tried}]; fix: unpack llvm-mingw-20250114-ucrt-ubuntu-20.04-x86_64 beside \
                 the main checkout (or point VIBEOS_ROOT at the dir holding it)"
            )
            .into());
        };
        target = Some(first.canonicalize()?);
    }
    let parent = link.parent().unwrap();
    fs::create_dir_all(parent)?;
    let staging = tempfile::Builder::new()
        .prefix(".toolchain-link-")
        .tempdir_in(parent)?;
    let tmp = staging.path().join("llvm-mingw");
    symlink(target.unwrap(), &tmp)?;
    fs::rename(tmp, link)?;
    Ok(true)
}
pub fn available(repo: &Path) -> Result<bool> {
    let dir = repo.join(".cache/canon-probes");
    let out = crate::cli_artifacts::command(
        &json!({"dir":dir,"repo":repo,"cwd":repo,"argv":["unshare","--map-root-user","--mount","true"],"timeout":10}),
    )?;
    Ok(out["returncode"] == 0)
}
/// The key of the sources that tools/build-infra built this from: it looks for it in the binary
/// before it files or takes a copy.
const SOURCE_KEY: Option<&str> = option_env!("VIBEOS_SOURCE_KEY");

pub fn dispatch(repo: &Path, r: &Value) -> Result<Value> {
    let a = &r["kwargs"];
    let env: Env = serde_json::from_value(
        a.get("env")
            .cloned()
            .unwrap_or_else(|| json!(std::env::vars().collect::<Env>())),
    )?;
    let build = PathBuf::from(a["build"].as_str().unwrap_or("."));
    let root = a["repo"].as_str().map(Path::new).unwrap_or(repo);
    let argv = || {
        serde_json::from_value::<Vec<String>>(a.get("argv").cloned().unwrap_or(json!([])))
            .map_err(Error::from)
    };
    match r["op"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches("cli_canon_")
    {
        "path" => Ok(json!(canon(&env))),
        "source_key" => Ok(json!(SOURCE_KEY)),
        "wrap" => Ok(json!(wrap(root, &argv()?))),
        "home" => Ok(json!(cmake_home(&build))),
        "is_canonical" => Ok(json!(cmake_home(&build) == Some(canon(&env)))),
        "carried" => Ok(json!(carried(&build))),
        "configure" => Ok(json!(configure(
            a["arch"].as_str().unwrap_or(""),
            &argv()?,
            &env
        ))),
        "toolchain" => Ok(json!(ensure_toolchain(root, &env)?)),
        "available" => Ok(json!(available(root)?)),
        op => Err(Error::new(format!(
            "unknown canonical build operation {op}"
        ))),
    }
}

#[cfg(test)]
mod toolchain_lookup_tests {
    use super::*;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?} failed");
    }

    /// The layout every Claude subagent worktree has: <root>/vibeos (main checkout),
    /// <root>/llvm-mingw-* beside it, and the worktree at <root>/vibeos/.claude/worktrees/x.
    /// Its own parent holds no toolchain; the main checkout's parent does.
    #[test]
    fn a_worktree_nested_under_claude_worktrees_finds_the_main_checkouts_toolchain() {
        let root = tempfile::tempdir().unwrap();
        let main = root.path().join("vibeos");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
        let tc = root.path().join("llvm-mingw-20250114-ucrt-ubuntu-20.04-x86_64");
        fs::create_dir_all(tc.join("bin")).unwrap();
        let wt = main.join(".claude/worktrees/agent-x");
        git(&main, &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()]);

        let env = Env::new();
        assert!(ensure_toolchain(&wt, &env).unwrap());
        let link = wt.join(".build-tools/llvm-mingw");
        assert_eq!(link.canonicalize().unwrap(), tc.canonicalize().unwrap());
    }

    #[test]
    fn no_toolchain_anywhere_fails_loudly_naming_every_dir_it_searched() {
        let root = tempfile::tempdir().unwrap();
        let main = root.path().join("vibeos");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
        let wt = main.join(".claude/worktrees/agent-x");
        git(&main, &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()]);

        let err = ensure_toolchain(&wt, &Env::new()).unwrap_err().to_string();
        let worktrees = main.join(".claude/worktrees").canonicalize().unwrap();
        let main_parent = root.path().canonicalize().unwrap();
        assert!(err.contains(&worktrees.display().to_string()), "{err}");
        assert!(err.contains(&main_parent.display().to_string()), "{err}");
        assert!(err.contains("llvm-mingw-20250114"), "{err}");
    }
}
