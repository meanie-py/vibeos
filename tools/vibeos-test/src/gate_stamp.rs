//! A gate stamp certifies the clean tree sampled at START, never a later checkout.
use crate::{Error, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
use vibeos_build::warmth;

fn git(repo: &Path, args: &[&str]) -> Result<String> {
    let out =
        vibeos_build::process::capture(Command::new("git").arg("-C").arg(repo).args(args), 60)?;
    if out.code != 0 {
        return Err(Error::new(out.stderr.trim()));
    }
    Ok(out.stdout.trim().to_owned())
}
pub fn tree_state(repo: &Path) -> Result<Value> {
    Ok(json!([
        git(repo, &["rev-parse", "HEAD^{tree}"])?,
        !git(repo, &["status", "--porcelain", "--untracked-files=no"])?.is_empty()
    ]))
}
fn warn(detail: &str, text: &str) -> Value {
    json!({"stage":{"name":"stamp","status":"warn","detail":detail},"log":text})
}
pub fn write(repo: &Path, a: &Value) -> Result<Value> {
    // `arches` booted green; `built` was compiled and linted. A push needs both: the gate arches
    // booted, and every build arch built, because i386 boots nowhere but feeds SysWOW64.
    let arches = a["arches"].as_array().ok_or("missing gate stamp arches")?;
    let built = a["built"].as_array().ok_or("missing gate stamp built")?;
    let covers = |have: &[Value], want: &[&str]| want.iter().all(|w| have.iter().any(|v| v == w));
    if !covers(arches, &vibeos_build::gate_arches()) || !covers(built, &vibeos_build::ARCHES) {
        return Ok(json!({"log":"gate green but partial arch set — no push stamp minted"}));
    }
    if !git(repo, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Ok(warn("dirty tree — no push stamp","gate green but the tree is DIRTY — no push stamp (commit first, then re-gate; the stamp must hash the exact content that was gated)"));
    }
    let tree = git(repo, &["rev-parse", "HEAD^{tree}"])?;
    if let Some(gated) = a["gated"].as_array() {
        if gated
            .first()
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            return Ok(warn("start tree unavailable — no push stamp", "gate green but its starting tree identity is unavailable — nothing can certify that this checkout is what ran. Re-gate after git identity is readable."));
        }
        if gated.get(1) == Some(&json!(true)) {
            return Ok(warn("dirty at start — no push stamp","gate green but the tree was DIRTY when the gate STARTED — what ran is not what any commit hashes to. Commit first, then gate."));
        }
        if gated
            .first()
            .and_then(Value::as_str)
            .is_some_and(|t| !t.is_empty() && t != tree)
        {
            return Ok(warn("tree changed mid-gate — no push stamp","gate green but the checkout MOVED during the gate — the boots validated the old tree, so stamping the new one would certify content nothing built. Re-gate the tree you mean to push."));
        }
    }
    // The lanes took the gate's one name for the tree on trust; this is where it is checked,
    // files git does not track yet included: the build's globs pick those up too.
    if let Some(start) = a["named"].as_str().and_then(|n| n.split(' ').next()) {
        let end = warmth::worktree_tree(repo)?;
        if end != start {
            let moved = git(repo, &["diff-tree", "-r", "--name-only", start, &end])?;
            let files: Vec<&str> = moved.lines().take(4).collect();
            return Ok(warn(
                &format!("sources changed mid-gate ({}) — no push stamp", files.join(", ")),
                &format!("gate green but these files changed while it ran, so its lanes may have built different sources: {}. Commit or remove them, then re-gate.", moved.lines().collect::<Vec<_>>().join(", ")),
            ));
        }
    }
    let head = git(repo, &["rev-parse", "HEAD"])?;
    let common = git(repo, &["rev-parse", "--git-common-dir"])?;
    let dir = repo.join(common).join("vibeos-gate-stamps");
    fs::create_dir_all(&dir)?;
    prune(&dir, 86400)?;
    let mut arches = arches.clone();
    arches.sort_by_key(|v| v.to_string());
    let mut built = built.clone();
    built.sort_by_key(|v| v.to_string());
    let stamp = json!({"tree":tree,"head":head,"time":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),"arches":arches,"built":built,"worktree":repo});
    let mut temp = tempfile::NamedTempFile::new_in(&dir)?;
    serde_json::to_writer_pretty(&mut temp, &stamp)?;
    temp.flush()?;
    temp.as_file().sync_all()?;
    temp.persist(dir.join(format!("{tree}.json")))
        .map_err(|e| Error::new(e.to_string()))?;
    Ok(
        json!({"stage":{"name":"stamp","status":"ok","detail":format!("push stamp minted for tree {}",tree.chars().take(12).collect::<String>())}}),
    )
}
pub fn prune(dir: &Path, age: u64) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.extension().is_some_and(|s| s == "json")
            && fs::metadata(&p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|d| d.as_secs() > age)
        {
            let _ = fs::remove_file(p);
        }
    }
    Ok(())
}
pub fn dispatch(repo: &Path, r: &Value) -> Result<Value> {
    let a = &r["kwargs"];
    match r["op"].as_str().unwrap_or("") {
        "gate_stamp_state" => Ok(tree_state(repo).unwrap_or(json!(["", false]))),
        "gate_stamp_prune" => {
            prune(
                Path::new(a["dir"].as_str().ok_or("missing stamp dir")?),
                a["max_age_s"].as_u64().unwrap_or(86400),
            )?;
            Ok(Value::Null)
        }
        "gate_stamp_write" => Ok(write(repo, a).unwrap_or_else(|e| {
            warn(
                &format!("stamp write failed: {e}"),
                "gate stamp publication failed",
            )
        })),
        op => Err(Error::new(format!("unknown stamp operation {op}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// i386 is built, never booted (cut step 4): a push stamp needs its build and must not say
    /// that it booted. A stamp covers one tree, so one minted for another tree proves nothing.
    #[test]
    fn a_stamp_needs_every_build_and_names_only_what_booted() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let sh = |args: &[&str]| {
            let mut c = Command::new("git");
            c.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
            c.args(["-c", "core.hooksPath=/dev/null"]);
            assert!(c.args(args).current_dir(repo).status().unwrap().success());
        };
        sh(&["init", "-q"]);
        fs::write(repo.join("a.rs"), "").unwrap();
        sh(&["add", "a.rs"]);
        sh(&["commit", "-q", "-m", "c"]);
        let gated = tree_state(repo).unwrap();
        let mint = |booted: &[&str], built: &[&str]| {
            write(
                repo,
                &json!({"arches": booted, "built": built, "gated": gated}),
            )
            .unwrap()
        };
        let tree = gated[0].as_str().unwrap();
        let file = repo.join(format!(".git/vibeos-gate-stamps/{tree}.json"));

        mint(&["amd64", "arm64"], &["amd64", "arm64"]);
        assert!(!file.exists(), "i386 was not built");
        mint(&["i386", "amd64"], &["i386", "amd64", "arm64"]);
        assert!(!file.exists(), "arm64 did not boot");

        let r = mint(&["amd64", "arm64"], &["i386", "amd64", "arm64"]);
        assert_eq!(r["stage"]["status"], "ok", "{r}");
        let s: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(s["arches"], json!(["amd64", "arm64"]));
        assert_eq!(s["built"], json!(["amd64", "arm64", "i386"]));
        assert_eq!(s["tree"], tree);
        fs::remove_file(&file).unwrap();

        // The lanes use the name from the start, so a change since then costs the stamp.
        let name = warmth::gate_tree(repo, &warmth::worktree_tree(repo).unwrap());
        let end = || {
            let a = json!({"arches": ["amd64", "arm64"], "built": ["i386", "amd64", "arm64"], "gated": gated, "named": name});
            let r = write(repo, &a).unwrap();
            assert_eq!(r["stage"]["status"] == "ok", file.exists(), "{r}");
            let _ = fs::remove_file(&file);
            r["stage"]["detail"].as_str().unwrap().to_owned()
        };
        fs::write(repo.join("a.rs"), "edited").unwrap();
        assert!(end().contains("dirty tree"));
        fs::write(repo.join("a.rs"), "").unwrap();
        fs::write(repo.join("b.rs"), "").unwrap();
        assert!(end().contains("changed mid-gate (b.rs)"));
        fs::remove_file(repo.join("b.rs")).unwrap();
        assert!(end().contains("minted"));
        fs::write(repo.join("a.rs"), "edited").unwrap();
        sh(&["commit", "-q", "-am", "moved"]);
        assert!(end().contains("changed mid-gate"));
    }
}
