//! Resolve every CMake `if()` that tests for the MSVC compiler, which this project never
//! uses (port of tools/strip_msvc_cmake.py). Every arch builds with clang (llvm-mingw),
//! where `MSVC` is unset and `CMAKE_C_COMPILER_ID` is "Clang", but upstream ReactOS still
//! carries an MSVC build and each upstream merge brings more of its branches. So each
//! `if`/`elseif` condition is partially evaluated with the MSVC facts fixed, and only what
//! that decides is rewritten:
//!
//! ```text
//! if(MSVC) A else() B endif()            ->  B (dedented)
//! if(NOT MSVC) A endif()                 ->  A (dedented)
//! if(MSVC AND X) A elseif(Y) B endif()   ->  if(Y) B endif()
//! if(MSVC OR X) A endif()                ->  if(X) A endif()
//! ```
//!
//! A condition with no MSVC atom is never touched, nor is any atom the facts do not
//! decide. `tools/codegen strip-msvc-cmake --write` after an upstream merge; the
//! `strip_msvc_cmake` lint (same engine, [pending]) reports what is left.
use regex::Regex;
use std::sync::LazyLock;

static CMD_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^([ \t]*)([A-Za-z_][A-Za-z0-9_]*)[ \t]*\(").unwrap());
#[derive(Clone, Debug)]
enum Node {
    Atom(String),
    Or(Vec<Node>),
    And(Vec<Node>),
    Not(Box<Node>),
    Paren(Box<Node>),
    Const(bool),
}
fn tokens(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i == b.len() {
            break;
        }
        if b[i] == b'(' || b[i] == b')' {
            out.push((b[i] as char).to_string());
            i += 1;
            continue;
        }
        let start = i;
        if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            if i == b.len() {
                return Err("unterminated quoted token".into());
            }
            i += 1;
        } else {
            while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' {
                i += 1;
            }
        }
        out.push(s[start..i].to_string());
    }
    Ok(out)
}
const BINARY: &[&str] = &[
    "STREQUAL",
    "STRLESS",
    "STRGREATER",
    "STRLESS_EQUAL",
    "STRGREATER_EQUAL",
    "EQUAL",
    "LESS",
    "GREATER",
    "LESS_EQUAL",
    "GREATER_EQUAL",
    "MATCHES",
    "VERSION_LESS",
    "VERSION_GREATER",
    "VERSION_EQUAL",
    "VERSION_LESS_EQUAL",
    "VERSION_GREATER_EQUAL",
    "IN_LIST",
    "IS_NEWER_THAN",
    "PATH_EQUAL",
];
const UNARY: &[&str] = &[
    "EXISTS",
    "COMMAND",
    "DEFINED",
    "TARGET",
    "POLICY",
    "TEST",
    "IS_DIRECTORY",
    "IS_SYMLINK",
    "IS_ABSOLUTE",
    "IS_READABLE",
    "IS_WRITABLE",
    "IS_EXECUTABLE",
];
struct Parser {
    t: Vec<String>,
    i: usize,
}
impl Parser {
    fn peek(&self) -> Option<&str> {
        self.t.get(self.i).map(String::as_str)
    }
    fn take(&mut self) -> Result<String, String> {
        let x = self
            .t
            .get(self.i)
            .ok_or("unexpected end of condition")?
            .clone();
        self.i += 1;
        Ok(x)
    }
    fn parse(&mut self) -> Result<Node, String> {
        let n = self.or()?;
        if self.peek().is_some() {
            return Err(format!("trailing tokens: {:?}", &self.t[self.i..]));
        }
        Ok(n)
    }
    fn or(&mut self) -> Result<Node, String> {
        let mut v = vec![self.and()?];
        while self.peek() == Some("OR") {
            self.take()?;
            v.push(self.and()?);
        }
        Ok(if v.len() == 1 {
            v.remove(0)
        } else {
            Node::Or(v)
        })
    }
    fn and(&mut self) -> Result<Node, String> {
        let mut v = vec![self.not()?];
        while self.peek() == Some("AND") {
            self.take()?;
            v.push(self.not()?);
        }
        Ok(if v.len() == 1 {
            v.remove(0)
        } else {
            Node::And(v)
        })
    }
    fn not(&mut self) -> Result<Node, String> {
        if self.peek() == Some("NOT") {
            self.take()?;
            Ok(Node::Not(Box::new(self.not()?)))
        } else {
            self.primary()
        }
    }
    fn primary(&mut self) -> Result<Node, String> {
        let tok = self
            .peek()
            .ok_or("unexpected end of condition")?
            .to_string();
        if tok == "(" {
            self.take()?;
            let n = self.or()?;
            if self.take()? != ")" {
                return Err("unbalanced parenthesis".into());
            }
            return Ok(Node::Paren(Box::new(n)));
        }
        if UNARY.contains(&tok.as_str()) {
            self.take()?;
            return Ok(Node::Atom(format!("{} {}", tok, self.take()?)));
        }
        let left = self.take()?;
        if self.peek().is_some_and(|p| BINARY.contains(&p)) {
            let op = self.take()?;
            return Ok(Node::Atom(format!("{left} {op} {}", self.take()?)));
        }
        Ok(Node::Atom(left))
    }
}
fn atom_value(s: &str) -> Option<bool> {
    let p: Vec<_> = s.split_whitespace().collect();
    if p.len() == 1 && ["MSVC", "MSVC_IDE"].contains(&p[0]) {
        return Some(false);
    }
    if p.len() == 3
        && ["CMAKE_C_COMPILER_ID", "CMAKE_CXX_COMPILER_ID"].contains(&p[0])
        && p[1] == "STREQUAL"
        && p[2].trim_matches('"') == "MSVC"
    {
        return Some(false);
    }
    None
}
fn simplify(n: Node) -> (Node, bool) {
    match n {
        Node::Atom(s) => {
            if let Some(v) = atom_value(&s) {
                (Node::Const(v), true)
            } else {
                (Node::Atom(s), false)
            }
        }
        Node::Paren(x) => {
            let (i, c) = simplify(*x);
            if matches!(i, Node::Const(_)) {
                (i, true)
            } else {
                (Node::Paren(Box::new(i)), c)
            }
        }
        Node::Not(x) => {
            let (i, c) = simplify(*x);
            if let Node::Const(v) = i {
                (Node::Const(!v), true)
            } else {
                (Node::Not(Box::new(i)), c)
            }
        }
        Node::Or(xs) => simplify_logic(xs, true),
        Node::And(xs) => simplify_logic(xs, false),
        Node::Const(v) => (Node::Const(v), false),
    }
}
fn simplify_logic(xs: Vec<Node>, is_or: bool) -> (Node, bool) {
    let absorbing = is_or;
    let mut out = vec![];
    let mut changed = false;
    for x in xs {
        let (y, c) = simplify(x);
        changed |= c;
        if let Node::Const(v) = y {
            changed = true;
            if v == absorbing {
                return (Node::Const(absorbing), true);
            }
        } else {
            out.push(y)
        }
    }
    if out.is_empty() {
        return (Node::Const(!absorbing), true);
    }
    if out.len() == 1 {
        return (out.remove(0), true);
    }
    (if is_or { Node::Or(out) } else { Node::And(out) }, changed)
}
fn render(n: &Node) -> String {
    match n {
        Node::Atom(s) => s.clone(),
        Node::Paren(x) => format!("({})", render(x)),
        Node::Not(x) => format!("NOT {}", render(x)),
        Node::Const(v) => {
            if *v {
                "TRUE".into()
            } else {
                "FALSE".into()
            }
        }
        Node::Or(xs) => xs.iter().map(render).collect::<Vec<_>>().join(" OR "),
        Node::And(xs) => xs.iter().map(render).collect::<Vec<_>>().join(" AND "),
    }
}
pub fn evaluate(cond: &str) -> Result<(Option<bool>, Option<String>), String> {
    let mut p = Parser {
        t: tokens(cond)?,
        i: 0,
    };
    let (n, changed) = simplify(p.parse()?);
    if let Node::Const(v) = n {
        return Ok((Some(v), None));
    }
    let n = if let Node::Paren(x) = n { *x } else { n };
    Ok((None, if changed { Some(render(&n)) } else { None }))
}
fn contains_fact(n: &Node) -> bool {
    match n {
        Node::Atom(s) => atom_value(s).is_some(),
        Node::Not(x) | Node::Paren(x) => contains_fact(x),
        Node::Or(xs) | Node::And(xs) => xs.iter().any(contains_fact),
        Node::Const(_) => false,
    }
}
pub fn mentions_facts(s: &str) -> bool {
    tokens(s)
        .ok()
        .and_then(|t| Parser { t, i: 0 }.parse().ok())
        .is_some_and(|n| contains_fact(&n))
}
#[derive(Clone, Debug)]
pub struct Cmd {
    pub name: String,
    pub args: String,
    pub start: usize,
    pub end: usize,
    pub indent: String,
}
pub fn commands(text: &str) -> Result<Vec<Cmd>, String> {
    let mut out = vec![];
    let mut pos = 0;
    while let Some(m) = CMD_START.find_at(text, pos) {
        let caps = CMD_START.captures_at(text, m.start()).unwrap();
        let name = caps.get(2).unwrap().as_str().to_ascii_lowercase();
        let start = m.start();
        let open = m.end();
        let b = text.as_bytes();
        let mut i = open;
        let mut depth = 1;
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        if b[i] == b'\\' {
                            i += 1;
                        }
                        i += 1
                    }
                    i += usize::from(i < b.len());
                }
                b'#' => {
                    while i < b.len() && b[i] != b'\n' {
                        i += 1
                    }
                }
                b'(' => {
                    depth += 1;
                    i += 1
                }
                b')' => {
                    depth -= 1;
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => i += 1,
            }
        }
        if depth != 0 {
            return Err("unterminated command".into());
        }
        let close = i;
        let end = text[close..]
            .find('\n')
            .map_or(text.len(), |x| close + x + 1);
        out.push(Cmd {
            name,
            args: text[open..close - 1].to_string(),
            start,
            end,
            indent: caps.get(1).unwrap().as_str().to_string(),
        });
        pos = end;
    }
    Ok(out)
}
pub fn pending(text: &str) -> Result<usize, String> {
    Ok(commands(text)?
        .iter()
        .filter(|c| ["if", "elseif"].contains(&c.name.as_str()) && mentions_facts(&c.args))
        .count())
}

struct Branch {
    cmd: Cmd,
    body_start: usize,
    body_end: usize,
}
struct Block {
    branches: Vec<Branch>,
    endif: Cmd,
}

/// Every if-block, outermost first in source order.
fn blocks(cmds: Vec<Cmd>) -> Result<Vec<Block>, String> {
    let mut stack: Vec<Vec<Branch>> = vec![];
    let mut found: Vec<(usize, Block)> = vec![];
    for c in cmds {
        match c.name.as_str() {
            "if" => {
                let body_start = c.end;
                stack.push(vec![Branch {
                    cmd: c,
                    body_start,
                    body_end: 0,
                }]);
            }
            "elseif" | "else" | "endif" if stack.is_empty() => {
                return Err(format!(
                    "{}() with no open if() at offset {}",
                    c.name, c.start
                ));
            }
            "elseif" | "else" => {
                let top = stack.last_mut().unwrap();
                top.last_mut().unwrap().body_end = c.start;
                let body_start = c.end;
                top.push(Branch {
                    cmd: c,
                    body_start,
                    body_end: 0,
                });
            }
            "endif" => {
                let mut br = stack.pop().unwrap();
                br.last_mut().unwrap().body_end = c.start;
                found.push((
                    stack.len(),
                    Block {
                        branches: br,
                        endif: c,
                    },
                ));
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err("if() without endif()".into());
    }
    found.sort_by_key(|(depth, b)| (*depth, b.branches[0].cmd.start));
    Ok(found.into_iter().map(|(_, b)| b).collect())
}

/// Python's `str.splitlines(keepends=True)` line boundaries (the ones a CMake file can
/// hold: \n, \r\n, \r, \v, \f, \x1c-\x1e, \x85,  ,  ).
fn split_lines_keep(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end = match c {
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
        out.push(&s[start..end]);
        start = end;
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn dedent(body: &str, to: &str) -> String {
    let lines = split_lines_keep(body);
    let widths: Vec<usize> = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .collect();
    let Some(min) = widths.iter().min() else {
        return String::new();
    };
    let cut = *min as isize - to.chars().count() as isize;
    if cut <= 0 {
        return body.to_owned();
    }
    let cut = cut as usize;
    lines
        .iter()
        .map(|l| {
            let head: String = l.chars().take(cut).collect();
            if head.trim().is_empty() {
                l.chars().skip(cut).collect::<String>()
            } else {
                (*l).to_owned()
            }
        })
        .collect()
}

/// The replacement for this block's whole span, or None if the facts decide nothing.
fn rewrite_block(text: &str, b: &Block) -> Result<Option<String>, String> {
    let mut kept: Vec<(&Branch, Option<String>)> = vec![]; // None = else
    let mut decided = false;
    for br in &b.branches {
        if br.cmd.name == "else" {
            kept.push((br, None));
            break;
        }
        let (value, rewritten) = evaluate(&br.cmd.args)?;
        match value {
            Some(false) => {
                decided = true;
                continue;
            }
            Some(true) => {
                decided = true;
                kept.push((br, None));
                break;
            }
            None => {}
        }
        decided |= rewritten.is_some();
        let cond = rewritten.unwrap_or_else(|| br.cmd.args.trim().to_owned());
        kept.push((br, Some(cond)));
    }
    if !decided {
        return Ok(None);
    }
    let indent = &b.branches[0].cmd.indent;
    let Some((first, cond)) = kept.first() else {
        return Ok(Some(String::new()));
    };
    if cond.is_none() {
        // An unconditional arm wins outright.
        return Ok(Some(dedent(
            &text[first.body_start..first.body_end],
            indent,
        )));
    }
    let mut out = String::new();
    for (n, (br, cond)) in kept.iter().enumerate() {
        match cond {
            None => out += &format!("{indent}else()\n"),
            Some(cond) => {
                let kw = if n == 0 { "if" } else { "elseif" };
                if br.cmd.name == kw && *cond == br.cmd.args.trim() {
                    out += &text[br.cmd.start..br.cmd.end];
                } else {
                    out += &format!("{indent}{kw}({cond})\n");
                }
            }
        }
        out += &text[br.body_start..br.body_end];
    }
    out += &text[b.endif.start..b.endif.end];
    Ok(Some(out))
}

static COMMENT_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[ \t]*#.*\n$").unwrap());
static TALKS_MSVC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)MSVC|msvc|clang-cl|\bVS\b|Visual Studio|\bcl\b|msbuild|PDB").unwrap()
});

/// The comment lines directly above a block (no blank line between) describe it. When the
/// whole block is deleted they describe nothing, so they go too; when its body survives,
/// they go only if they are about the MSVC side.
fn swallow_attached_comment(text: &str, start: usize, deleted: bool) -> usize {
    let lines = split_lines_keep(&text[..start]);
    let mut k = lines.len();
    while k > 0 && COMMENT_LINE.is_match(lines[k - 1]) {
        k -= 1;
    }
    if k == lines.len() || !(deleted || TALKS_MSVC.is_match(&lines[k..].concat())) {
        return start;
    }
    lines[..k].iter().map(|l| l.len()).sum()
}

/// Resolve the facts everywhere, one block at a time until nothing changes.
pub fn rewrite(text: &str) -> Result<String, String> {
    let mut text = text.to_owned();
    'outer: for _ in 0..10_000 {
        for b in blocks(commands(&text)?)? {
            let Some(new) = rewrite_block(&text, &b)? else {
                continue;
            };
            let (start, end) = (b.branches[0].cmd.start, b.endif.end);
            let start = swallow_attached_comment(&text, start, new.is_empty());
            if new.is_empty() {
                let mut before = text[..start].to_owned();
                let mut after = &text[end..];
                // Don't leave a double blank line where the block was...
                if before.ends_with("\n\n") && after.starts_with('\n') {
                    after = &after[1..];
                }
                // ...nor a trailing one at the end of the file.
                if after.trim().is_empty() {
                    before = if before.trim().is_empty() {
                        String::new()
                    } else {
                        format!("{}\n", before.trim_end_matches('\n'))
                    };
                    after = "";
                }
                text = before + after;
            } else {
                text = format!("{}{new}{}", &text[..start], &text[end..]);
            }
            continue 'outer;
        }
        return Ok(text);
    }
    Err("no fixpoint".into())
}

/// `tools/codegen strip-msvc-cmake --write [PATH...]` over `root` (default: every tracked
/// CMake file outside vendor/). Output and exit status as the Python's.
pub fn write_cli(root: &std::path::Path, paths: &[String]) -> Result<u8, String> {
    let files: Vec<std::path::PathBuf> = if paths.is_empty() {
        let out = std::process::Command::new("git")
            .args(["ls-files", "*.cmake", "*CMakeLists.txt"])
            .current_dir(root)
            .output()
            .map_err(|e| format!("git ls-files: {e}"))?;
        if !out.status.success() {
            return Err("git ls-files failed".into());
        }
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .filter(|p| !p.starts_with("vendor/"))
            .map(|p| root.join(p))
            .collect()
    } else {
        paths
            .iter()
            .map(|p| std::path::absolute(p).map_err(|e| format!("{p}: {e}")))
            .collect::<Result<_, _>>()?
    };
    let (mut left, mut changed) = (0, 0);
    for f in files {
        let Ok(bytes) = std::fs::read(&f) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if !text.contains("MSVC") {
            continue;
        }
        let rel = f.strip_prefix(root).unwrap_or(&f).display().to_string();
        let step = (|| -> Result<(), String> {
            if pending(&text)? == 0 {
                return Ok(());
            }
            let new = rewrite(&text)?;
            if new != text {
                std::fs::write(&f, &new).map_err(|e| format!("{rel}: {e}"))?;
                changed += 1;
            }
            let rest = pending(&new)?;
            if rest > 0 {
                left += rest;
                eprintln!("{rel}: {rest} site(s) could not be resolved");
            }
            Ok(())
        })();
        if let Err(e) = step {
            left += 1;
            eprintln!("{rel}: cannot parse ({e})");
        }
    }
    println!("[strip_msvc_cmake] rewrote {changed} file(s); {left} site(s) left");
    Ok(u8::from(left > 0))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn condition_evaluation_matches_python_controls() {
        for (s,v,r) in [("MSVC",Some(false),None),("NOT MSVC",Some(true),None),("MSVC OR ARCH STREQUAL \"i386\"",None,Some("ARCH STREQUAL \"i386\"")),("NOT DEFINED MSVC_STATIC_RUNTIME AND MSVC",Some(false),None),("ARCH STREQUAL \"i386\"",None,None),("MSVC OR USE_NATIVE_SEH OR ((CMAKE_C_COMPILER_ID STREQUAL \"Clang\") AND (ARCH STREQUAL \"amd64\"))",None,Some("USE_NATIVE_SEH OR ((CMAKE_C_COMPILER_ID STREQUAL \"Clang\") AND (ARCH STREQUAL \"amd64\"))"))]{assert_eq!(evaluate(s).unwrap(),(v,r.map(str::to_string)),"{s}");}
    }
    #[test]
    fn scanner_control_bad_and_good() {
        let bad = "if(MSVC OR X)\n    a()\nendif()\n";
        let good = "if(CMAKE_C_COMPILER_ID STREQUAL \"Clang\")\n    a()\nendif()\n";
        assert_eq!(pending(bad).unwrap(), 1);
        assert_eq!(pending(good).unwrap(), 0);
    }
    #[test]
    fn nested_and_multiline_commands() {
        assert_eq!(
            pending("if (NOT MSVC AND\n    (ARCH STREQUAL \"i386\"))\n  a()\nendif()\n").unwrap(),
            1
        );
        assert_eq!(
            pending("IF ( X ) # MSVC in comment\n a()\nENDIF()\n").unwrap(),
            0
        );
    }
    #[test]
    fn rewrite_resolves_each_shape_and_keeps_what_the_facts_do_not_decide() {
        let r = |s: &str| rewrite(s).unwrap();
        assert_eq!(r("if(MSVC)\n    a()\nelse()\n    b()\nendif()\n"), "b()\n");
        assert_eq!(
            r("x()\n    if(NOT MSVC)\n        a()\n    endif()\n"),
            "x()\n    a()\n"
        );
        assert_eq!(
            r("if(MSVC AND X)\n  a()\nelseif(Y)\n  b()\nendif()\n"),
            "if(Y)\n  b()\nendif()\n"
        );
        assert_eq!(
            r("if(MSVC OR X) # keep\n  a()\nendif()\n"),
            "if(X)\n  a()\nendif()\n"
        );
        // An untouched condition keeps its own line, comment included.
        let same = "if(ARCH STREQUAL \"i386\") # c\n  a()\nendif()\n";
        assert_eq!(r(same), same);
        // A deleted block takes its attached comment and leaves no double blank line...
        assert_eq!(
            r("a()\n\n# msvc only\nif(MSVC)\n  b()\nendif()\n\nc()\n"),
            "a()\n\nc()\n"
        );
        // ...and no trailing blank at the end of the file.
        assert_eq!(r("a()\n\nif(MSVC)\n  b()\nendif()\n"), "a()\n");
        // A surviving body keeps a comment unless it talks about the MSVC side.
        assert_eq!(r("# why\nif(NOT MSVC)\n  a()\nendif()\n"), "# why\na()\n");
        assert_eq!(
            r("# clang-cl does this\nif(NOT MSVC)\n  a()\nendif()\n"),
            "a()\n"
        );
        // Nested blocks resolve outermost first, to a fixpoint.
        assert_eq!(
            r("if(NOT MSVC)\n  if(MSVC)\n    a()\n  else()\n    b()\n  endif()\nendif()\n"),
            "b()\n"
        );
        assert!(rewrite("endif()\n").is_err());
    }

    /// tools/test_strip_msvc_cmake.py's cases, verbatim (the Python suite retired with it).
    #[test]
    fn the_python_suites_cases() {
        let clang64 = "((CMAKE_C_COMPILER_ID STREQUAL \"Clang\") AND (ARCH STREQUAL \"amd64\"))";
        for (cond, value, text) in [
            ("NOT MSVC", Some(true), None),
            ("CMAKE_C_COMPILER_ID STREQUAL \"MSVC\"", Some(false), None),
            ("MSVC AND ARCH STREQUAL \"i386\"", Some(false), None),
            (
                "MSVC OR ARCH STREQUAL \"i386\"",
                None,
                Some("ARCH STREQUAL \"i386\"".to_string()),
            ),
            (
                "NOT (MSVC AND CMAKE_C_COMPILER_ID STREQUAL \"Clang\")",
                Some(true),
                None,
            ),
            (
                &format!("MSVC OR USE_NATIVE_SEH OR {clang64}"),
                None,
                Some(format!("USE_NATIVE_SEH OR {clang64}")),
            ),
            (
                "NOT MSVC AND NOT CMAKE_C_COMPILER_ID STREQUAL \"Clang\"",
                None,
                Some("NOT CMAKE_C_COMPILER_ID STREQUAL \"Clang\"".to_string()),
            ),
            (
                "NOT DEFINED MSVC_STATIC_RUNTIME AND MSVC",
                Some(false),
                None,
            ),
            ("ARCH STREQUAL \"i386\"", None, None),
            ("CMAKE_C_COMPILER_ID STREQUAL \"Clang\"", None, None),
        ] {
            assert_eq!(evaluate(cond).unwrap(), (value, text), "{cond}");
        }
        for (src, want) in [
            ("a()\n\n# MSVC needs this\nif(MSVC)\n    b()\nendif()\n\nc()\n", "a()\n\nc()\n"),
            ("a()\n\n# Newer VS versions link to _ftol2\nif(MSVC AND X)\n    b()\nendif()\n", "a()\n"),
            ("# Section header\n\nif(MSVC)\n    b()\nendif()\nc()\n", "# Section header\n\nc()\n"),
            (
                "# clang-cl defines this one for itself\nif(NOT (MSVC AND Y))\n    a()\nendif()\n# Activate assembly\nif(MSVC)\n    m()\nelse()\n    g()\nendif()\n",
                "a()\n# Activate assembly\ng()\n",
            ),
            (
                "if(MSVC)\n    a()\nelse()\n    b()\n    if(X)\n        c()\n    endif()\nendif()\n",
                "b()\nif(X)\n    c()\nendif()\n",
            ),
            ("if(Y)\n    if (NOT MSVC)\n        a()\n    endif()\nendif()\n", "if(Y)\n    a()\nendif()\n"),
            (
                "if(MSVC)\n  a()\nelseif(ARCH STREQUAL \"arm\")\n  b()\nelse()\n  c()\nendif()\n",
                "if(ARCH STREQUAL \"arm\")\n  b()\nelse()\n  c()\nendif()\n",
            ),
            (
                "if(A)\n  a()\nelseif(MSVC)\n  b()\nelse()\n  c()\nendif()\n",
                "if(A)\n  a()\nelse()\n  c()\nendif()\n",
            ),
            (
                "if(MSVC OR ARCH STREQUAL \"i386\")\n    a()\nendif()\n",
                "if(ARCH STREQUAL \"i386\")\n    a()\nendif()\n",
            ),
            (
                "if (NOT MSVC AND\n    (ARCH STREQUAL \"i386\"))\n    a()\nendif()\n",
                "if(ARCH STREQUAL \"i386\")\n    a()\nendif()\n",
            ),
        ] {
            assert_eq!(rewrite(src).unwrap(), want, "{src:?}");
        }
        let untouched = "IF ( X )  # keep\n  a()\nELSE ()\n  b()\nENDIF ( X )\n";
        assert_eq!(rewrite(untouched).unwrap(), untouched);
        assert_eq!(pending(untouched).unwrap(), 0);
    }

    #[test]
    fn write_resolves_what_check_counts() {
        let d = std::env::temp_dir().join(format!("cmake-msvc-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("CMakeLists.txt");
        std::fs::write(
            &f,
            "if(MSVC)\n  a()\nendif()\nif(NOT MSVC)\n  b()\nendif()\n",
        )
        .unwrap();
        assert_eq!(pending(&std::fs::read_to_string(&f).unwrap()).unwrap(), 2);
        assert_eq!(write_cli(&d, &[f.display().to_string()]).unwrap(), 0);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "b()\n");
        let _ = std::fs::remove_dir_all(&d);
    }
}
