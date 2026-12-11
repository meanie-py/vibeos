//! The source lines of each live TU that survive the preprocessor: `port-audit --compiled`.
//!
//! port_audit's headline counts WHOLE files, and a whole-file count overstates any TU built
//! with most of itself `#if`'d away. advapi32_vista compiles reg.c's `_ADVAPI32_VISTA_` slice,
//! about 1,070 of its 5,300 lines. This is a second column beside the whole-file one, not a
//! replacement: it costs one `clang -E` per compile-db entry per arch, so it is on demand.
//!
//! Each entry is preprocessed with its OWN command, since one file can be compiled twice
//! under different defines. Its line sets are unioned across entries and across arches, so a
//! line compiled only on arm64 still counts once. Only the TU's own lines are kept (clang's
//! `# N "file"` markers), and a line counts when it carries a token: comments, blanks,
//! directives and compiled-out regions do not.
//!
//! Twinned (flipped, no-longer-compiled) TUs are NOT measured: they have no command, and
//! borrowing a neighbour's flags (as vibeos-lint's `scan_lost_functions` does) is owed work.
//! Their column stays whole-file.
use regex::Regex;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex, OnceLock,
    },
};

const CANON: &str = "/tmp/vibeos";
const SOURCE_SUFFIXES: &[&str] = &[".c", ".cpp", ".cc", ".cxx"];
const TAIL: &[&str] = &["-E", "-Wno-everything", "-ferror-limit=0"];

fn line_marker() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"^# (\d+) "((?:[^"\\]|\\.)*)""#).unwrap())
}

/// The canonical build path (`/tmp/vibeos`, a per-build bind mount) mapped onto this
/// checkout, anywhere in the argument (`-I/tmp/vibeos/sdk/include`).
fn real(root: &Path, s: &str) -> String {
    s.replace(CANON, &root.display().to_string())
}

/// The line numbers of `tu` that carry a token in `-E` output.
pub fn own_lines(pre: &str, tu: &str) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let (mut mine, mut line) = (false, 0u32);
    for l in pre.lines() {
        if let Some(c) = line_marker().captures(l) {
            mine = c[2].replace("\\\\", "\\") == tu;
            // `# N "file"`: the NEXT line is line N
            line = c[1].parse().unwrap_or(0);
            continue;
        }
        if mine && !l.trim().is_empty() {
            out.insert(line);
        }
        line += 1;
    }
    out
}

struct Entry {
    dir: String,
    file: String,
    args: Vec<String>,
}

/// A compile-db command turned into its `-E` form: no object, no depfile, no -Werror.
fn preprocess(e: &Entry) -> Result<String, String> {
    let mut cmd: Vec<&str> = Vec::new();
    let mut skip = false;
    for a in &e.args {
        if skip {
            skip = false;
            continue;
        }
        if matches!(a.as_str(), "-o" | "-MF" | "-MT" | "-MQ") {
            skip = true;
            continue;
        }
        if matches!(a.as_str(), "-c" | "-MD" | "-MMD")
            || *a == e.file
            || (a.starts_with("-W") && a.contains("error"))
        {
            continue;
        }
        cmd.push(a);
    }
    cmd.extend(TAIL);
    cmd.push(&e.file);
    let o = Command::new(cmd[0])
        .args(&cmd[1..])
        .current_dir(&e.dir)
        .output()
        .map_err(|err| format!("{}: {err}", cmd[0]))?;
    // A partly-failed parse still yields output for what it could read; the count is then a
    // floor. A TU that produced NOTHING is a measurement failure, not zero lines.
    if o.stdout.is_empty() {
        return Err(format!(
            "clang -E produced no output for {}: {}",
            e.file,
            String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("")
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

fn entries(repo: &Path, arch: &str) -> Result<Vec<Entry>, String> {
    let db = repo.join(format!("build-{arch}/compile_commands.json"));
    let text = fs::read_to_string(&db)
        .map_err(|e| format!("{}: {e}\n  fix: ./vibeos-cli build --arch {arch}", db.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", db.display()))?;
    let root = repo.display().to_string();
    let mut out = vec![];
    for e in v.as_array().ok_or("compile_commands.json is not an array")? {
        let file = real(repo, e["file"].as_str().unwrap_or_default());
        if !SOURCE_SUFFIXES.iter().any(|s| file.ends_with(s)) || !file.starts_with(&root) {
            continue;
        }
        let args: Vec<String> = match e.get("arguments").and_then(Value::as_array) {
            Some(a) => a.iter().filter_map(|x| x.as_str().map(|s| real(repo, s))).collect(),
            None => shlex::split(&real(repo, e["command"].as_str().unwrap_or_default()))
                .ok_or_else(|| format!("unparsable command for {file}"))?,
        };
        out.push(Entry {
            dir: real(repo, e["directory"].as_str().unwrap_or_default()),
            file,
            args,
        });
    }
    Ok(out)
}

/// Repo-relative path -> token-carrying line numbers, unioned over `arches` and over every
/// compile-db entry. Only paths in `wanted` are preprocessed.
pub fn measure(
    repo: &Path,
    arches: &[&str],
    wanted: &BTreeSet<String>,
) -> Result<BTreeMap<String, BTreeSet<u32>>, String> {
    let root = format!("{}/", repo.display());
    let mut work: Vec<Entry> = vec![];
    for arch in arches {
        work.extend(
            entries(repo, arch)?
                .into_iter()
                .filter(|e| e.file.strip_prefix(&root).is_some_and(|r| wanted.contains(r))),
        );
    }
    let next = AtomicUsize::new(0);
    let out: Mutex<BTreeMap<String, BTreeSet<u32>>> = Mutex::default();
    let err: Mutex<Option<String>> = Mutex::default();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(e) = work.get(i) else { break };
                match preprocess(e) {
                    Ok(pre) => {
                        let lines = own_lines(&pre, &e.file);
                        let rel = e.file[root.len()..].to_string();
                        out.lock().unwrap().entry(rel).or_default().extend(lines);
                    }
                    Err(m) => {
                        err.lock().unwrap().get_or_insert(m);
                    }
                }
            });
        }
    });
    if let Some(m) = err.into_inner().unwrap() {
        return Err(m);
    }
    Ok(out.into_inner().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_the_tus_own_token_lines() {
        // What `clang -E` leaves: a header's inline, two live lines, a gap where `#if 0` was.
        let pre = "# 1 \"/r/x.c\"\n\
            # 1 \"/r/inc/h.h\" 1\n\
            static int h(void) { return 0; }\n\
            # 3 \"/r/x.c\" 2\n\
            int a;\n\
            \n\
            int b;\n\
            # 20 \"/r/x.c\"\n\
            int c;\n";
        let got = own_lines(pre, "/r/x.c");
        assert_eq!(got.into_iter().collect::<Vec<_>>(), vec![3, 5, 20]);
    }

    #[test]
    fn the_canonical_build_path_maps_anywhere_in_an_argument() {
        assert_eq!(real(Path::new("/w"), "-I/tmp/vibeos/sdk/include"), "-I/w/sdk/include");
    }
}
