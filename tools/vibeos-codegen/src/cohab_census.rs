//! Census of commented-out source references across every CMake file (port of
//! tools/cohab_census.py's writer and report; the `cohab_census` lint shares the format).
//!
//! A cohab flip is held in place by a COMMENT: `#${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c`
//! keeps a C translation unit out of the link while its Rust twin owns the symbols. Drop
//! the `#` and both definitions are live -- the 2026-09-19 partial flip that froze the
//! guest while smoke passed on all three arches. An upstream merge can do that with no
//! conflict at all, so the census records every such line and the lint diffs against it.
//!
//! The pattern is deliberately WIDE (any comment line naming a source file): this is a
//! differ, not a classifier, so stable prose costs one baseline line while a miss costs a
//! frozen guest. Line numbers are not part of the key (a merge shifts them all); the key
//! is (file, whitespace-normalized text), with a count so a duplicate cannot hide.
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const CENSUS: &str = "tools/cohab-census.txt";
pub static SRC_IN_COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*#.*?[A-Za-z0-9_${}/.+-]*[A-Za-z0-9_+-]\.(?:c|cpp|cxx|cc|S|s|asm|inc)\b")
        .unwrap()
});
/// Never entered: build products, caches, and `.claude` (whose subagent worktrees are whole
/// second checkouts at other commits -- walking one reports another tree's comments).
const SKIP_DIRS: &[&str] = &[
    ".cache",
    ".git",
    "build",
    "output",
    "target",
    "__pycache__",
    ".claude",
];

pub type Census = BTreeMap<(String, String), usize>;

pub fn normalized(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every CMakeLists.txt / *.cmake under `root`, PRUNING build dirs rather than filtering
/// them afterwards (a walk that descends into `build-*` dies when a cargo temp dir
/// vanishes mid-walk, which is routine while a gate builds). A directory that disappears
/// underneath is skipped, never an error.
pub fn cmake_files(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ty) = e.file_type() else { continue };
            if ty.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) && !name.starts_with("build-") {
                    walk(&e.path(), out);
                }
            } else if name == "CMakeLists.txt" || name.ends_with(".cmake") {
                out.push(e.path());
            }
        }
    }
    let mut out = vec![];
    walk(root, &mut out);
    out.sort();
    out
}

/// One file's contribution, keyed by `rel` (a `/`-separated path relative to the root).
pub fn scan_text(rel: &str, text: &str, into: &mut Census) {
    for line in python_lines(text) {
        if SRC_IN_COMMENT.is_match(line) {
            *into.entry((rel.to_owned(), normalized(line))).or_default() += 1;
        }
    }
}

/// Python's `str.splitlines()` (the boundaries the original used, \r and \f included).
fn python_lines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let next = match c {
            '\r' => match it.peek() {
                Some((_, '\n')) => {
                    it.next();
                    i + 2
                }
                _ => i + 1,
            },
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(&s[start..i]);
        start = next;
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

pub fn census(root: &Path) -> Census {
    let mut c = Census::new();
    for p in cmake_files(root) {
        let rel = p
            .strip_prefix(root)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(bytes) = std::fs::read(&p) else {
            continue;
        };
        scan_text(&rel, &String::from_utf8_lossy(&bytes), &mut c);
    }
    c
}

pub fn render(c: &Census) -> String {
    c.iter()
        .map(|((f, t), n)| format!("{f}\t{n}\t{t}\n"))
        .collect()
}

pub fn load(s: &str) -> Result<Census, String> {
    let mut out = Census::new();
    for (i, line) in s.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut p = line.splitn(3, '\t');
        let f = p.next().unwrap_or("");
        let n = p
            .next()
            .ok_or_else(|| format!("cohab-census.txt:{}: malformed entry", i + 1))?
            .parse::<usize>()
            .map_err(|_| format!("cohab-census.txt:{}: invalid count", i + 1))?;
        let t = p
            .next()
            .ok_or_else(|| format!("cohab-census.txt:{}: missing normalized text", i + 1))?;
        out.insert((f.to_string(), t.to_string()), n);
    }
    Ok(out)
}

/// The findings, then (if any) the explanation of which direction is dangerous and how to
/// re-record. Empty == unchanged.
pub fn report(before: &Census, now: &Census) -> Vec<String> {
    let mut out = Vec::new();
    let (mut removed, mut added) = (0, 0);
    for key in before.keys().chain(now.keys()).collect::<BTreeSet<_>>() {
        let b = *before.get(key).unwrap_or(&0);
        let a = *now.get(key).unwrap_or(&0);
        if a == b {
            continue;
        }
        let tag = if a < b {
            removed += 1;
            "CENSUS-REMOVED"
        } else {
            added += 1;
            "CENSUS-ADDED"
        };
        out.push(format!("[{tag}] {}: {b} -> {a}: {}", key.0, key.1));
    }
    if out.is_empty() {
        return out;
    }
    out.push(String::new());
    if removed > 0 {
        out.push(format!(
            "  {removed} REMOVED: a comment-out disappeared. That is the dangerous direction --"
        ));
        out.push(
            "  it can mean a flipped .c went back into the build beside its Rust twin, which"
                .into(),
        );
        out.push(
            "  is the 2026-09-19 partial flip that froze the guest while smoke passed on all"
                .into(),
        );
        out.push("  three arches. Read each one before accepting it.".into());
    }
    if added > 0 {
        out.push(format!(
            "  {added} ADDED: a new comment-out. Routine -- it is what flipping a"
        ));
        out.push("  module to Rust looks like.".into());
    }
    out.push(String::new());
    out.push("  If every line above is a change you MEANT to make (including one that".into());
    out.push("  arrived by merging another lane's flip), re-record the snapshot:".into());
    out.push("      tools/codegen cohab-census --write".into());
    out.push("  and commit tools/cohab-census.txt with that change.".into());
    out
}

/// `tools/codegen cohab-census [--write] [--root DIR] [--census FILE]`: write the snapshot,
/// or print the findings against it (exit 1 when there are any).
pub fn cli(root: &Path, census_path: Option<PathBuf>, write: bool) -> Result<u8, String> {
    let path = census_path.unwrap_or_else(|| root.join(CENSUS));
    let now = census(root);
    if write {
        std::fs::write(&path, render(&now)).map_err(|e| format!("{}: {e}", path.display()))?;
        println!(
            "cohab_census: wrote {} entries to {}",
            now.len(),
            path.display()
        );
        return Ok(0);
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!(
            "[CENSUS-MISSING] {} absent -- run --write to seed it",
            path.display()
        );
        return Ok(1);
    };
    let findings = report(&load(&text)?, &now);
    for line in &findings {
        println!("{line}");
    }
    Ok(u8::from(!findings.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    const FLIP: &str = "    #${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c\n";

    #[test]
    fn uncommenting_a_source_line_is_a_dangerous_finding_and_the_walk_prunes() {
        let t = std::env::temp_dir().join(format!("cohab-census-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("ntoskrnl")).unwrap();
        std::fs::create_dir_all(t.join("build-arm64/x")).unwrap();
        std::fs::create_dir_all(t.join(".cache/f")).unwrap();
        std::fs::create_dir_all(t.join(".claude/worktrees/w")).unwrap();
        std::fs::write(t.join("build-arm64/x/CMakeLists.txt"), "# decoy.c\n").unwrap();
        std::fs::write(t.join(".cache/f/CMakeLists.txt"), "# cached.c\n").unwrap();
        std::fs::write(t.join(".claude/worktrees/w/CMakeLists.txt"), "# other.c\n").unwrap();
        let cm = t.join("ntoskrnl/ntos.cmake");
        std::fs::write(&cm, format!("list(APPEND SOURCE\n{FLIP})\n")).unwrap();
        assert_eq!(cmake_files(&t), vec![cm.clone()]);
        let census_file = t.join("cohab-census.txt");
        assert_eq!(cli(&t, Some(census_file.clone()), true).unwrap(), 0);
        assert_eq!(cli(&t, Some(census_file.clone()), false).unwrap(), 0);
        std::fs::write(
            &cm,
            format!("list(APPEND SOURCE\n{})\n", FLIP.replacen('#', "", 1)),
        )
        .unwrap();
        let was = load(&std::fs::read_to_string(&census_file).unwrap()).unwrap();
        let r = report(&was, &census(&t));
        assert!(
            r[0].starts_with("[CENSUS-REMOVED] ntoskrnl/ntos.cmake: 1 -> 0:"),
            "{r:?}"
        );
        assert!(r.join("\n").contains("dangerous direction"));
        assert!(r.join("\n").contains("--write"));
        assert_eq!(cli(&t, Some(census_file), false).unwrap(), 1);
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn duplicates_count_and_the_key_is_normalized() {
        let mut c = Census::new();
        scan_text("a.cmake", "# x.c\n#   x.c\n# no file\n# f.txt\n", &mut c);
        assert_eq!(c.get(&("a.cmake".into(), "# x.c".into())), Some(&2));
        assert_eq!(c.len(), 1);
        assert_eq!(load(&render(&c)).unwrap(), c);
    }
}
