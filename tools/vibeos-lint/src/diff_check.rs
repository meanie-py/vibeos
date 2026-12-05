//! The integrator's content check over a git range, one place for the patterns.
//!
//! What a merge must not bring in, read from the ADDED lines of `git diff <range>`:
//! a nightly feature gate or RUSTC_BOOTSTRAP (the same patterns `scan_nightly_surface`
//! ratchets), conflict markers, and a hand-written `memcpy`/`memset`/`memmove`/`memcmp`
//! BODY (LLVM folds the byte loop back into a call to itself: a silent hang; an extern
//! declaration is fine). It also counts added `from_raw_parts` for a human to inspect,
//! lists deleted `.rs` (paid translations), and lists vendored paths. When the range
//! touches vendored trees, every `patch:` in the tip's vendor.yaml must still
//! reverse-apply to the tip's tree (`vendor_patch_fresh`, run on an archive of the tip).
use crate::rules::{nightly_surface, vendor_patch_fresh};
use regex::Regex;
use serde_json::{json, Value};
use std::{path::Path, process::Command, sync::LazyLock};

static MEM_BODY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bfn\s+(memcpy|memset|memmove|memcmp)\s*[(<]").unwrap());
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
        let code = is_paid_rs(&file) && !added.trim_start().starts_with("//");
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

/// A `.rs` that may be paid translation output: everything outside the hand-written
/// tooling (`tools/`), harnesses (`tests/`) and docs. Excluding is the safe direction:
/// translations live under `sdk/lib/rust/` today, but `modules/rosapps` holds two and a
/// new home would otherwise be unguarded.
fn is_paid_rs(path: &str) -> bool {
    path.ends_with(".rs") && !["tools/", "tests/", "docs/"].iter().any(|p| path.starts_with(p))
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
    let mut vendored = Vec::new();
    for l in status.lines() {
        let mut parts = l.split('\t');
        let st = parts.next().unwrap_or("");
        let paths: Vec<&str> = parts.collect();
        if st == "D" && paths.first().is_some_and(|p| is_paid_rs(p)) {
            deleted_rs.push(paths[0].to_owned());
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
    let clean = findings.is_empty() && deleted_rs.is_empty() && patches.is_empty();
    Ok(json!({"range": range, "clean": clean, "findings": findings,
              "from_raw_parts_added": raw_parts, "deleted_rs": deleted_rs,
              "vendored": vendored, "stale_patches": patches, "patch_tree": tested}))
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
    #[test]
    fn a_moved_translation_or_a_deleted_harness_is_not_a_deleted_translation() {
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
        for f in ["sdk/lib/rust/a/src/moved.rs", "sdk/lib/rust/c/src/gone.rs", "tests/host/h/main.rs"] {
            std::fs::create_dir_all(r.join(f).parent().unwrap()).unwrap();
            std::fs::write(r.join(f), &body).unwrap();
        }
        sh(&["add", "-A"]);
        sh(&["commit", "-qm", "base"]);
        std::fs::create_dir_all(r.join("sdk/lib/rust/b/src")).unwrap();
        std::fs::rename(r.join("sdk/lib/rust/a/src/moved.rs"), r.join("sdk/lib/rust/b/src/moved.rs")).unwrap();
        std::fs::remove_file(r.join("sdk/lib/rust/c/src/gone.rs")).unwrap();
        std::fs::remove_file(r.join("tests/host/h/main.rs")).unwrap();
        sh(&["add", "-A"]);
        sh(&["commit", "-qm", "move"]);
        let v = check(r, "HEAD~1..HEAD", None).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(v["deleted_rs"], json!(["sdk/lib/rust/c/src/gone.rs"]), "{v}");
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
