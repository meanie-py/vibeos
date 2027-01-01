//! Parsing Rust for the linters and codemods, around one weakness of the grammar.
use tree_sitter::{Node, Parser};

/// tree-sitter-rust 0.24 reads `v as T <= limit` as an assignment with a
/// stray '<'. For analysis only, reparse those exact operator spans with an
/// equal-width comparison of the same precedence. Consumers read token text
/// from the original source. Never use the substitute to emit Rust.
pub fn parse(parser: &mut Parser, src: &str) -> Option<tree_sitter::Tree> {
    fn ends_in_cast(mut node: Node) -> bool {
        loop {
            if node.kind() == "type_cast_expression" {
                return true;
            }
            let Some(last) = node.named_child(node.named_child_count().saturating_sub(1)) else {
                return false;
            };
            node = last;
        }
    }
    fn collect(n: Node, src: &str, offsets: &mut Vec<usize>) {
        if !n.has_error() {
            return;
        }
        if n.is_error()
            && &src[n.byte_range()] == "<"
            && src[n.start_byte()..].starts_with("<=")
            && n.parent()
                .is_some_and(|p| p.kind() == "assignment_expression")
        {
            offsets.push(n.start_byte());
        }
        let mut cursor = n.walk();
        for child in n.children(&mut cursor) {
            collect(child, src, offsets);
        }
    }
    let tree = parser.parse(src, None)?;
    let mut offsets = Vec::new();
    collect(tree.root_node(), src, &mut offsets);
    if offsets.is_empty() {
        return Some(tree);
    }
    let mut shadow = src.as_bytes().to_vec();
    for &at in &offsets {
        shadow[at] = b'>';
    }
    let retry = parser.parse(shadow, None)?;
    if retry.root_node().has_error()
        || !offsets.iter().all(|at| {
            retry
                .root_node()
                .descendant_for_byte_range(*at, *at + 2)
                .is_some_and(|n| {
                    n.kind() == ">="
                        && n.parent().is_some_and(|p| p.kind() == "binary_expression")
                        && n.prev_named_sibling().is_some_and(ends_in_cast)
                })
        })
    {
        return Some(tree);
    }
    Some(retry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_comparisons_preserve_offsets_and_real_errors() {
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        for src in [
            "fn f(){if x as u32 <= n {}}",
            "fn f(){if a + x as u32 <= n {}}",
            "fn f(){if x as u32 <= y && y as u32 <= n {}}",
        ] {
            let tree = parse(&mut p, src).unwrap();
            assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
            assert_eq!(tree.root_node().end_byte(), src.len());
        }
        assert!(parse(&mut p, "fn f(){goto exit;}").unwrap().root_node().has_error());
    }
}
