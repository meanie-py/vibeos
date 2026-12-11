//! A hand-expanded `LIST_FOR_EACH_ENTRY_SAFE` that frees the node and then steps through it.
//!
//! The SAFE macro reads `next` BEFORE the body runs, so the body may free the node. A lowering
//! that keeps the plain walk's step at the bottom, `cursor = (*cursor).next`, instead reads the
//! link out of memory the body just handed back to the allocator. cabinet's `free_folder` did
//! exactly this (it even computed `file_next` and never used it): the heap reuses a freed
//! block's first word for its own bookkeeping, so the walk wandered into heap internals and
//! every `FCIFlushCabinet` spun forever -- advpack's `files` winetest timed out on both the
//! Rust and the C advpack because both build their test cabinet through it.
//!
//! Flagged: in a `while CUR != HEAD {` loop whose LAST statement-level step is
//! `CUR = (*CUR).next` (or `.Flink`), a call at the body's top level to a function with `free`
//! in its name, made before that step with nothing reassigning `CUR` in between, one of whose
//! arguments is the node itself -- `CUR`, or a binding the body derived from `CUR`, optionally
//! cast. Freeing a MEMBER (`(*e).Buffer`) is not this bug: the C does that and steps legally.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct ListWalkFreedStep;
impl Rule for ListWalkFreedStep {
    fn name(&self) -> &'static str {
        "scan_list_walk_freed_step"
    }
    fn needs_sdk_rust(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sdk_rust_files() {
            let path = file.path.to_string_lossy();
            for (line, callee, cursor) in scan_text(&file.text) {
                out.push(format!(
                    "{path}:{line}: LIST_WALK_FREED_STEP {callee}() frees the node, then \
                     `{cursor} = (*{cursor}).next` reads the freed memory; take next BEFORE the free"
                ));
            }
        }
        Ok(out)
    }
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("valid list-freed-step regex"))
}
fn lex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(&RE, r#"(?s)/\*.*?\*/|//[^\n]*|"(?:\\.|[^"\\])*""#)
}
fn walk() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(&RE, r"\bwhile\s+([A-Za-z_]\w*)\s*!=\s*[^{};]+?\{")
}
fn free_call() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(&RE, r"(?i)\b(\w*free\w*)\s*(?:\)\s*)?\(")
}
fn binding() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(
        &RE,
        r"\b(?:let\s+(?:mut\s+)?)?(\w+)\s*(?::[^=;]*)?=\s*([^;]*)",
    )
}

/// Comments and string literals blanked to spaces, newlines kept, so offsets and lines hold.
fn mask(text: &str) -> String {
    lex()
        .replace_all(text, |c: &regex::Captures<'_>| {
            c[0].chars()
                .map(|ch| if ch == '\n' { '\n' } else { ' ' })
                .collect::<String>()
        })
        .into_owned()
}

/// Byte offset of the `}` closing the `{` at `open`.
fn block_end(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, b) in text.bytes().enumerate().skip(open) {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Offset just past the `)` matching the `(` that ends at `open_end`.
fn call_end(text: &str, open_end: usize) -> usize {
    let mut depth = 1usize;
    for (i, b) in text.bytes().enumerate().skip(open_end) {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// (line of the `while`, the freeing callee, the cursor).
fn scan_text(text: &str) -> Vec<(usize, String, String)> {
    if !text.contains("while") || !text.to_ascii_lowercase().contains("free") {
        return vec![];
    }
    let masked = mask(text);
    let mut out = Vec::new();
    for w in walk().captures_iter(&masked) {
        let cur = &w[1];
        let whole = w.get(0).unwrap();
        let open = whole.end() - 1;
        let Some(close) = block_end(&masked, open) else {
            continue;
        };
        let body = &masked[open..close];
        let cur_q = regex::escape(cur);
        let step = Regex::new(&format!(
            r"(?:^|[^\w.]){cur_q}\s*=\s*\(\*\s*{cur_q}\s*\)\s*\.\s*(?:next|Flink)\b"
        ))
        .unwrap();
        let Some(step_at) = step.find_iter(body).last().map(|m| m.start()) else {
            continue;
        };
        let mentions = |s: &str, name: &str| {
            Regex::new(&format!(r"\b{}\b", regex::escape(name)))
                .unwrap()
                .is_match(s)
        };
        let mut names = vec![cur.to_owned()];
        for b in binding().captures_iter(&body[..step_at]) {
            if &b[1] != cur && mentions(&b[2], cur) && !names.iter().any(|n| n == &b[1]) {
                names.push(b[1].to_owned());
            }
        }
        let reassign = Regex::new(&format!(r"(?:^|[^\w.]){cur_q}\s*=[^=]")).unwrap();
        for f in free_call().captures_iter(&body[..step_at]) {
            let m = f.get(0).unwrap();
            let before = &body[1..m.start()];
            if before.matches('{').count() != before.matches('}').count() {
                continue; // inside a branch: the step may not follow it
            }
            let end = call_end(body, m.end());
            if reassign.is_match(&body[end.min(step_at)..step_at]) {
                continue;
            }
            let args = &body[m.end()..end.saturating_sub(1)];
            let frees_node = args.split(',').map(str::trim).any(|arg| {
                names.iter().any(|n| {
                    Regex::new(&format!(
                        r"^\(?\s*{}\s*(?:as\s+[^,]*)?\)?$",
                        regex::escape(n)
                    ))
                    .unwrap()
                    .is_match(arg)
                })
            });
            if frees_node {
                let line = masked[..whole.start()].matches('\n').count() + 1;
                out.push((line, f[1].to_owned(), cur.to_owned()));
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::scan_text;

    /// cabinet's free_folder as shipped: `file_next` computed, never used.
    const SHIPPED: &str = "\
unsafe fn free_folder(fci: *mut FCI_Int, folder: *mut folder) {
    let head_files = core::ptr::addr_of_mut!((*folder).files_list);
    let mut cursor = (*head_files).next;
    while cursor != head_files {
        file = (cursor as *mut u8).sub(core::mem::offset_of!(file, entry)) as *mut file;
        file_next = ((*cursor).next as *mut u8).sub(core::mem::offset_of!(file, entry)) as *mut file;
        free_file(fci, file);
        cursor = (*cursor).next;
    }
}
";

    #[test]
    fn the_shipped_walk_is_listed() {
        assert_eq!(
            scan_text(SHIPPED),
            vec![(4, "free_file".to_owned(), "cursor".to_owned())]
        );
    }

    #[test]
    fn taking_next_first_is_not() {
        let fixed = SHIPPED.replace(
            "        free_file(fci, file);\n        cursor = (*cursor).next;",
            "        let next = (*cursor).next;\n        free_file(fci, file);\n        cursor = next;",
        );
        assert!(scan_text(&fixed).is_empty());
    }

    #[test]
    fn freeing_a_member_is_not() {
        // ks swenum: the C frees the link buffer, unlinks, steps, then frees the node.
        let rs = "\
    while Entry != head {
        CurEntry = (Entry as usize - offset_of!(T, Entry)) as *mut T;
        FreeItem((*CurEntry).SymbolicLink.Buffer as PVOID);
        RemoveEntryList(Entry);
        Entry = (*Entry).Flink;
        FreeItem(CurEntry as PVOID);
    }
";
        assert!(scan_text(rs).is_empty());
    }

    #[test]
    fn a_free_in_a_branch_is_not() {
        let rs = "\
    while cur != head {
        let node = cur as *mut T;
        if dead(node) {
            free_node(node);
            cur = saved;
            continue;
        }
        cur = (*cur).next;
    }
";
        assert!(scan_text(rs).is_empty());
    }

    #[test]
    fn a_free_through_a_cast_is_listed() {
        let rs = "\
    while e != head {
        let item = e as *mut ITEM;
        HeapFree(GetProcessHeap(), 0, item as *mut c_void);
        e = (*e).next;
    }
";
        assert_eq!(
            scan_text(rs),
            vec![(1, "HeapFree".to_owned(), "e".to_owned())]
        );
    }
}
