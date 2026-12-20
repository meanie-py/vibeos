//! A Rust source file's identity as compiled code: its tokens, without comments, doc
//! attributes and `#[cfg(test)]` items, which a shipped binary never contains.
//!
//! The artifact store's identity hashed whole files, so a test-only edit of one of its 22
//! sources rebuilt 661 cells per arch in every lane. Of 27 such edits in the two weeks to
//! 2026-12-19, 5 touched only tests or comments; 12 more touched only code since moved out of
//! those sources (build_reporting.rs, stage_supervision.rs).
//!
//! Every doubt keeps the text: a file that does not lex is hashed whole, a `#[cfg(test)]` on
//! anything but a plain item stays, and nothing is dropped inside a macro invocation, where
//! attributes are data.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use sha2::{Digest, Sha256};

/// Hex SHA-256 of `bytes` as code when `name` is a Rust file, else of the bytes.
pub fn digest(name: &str, bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    let tokens = name
        .ends_with(".rs")
        .then(|| std::str::from_utf8(bytes).ok()?.parse::<TokenStream>().ok())
        .flatten();
    match tokens {
        Some(tokens) => {
            hash.update(b"tokens\0");
            feed(&mut hash, tokens, true);
        }
        None => {
            hash.update(b"bytes\0");
            hash.update(bytes);
        }
    }
    format!("{:x}", hash.finalize())
}

fn put(hash: &mut Sha256, kind: u8, text: &str) {
    hash.update([kind]);
    hash.update((text.len() as u64).to_le_bytes());
    hash.update(text.as_bytes());
}

fn feed(hash: &mut Sha256, tokens: TokenStream, strip: bool) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    while at < tokens.len() {
        if strip {
            if let Some(next) = dropped(&tokens, at) {
                at = next;
                continue;
            }
        }
        match &tokens[at] {
            TokenTree::Ident(i) => put(hash, b'i', &i.to_string()),
            TokenTree::Literal(l) => put(hash, b'l', &l.to_string()),
            TokenTree::Punct(p) => {
                let joint = p.spacing() == proc_macro2::Spacing::Joint;
                put(
                    hash,
                    if joint { b'j' } else { b'p' },
                    &p.as_char().to_string(),
                );
            }
            TokenTree::Group(g) => {
                put(hash, b'(', &format!("{:?}", g.delimiter()));
                feed(hash, g.stream(), strip && !macro_input(&tokens, at));
                put(hash, b')', "");
            }
        }
        at += 1;
    }
}

/// `name! (..)` or `macro_rules! name {..}`: the group at `at` is a macro's input.
fn macro_input(tokens: &[TokenTree], at: usize) -> bool {
    let bang = |i: usize| punct(&tokens[i], '!') && i > 0 && ident(&tokens[i - 1]).is_some();
    (at >= 1 && bang(at - 1)) || (at >= 2 && ident(&tokens[at - 1]).is_some() && bang(at - 2))
}

fn punct(token: &TokenTree, c: char) -> bool {
    matches!(token, TokenTree::Punct(p) if p.as_char() == c)
}

fn ident(token: &TokenTree) -> Option<String> {
    match token {
        TokenTree::Ident(i) => Some(i.to_string()),
        _ => None,
    }
}

/// The attribute at `at` (`#[..]` or `#![..]`) without spaces, and the index after it.
fn attribute(tokens: &[TokenTree], at: usize) -> Option<(String, usize)> {
    if !punct(tokens.get(at)?, '#') {
        return None;
    }
    let at = at + 1 + usize::from(punct(tokens.get(at + 1)?, '!'));
    match tokens.get(at)? {
        TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket => {
            let text = g.stream().to_string();
            Some((text.split_whitespace().collect(), at + 1))
        }
        _ => None,
    }
}

/// The index after what is dropped at `at`: a doc attribute, or a `#[cfg(test)]` item.
fn dropped(tokens: &[TokenTree], at: usize) -> Option<usize> {
    let (text, after) = attribute(tokens, at)?;
    if text.starts_with("doc=") {
        return Some(after);
    }
    // An inner `#![cfg(test)]` governs the whole file, not the next item.
    if text != "cfg(test)" || punct(&tokens[at + 1], '!') {
        return None;
    }
    let mut at = after;
    while let Some((_, next)) = attribute(tokens, at) {
        at = next;
    }
    let words: Vec<String> = tokens[at..]
        .iter()
        .filter(|t| !matches!(t, TokenTree::Group(_) | TokenTree::Literal(_)))
        .map_while(ident)
        .take(5)
        .collect();
    let keyword = words
        .iter()
        .map(String::as_str)
        .find(|w| !["pub", "unsafe", "async", "extern"].contains(w))?;
    let to_semicolon = match keyword {
        "const" => !words.iter().any(|w| w == "fn"),
        "use" | "static" | "type" => true,
        "mod" | "fn" | "impl" | "trait" | "enum" | "struct" | "macro_rules" => false,
        _ => return None,
    };
    let end = tokens[at..].iter().position(|t| {
        punct(t, ';')
            || (!to_semicolon
                && matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
    })?;
    Some(at + end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> String {
        digest("x.rs", text.as_bytes())
    }

    #[test]
    fn tests_comments_and_layout_do_not_count() {
        let base = "pub fn f() -> u32 { 1 }\nstruct S;\n";
        for same in [
            "// why\npub fn f() -> u32 {\n    /* a { */ 1\n}\nstruct S;\n",
            "//! top\n/// doc\npub fn f() -> u32 { 1 }\n#[doc = \"x\"]\nstruct S;\n",
            "pub fn f() -> u32 { 1 }\nstruct S;\n#[cfg(test)]\nmod t { use super::*; #[test] fn a() { f(); } }\n",
            "#[cfg(test)]\nuse a::{b, c};\npub fn f() -> u32 { 1 }\nstruct S;\n",
            "pub fn f() -> u32 { 1 }\n#[cfg(test)]\n#[allow(dead_code)]\npub(crate) const fn g() -> [u8; 2] { [0; 2] }\nstruct S;\n",
            "#[cfg(test)]\nconst A: S = S { a: 1 };\npub fn f() -> u32 { 1 }\nstruct S;\n",
            "#[cfg(test)]\n#[path = \"t.rs\"]\nmod t;\npub fn f() -> u32 { 1 }\nstruct S;\n",
        ] {
            assert_eq!(d(base), d(same), "{same}");
        }
    }

    #[test]
    fn every_doubt_keeps_the_text() {
        for (a, b) in [
            // Not test-only, or not only on a test build.
            (
                "#[cfg(not(test))]\nfn f() { 1 }",
                "#[cfg(not(test))]\nfn f() { 2 }",
            ),
            (
                "#[cfg(any(test, unix))]\nfn f() { 1 }",
                "#[cfg(any(test, unix))]\nfn f() { 2 }",
            ),
            // The item after a test item.
            (
                "#[cfg(test)]\nuse a::b;\nfn f() { 1 }",
                "#[cfg(test)]\nuse a::b;\nfn f() { 2 }",
            ),
            (
                "#[cfg(test)]\nmod t;\nfn f() { 1 }",
                "#[cfg(test)]\nmod t;\nfn f() { 2 }",
            ),
            // Statements, fields and macro input are not plain items.
            (
                "fn f() { #[cfg(test)] g(1); }",
                "fn f() { #[cfg(test)] g(2); }",
            ),
            (
                "m! { #[cfg(test)] fn f() { 1 } }",
                "m! { #[cfg(test)] fn f() { 2 } }",
            ),
            ("m!(#[doc = \"a\"] x);", "m!(#[doc = \"b\"] x);"),
            (
                "macro_rules! m { () => { 1 } }",
                "macro_rules! m { () => { 2 } }",
            ),
            // Text that only looks like a comment or a test.
            ("const A: &str = \"// 1\";", "const A: &str = \"// 2\";"),
            (
                "const A: &str = r#\"#[cfg(test)] mod t { 1 }\"#;",
                "const A: &str = r#\"#[cfg(test)] mod t { 2 }\"#;",
            ),
            // Token boundaries.
            ("f(a - - b)", "f(a -- b)"),
            ("a = b;", "a == b;"),
            // Does not lex: compared as bytes.
            ("fn f() { // 1", "fn f() { // 2"),
        ] {
            assert_ne!(d(a), d(b), "{a}");
        }
        assert_ne!(digest("a.json", b"{} "), digest("a.json", b"{}"));
    }
}
