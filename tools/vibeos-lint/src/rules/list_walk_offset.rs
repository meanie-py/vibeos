//! A hand-expanded `LIST_FOR_EACH_ENTRY` whose container arithmetic names a different field
//! than the loop's end test.
//!
//! `LIST_FOR_EACH_ENTRY(conn, &head, T, common.protseq_entry)` expands to three container
//! computations (the start, the step, and, in a second walk, the start again), each
//! `entry - offset_of!(T, common.protseq_entry)`. rpcrt4's `rpcrt4_protseq_sock_get_wait_array`
//! got the first right and wrote `offset_of!(T, common)` in the other two, so every listener
//! after the first was a garbage pointer: the rpc and server winetests died with an access
//! violation in it. The end test, `addr_of_mut!((*conn).F) != &head`, names the member the walk
//! is really over, so a container offset naming any other field in the same walk is this bug.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct ListWalkOffset;
impl Rule for ListWalkOffset {
    fn name(&self) -> &'static str {
        "scan_list_walk_offset"
    }
    fn needs_sdk_rust(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sdk_rust_files() {
            let path = file.path.to_string_lossy();
            for (line, field, other) in scan_text(&file.text) {
                out.push(format!(
                    "{path}:{line}: LIST_WALK_OFFSET walk over .{field} steps by offset_of!(.., {other})"
                ));
            }
        }
        Ok(out)
    }
}

fn end_test() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"while\s+(?:(?:::)?core::ptr::|ptr::)?addr_of(?:_mut)?!\(\s*\(\*\s*(\w+)\s*\)\s*\.\s*([\w.]+)\s*\)\s*!=",
        )
        .unwrap()
    })
}

/// Back to a char boundary at or below `i`.
fn floor(text: &str, mut i: usize) -> usize {
    i = i.min(text.len());
    while !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// (line of the `while`, the walked member, the other member a container step names).
fn scan_text(text: &str) -> Vec<(usize, String, String)> {
    if !text.contains("offset_of!") || !text.contains("while") {
        return vec![];
    }
    let mut out = Vec::new();
    for m in end_test().captures_iter(text) {
        let (var, field) = (&m[1], &m[2]);
        let whole = m.get(0).unwrap();
        // The start is assigned just above the loop, the step at the bottom of its body.
        let lo = floor(text, whole.start().saturating_sub(600));
        let hi = floor(text, whole.end() + 1500);
        let step = Regex::new(&format!(
            r"\b{}\s*=\s*\([^;]*?offset_of!\(\s*[\w:]+\s*,\s*([\w.]+)\s*\)",
            regex::escape(var)
        ))
        .unwrap();
        let mut seen = Vec::new();
        for s in step.captures_iter(&text[lo..hi]) {
            let other = s[1].to_owned();
            if other != field && !seen.contains(&other) {
                seen.push(other);
            }
        }
        for other in seen {
            let line = text[..whole.start()].matches('\n').count() + 1;
            out.push((line, field.to_owned(), other));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::scan_text;

    const SHIPPED: &str = "\
    conn = ((*protseq).listeners.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize)
    ) as *mut RpcConnection_tcp;
    while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
        conn = ((*conn).common.protseq_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcConnection_tcp, common) as isize)
        ) as *mut RpcConnection_tcp;
    }
";

    #[test]
    fn the_shipped_step_is_listed() {
        assert_eq!(
            scan_text(SHIPPED),
            vec![(4, "common.protseq_entry".to_owned(), "common".to_owned())]
        );
    }

    #[test]
    fn a_consistent_walk_is_not() {
        let fixed = SHIPPED.replace(
            "offset_of!(RpcConnection_tcp, common) as",
            "offset_of!(RpcConnection_tcp, common.protseq_entry) as",
        );
        assert!(scan_text(&fixed).is_empty());
    }

    #[test]
    fn another_variables_offset_is_not_this_walks() {
        let rs = "\
    other = (p as *mut u8).sub(offset_of!(T, a)) as *mut T;
    while core::ptr::addr_of_mut!((*conn).entry) != head {
        conn = ((*conn).entry.next as *mut u8).sub(offset_of!(C, entry)) as *mut C;
    }
";
        assert!(scan_text(rs).is_empty());
    }
}
