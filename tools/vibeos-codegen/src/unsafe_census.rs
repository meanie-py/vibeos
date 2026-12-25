//! Source inventory across cfg variants. No expansion or type resolution.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use tree_sitter::{Node, Parser};

const KEYS: &[&str] = &[
    "files",
    "functions",
    "unsafe_fn",
    "unsafe_abi_fn",
    "unsafe_block",
    "unsafe_type",
    "unsafe_impl",
    "unsafe_trait",
    "unsafe_decl",
    "foreign_block",
    "static_mut",
    "deref",
    "ptr_offset",
    "transmute",
    "asm",
    "parse_error_files",
];
type Counts = BTreeMap<&'static str, usize>;
fn empty() -> Counts {
    KEYS.iter().map(|&k| (k, 0)).collect()
}
fn add(to: &mut Counts, from: &Counts) {
    for (&k, v) in from {
        *to.entry(k).or_default() += v;
    }
}
fn child(n: Node, kind: &str) -> bool {
    let mut c = n.walk();
    let found = n.children(&mut c).any(|x| x.kind() == kind);
    found
}
fn visit(n: Node, s: &str, out: &mut Counts) {
    let inc = |out: &mut Counts, k: &'static str| *out.get_mut(k).unwrap() += 1;
    match n.kind() {
        "token_tree" | "macro_definition" | "line_comment" | "block_comment" => return,
        "function_item" => inc(out, "functions"),
        "unsafe" => {
            let mut owner = n.parent().unwrap();
            let abi = child(owner, "extern_modifier");
            if owner.kind() == "function_modifiers" {
                owner = owner.parent().unwrap();
            }
            let key = match owner.kind() {
                "function_item" => {
                    if abi {
                        inc(out, "unsafe_abi_fn");
                    }
                    "unsafe_fn"
                }
                "function_type" => "unsafe_type",
                "impl_item" => "unsafe_impl",
                "trait_item" => "unsafe_trait",
                "unsafe_block" => "unsafe_block",
                _ => "unsafe_decl",
            };
            inc(out, key);
        }
        "foreign_mod_item" => inc(out, "foreign_block"),
        "static_item" if child(n, "mutable_specifier") => inc(out, "static_mut"),
        "unary_expression" if child(n, "*") => inc(out, "deref"),
        "call_expression" | "macro_invocation" => {
            let field = if n.kind() == "call_expression" {
                "function"
            } else {
                "macro"
            };
            if let Some(mut f) = n.child_by_field_name(field) {
                if f.kind() == "generic_function" {
                    if let Some(inner) = f.child_by_field_name("function") {
                        f = inner;
                    }
                }
                let name = f
                    .child_by_field_name("field")
                    .or_else(|| f.child_by_field_name("name"))
                    .unwrap_or(f);
                match &s[name.byte_range()] {
                    "add" | "sub" | "offset" | "offset_from" if f.kind() == "field_expression" => {
                        inc(out, "ptr_offset")
                    }
                    "transmute" | "transmute_copy" => inc(out, "transmute"),
                    "asm" | "global_asm" | "naked_asm" if field == "macro" => inc(out, "asm"),
                    _ => (),
                }
            }
        }
        _ => (),
    }
    let mut c = n.walk();
    for x in n.children(&mut c) {
        visit(x, s, out);
    }
}
// tree-sitter-rust 0.24 reads `v as T <= limit` as an assignment with a
// stray '<'. For analysis only, reparse those exact operator spans with an
// equal-width comparison of the same precedence. Consumers read token text
// from the original source. Never use the substitute to emit Rust.
pub(crate) fn parse(parser: &mut Parser, src: &str) -> Option<tree_sitter::Tree> {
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
        assert!(
            !tree.root_node().has_error(),
            "{}",
            tree.root_node().to_sexp()
        );
        assert_eq!(tree.root_node().end_byte(), src.len());
    }
    assert!(parse(&mut p, "fn f(){goto exit;}")
        .unwrap()
        .root_node()
        .has_error());
}
fn scan(
    parser: &mut Parser,
    dir: &Path,
    rows: &mut BTreeMap<String, Counts>,
    errors: &mut BTreeSet<String>,
    prefix: &str,
    boundaries: &mut crate::unsafe_boundaries::Index,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            scan(parser, &p, rows, errors, &name, boundaries)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            let s = fs::read_to_string(&p).map_err(|e| format!("{name}: {e}"))?;
            let tree = parse(parser, &s).ok_or_else(|| format!("parser failed: {name}"))?;
            let row = rows
                .entry(name.trim_end_matches(".rs").to_owned())
                .or_insert_with(empty);
            inc_file(row, tree.root_node(), &s);
            let (krate, path) = name.split_once('/').unwrap();
            boundaries.add(tree.root_node(), &s, &format!("{krate}/src/{path}"));
            if tree.root_node().has_error() {
                errors.insert(name);
            }
        }
    }
    Ok(())
}
fn inc_file(out: &mut Counts, n: Node, s: &str) {
    *out.get_mut("files").unwrap() += 1;
    *out.get_mut("parse_error_files").unwrap() += usize::from(n.has_error());
    visit(n, s, out);
}
pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    if args.first().is_some_and(|a| a == "--adoption") {
        return crate::unsafe_adoption::cli(root, &args[1..]);
    }
    if args.first().is_some_and(|a| a == "--boundaries") {
        return crate::unsafe_boundaries::cli(root, &args[1..]);
    }
    let json = match args {
        [] => false,
        [x] if x == "--json" => true,
        _ => {
            return Err(
                "usage: tools/codegen unsafe-census [--json | --boundaries FILE.rs ... | --adoption FILE.rs ... | --adoption --compare BASE TIP [--json]]".into(),
            )
        }
    };
    let rust = root.join("sdk/lib/rust");
    let names = scope(&rust)?;
    report(&rust, names, json)
}

pub(crate) fn scope(rust: &Path) -> Result<BTreeSet<String>, String> {
    let manifest = fs::read_to_string(rust.join("kernel-rust/Cargo.toml"))
        .map_err(|e| e.to_string())?
        .parse::<toml::Table>()
        .map_err(|e| e.to_string())?;
    let mut names = BTreeSet::from([
        "kernel-rust",
        "hal-rust",
        "win32k-rust",
        "ntkrnl-sys",
        "win32k-sys",
    ]);
    for dep in manifest
        .get("dependencies")
        .and_then(|v| v.as_table())
        .ok_or("missing kernel dependencies")?
        .keys()
    {
        if dep.ends_with("-rust") || dep.starts_with("ke-") {
            names.insert(dep);
        }
    }
    Ok(names.into_iter().map(str::to_owned).collect())
}

fn report(rust: &Path, names: BTreeSet<String>, json: bool) -> Result<u8, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let mut modules = BTreeMap::new();
    let mut errors = BTreeSet::new();
    let mut boundaries = crate::unsafe_boundaries::Index::default();
    for name in &names {
        scan(
            &mut parser,
            &rust.join(name).join("src"),
            &mut modules,
            &mut errors,
            name,
            &mut boundaries,
        )?;
    }
    let boundaries = boundaries.finish();
    let mut total = empty();
    let mut bodies = empty();
    let mut bindings = empty();
    let mut crates = BTreeMap::new();
    let mut subsystems = BTreeMap::new();
    for (path, row) in &modules {
        let (name, rest) = path.split_once('/').unwrap();
        let sub = rest.split('/').next().unwrap();
        add(crates.entry(name).or_insert_with(empty), row);
        add(
            subsystems
                .entry(format!("{name}/{sub}"))
                .or_insert_with(empty),
            row,
        );
        add(&mut total, row);
        add(
            if name.ends_with("-sys") {
                &mut bindings
            } else {
                &mut bodies
            },
            row,
        );
    }
    if !errors.is_empty() {
        eprintln!("warning: tree-sitter recovered syntax errors in {} files. See --json parse_errors for paths.",errors.len());
    }
    if json {
        println!(
            "{}",
            serde_json::json!({"boundaries":boundaries,"total":total,"bodies":bodies,"bindings":bindings,"crates":crates,"subsystems":subsystems,"modules":modules,"parse_errors":errors})
        );
    } else {
        boundaries.print_summary();
        println!("scope\t{}", KEYS.join("\t"));
        for (name, row) in std::iter::once(("total", &total))
            .chain([("bodies", &bodies), ("bindings", &bindings)])
            .chain(crates.iter().map(|(k, v)| (*k, v)))
            .chain(subsystems.iter().map(|(k, v)| (k.as_str(), v)))
        {
            println!(
                "{name}\t{}",
                KEYS.iter()
                    .map(|k| row[k].to_string())
                    .collect::<Vec<_>>()
                    .join("\t")
            );
        }
    }
    Ok(0)
}
#[test]
fn inventory() {
    let src = r#"// unsafe fn ignored()
 unsafe extern "C" fn a(p:*mut u8){unsafe{*p.add(1)=0; core::arch::asm!("");} let _="unsafe"; }
 type F=unsafe fn(); unsafe trait T{} unsafe impl T for u8{}
 extern "C"{static mut X:u32;fn b();}
 fn c(){unsafe{core::mem::transmute::<u32,i32>(1);}}
 macro_rules! m {()=>{unsafe{}}}"#;
    let mut p = Parser::new();
    p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let t = p.parse(src, None).unwrap();
    let mut row = empty();
    inc_file(&mut row, t.root_node(), src);
    for &k in KEYS {
        assert_eq!(
            row[k],
            match k {
                "unsafe_decl" | "parse_error_files" => 0,
                "functions" | "unsafe_block" => 2,
                _ => 1,
            },
            "{k}: {row:?}"
        );
    }
}
