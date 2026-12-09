//! The integrator's ACCEPTED queue, so `land-status --tip` can answer for a tip that is
//! accepted but not yet merged into `integration`. Before this, such a tip read "NOT
//! LANDED, not in the integrator's current batch", and two lanes concluded in one night
//! that their submissions were lost; one resubmitted (2026-12-08).
//!
//! The integrator replaces the WHOLE queue on every change (`land-status --set-queue -`,
//! JSON on stdin): it reorders constantly, and one atomic replace cannot drift the way a log
//! of add/remove edits can. The file lives in the git common dir, so every worktree reads
//! the same one, like the `integration` ref beside it. `land --direct` drops the slots its
//! push landed, so the cleanup does not depend on anyone remembering it.
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const FILE: &str = "vibeos-land-queue.json";
/// A queue not rewritten for this long is reported STALE: the integrator writes it on every
/// change, so silence this long means it stopped (or is gone), not that nothing moved.
pub const STALE_MS: u64 = 6 * 3600 * 1000;
const STATES: &[&str] = &["gating", "queued", "held"];

fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn is_ancestor(repo: &Path, a: &str, b: &str) -> bool {
    Command::new("git")
        .args(["merge-base", "--is-ancestor", a, b])
        .current_dir(repo)
        .status()
        .is_ok_and(|s| s.success())
}
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// `$GIT_COMMON_DIR/vibeos-land-queue.json`: shared by every worktree of the clone.
pub fn path(repo: &Path) -> Option<PathBuf> {
    git(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .map(|d| PathBuf::from(d).join(FILE))
}

/// The queue on disk, `None` when the integrator has never written one.
pub fn read(repo: &Path) -> Result<Option<Value>, String> {
    let Some(p) = path(repo) else { return Ok(None) };
    match fs::read_to_string(&p) {
        Ok(t) => serde_json::from_str(&t)
            .map(Some)
            .map_err(|e| format!("{}: {e}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

fn write(repo: &Path, q: &Value) -> Result<PathBuf, String> {
    let p = path(repo).ok_or("not a git repository")?;
    let tmp = p.with_extension(format!("json.{}", std::process::id()));
    let text = serde_json::to_string_pretty(q).map_err(|e| e.to_string())? + "\n";
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(p)
}

/// Validate the integrator's whole queue and replace the file with it. Every sha must
/// resolve to a commit HERE and is stored in full; anything malformed is refused whole,
/// since a half-written queue would answer wrongly for every lane.
pub fn set(repo: &Path, input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| format!("queue is not JSON: {e}"))?;
    let slots = v["slots"]
        .as_array()
        .ok_or("queue needs {\"slots\": [...]}")?;
    let mut out = vec![];
    for (i, s) in slots.iter().enumerate() {
        let n = i + 1;
        let label = s["label"]
            .as_str()
            .filter(|l| !l.trim().is_empty())
            .ok_or(format!("slot {n}: needs a non-empty \"label\""))?;
        let state = s["state"].as_str().unwrap_or("queued");
        if !STATES.contains(&state) {
            return Err(format!(
                "slot {n} ({label}): state {state:?} is not one of {STATES:?}"
            ));
        }
        let tips = s["tips"]
            .as_array()
            .filter(|t| !t.is_empty())
            .ok_or(format!(
                "slot {n} ({label}): needs a non-empty \"tips\" list"
            ))?;
        let mut resolved = vec![];
        for t in tips {
            let sha = t["sha"]
                .as_str()
                .ok_or(format!("slot {n} ({label}): a tip without \"sha\""))?;
            let full = git(
                repo,
                &["rev-parse", "--verify", "-q", &format!("{sha}^{{commit}}")],
            )
            .ok_or(format!(
                "slot {n} ({label}): {sha} is not a commit here (fetch the lane's branch?)"
            ))?;
            resolved.push(json!({"branch": t["branch"].as_str().unwrap_or(""), "sha": full}));
        }
        out.push(json!({"label": label, "state": state, "tips": resolved}));
    }
    let count = out.len();
    let p = write(repo, &json!({"written_ms": now_ms(), "slots": out}))?;
    Ok(format!(
        "land queue: {count} slot(s) written to {}",
        p.display()
    ))
}

/// After a push landed `master`: drop every slot whose tips are all on it. Returns the
/// labels dropped. `written_ms` is kept, so staleness still measures the integrator.
pub fn prune_landed(repo: &Path, master: &str) -> Result<Vec<String>, String> {
    let Some(mut q) = read(repo)? else {
        return Ok(vec![]);
    };
    let Some(slots) = q["slots"].as_array().cloned() else {
        return Ok(vec![]);
    };
    let (mut keep, mut gone) = (vec![], vec![]);
    for s in slots {
        let tips = s["tips"].as_array().cloned().unwrap_or_default();
        let landed = !tips.is_empty()
            && tips.iter().all(|t| {
                t["sha"]
                    .as_str()
                    .is_some_and(|sha| is_ancestor(repo, sha, master))
            });
        if landed {
            gone.push(s["label"].as_str().unwrap_or("?").to_owned());
        } else {
            keep.push(s);
        }
    }
    if !gone.is_empty() {
        q["slots"] = Value::Array(keep);
        write(repo, &q)?;
    }
    Ok(gone)
}

fn age(ms: u64) -> String {
    let m = ms / 60_000;
    if m < 60 {
        format!("{m}m")
    } else {
        format!("{}h{:02}m", m / 60, m % 60)
    }
}

fn freshness(q: &Value) -> String {
    let written = q["written_ms"].as_u64().unwrap_or(0);
    let ago = now_ms().saturating_sub(written);
    if ago > STALE_MS {
        format!(
            "STALE: the queue was written {} ago (over 6h), so the integrator may have \
             stopped updating it; ask it before relying on this",
            age(ago)
        )
    } else {
        format!("queue written {} ago", age(ago))
    }
}

/// Where `tip` (a full sha) stands in the queue: `(exit code, line)`, or `None` if no slot
/// holds it. A tip equal to, or an ancestor of, a queued sha is accepted. A tip that is a
/// DESCENDANT of one was committed after sending: the queued part is accepted, its newer
/// commits are not, and that is exactly what makes a lane resubmit or wait wrongly.
pub fn explain(repo: &Path, q: &Value, tip: &str) -> Option<(u8, String)> {
    let slots = q["slots"].as_array()?;
    let total = slots.len();
    let short = |s: &str| s[..s.len().min(12)].to_owned();
    let mut newer: Option<(u8, String)> = None;
    for (i, s) in slots.iter().enumerate() {
        let label = s["label"].as_str().unwrap_or("?");
        let state = s["state"].as_str().unwrap_or("queued");
        let ahead: Vec<String> = slots[..i]
            .iter()
            .filter(|x| x["state"].as_str() != Some("held"))
            .map(|x| x["label"].as_str().unwrap_or("?").to_owned())
            .collect();
        let place = match state {
            "held" => format!(
                "slot {} of {total} `{label}`, HELD: not moving until the integrator \
                 releases it",
                i + 1
            ),
            "gating" => format!("slot {} of {total} `{label}`, GATING now", i + 1),
            _ => format!(
                "slot {} of {total} `{label}`, queued behind: {}",
                i + 1,
                if ahead.is_empty() {
                    "nothing".to_owned()
                } else {
                    ahead.join(", ")
                }
            ),
        };
        for t in s["tips"].as_array().into_iter().flatten() {
            let Some(sha) = t["sha"].as_str() else {
                continue;
            };
            if sha == tip || is_ancestor(repo, tip, sha) {
                let how = if sha == tip {
                    String::new()
                } else {
                    format!(" (inside the queued {})", short(sha))
                };
                return Some((
                    0,
                    format!(
                        "  ACCEPTED: {}{how} is in the integrator's queue: {place}. {}.",
                        short(tip),
                        freshness(q)
                    ),
                ));
            }
            if newer.is_none() && is_ancestor(repo, sha, tip) {
                let n = git(repo, &["rev-list", "--count", &format!("{sha}..{tip}")])
                    .unwrap_or_else(|| "?".into());
                newer = Some((
                    1,
                    format!(
                        "  ACCEPTED as {} in {place}; your {n} newer commit(s) up to {} are \
                         NOT queued: send a new `merge <branch> @ <sha>` line for them. {}.",
                        short(sha),
                        short(tip),
                        freshness(q)
                    ),
                ));
            }
        }
    }
    newer
}

/// The plain `land-status` listing of the queue.
pub fn listing(q: &Value) -> Vec<String> {
    let mut lines = vec![format!("  accepted queue ({}):", freshness(q))];
    for (i, s) in q["slots"].as_array().into_iter().flatten().enumerate() {
        let tips: Vec<String> = s["tips"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| {
                let sha = t["sha"].as_str().unwrap_or("");
                format!(
                    "{} @ {}",
                    t["branch"].as_str().unwrap_or(""),
                    &sha[..sha.len().min(12)]
                )
            })
            .collect();
        lines.push(format!(
            "    {}. [{}] {}: {}",
            i + 1,
            s["state"].as_str().unwrap_or("queued"),
            s["label"].as_str().unwrap_or("?"),
            tips.join(", ")
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Repo(PathBuf);
    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn sh(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }
    fn repo() -> Repo {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!(
            "land-queue-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&d).unwrap();
        sh(&d, &["init", "-q", "-b", "master"]);
        for (k, v) in [("user.email", "t@t"), ("user.name", "t")] {
            sh(&d, &["config", k, v]);
        }
        Repo(d)
    }
    fn commit(r: &Repo, name: &str) -> String {
        fs::write(r.0.join(name), name).unwrap();
        sh(&r.0, &["add", "-A"]);
        sh(&r.0, &["commit", "-qm", name]);
        sh(&r.0, &["rev-parse", "HEAD"])
    }
    fn queue(slots: &[(&str, &str, &str)]) -> String {
        let s: Vec<Value> = slots
            .iter()
            .map(|(l, st, sha)| json!({"label": l, "state": st, "tips": [{"branch": l, "sha": sha}]}))
            .collect();
        json!({ "slots": s }).to_string()
    }

    #[test]
    fn accepted_held_descendant_and_absent_tips() {
        let r = repo();
        let base = commit(&r, "base");
        let a = commit(&r, "a");
        let sent = commit(&r, "b");
        let later = commit(&r, "c");
        sh(&r.0, &["checkout", "-q", "-b", "other", &base]);
        let other = commit(&r, "o");
        let held = commit(&r, "h");
        set(
            &r.0,
            &queue(&[
                ("287", "gating", &other),
                ("mine", "queued", &sent),
                ("286", "held", &held),
            ]),
        )
        .unwrap();
        let q = read(&r.0).unwrap().unwrap();
        // The queued sha itself, and an older commit inside it: accepted, behind 287.
        let (rc, line) = explain(&r.0, &q, &sent).unwrap();
        assert_eq!(rc, 0);
        assert!(
            line.contains("ACCEPTED")
                && line.contains("slot 2 of 3 `mine`")
                && line.contains("behind: 287"),
            "{line}"
        );
        assert!(explain(&r.0, &q, &a)
            .unwrap()
            .1
            .contains("inside the queued"));
        // Committed after sending: the queued part is accepted, the newer commit is not.
        let (rc, line) = explain(&r.0, &q, &later).unwrap();
        assert_eq!(rc, 1);
        assert!(
            line.contains("ACCEPTED as")
                && line.contains("1 newer commit(s)")
                && line.contains("NOT queued"),
            "{line}"
        );
        // Held is said so, not "queued behind".
        assert!(explain(&r.0, &q, &held).unwrap().1.contains("HELD"));
        // A held slot ahead is not something you wait behind.
        set(
            &r.0,
            &queue(&[("286", "held", &held), ("mine", "queued", &sent)]),
        )
        .unwrap();
        let q = read(&r.0).unwrap().unwrap();
        assert!(explain(&r.0, &q, &sent)
            .unwrap()
            .1
            .contains("behind: nothing"));
        // Not in any slot (base is an ancestor of every tip, so use an unrelated commit).
        sh(&r.0, &["checkout", "-q", "--orphan", "lone"]);
        let lone = commit(&r, "lone");
        assert!(explain(&r.0, &q, &lone).is_none());
        assert_eq!(listing(&q).len(), 3);
    }

    #[test]
    fn set_refuses_malformed_queues_whole() {
        let r = repo();
        let a = commit(&r, "a");
        assert!(set(&r.0, "not json").is_err());
        assert!(set(&r.0, "{}").is_err());
        assert!(set(&r.0, &queue(&[("x", "parked", &a)]))
            .unwrap_err()
            .contains("not one of"));
        assert!(set(&r.0, &queue(&[("x", "queued", "deadbeef")]))
            .unwrap_err()
            .contains("not a commit"));
        assert!(set(
            &r.0,
            &json!({"slots": [{"label": "x", "tips": []}]}).to_string()
        )
        .is_err());
        assert!(
            read(&r.0).unwrap().is_none(),
            "nothing is written on a refusal"
        );
        // A short sha is stored in full.
        set(&r.0, &queue(&[("x", "queued", &a[..10])])).unwrap();
        assert_eq!(
            read(&r.0).unwrap().unwrap()["slots"][0]["tips"][0]["sha"],
            a.as_str()
        );
    }

    #[test]
    fn a_push_drops_the_slots_it_landed_and_staleness_shows() {
        let r = repo();
        let a = commit(&r, "a");
        let b = commit(&r, "b");
        set(
            &r.0,
            &queue(&[("first", "gating", &a), ("second", "queued", &b)]),
        )
        .unwrap();
        assert_eq!(prune_landed(&r.0, &a).unwrap(), ["first"]);
        let q = read(&r.0).unwrap().unwrap();
        assert_eq!(q["slots"].as_array().unwrap().len(), 1);
        assert!(prune_landed(&r.0, &a).unwrap().is_empty());
        let mut old = q.clone();
        old["written_ms"] = json!(now_ms() - STALE_MS - 60_000);
        assert!(explain(&r.0, &old, &b).unwrap().1.contains("STALE"));
        assert!(!explain(&r.0, &q, &b).unwrap().1.contains("STALE"));
    }
}
