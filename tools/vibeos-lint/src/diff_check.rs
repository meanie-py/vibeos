//! The integrator's content check over a git range, one place for the patterns.
//!
//! What a merge must not bring in, read from the ADDED lines of `git diff <range>`:
//! a nightly feature gate or RUSTC_BOOTSTRAP (the same patterns `scan_nightly_surface`
//! ratchets), conflict markers, and a hand-written `memcpy`/`memset`/`memmove`/`memcmp`
//! BODY (LLVM folds the byte loop back into a call to itself: a silent hang; an extern
//! declaration is fine). It also counts added `from_raw_parts` for a human to inspect,
//! lists deleted `.rs` (the merge request gives each a reason) and moved ones, and lists
//! vendored paths. When the range
//! touches vendored trees, every `patch:` in the tip's vendor.yaml must still
//! reverse-apply to the tip's tree (`vendor_patch_fresh`, run on an archive of the tip).
//!
//! It also refuses OVERSIZED blobs, the pre-commit hook's guard, because a hook is skippable
//! without a sound: in a worktree `.git` is a file, so `git -c core.hooksPath=.git/hooks`
//! resolves to nothing and git reads a missing hooks dir as "no hooks" (research's merge,
//! 2026-12-05). The cap covers every blob any commit in the range introduces, not just the
//! tip's tree: GitHub refuses a 100 MB object anywhere in pushed history, and a runaway
//! blob committed then fixed in the next commit is still in it.
use crate::rules::{nightly_surface, vendor_patch_fresh};
use regex::Regex;
use serde_json::{json, Value};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::LazyLock,
};

/// The pre-commit hook's limits: `$VIBEOS_MAX_BLOB_MB` (default 50) for any blob, and 20x
/// growth of a path that was already over 64 KB (the 483 KB -> 565 MB roadmap).
const GROWTH_FLOOR: u64 = 64 * 1024;
const GROWTH_FACTOR: u64 = 20;
fn max_blob() -> u64 {
    std::env::var("VIBEOS_MAX_BLOB_MB")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(50)
        * 1024
        * 1024
}

static MEM_BODY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bfn\s+(memcpy|memset|memmove|memcmp)\s*[(<]").unwrap());
/// The one sanctioned Rust mem* body (AGENTS.md): crt/mem/memcmp, a `#![no_builtins]`
/// standalone object that scan_mem_self_calls requires and checks for a self-call on every
/// arch (binary/mem_calls.rs REQUIRED). Any other body is still a finding.
const SANCTIONED_MEM_BODIES: &[&str] = &["sdk/lib/rust/memcmp-rust/op/memcmp.rs"];
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(<<<<<<<|>>>>>>>)( |$)|^=======$").unwrap());

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `git cat-file --batch-check` sizes for `ids`, in order; None for a non-blob.
fn blob_sizes(root: &Path, ids: &[&str]) -> Result<Vec<Option<u64>>, String> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut child = Command::new("git")
        .current_dir(root)
        .args(["cat-file", "--batch-check=%(objecttype) %(objectsize)"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git cat-file: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("git cat-file: no stdin")?;
    let input = ids.join("\n") + "\n";
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git cat-file: {e}"))?;
    writer
        .join()
        .map_err(|_| "git cat-file: writer panicked")?
        .map_err(|e| format!("git cat-file: {e}"))?;
    if !out.status.success() {
        return Err("git cat-file --batch-check failed".into());
    }
    let sizes: Vec<Option<u64>> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| match l.split_once(' ') {
            Some(("blob", n)) => n.parse().ok(),
            _ => None,
        })
        .collect();
    if sizes.len() != ids.len() {
        return Err(format!(
            "git cat-file answered {} of {} objects",
            sizes.len(),
            ids.len()
        ));
    }
    Ok(sizes)
}

/// `range`'s tip and base as rev-list wants them: every object reachable from the tip and not
/// from the base, so a blob added in one commit and deleted in the next still counts.
fn range_ends(range: &str) -> (Option<&str>, &str) {
    let (base, tip) = match range.split_once("...").or_else(|| range.split_once("..")) {
        Some((b, t)) => (Some(b), t),
        None => (None, range),
    };
    (
        base.filter(|b| !b.is_empty()),
        if tip.is_empty() { "HEAD" } else { tip },
    )
}

/// Oversized blobs `range` brings in. Each finding names the path the blob arrived at.
pub fn oversized(root: &Path, range: &str) -> Result<Vec<Value>, String> {
    oversized_with(root, range, max_blob())
}

fn oversized_with(root: &Path, range: &str, max: u64) -> Result<Vec<Value>, String> {
    let (base, tip) = range_ends(range);
    let mut args = vec!["rev-list", "--objects", tip];
    if let Some(b) = base {
        args.extend(["--not", b]);
    }
    let listing = git(root, &args)?;
    let objects: Vec<(&str, &str)> = listing.lines().filter_map(|l| l.split_once(' ')).collect();
    let ids: Vec<&str> = objects.iter().map(|(id, _)| *id).collect();
    let mut found = Vec::new();
    for ((id, path), size) in objects.iter().zip(blob_sizes(root, &ids)?) {
        if let Some(size) = size.filter(|s| *s > max) {
            found.push(
                json!({"kind": "oversized_blob", "path": path, "blob": id, "bytes": size,
                              "limit_bytes": max}),
            );
        }
    }
    // Growth, path by path over the range's diff (rename-aware, so a moved file keeps its
    // old size as the baseline).
    let raw = git(root, &["diff", "--raw", "--no-abbrev", "-M", range])?;
    let mut pairs = Vec::new();
    for l in raw.lines() {
        let Some((meta, paths)) = l.split_once('\t') else {
            continue;
        };
        let f: Vec<&str> = meta.split_whitespace().collect();
        if f.len() < 5 || !(f[4].starts_with('M') || f[4].starts_with('R')) {
            continue;
        }
        let path = paths.rsplit('\t').next().unwrap_or(paths);
        pairs.push((path.to_owned(), f[2].to_owned(), f[3].to_owned()));
    }
    let ids: Vec<&str> = pairs
        .iter()
        .flat_map(|(_, a, b)| [a.as_str(), b.as_str()])
        .collect();
    let sizes = blob_sizes(root, &ids)?;
    for (i, (path, _, _)) in pairs.iter().enumerate() {
        if let (Some(old), Some(new)) = (sizes[2 * i], sizes[2 * i + 1]) {
            if grew_runaway(old, new) {
                found.push(
                    json!({"kind": "runaway_growth", "path": path, "old_bytes": old,
                                  "bytes": new}),
                );
            }
        }
    }
    Ok(found)
}

fn grew_runaway(old: u64, new: u64) -> bool {
    old > GROWTH_FLOOR && new > old.saturating_mul(GROWTH_FACTOR)
}

fn is_vendored(path: &str) -> bool {
    path.starts_with("vendor/") || path == "vendor.yaml" || path.starts_with("vendor-patches/")
}

/// Findings over the added lines of a unified diff (`-U0` is enough).
pub fn scan_diff(diff: &str) -> (Vec<Value>, usize) {
    let feature = Regex::new(nightly_surface::FEATURE).unwrap();
    let boot = Regex::new(nightly_surface::BOOTSTRAP).unwrap();
    let (mut file, mut line, mut raw_parts) = (String::new(), 0usize, 0usize);
    let mut out = Vec::new();
    let mut lines = diff.lines().peekable();
    while let Some(l) = lines.next() {
        if let Some(p) = l.strip_prefix("+++ ") {
            file = p.strip_prefix("b/").unwrap_or(p).to_owned();
            continue;
        }
        if let Some(h) = l.strip_prefix("@@ ") {
            // @@ -a,b +c,d @@
            line = h
                .split_whitespace()
                .find_map(|t| t.strip_prefix('+'))
                .and_then(|t| t.split(',').next())
                .and_then(|t| t.parse().ok())
                .unwrap_or(0);
            continue;
        }
        let Some(added) = l.strip_prefix('+') else {
            if !l.starts_with('-') && !l.starts_with('\\') {
                line += 1;
            }
            continue;
        };
        let at = line;
        line += 1;
        let rs = file.ends_with(".rs");
        let prose = [".md", ".rst", ".txt"].iter().any(|e| file.ends_with(e))
            && !file.ends_with("CMakeLists.txt");
        let mut hit = |kind: &str| {
            out.push(json!({"kind": kind, "file": file, "line": at, "text": added.trim()}))
        };
        if rs && feature.is_match(added) {
            hit("nightly-feature");
        }
        // Where RUSTC_BOOTSTRAP can SET it for a build: CMake (scan_nightly_surface's
        // scope) and a cargo config's [env]. Tooling that strips or asserts its absence
        // (`unset … RUSTC_BOOTSTRAP`, the test suites) mentions it legitimately.
        let sets_env = file.ends_with("CMakeLists.txt")
            || file.ends_with(".cmake")
            || file.contains(".cargo/config");
        if sets_env && boot.is_match(added) && !added.trim_start().starts_with('#') {
            hit("rustc-bootstrap");
        }
        if !prose && MARKER.is_match(added) {
            hit("conflict-marker");
        }
        // Shipped code only (a body there self-recurses through LLVM's idiom folding); the
        // lint's own comments and test fixtures name these signatures on purpose.
        let code = is_system_rs(&file)
            && !added.trim_start().starts_with("//")
            && !SANCTIONED_MEM_BODIES.contains(&file.as_str());
        if let Some(m) = MEM_BODY.find(added).filter(|_| code) {
            // A declaration's signature reaches `;` before any `{`; a body opens `{` first.
            // Bindgen splits a long one over several lines (tftpd's island: `pub fn memcmp(`,
            // one parameter per line, `) -> c_int;`), so read on through the added lines,
            // not just the next one. A non-added line ends the hunk: undecided is a body.
            // From the `fn` on: an `extern "C" { fn memset(..); }` one-liner opens its block
            // brace BEFORE the signature.
            let decl = std::iter::once(&added[m.start()..])
                .chain(lines.clone().map_while(|n| n.strip_prefix('+')))
                .take(24)
                .find_map(|n| {
                    if n.contains('{') {
                        Some(false)
                    } else if n.trim_end().ends_with(';') {
                        Some(true)
                    } else {
                        None
                    }
                })
                .unwrap_or(false);
            if !decl {
                hit("mem-body");
            }
        }
        if rs && added.contains("from_raw_parts") {
            raw_parts += 1;
        }
    }
    (out, raw_parts)
}

/// A `.rs` of the system itself: everything outside the hand-written
/// tooling (`tools/`), harnesses (`tests/`) and docs. Excluding is the safe direction:
/// translations live under `sdk/lib/rust/` today, but `modules/rosapps` holds two and a
/// new home would otherwise be unguarded.
fn is_system_rs(path: &str) -> bool {
    path.ends_with(".rs") && !["tools/", "tests/", "docs/"].iter().any(|p| path.starts_with(p))
}

/// A `.rs` whose deletion needs a reason: the system's, and that of our tools and tests.
fn is_kept_rs(path: &str) -> bool {
    path.ends_with(".rs") && !path.starts_with("docs/")
}

/// The content check over `range` (e.g. `origin/master...<sha>`), as JSON. Vendored patches
/// are tested against `patch_tree` when given (a tree or commit), else the range's tip. A
/// tip behind master carries master's since-fixed staleness in its own tree, so the batch
/// tool passes the MERGE RESULT: what would actually land (257's freetype/zlib/libjpeg
/// "stale" patches were fixed on master, and stale only in the tip's old tree).
pub fn check(root: &Path, range: &str, patch_tree: Option<&str>) -> Result<Value, String> {
    let diff = git(root, &["diff", "--no-color", "--no-ext-diff", "-U0", range])?;
    let (findings, raw_parts) = scan_diff(&diff);
    // With rename detection: a translation MOVED to another crate (261: kbdimage's two .rs
    // into a difftest crate, 100% and 84% similar) is not a deleted one. A rewrite below
    // git's similarity threshold still shows as D + A and is still reported.
    let status = git(root, &["diff", "--no-color", "--name-status", "-M", range])?;
    let mut deleted_rs = Vec::new();
    let mut moved_rs = Vec::new();
    let mut vendored = Vec::new();
    for l in status.lines() {
        let mut parts = l.split('\t');
        let st = parts.next().unwrap_or("");
        let paths: Vec<&str> = parts.collect();
        match paths[..] {
            [old] if st == "D" && is_kept_rs(old) => deleted_rs.push(old.to_owned()),
            [old, new] if st.starts_with('R') && is_kept_rs(old) => {
                // Under a name that is no `.rs` of ours any more, it is gone from the build.
                if is_kept_rs(new) {
                    moved_rs.push(json!({"from": old, "to": new}));
                } else {
                    deleted_rs.push(old.to_owned());
                }
            }
            _ => {}
        }
        for p in paths.iter().filter(|p| is_vendored(p)) {
            vendored.push((*p).to_owned());
        }
    }
    let tip = range.rsplit("..").next().unwrap_or(range).trim_start_matches('.');
    let tested = patch_tree.unwrap_or(if tip.is_empty() { "HEAD" } else { tip });
    let patches = if vendored.is_empty() {
        Vec::new()
    } else {
        vendor_patches_at(root, tested)?
    };
    let big = oversized(root, range)?;
    let clean =
        findings.is_empty() && deleted_rs.is_empty() && patches.is_empty() && big.is_empty();
    Ok(
        json!({"range": range, "clean": clean, "findings": findings, "oversized": big,
              "from_raw_parts_added": raw_parts, "deleted_rs": deleted_rs, "moved_rs": moved_rs,
              "vendored": vendored, "stale_patches": patches, "patch_tree": tested}),
    )
}

/// `vendor_patch_fresh` against `tip`'s vendored trees (any tree-ish), from an archive of it.
fn vendor_patches_at(root: &Path, tip: &str) -> Result<Vec<String>, String> {
    let dir = std::env::temp_dir().join(format!("diff-check-{}-{tip}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let result = (|| {
        // Archive what the check reads: the registry, every patch, each patched tree and
        // the directory its header says to apply from (amd-libm's lives under sdk/).
        let text = git(root, &["show", &format!("{tip}:vendor.yaml")])?;
        let registry = crate::yaml::parse(&text)?;
        let mut paths = vec!["vendor.yaml".to_owned()];
        for tree in registry["trees"].as_array().into_iter().flatten() {
            if let (Some(path), Some(patch)) = (tree["path"].as_str(), tree["patch"].as_str()) {
                paths.extend([path.trim_end_matches('/').to_owned(), patch.to_owned()]);
                if let Ok(p) = git(root, &["show", &format!("{tip}:{patch}")]) {
                    paths.extend(vendor_patch_fresh::apply_root(&p));
                }
            }
        }
        paths.sort();
        paths.dedup();
        // A path the tip lacks is the patch check's finding to make, not archive's error.
        paths.retain(|p| {
            Command::new("git")
                .current_dir(root)
                .args(["cat-file", "-e", &format!("{tip}:{p}")])
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        });
        let archive = Command::new("git")
            .current_dir(root)
            .args(["archive", "--format=tar", tip])
            .args(&paths)
            .output()
            .map_err(|e| format!("git archive: {e}"))?;
        if !archive.status.success() {
            return Err(format!(
                "git archive {tip}: {}",
                String::from_utf8_lossy(&archive.stderr).trim()
            ));
        }
        let mut tar = Command::new("tar")
            .args(["-x", "-C"])
            .arg(&dir)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("tar: {e}"))?;
        std::io::Write::write_all(tar.stdin.as_mut().unwrap(), &archive.stdout)
            .map_err(|e| format!("tar: {e}"))?;
        drop(tar.stdin.take());
        if !tar.wait().map_err(|e| e.to_string())?.success() {
            return Err("tar -x failed".into());
        }
        let text = std::fs::read_to_string(dir.join("vendor.yaml")).map_err(|e| e.to_string())?;
        let registry = crate::yaml::parse(&text)?;
        let mut out = Vec::new();
        for tree in registry["trees"].as_array().into_iter().flatten() {
            if let (Some(path), Some(patch)) = (tree["path"].as_str(), tree["patch"].as_str()) {
                out.extend(vendor_patch_fresh::check(&dir, path, patch)?);
            }
        }
        Ok(out)
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A fresh scratch dir, removed on drop (vibeos-lint has no tempfile dependency).
    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(tag: &str) -> Self {
            let d = std::env::temp_dir().join(format!("diff-check-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Self(d)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sh(root: &Path, script: &str) {
        let st = Command::new("sh")
            .current_dir(root)
            .args(["-c", script])
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .status()
            .unwrap();
        assert!(st.success(), "{script}");
    }

    #[test]
    fn a_blob_over_the_cap_is_caught_even_if_a_later_commit_removed_it() {
        let d = Scratch::new("cap");
        let r = d.path();
        sh(
            r,
            "git init -q -b master . && echo a > small && git add . && git commit -qm base",
        );
        // Added then deleted inside the range: absent from the tip's tree and from the diff,
        // but in the pushed history all the same.
        sh(
            r,
            "git switch -qc lane && head -c 3000 /dev/zero > big && git add big && \
               git commit -qm big && git rm -q big && git commit -qm gone && echo b >> small && \
               git commit -qam small",
        );
        let found = oversized_with(r, "master...lane", 2000).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0]["kind"], "oversized_blob");
        assert_eq!(found[0]["path"], "big");
        assert_eq!(found[0]["bytes"], 3000);
        // The base's own blobs are not the range's to answer for.
        assert!(oversized_with(r, "master...lane", 1)
            .unwrap()
            .iter()
            .all(|f| f["path"] != "small" || f["bytes"] != 2));
        assert!(oversized_with(r, "master...master", 1).unwrap().is_empty());
    }

    #[test]
    fn a_runaway_edit_is_caught_and_ordinary_growth_is_not() {
        let d = Scratch::new("growth");
        let r = d.path();
        sh(
            r,
            "git init -q -b master . && head -c 70000 /dev/zero | tr '\\0' x > doc && \
               head -c 100 /dev/zero | tr '\\0' y > tiny && git add . && git commit -qm base",
        );
        sh(
            r,
            "git switch -qc lane && head -c 1500000 /dev/zero | tr '\\0' x > doc && \
               head -c 5000 /dev/zero | tr '\\0' y > tiny && git commit -qam grow",
        );
        let found = oversized_with(r, "master...lane", u64::MAX).unwrap();
        // doc: 70 KB -> 1.5 MB is >20x from over 64 KB. tiny grew 50x but from under 64 KB.
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0]["kind"], "runaway_growth");
        assert_eq!(found[0]["path"], "doc");
        assert_eq!(found[0]["old_bytes"], 70000);
    }

    #[test]
    fn a_move_git_recognizes_is_shown_and_every_other_lost_rs_counts_as_deleted() {
        let dir = std::env::temp_dir().join(format!("diff-check-rename-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let r = dir.as_path();
        let sh = |args: &[&str]| {
            let ok = std::process::Command::new("git").args(args).current_dir(r).output().unwrap();
            assert!(ok.status.success(), "{args:?}: {}", String::from_utf8_lossy(&ok.stderr));
        };
        sh(&["init", "-q"]);
        sh(&["config", "user.email", "t@t"]);
        sh(&["config", "user.name", "t"]);
        let body: String = (0..40).map(|i| format!("pub fn f{i}() -> u32 {{ {i} }}\n")).collect();
        for f in [
            "sdk/lib/rust/a/src/moved.rs",
            "sdk/lib/rust/a/src/rewritten.rs",
            "sdk/lib/rust/a/src/parked.rs",
            "sdk/lib/rust/c/src/gone.rs",
            "tests/host/h/main.rs",
            "tools/t/src/gone.rs",
            "docs/example.rs",
        ] {
            std::fs::create_dir_all(r.join(f).parent().unwrap()).unwrap();
            // Each its own text, so that git pairs each with its own new place.
            std::fs::write(r.join(f), body.replace("pub fn f", &format!("pub fn {}", f.replace(['/', '.'], "_")))).unwrap();
        }
        sh(&["add", "-A"]);
        sh(&["commit", "-qm", "base"]);
        std::fs::create_dir_all(r.join("sdk/lib/rust/b/src")).unwrap();
        std::fs::rename(r.join("sdk/lib/rust/a/src/moved.rs"), r.join("sdk/lib/rust/b/src/moved.rs")).unwrap();
        std::fs::rename(r.join("sdk/lib/rust/a/src/parked.rs"), r.join("sdk/lib/rust/a/src/parked.rs.off")).unwrap();
        // Moved, and hardly a line of it is left.
        std::fs::remove_file(r.join("sdk/lib/rust/a/src/rewritten.rs")).unwrap();
        let other: String = (0..40).map(|i| format!("static TABLE_{i}: [u8; {i}] = [0; {i}];\n")).collect();
        std::fs::write(r.join("sdk/lib/rust/b/src/rewritten.rs"), other).unwrap();
        for f in ["sdk/lib/rust/c/src/gone.rs", "tests/host/h/main.rs", "tools/t/src/gone.rs", "docs/example.rs"] {
            std::fs::remove_file(r.join(f)).unwrap();
        }
        sh(&["add", "-A"]);
        sh(&["commit", "-qm", "move"]);
        let v = check(r, "HEAD~1..HEAD", None).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let deleted = json!([
            "sdk/lib/rust/a/src/parked.rs",
            "sdk/lib/rust/a/src/rewritten.rs",
            "sdk/lib/rust/c/src/gone.rs",
            "tests/host/h/main.rs",
            "tools/t/src/gone.rs",
        ]);
        assert_eq!(v["deleted_rs"], deleted, "{v}");
        let moved = json!([{"from": "sdk/lib/rust/a/src/moved.rs", "to": "sdk/lib/rust/b/src/moved.rs"}]);
        assert_eq!(v["moved_rs"], moved, "{v}");
    }
    fn kinds(diff: &str) -> Vec<String> {
        scan_diff(diff).0.iter().map(|f| f["kind"].as_str().unwrap().to_owned()).collect()
    }
    #[test]
    fn a_signature_bindgen_split_over_lines_is_a_declaration_and_a_split_body_is_not() {
        // tftpd's island (batch 276): `pub fn memcmp(` then one parameter per line.
        let d = "+++ b/sdk/lib/rust/t/src/types_amd64.rs\n@@ -0,0 +1,12 @@\n\
                 +unsafe extern \"C\" {\n+    pub fn memcmp(\n+        _Buf1: *const c_void,\n\
                 +        _Size: usize,\n+    ) -> c_int;\n+}\n\
                 +pub unsafe extern \"C\" fn memset(\n+    d: *mut u8,\n+    n: usize,\n\
                 +) -> *mut u8 {\n+    d\n+}\n";
        assert_eq!(kinds(d), ["mem-body"]);
        assert_eq!(scan_diff(d).0[0]["line"].as_u64(), Some(7));
    }
    #[test]
    fn only_the_sanctioned_memcmp_object_may_define_a_mem_body() {
        let body = "+pub unsafe extern \"C\" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {\n";
        let sanctioned =
            format!("+++ b/sdk/lib/rust/memcmp-rust/op/memcmp.rs\n@@ -0,0 +1,1 @@\n{body}");
        assert!(kinds(&sanctioned).is_empty());
        let elsewhere = format!("+++ b/sdk/lib/rust/memcmp-rust/src/lib.rs\n@@ -0,0 +1,1 @@\n{body}");
        assert_eq!(kinds(&elsewhere), ["mem-body"]);
    }
    #[test]
    fn added_lines_are_scanned_and_context_is_not() {
        let d = "+++ b/sdk/lib/rust/x/src/lib.rs\n@@ -0,0 +1,6 @@\n+#![feature(c_variadic)]\n\
                 +pub unsafe extern \"C\" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {\n\
                 +extern \"C\" { fn memset(d: *mut u8, c: i32, n: usize) -> *mut u8; }\n\
                 +let s = core::slice::from_raw_parts(p, n);\n+<<<<<<< HEAD\n+=======\n\
                 +++ b/docs/x.md\n@@ -1,0 +2,1 @@\n+=======\n";
        assert_eq!(
            kinds(d),
            ["nightly-feature", "mem-body", "conflict-marker", "conflict-marker"]
        );
        assert_eq!(scan_diff(d).1, 1);
        let f = &scan_diff(d).0[0];
        assert_eq!((f["file"].as_str(), f["line"].as_u64()), (Some("sdk/lib/rust/x/src/lib.rs"), Some(1)));
    }
    #[test]
    fn bootstrap_in_cmake_is_caught_but_not_in_a_comment_or_prose() {
        let d = "+++ b/x/CMakeLists.txt\n@@ -1,0 +1,2 @@\n+set(ENV{RUSTC_BOOTSTRAP} 1)\n\
                 +# RUSTC_BOOTSTRAP is forbidden\n+++ b/AGENTS.md\n@@ -1,0 +1,1 @@\n+RUSTC_BOOTSTRAP=1\n\
                 +++ b/tools/build-infra\n@@ -1,0 +1,1 @@\n+unset RUSTFLAGS RUSTC_BOOTSTRAP\n";
        assert_eq!(kinds(d), ["rustc-bootstrap"]);
    }
}
