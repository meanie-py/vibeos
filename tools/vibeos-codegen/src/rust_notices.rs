//! Copyright and licence notices on translated Rust (`tools/codegen rust-notices`).
//!
//! A `.rs` file translated from C keeps the notice of every C file it came from: the C's
//! leading comment, its text word for word, as `//` lines at the very top, then one line
//! `// Translated to Rust from <c path>[, <c path>...]`. Nothing here writes a notice of its
//! own: C without one gets the last line only, and C whose notice grants nothing gets exactly
//! that notice.
//!
//! `tools/rust-notices.tsv` says which C each file came from and carries a seal, a hash of the
//! block as written. With the seal a file can be checked after its C has been deleted.
//! Matches nobody has confirmed are in `tools/rust-notices-review.tsv` and are never written.
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

pub const MAP: &str = "tools/rust-notices.tsv";
pub const REVIEW: &str = "tools/rust-notices-review.tsv";
pub const MARKER: &str = "// Translated to Rust from ";
/// Seal of a row whose file has not been written yet.
pub const PENDING: &str = "-";
/// Seal of a file whose C has no notice: it holds the marker line alone.
pub const NO_NOTICE: &str = "no-notice";

/// A comment that has this holds a notice: a copyright, a licence or an author.
static NOTICE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)copyright|\(c\)|\u{a9}|licen[cs]e|SPDX|programm?ers?\s*:|authors?\s*:|see copying|public domain|written by|\bhistory:|permission to use|taken from|[\w.-]@[\w-]+\.[a-z]{2,}\b").unwrap()
});
/// Licence text, wherever in the comment it stands.
static LEGAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)copyright|\(c\)|\u{a9}|licen[cs]e|SPDX|see copying|public domain|warrant(?:y|ies)|redistribut|permission|\bdisclaim|liable for|provided .as is|this notice|misrepresented").unwrap()
});
/// Someone, or something the code comes from.
static CREDIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i:programm?ers?\s*:|authors?\s*:|written by|@[\w-]+\.[a-z]{2,}\b| at \w+ dot |\bthanks to\b|\bindebted\b|\bcontribut)|\bby (?:Dr\. )?[A-Z][a-z]+ (?:[A-Z]\.? )?[A-Z][a-z]|[A-Z][a-z]+ [A-Z][a-z]+, (?:19|20)\d\d\b").unwrap()
});
static ORIGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:taken|stolen?|ripped|borrowed|derived|adapted|ported|copied|cloned?|imported|available) (?:[\w-]+ ){0,3}from\b|\bbased (?:\w+ ){0,3}on\b|\bfrom wine\b").unwrap()
});
/// The first line of a change when no heading says that changes follow.
static CHANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\W*(?:[\d/.-]+|\d+[- ][A-Z][a-z]+[- ]\d+|\d{4} [A-Z][a-z]+) *\([A-Z]").unwrap()
});
/// The heading of a list of changes.
static HISTORY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\W*(?:[a-z]+ ){0,2}(?:history|revisions?|change ?log|changes)\s*:|^\W*(?:[a-z]+ )?(?:history|change ?log)\W*$").unwrap()
});
/// A line in it that names someone or says when.
static ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"@\w|\([A-Z][\w.]+|\b[Bb]y:? [A-Z]|\b(?:19|20)\d\d(?:\d{4})?\b|\b\d{1,2}[-/. ](?:\d{1,2}|[A-Z][a-z]{2})[-/. ]\d{2}").unwrap()
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub rs: String,
    /// Repo paths, or `<commit>^:<path>` for C that is only in history.
    pub sources: Vec<String>,
    pub seal: String,
    /// `no-grant`: the C's notice claims a copyright and grants nothing.
    pub note: String,
}

/// The comment lines above the rows, and the rows.
#[derive(Clone, Debug, Default)]
pub struct Map {
    pub head: String,
    pub rows: Vec<Row>,
}

pub fn parse_map(text: &str) -> Result<Map, String> {
    let mut map = Map::default();
    let mut seen = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            map.head += line;
            map.head.push('\n');
            continue;
        }
        let cells: Vec<_> = line.split('\t').collect();
        let (rs, sources, seal, note) = match cells[..] {
            [rs, sources, seal] => (rs, sources, seal, ""),
            [rs, sources, seal, note] => (rs, sources, seal, note),
            _ => {
                return Err(format!(
                    "{MAP}:{}: expected 3 or 4 tab-separated cells",
                    i + 1
                ))
            }
        };
        if sources.is_empty() || seal.is_empty() {
            return Err(format!(
                "{MAP}:{}: a row needs its C sources and a seal",
                i + 1
            ));
        }
        if !seen.insert(rs.to_owned()) {
            return Err(format!("{MAP}:{}: {rs} is listed twice", i + 1));
        }
        map.rows.push(Row {
            rs: rs.into(),
            sources: sources.split(';').map(String::from).collect(),
            seal: seal.into(),
            note: note.into(),
        });
    }
    Ok(map)
}

pub fn print_map(map: &Map) -> String {
    let mut rows: Vec<_> = map.rows.iter().collect();
    rows.sort_by(|a, b| a.rs.cmp(&b.rs));
    let mut out = map.head.clone();
    for r in rows {
        let line = format!("{}\t{}\t{}\t{}", r.rs, r.sources.join(";"), r.seal, r.note);
        out += line.trim_end();
        out.push('\n');
    }
    out
}

pub fn load(root: &Path) -> Result<Map, String> {
    let text = std::fs::read_to_string(root.join(MAP)).map_err(|e| format!("{MAP}: {e}"))?;
    parse_map(&text)
}

/// The `.rs` files of the review list.
pub fn load_review(root: &Path) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(root.join(REVIEW)).map_err(|e| format!("{REVIEW}: {e}"))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .map(String::from)
        .collect())
}

/// `<commit>^:<path>` or a plain path, as the path alone.
/// The C or header a file of generated tables says it comes from (rustconv.c_data_port's
/// first line).
pub fn tables_of(text: &str) -> Option<&str> {
    static HEAD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\A//! `([^`]+)`(?:'s tables,| as Rust: its data tables,) generated by ")
            .unwrap()
    });
    Some(HEAD.captures(after(text))?.get(1)?.as_str())
}

pub fn source_path(source: &str) -> &str {
    source.split_once(':').map_or(source, |(_, p)| p)
}

pub fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_owned(),
        // Old headers spell names in Latin-1.
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

/// The comments before the first token: each `/* */`, and each run of `//` lines, with the
/// offset just past it.
fn leading_comments(text: &str) -> Vec<(&str, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        at += text[at..].len() - text[at..].trim_start().len();
        let rest = &text[at..];
        let len = if rest.starts_with("/*") {
            match rest[2..].find("*/") {
                Some(end) => end + 4,
                None => return out,
            }
        } else if rest.starts_with("//") {
            let mut len = 0;
            for line in rest.split_inclusive('\n') {
                if !line.trim_start().starts_with("//") {
                    break;
                }
                len += line.len();
            }
            len
        } else {
            return out;
        };
        out.push((&rest[..len], at + len));
        at += len;
    }
}

/// A comment's text by line, without the characters that make it a comment or a box.
fn plain(comment: &str) -> Vec<String> {
    let block = comment.starts_with("/*");
    let body = if block {
        &comment[2..comment.len() - 2]
    } else {
        comment
    };
    let mut lines: Vec<String> = body
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let line = line.trim_end();
            let bare = line.trim_start();
            let text = if block {
                let text = bare.trim_start_matches('*');
                if i > 0 && text.len() == bare.len() {
                    // No `*` down the side: the indentation is part of the text.
                    return line.to_owned();
                }
                text
            } else {
                bare.trim_start_matches('/')
            };
            text.strip_prefix(' ').unwrap_or(text).to_owned()
        })
        .collect();
    // Microsoft's `/*++` and `--*/` are part of the box.
    let frame = |l: &String| matches!(l.trim(), "" | "++" | "--");
    while lines.last().is_some_and(frame) {
        lines.pop();
    }
    let blank = lines.iter().take_while(|l| frame(l)).count();
    lines.drain(..blank);
    lines
}

/// The lines of a notice without what is none: a history keeps the lines that say who and when,
/// and after the last licence text only credits stay. What stays is word for word.
fn names_and_terms(lines: &[String]) -> Vec<String> {
    #[derive(Default)]
    struct Part {
        lines: Vec<String>,
        /// Licence text: all before the last such part stays, but for histories.
        legal: bool,
        credit: bool,
        history: bool,
        /// The C has no blank line between the part before and this one.
        joined: bool,
    }
    let mut parts: Vec<Part> = Vec::new();
    let mut in_history = false;
    let mut heading = false;
    for para in lines
        .split(|l| l.trim().is_empty())
        .filter(|p| !p.is_empty())
    {
        let mut para = para;
        let at = para.iter().position(|l| HISTORY.is_match(l));
        if let Some(at) = at.filter(|_| !in_history) {
            in_history = true;
            if at > 0 {
                let text = para[..at].join("\n");
                parts.push(Part {
                    lines: para[..at].to_vec(),
                    legal: LEGAL.is_match(&text),
                    credit: CREDIT.is_match(&text) || ORIGIN.is_match(&text),
                    ..Part::default()
                });
            }
            parts.push(Part {
                lines: vec![para[at].clone()],
                credit: ENTRY.is_match(&para[at]),
                history: true,
                joined: at > 0,
                ..Part::default()
            });
            para = &para[at + 1..];
        }
        let text = para.join("\n");
        let legal = LEGAL.is_match(&text);
        let origin = ORIGIN.is_match(&text);
        let change = para.first().is_some_and(|l| CHANGE.is_match(l));
        if !legal && (in_history || change) {
            let entries: Vec<_> = para
                .iter()
                .filter(|l| origin || ENTRY.is_match(l))
                .cloned()
                .collect();
            if entries.is_empty() {
                continue;
            }
            match parts.last_mut() {
                Some(last) if last.history => {
                    last.lines.extend(entries);
                    last.credit = true;
                }
                _ => parts.push(Part {
                    lines: entries,
                    credit: true,
                    history: true,
                    ..Part::default()
                }),
            }
            continue;
        }
        let credit = CREDIT.is_match(&text) || origin;
        parts.push(Part {
            lines: para.to_vec(),
            legal,
            credit: credit || heading,
            ..Part::default()
        });
        // `Author:` and the like with the name in the next paragraph.
        heading = (legal || credit) && para.len() == 1 && text.trim_end().ends_with(':');
    }
    let last = parts.iter().rposition(|p| p.legal).unwrap_or(0);
    let mut out = Vec::new();
    let mut before = false;
    for (i, part) in parts.into_iter().enumerate() {
        let stays = i <= last && !part.history || part.credit || part.legal;
        let joined = part.joined && before;
        before = stays;
        if !stays {
            continue;
        }
        if !out.is_empty() && !joined {
            out.push(String::new());
        }
        out.extend(part.lines);
    }
    out
}

/// The notice of one C file: the names and terms in the comments before its first token, up to
/// the last that has any. Empty if none does. Wine and zlib files that open with
/// `#ifdef ... #include ... #else` have it after those lines, so the first group of comments
/// between preprocessor lines that has a notice counts.
pub fn notice(c: &str) -> Vec<String> {
    let mut rest = c;
    let comments = loop {
        let comments = leading_comments(rest);
        if comments.iter().any(|(t, _)| NOTICE.is_match(t)) {
            break comments;
        }
        rest = rest[comments.last().map_or(0, |c| c.1)..].trim_start();
        if !rest.starts_with('#') {
            return Vec::new();
        }
        let mut len = 0;
        for line in rest.split_inclusive('\n') {
            len += line.len();
            if !line.trim_end().ends_with('\\') {
                break;
            }
        }
        rest = &rest[len..];
    };
    let last = comments
        .iter()
        .rposition(|(t, _)| NOTICE.is_match(t))
        .unwrap();
    let mut out = Vec::new();
    for (comment, _) in &comments[..=last] {
        let lines = plain(comment);
        if !out.is_empty() && !lines.is_empty() {
            out.push(String::new());
        }
        out.extend(lines);
    }
    names_and_terms(&out)
}

/// The whole block, one `//` line per line, ending in the marker line.
pub fn block(sources: &[String], notices: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (i, lines) in notices.iter().enumerate() {
        // Files of one component often share a notice to the letter: once is enough.
        if lines.is_empty() || notices[..i].contains(lines) {
            continue;
        }
        for line in lines {
            out += format!("// {line}").trim_end();
            out.push('\n');
        }
        out += "//\n";
    }
    let paths: Vec<_> = sources.iter().map(|s| source_path(s)).collect();
    out + MARKER + &paths.join(", ") + "\n"
}

pub fn seal(block: &str) -> String {
    if block.starts_with(MARKER) {
        return NO_NOTICE.into();
    }
    let hash = Sha256::digest(block.as_bytes());
    hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn doc_comment(line: &str) -> bool {
    line.starts_with("//!") || (line.starts_with("///") && !line.starts_with("////"))
}

/// The block at the top of a `.rs` file (LF line ends), and where the rest starts. `None`
/// when the file does not open with one.
pub fn own_block(text: &str) -> Option<(String, usize)> {
    let start = text.len() - text.trim_start_matches('\u{feff}').len();
    let mut at = start;
    for line in text[start..].split_inclusive('\n') {
        if !line.starts_with("//") || doc_comment(line) {
            return None;
        }
        at += line.len();
        if line.starts_with(MARKER) {
            let block = text[start..at].replace("\r\n", "\n");
            let rest = &text[at..];
            let gap = ["\r\n", "\n"].iter().find(|e| rest.starts_with(**e));
            return Some((block, at + gap.map_or(0, |e| e.len())));
        }
    }
    None
}

/// The file without the block at its top, for whatever looks for a mark in a file's first lines.
pub fn after(text: &str) -> &str {
    own_block(text).map_or(text, |(_, end)| &text[end..])
}

/// `text` with `block` at its top, in place of an earlier block or of the same notice
/// written as a plain comment.
pub fn put(text: &str, block: &str, notices: &[Vec<String>]) -> String {
    let bom = text.len() - text.trim_start_matches('\u{feff}').len();
    let mut from = own_block(text).map_or(bom, |(_, end)| end);
    if let Some((comment, end)) = leading_comments(&text[from..]).first() {
        let doc = doc_comment(comment)
            || comment.starts_with("/*!")
            || (comment.starts_with("/**") && !comment.starts_with("/***"));
        let lines = plain(comment);
        if !doc && !lines.is_empty() && notices.contains(&lines) {
            from += end;
            from += text[from..].len() - text[from..].trim_start_matches(['\r', '\n']).len();
        }
    }
    let crlf = text
        .split_inclusive('\n')
        .next()
        .is_some_and(|l| l.ends_with("\r\n"));
    let block = if crlf {
        block.replace('\n', "\r\n")
    } else {
        block.into()
    };
    let gap = if crlf { "\r\n" } else { "\n" };
    let rest = &text[from..];
    let gap = if rest.is_empty() { "" } else { gap };
    format!("{}{block}{gap}{rest}", &text[..bom])
}

/// Every token of a Rust file, doc comments included and other comments left out.
pub fn tokens(text: &str) -> Result<Vec<&str>, String> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| format!("Rust grammar: {e}"))?;
    let tree = parser.parse(text, None).ok_or("Rust parser cancelled")?;
    let mut out = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let part = &text[node.byte_range()];
        let comment = matches!(node.kind(), "line_comment" | "block_comment");
        let doc = comment
            && (doc_comment(part)
                || part.starts_with("/*!")
                || (part.starts_with("/**") && !part.starts_with("/***") && part != "/**/"));
        if !part.is_empty() && (doc || (!comment && node.child_count() == 0)) {
            out.push(part);
        }
        if !comment && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(out);
            }
        }
    }
}

/// C text by source, from the tree or, for `<commit>^:<path>`, from git. `None` for C that is
/// not there: deleted since, or in history that this copy does not have (a shallow clone, a
/// snapshot without `.git`).
pub fn read_sources(
    root: &Path,
    wanted: &BTreeSet<&str>,
) -> Result<BTreeMap<String, Option<String>>, String> {
    let mut out = BTreeMap::new();
    let mut old = Vec::new();
    for &source in wanted {
        if source.contains(':') {
            old.push(source);
        } else {
            let bytes = std::fs::read(root.join(source)).ok();
            out.insert(source.to_owned(), bytes.map(|b| decode(&b)));
        }
    }
    if old.is_empty() {
        return Ok(out);
    }
    let mut git = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("git cat-file: {e}"))?;
    let mut to = git.stdin.take().unwrap();
    let mut from = BufReader::new(git.stdout.take().unwrap());
    for source in old {
        let fail = |e: std::io::Error| format!("git cat-file {source}: {e}");
        let mut header = String::new();
        // Outside a clone git has ended already: nothing takes the line, nothing answers.
        if writeln!(to, "{source}").is_ok() {
            from.read_line(&mut header).map_err(fail)?;
        }
        let cells: Vec<_> = header.split_whitespace().collect();
        let text = match cells[..] {
            [_, "blob", size] => {
                let size = size
                    .parse::<usize>()
                    .map_err(|e| format!("{source}: {e}"))?;
                let mut bytes = vec![0; size + 1];
                from.read_exact(&mut bytes).map_err(fail)?;
                bytes.pop();
                Some(decode(&bytes))
            }
            [] | [_, "missing"] => None,
            _ => return Err(format!("{source}: not a file: {}", header.trim())),
        };
        out.insert(source.to_owned(), text);
    }
    drop(to);
    git.wait().map_err(|e| format!("git cat-file: {e}"))?;
    Ok(out)
}

/// What a file should hold, or why that cannot be said.
pub enum Wanted {
    Block(String, Vec<Vec<String>>),
    /// A C file has left the tree since the block was written; the seal still speaks for it.
    Sealed,
    Missing(String),
}

pub fn wanted(row: &Row, c: &BTreeMap<String, Option<String>>) -> Wanted {
    let mut notices = Vec::new();
    for source in &row.sources {
        match c.get(source).and_then(Option::as_ref) {
            Some(text) => notices.push(notice(text)),
            None if row.seal != PENDING => return Wanted::Sealed,
            None => return Wanted::Missing(source.clone()),
        }
    }
    Wanted::Block(block(&row.sources, &notices), notices)
}

/// What is wrong with one listed file. `text` is `None` when the file is gone.
pub fn check_row(row: &Row, text: Option<&str>, wanted: &Wanted) -> Option<String> {
    const FIX: &str = "run `tools/codegen rust-notices`";
    let Some(text) = text else {
        return Some(format!(
            "{}: listed in {MAP} but gone. Rename or remove its row, and list the files its \
             functions moved to (`tools/codegen rust-notices --add <rs> <c>...`)",
            row.rs
        ));
    };
    if row.seal == PENDING {
        return Some(format!("{}: its notice was never written; {FIX}", row.rs));
    }
    let Some((have, _)) = own_block(text) else {
        return Some(format!(
            "{}: lost the notice of the C it was translated from ({}); {FIX}",
            row.rs,
            row.sources
                .iter()
                .map(|s| source_path(s))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    };
    if seal(&have) != row.seal {
        return Some(format!("{}: its notice was edited; {FIX}", row.rs));
    }
    match wanted {
        Wanted::Block(want, _) if *want != have => Some(format!(
            "{}: the notice of its C, or its list of sources, has changed since; {FIX}",
            row.rs
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(c: &str) -> Vec<String> {
        notice(c)
    }

    #[test]
    fn a_notice_keeps_its_words_and_loses_its_decoration() {
        assert_eq!(
            lines(
                "/*\n * PROJECT:  X\n *\n *   indented (c) 2001\n */\n\n/* INCLUDES ***/\nint a;"
            ),
            ["PROJECT:  X", "", "  indented (c) 2001"]
        );
        assert_eq!(
            lines("// Copyright A\n//\n// B\n#include <x>\n// License"),
            ["Copyright A"]
        );
        assert_eq!(
            lines("/**\n * $Id$\n */\n/* Copyright A */\nint a;"),
            ["$Id$", "", "Copyright A"]
        );
        assert_eq!(
            lines("/*++\n\nCopyright (c) M\n\nAuthor:\n\n    N\n\nX:\n--*/\nint a;"),
            ["Copyright (c) M", "", "Author:", "", "    N"]
        );
        assert_eq!(
            lines("/*\n    Copyright A\n      B\n*/"),
            ["    Copyright A", "      B"]
        );
    }

    #[test]
    fn a_notice_after_a_precompiled_header_or_in_a_history_counts() {
        let c = "#ifdef X\n#include \"precomp.h\"\n#else\n/*\n * Copyright A\n */\n#include <y>";
        assert_eq!(lines(c), ["Copyright A"]);
        assert_eq!(
            lines("/*\n * History:\n *  (Eric)\n */\n"),
            ["History:", " (Eric)"]
        );
        assert!(lines("#define A \\\n  b\nint a; /* Copyright later */").is_empty());
    }

    #[test]
    fn design_notes_and_what_changed_are_not_part_of_a_notice() {
        assert_eq!(
            lines(
                "/*\n * DIR.C\n *\n * History:\n *\n * 01/29/97 (Tim N)\n *   started.\n *\n \
                 * fixed more\n *\n * 3-Aug-1998 (Rob L)\n *   fixed\n */"
            ),
            [
                "DIR.C",
                "",
                "History:",
                "01/29/97 (Tim N)",
                "3-Aug-1998 (Rob L)"
            ]
        );
        assert_eq!(
            lines(
                "/*\n * Copyright A\n *\n * Does this.\n *\n * GPL license text.\n *\n * TODO:\n \
                 * - all\n *\n * I stole from B's c.c.\n *\n * Bugs\n */"
            ),
            [
                "Copyright A",
                "",
                "Does this.",
                "",
                "GPL license text.",
                "",
                "I stole from B's c.c."
            ]
        );
        assert_eq!(
            lines("/*\n * Author: N\n * UPDATE HISTORY:\n *  Created 22/05/98\n */"),
            ["Author: N", "UPDATE HISTORY:", " Created 22/05/98"]
        );
        // Licence text under a history stays whole; a history without names goes.
        assert_eq!(
            lines("/*\n * Changes:\n * more\n *\n * Permission is granted\n * to all. Copyright A\n */"),
            ["Permission is granted", "to all. Copyright A"]
        );
    }

    /// Headers from our tree, one per kind of licence, and one long change log. A line that the
    /// notice leaves out has a `~` in front; every other line has to be in it, in order.
    #[test]
    fn whole_licences_and_every_name_come_through() {
        // A ruler between paragraphs may stay or go.
        let has_words = |l: &str| l.contains(char::is_alphanumeric);
        let mut wrong = String::new();
        for header in include_str!("../tests/data/notice_headers.txt")
            .split("=== ")
            .skip(1)
        {
            let (name, marked) = header.split_once('\n').unwrap();
            let c = marked.replace("\n~", "\n");
            let left_out: BTreeSet<String> = marked
                .lines()
                .filter_map(|l| l.strip_prefix('~'))
                .map(|l| {
                    plain(&format!("//{l}"))
                        .concat()
                        .trim_matches([' ', '*', '/'])
                        .into()
                })
                .collect();
            let kept = notice(&format!("{c}int x;\n"));
            let mut kept = kept.iter().filter(|l| has_words(l)).peekable();
            for (comment, _) in leading_comments(&c) {
                for line in plain(comment).iter().filter(|l| has_words(l)) {
                    let is_kept = kept.next_if_eq(&line).is_some();
                    if is_kept == left_out.contains(line.trim_matches([' ', '*', '/'])) {
                        wrong += &format!("{name}: kept: {is_kept}: {line}\n");
                    }
                }
            }
            assert_eq!(kept.next(), None, "{name}: not from the header");
        }
        assert!(wrong.is_empty(), "{wrong}");
    }

    #[test]
    fn c_that_only_history_has_may_be_out_of_reach() {
        // Outside a clone, and in one without that commit, the seal has to do.
        let temp = crate::resources::TempDir::new().unwrap();
        let source = "0123456789abcdef0123456789abcdef01234567^:a.c";
        let wanted = BTreeSet::from([source]);
        let none = BTreeMap::from([(source.to_owned(), None)]);
        assert_eq!(read_sources(temp.path(), &wanted).unwrap(), none);
        let git = |args: &[&str]| {
            let mut git = Command::new("git");
            git.arg("-C").arg(temp.path()).args(args);
            assert!(git.status().unwrap().success());
        };
        git(&["init", "-q"]);
        assert_eq!(read_sources(temp.path(), &wanted).unwrap(), none);
    }

    #[test]
    fn c_without_a_notice_gets_the_marker_only() {
        assert!(lines("/* helpers */\nint a; /* Copyright later */").is_empty());
        let b = block(&["a/b.c".into()], &[vec![]]);
        assert_eq!(b, "// Translated to Rust from a/b.c\n");
        assert_eq!(seal(&b), NO_NOTICE);
    }

    #[test]
    fn old_encodings_and_nested_comment_openers_are_safe() {
        let c = decode(b"/* Copyright Herv\xe9 /* x */\n");
        let b = block(&["1^:a.c".into(), "b.c".into()], &[notice(&c), notice(&c)]);
        assert_eq!(
            b,
            "// Copyright Herv\u{e9} /* x\n//\n// Translated to Rust from a.c, b.c\n"
        );
    }

    #[test]
    fn writing_twice_changes_nothing_and_tokens_stay() {
        let n = vec![vec!["Copyright A".to_owned()]];
        let b = block(&["a.c".into()], &n);
        for rs in [
            "//! doc\nfn a() {}\n",
            "// rustconv-assembly: whole-tu\nfn a() {}\n",
            "\u{feff}fn a() {}\r\n",
            "/* Copyright A */\n\n\nfn a() {}\n",
            "/// Copyright A\nfn a() {}\n",
            "",
        ] {
            let once = put(rs, &b, &n);
            assert_eq!(put(&once, &b, &n), once, "{rs:?}");
            assert_eq!(tokens(rs).unwrap(), tokens(&once).unwrap(), "{rs:?}");
            assert_eq!(
                once.matches("Copyright A").count(),
                1 + rs.matches("///").count()
            );
            assert_eq!(own_block(&once).unwrap().0, b);
            assert_eq!(after(&once), after(&put(after(&once), &b, &n)));
            assert_eq!(after(rs), rs);
        }
        // A changed notice replaces the block in place.
        let n2 = vec![vec!["Copyright A and B".to_owned()]];
        let b2 = block(&["a.c".into()], &n2);
        assert_eq!(
            put(&put("fn a() {}\n", &b, &n), &b2, &n2),
            format!("{b2}\nfn a() {{}}\n")
        );
    }

    #[test]
    fn tokens_see_code_and_doc_comments() {
        assert_ne!(tokens("fn a() {}").unwrap(), tokens("fn b() {}").unwrap());
        assert_ne!(tokens("//! a\n").unwrap(), tokens("//! b\n").unwrap());
        assert_eq!(
            tokens("// a\nfn a() {}").unwrap(),
            tokens("fn a() {} /* b */").unwrap()
        );
    }

    #[test]
    fn generated_tables_name_their_c() {
        let head = "//! `a/b.h`'s tables, generated by `rustconv data-port a/b.c` from clang's\n";
        assert_eq!(tables_of(head), Some("a/b.h"));
        let below = format!("// Copyright A\n//\n{MARKER}a/b.h\n\n{head}");
        assert_eq!(tables_of(&below), Some("a/b.h"));
        let module =
            "//! `a/b.c` as Rust: its data tables, generated by `rustconv data-port` from\n";
        assert_eq!(tables_of(module), Some("a/b.c"));
        assert_eq!(tables_of(&format!("fn a() {{}}\n{head}")), None);
    }

    #[test]
    fn check_finds_a_lost_an_edited_and_an_outdated_notice() {
        let c = |t: &str| BTreeMap::from([("a.c".to_owned(), Some(t.to_owned()))]);
        let mut row = Row {
            rs: "x.rs".into(),
            sources: vec!["a.c".into()],
            seal: PENDING.into(),
            note: String::new(),
        };
        let Wanted::Block(b, n) = wanted(&row, &c("/* Copyright A */")) else {
            panic!()
        };
        let good = put("fn a() {}\n", &b, &n);
        assert!(check_row(
            &row,
            Some("fn a() {}\n"),
            &wanted(&row, &c("/* Copyright A */"))
        )
        .unwrap()
        .contains("never written"));
        row.seal = seal(&b);
        let w = wanted(&row, &c("/* Copyright A */"));
        assert!(check_row(&row, Some(&good), &w).is_none());
        assert!(check_row(&row, Some("fn a() {}\n"), &w)
            .unwrap()
            .contains("lost"));
        assert!(check_row(&row, None, &w).unwrap().contains("gone"));
        let edited = good.replace("Copyright A", "Copyright Z");
        assert!(check_row(&row, Some(&edited), &w)
            .unwrap()
            .contains("edited"));
        let newer = wanted(&row, &c("/* Copyright A, B */"));
        assert!(check_row(&row, Some(&good), &newer)
            .unwrap()
            .contains("changed"));
        // The C may be deleted later: the seal is enough.
        let gone = wanted(&row, &BTreeMap::from([("a.c".to_owned(), None)]));
        assert!(matches!(gone, Wanted::Sealed));
        assert!(check_row(&row, Some(&good), &gone).is_none());
    }
}
