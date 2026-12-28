//! `p = f(..);` immediately followed by `return addr_of_mut!((*p).field)` with no null check.
//!
//! C's `return &item->member.row;` over a NULL `item` is plain pointer arithmetic, and the
//! C idiom relies on it: it computes the address eagerly and dereferences it only when it
//! is valid. In Rust the place expression `(*p).field` on NULL is UB, so LLVM concludes
//! `p` is non-null and deletes every NULL exit of the callee that produced it, inlined
//! loops included. riched20's row_from_cursor returned `&raw (*item).member.row` from
//! ME_FindItemBack; before the first wrap there is no row, and the inlined walk lost its
//! `di != NULL` exit and read address 0, so every i386 riched20 test process faulted in
//! WM_SETTEXT. The fix: `if p.is_null() { return null_mut(); }` before the place.
//!
//! The shape is narrow on purpose. The pointer comes from a call in the statement directly
//! before the `return`, and nothing in between mentions `is_null`. A callee that cannot
//! return NULL (an allocator whose failure is handled elsewhere) is the exception to
//! baseline.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct PlaceOverNullable;
const INPUTS: &[SourceSet] =
    &[
        SourceSet::tree("place-over-nullable-rust", &["sdk/lib/rust"], &["rs"], &[])
            .with_pruning(&["target", ".responses"])
            .with_inputs(),
    ];

/// `[let [mut]] x[: T] = callee(` at the start of a statement.
static ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:let\s+(?:mut\s+)?)?([A-Za-z_]\w*)(?:\s*:\s*[^=;\n]+)?\s*=\s*([A-Za-z_][\w:]*)\s*\(")
        .unwrap()
});
/// `return <place-of>((*x).` / `return &raw mut (*x).` -- `x` checked by the caller.
static PLACE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*return\s+(?:(?:core::ptr::|ptr::)?addr_of(?:_mut)?!\s*\(\s*\(\s*\*\s*([A-Za-z_]\w*)\s*\)|&raw\s+(?:mut|const)\s+\(\s*\*\s*([A-Za-z_]\w*)\s*\))\s*\.",
    )
    .unwrap()
});

/// Comments blanked, newlines kept (line numbers stay true).
fn strip_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                out[i] = b' ';
                i += 1;
            }
        } else if b[i..].starts_with(b"/*") {
            let mut depth = 0;
            while i < b.len() {
                if b[i..].starts_with(b"/*") {
                    depth += 1;
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                } else if b[i..].starts_with(b"*/") {
                    depth -= 1;
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if b[i] != b'\n' {
                        out[i] = b' ';
                    }
                    i += 1;
                }
            }
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else {
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// End of the statement whose call opens at `open` (the `(`): the `;` after its `)`.
fn statement_end(t: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (k, &c) in t[open..].iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            b';' if depth == 0 => return Some(open + k + 1),
            _ => {}
        }
    }
    None
}

pub fn findings(text: &str) -> Vec<(usize, String, String)> {
    let t = strip_comments(text);
    let bytes = t.as_bytes();
    let mut out = vec![];
    for m in ASSIGN.captures_iter(&t) {
        let var = &m[1];
        let callee = &m[2];
        // An allocator / constructor (`ME_MakeDI`, C++ `X__new_0`): the C assumes it non-NULL too
        // (it writes through it unchecked), so the place adds no new assumption.
        let lc = callee.to_ascii_lowercase();
        if callee.ends_with("null_mut")
            || callee.ends_with("null")
            || ["new", "alloc", "make", "create"]
                .iter()
                .any(|w| lc.contains(w))
        {
            continue;
        }
        let open = m.get(0).unwrap().end() - 1;
        let Some(end) = statement_end(bytes, open) else {
            continue;
        };
        let rest = &t[end..];
        let Some(p) = PLACE.captures(rest) else {
            continue;
        };
        let target = p.get(1).or(p.get(2)).unwrap().as_str();
        if target != var {
            continue;
        }
        let line = t[..m.get(0).unwrap().start()]
            .bytes()
            .filter(|&c| c == b'\n')
            .count()
            + 1;
        out.push((line, var.to_owned(), callee.to_owned()));
    }
    out
}

impl Rule for PlaceOverNullable {
    fn name(&self) -> &'static str {
        "scan_place_over_nullable"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/") || p.contains("/.responses/") {
                continue;
            }
            for (line, var, callee) in findings(&f.text) {
                out.push(format!(
                    "{}:{}: [PLACE_OVER_NULLABLE] `{var} = {callee}(..)` then `(*{var}).field` with no \
                     null check -- C's `&p->field` on NULL is arithmetic, Rust's is UB, and LLVM \
                     then deletes {callee}'s NULL exits (riched20 row_from_cursor read address 0). \
                     Add `if {var}.is_null() {{ return null_mut(); }}`.",
                    f.path.display(),
                    line
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::findings;

    #[test]
    fn unguarded_place_after_finder_is_flagged() {
        let src = "fn row_from_cursor(c: *mut C) -> *mut R {\n    let mut item: *mut D = core::ptr::null_mut();\n    item = ME_FindItemBack(run_get_di((*c).run), diStartRow);\n    return core::ptr::addr_of_mut!((*item).member.row);\n}\n";
        let f = findings(src);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 3);
        assert_eq!(f[0].2, "ME_FindItemBack");
    }

    #[test]
    fn raw_place_is_flagged_too() {
        let src = "fn f() -> *mut R {\n    let item = find(x);\n    return &raw mut (*item).member.row;\n}\n";
        assert_eq!(findings(src).len(), 1);
    }

    #[test]
    fn guarded_or_other_variable_passes() {
        let src = "fn n() -> *mut B {\n    let p = FreeSelTool__new_0();\n    return core::ptr::addr_of_mut!((*p).__base0);\n}\nfn f() -> *mut R {\n    item = find(x);\n    if item.is_null() {\n        return core::ptr::null_mut();\n    }\n    return core::ptr::addr_of_mut!((*item).member.row);\n}\nfn g() -> *mut R {\n    other = find(x);\n    return core::ptr::addr_of_mut!((*item).member.row);\n}\nfn h() -> *mut R {\n    let item = core::ptr::null_mut();\n    return core::ptr::addr_of_mut!((*item).f);\n}\n";
        assert!(findings(src).is_empty(), "{:?}", findings(src));
    }
}
