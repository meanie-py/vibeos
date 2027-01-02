//! Compare committed blobs at identical paths using one version of the scanner.
//! Never switch branches, read worktree contents or count a deletion as adoption.
use super::{Parser, Report};
use serde::Serialize;
use std::{collections::BTreeSet, fmt::Write, path::Path, process::Command};

#[derive(Default, Serialize)]
struct Paths {
    compared: Vec<String>,
    added: Vec<String>,
    deleted: Vec<String>,
    excluded: Vec<String>,
}

fn caller(path: &str) -> bool {
    let Some((krate, rest)) = path
        .strip_prefix("sdk/lib/rust/")
        .and_then(|s| s.split_once("/src/"))
    else {
        return false;
    };
    let name = rest.rsplit('/').next().unwrap();
    !krate.contains('/')
        && !matches!(krate, "kernel-safety" | "kernel-safety-loom")
        && !krate.ends_with("-sys")
        && !krate.ends_with("-cargo")
        && name.ends_with(".rs")
        && !matches!(
            name,
            "global_barrier.rs" | "types_i386.rs" | "types_amd64.rs" | "types_arm64.rs"
        )
        && !name.starts_with("bindgen_")
        && !name.starts_with("offset_check_")
}

fn paths(diff: &str) -> Result<Paths, String> {
    let mut fields = diff.split_terminator('\0');
    let mut paths = Paths::default();
    while let Some(kind) = fields.next() {
        let file = fields.next().ok_or("missing path in git diff")?;
        match kind {
            "M" if caller(file) => &mut paths.compared,
            "A" => &mut paths.added,
            "D" => &mut paths.deleted,
            "M" | "T" => &mut paths.excluded,
            _ => return Err(format!("{file}: unexpected git diff status {kind}")),
        }
        .push(file.to_owned());
    }
    Ok(paths)
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        // A Git hook can export its own repository and index. Resolve both
        // revisions in the requested root, including in temporary test repos.
        .env_remove("GIT_DIR")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {}: {e}", args[0]))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("git {}: {e}", args[0]))
}

fn commit(root: &Path, name: &str) -> Result<String, String> {
    let oid = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{name}^{{commit}}"),
        ],
    )?;
    Ok(oid.trim().to_owned())
}

#[derive(Serialize)]
struct Comparison {
    base: String,
    tip: String,
    paths: Paths,
    before: Report,
    after: Report,
}

impl Comparison {
    fn read(root: &Path, parser: &mut Parser, base: &str, tip: &str) -> Result<Self, String> {
        let base = commit(root, base)?;
        let tip = commit(root, tip)?;
        let paths = paths(&git(
            root,
            &[
                "diff",
                "--no-renames",
                "--no-ext-diff",
                "--name-status",
                "-z",
                &base,
                &tip,
                "--",
                "sdk/lib/rust/*/src/*.rs",
            ],
        )?)?;
        let mut scan = |revision: &str| -> Result<Report, String> {
            let mut report = Report::default();
            for file in &paths.compared {
                let spec = format!("{revision}:{file}");
                let src =
                    git(root, &["cat-file", "blob", &spec]).map_err(|e| format!("{spec}: {e}"))?;
                report
                    .add_source(parser, file, &src)
                    .map_err(|e| format!("{revision}: {e}"))?;
            }
            Ok(report)
        };
        let before = scan(&base)?;
        let after = scan(&tip)?;
        Ok(Self {
            base,
            tip,
            paths,
            before,
            after,
        })
    }

    fn markdown(&self) -> String {
        let mut out = format!(
            "Compared {} modified Rust files at `{}` and `{}`. Omitted {} added, {} deleted and {} excluded paths.\n\n",
            self.paths.compared.len(), self.base, self.tip, self.paths.added.len(),
            self.paths.deleted.len(), self.paths.excluded.len()
        );
        out.push_str("| Native calls | Before | After | Typed calls | Before | After |\n|---|---:|---:|---|---:|---:|\n");
        let mut keys: BTreeSet<_> = self
            .before
            .counts
            .keys()
            .chain(self.after.counts.keys())
            .copied()
            .collect();
        let cell = |key: &str| {
            let a = self.before.counts.get(key).copied().unwrap_or_default();
            let b = self.after.counts.get(key).copied().unwrap_or_default();
            format!("`{key}` | {a} | {b}")
        };
        for &(native, typed) in PAIRS {
            let left = keys.remove(native);
            let right = keys.remove(typed);
            if left || right {
                writeln!(out, "| {} | {} |", cell(native), cell(typed)).unwrap();
            }
        }
        // Preserve unpaired markers. No native measurement is different from zero.
        for key in keys {
            if key.starts_with("native.") {
                writeln!(out, "| {} | — | — | — |", cell(key)).unwrap();
            } else {
                writeln!(out, "| — | — | — | {} |", cell(key)).unwrap();
            }
        }
        out.push_str("\nCounts are direct source calls. One owner can replace several releases. Native calls inside scoped callbacks still count.\n");
        out
    }
}

const PAIRS: &[(&str, &str)] = &[
    ("native.object_release", "typed.object"),
    ("native.user_copy", "typed.user_buffer"),
    ("native.handle_close", "typed.kernel_handle"),
    ("native.pool_free", "typed.pool_buffer"),
    ("native.spin", "typed.spin"),
    ("native.push", "typed.push"),
    ("native.resource", "typed.resource"),
    ("native.mutex", "typed.mutex"),
    ("native.wait", "typed.wait"),
    ("native.skip_stack", "typed.forward"),
    ("native.window", "typed.window"),
    ("native.leave_user", "typed.leave_user"),
];

pub(super) fn cli(root: &Path, parser: &mut Parser, args: &[String]) -> Result<u8, String> {
    let (base, tip, json) = match args {
        [a, b] => (a, b, false),
        [a, b, flag] if flag == "--json" => (a, b, true),
        _ => {
            return Err(
                "usage: tools/codegen unsafe-census --adoption --compare BASE TIP [--json]".into(),
            )
        }
    };
    let report = Comparison::read(root, parser, base, tip)?;
    if json {
        serde_json::to_writer(std::io::stdout().lock(), &report).map_err(|e| e.to_string())?;
        println!();
    } else {
        print!("{}", report.markdown());
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::TempDir;
    use std::fs;

    #[test]
    fn only_matched_implementation_paths_contribute() {
        let data = concat!(
            "M\0sdk/lib/rust/io-rust/src/a file.rs\0",
            "M\0sdk/lib/rust/io-rust/src/nested/bindgen_i386.rs\0",
            "M\0sdk/lib/rust/ntkrnl-sys/src/helpers.rs\0",
            "M\0sdk/lib/rust/kernel-safety/src/lib.rs\0",
            "T\0sdk/lib/rust/io-rust/src/type.rs\0",
            "D\0sdk/lib/rust/io-rust/src/old.rs\0",
            "A\0sdk/lib/rust/io-rust/src/new.rs\0",
        );
        let p = paths(data).unwrap();
        assert_eq!(p.compared, ["sdk/lib/rust/io-rust/src/a file.rs"]);
        assert_eq!(p.excluded.len(), 4);
        assert_eq!(p.deleted.len(), 1);
        assert_eq!(p.added.len(), 1);
        assert!(paths("M\0").is_err());
        assert!(paths("R100\0old\0new\0").is_err());
    }

    #[test]
    fn both_reports_use_commits_even_with_a_dirty_worktree() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let file = "sdk/lib/rust/demo-rust/src/owner.rs";
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        git(root, &["init", "-q"]).unwrap();
        let record = |source: &str| {
            fs::write(&path, source).unwrap();
            git(root, &["add", "--", file]).unwrap();
            git(
                root,
                &[
                    "-c",
                    "user.email=test@example.invalid",
                    "-c",
                    "user.name=fixture",
                    "-c",
                    "core.hooksPath=unused",
                    "commit",
                    "--no-gpg-sign",
                    "-qm",
                    "fixture",
                ],
            )
            .unwrap();
        };
        record("fn f(){ ExFreePool(x); ExFreePool(y); }");
        record("fn f(){ PoolBuffer::adopt(x, tag, free); other.with_units(f); }");
        fs::write(&path, "fn incomplete(").unwrap();
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let r = Comparison::read(root, &mut parser, "HEAD^", "HEAD").unwrap();
        assert_eq!(r.paths.compared, [file]);
        assert_eq!(r.before.files, 1);
        assert_eq!(r.after.files, 1);
        assert_eq!(r.after.sites[0].file, file);
        assert_eq!(r.after.sites[0].caller, "f");
        let table = r.markdown();
        assert!(table.contains("| `native.pool_free` | 2 | 0 | `typed.pool_buffer` | 0 | 1 |"));
        assert!(table.contains("| — | — | — | `typed.unicode` | 0 | 1 |"));
        assert!(!table.contains("native.spin"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "fn incomplete(");
        record("fn incomplete(");
        let err = Comparison::read(root, &mut parser, "HEAD^", "HEAD")
            .err()
            .unwrap();
        assert!(err.contains(file) && err.contains("Rust parse failed"));
    }
}
