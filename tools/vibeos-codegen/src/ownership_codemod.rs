//! Common syntax, edit validation and file handling for ownership migrations.
use std::{collections::BTreeSet, fs, ops::Range, path::Path};
use tree_sitter::{Node, Parser};

pub(crate) type Edit = (Range<usize>, String);

pub(crate) fn text<'a>(n: Node, src: &'a str) -> &'a str {
    &src[n.byte_range()]
}

pub(crate) fn children(n: Node) -> Vec<Node> {
    let mut c = n.walk();
    n.named_children(&mut c)
        .filter(|n| !matches!(n.kind(), "line_comment" | "block_comment"))
        .collect()
}

pub(crate) fn walk<'a>(n: Node<'a>, f: &mut impl FnMut(Node<'a>)) {
    f(n);
    let mut cursor = n.walk();
    for child in n.named_children(&mut cursor) {
        walk(child, f);
    }
}

pub(crate) fn direct<'a>(call: Node<'a>, src: &str, name: &str) -> Option<Vec<Node<'a>>> {
    (call.kind() == "call_expression" && text(call.child_by_field_name("function")?, src) == name)
        .then(|| children(call.child_by_field_name("arguments").unwrap()))
}

pub(crate) fn sibling(mut n: Node, next: bool) -> Option<Node> {
    loop {
        n = if next {
            n.next_named_sibling()?
        } else {
            n.prev_named_sibling()?
        };
        if !matches!(n.kind(), "line_comment" | "block_comment") {
            return Some(n);
        }
    }
}

#[derive(Default)]
pub(crate) struct Plan {
    pub(crate) edits: Vec<Edit>,
    pub(crate) sites: Vec<(usize, String, String)>,
}

pub(crate) fn parse(src: &str) -> Result<tree_sitter::Tree, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = crate::rust_syntax::parse(&mut parser, src).ok_or("Rust parse failed")?;
    if tree.root_node().has_error() {
        let mut node = tree.root_node();
        while !node.is_error() && !node.is_missing() {
            let mut cursor = node.walk();
            let Some(child) = node.children(&mut cursor).find(|n| n.has_error()) else {
                break;
            };
            node = child;
        }
        let p = node.start_position();
        return Err(format!(
            "Rust parser error at {}:{}, refusing edits",
            p.row + 1,
            p.column + 1
        ));
    }
    Ok(tree)
}

pub(crate) fn render(src: &str, mut edits: Vec<Edit>) -> Result<String, String> {
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = src.to_owned();
    let mut limit = src.len();
    for (r, v) in edits.into_iter().rev() {
        if r.end > limit {
            return Err("overlapping ownership edits".into());
        }
        limit = r.start;
        out.replace_range(r, &v);
    }
    parse(&out)?;
    Ok(out)
}

pub(crate) fn run(
    root: &Path,
    args: &[String],
    command: &str,
    resource: &str,
    plan: fn(&str, &BTreeSet<String>) -> Result<Plan, String>,
    validate: fn(&Path) -> Result<(), String>,
) -> Result<u8, String> {
    let usage = format!("usage: tools/codegen {command} [--write] [--only Function]... sdk/lib/rust/CRATE/src/FILE.rs ...");
    let usage = usage.as_str();
    let mut write = false;
    let mut only = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--write" => write = true,
            "--only" => {
                only.insert(args.next().ok_or(usage)?.clone());
            }
            _ if a.starts_with('-') => return Err(usage.into()),
            _ => {
                files.insert(a);
            }
        }
    }
    if files.is_empty() {
        return Err(usage.into());
    }
    let base = root
        .join("sdk/lib/rust")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let mut changes = vec![];
    let mut count = 0;
    let mut matched = BTreeSet::new();
    for file in files {
        let path = root
            .join(file)
            .canonicalize()
            .map_err(|e| format!("{file}: {e}"))?;
        let rel = path.strip_prefix(&base).map_err(|_| usage)?;
        let krate = base.join(rel.iter().next().ok_or(usage)?);
        if !path.starts_with(krate.join("src")) || !file.ends_with(".rs") {
            return Err(usage.into());
        }
        let src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let plan = plan(&src, &only).map_err(|e| format!("{file}: {e}"))?;
        if plan.sites.is_empty() {
            continue;
        }
        for (line, name, var) in &plan.sites {
            println!("{file}:{line} {name} {var}");
            matched.insert(name.clone());
        }
        count += plan.sites.len();
        let out = render(&src, plan.edits)?;
        if write {
            validate(&krate).map_err(|e| format!("{file}: {e}"))?;
            changes.push((path, src, out));
        }
    }
    if !only.is_subset(&matched) {
        return Err(format!(
            "no eligible site for {:?}",
            only.difference(&matched).collect::<Vec<_>>()
        ));
    }
    for (path, src, out) in changes {
        if fs::read_to_string(&path).map_err(|e| e.to_string())? != src {
            return Err(format!("{} changed during review", path.display()));
        }
        fs::write(&path, out).map_err(|e| e.to_string())?;
    }
    println!(
        "{} {count} {resource}",
        if write { "converted" } else { "would convert" }
    );
    Ok(0)
}

#[cfg(test)]
pub(crate) fn run_fixture(generated: &str) {
    use std::process::Command;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let dir = std::env::temp_dir().join(format!(
        "vibeos-owner-test-{}-{}",
        std::process::id(),
        now.as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let lib =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/lib/rust/kernel-safety/src/lib.rs");
    fs::write(dir.join("fixture.rs"), generated).unwrap();
    let run = |command: &mut Command| {
        let output = command.current_dir(&dir).output().unwrap();
        assert!(
            output.status.success(),
            "{command:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    run(Command::new("rustc")
        .args([
            "--edition=2021",
            "--crate-name=kernel_safety",
            "--crate-type=rlib",
        ])
        .arg(lib));
    run(Command::new("rustc").args([
        "--edition=2021",
        "--extern",
        "kernel_safety=libkernel_safety.rlib",
        "fixture.rs",
    ]));
    run(&mut Command::new(dir.join("fixture")));
    fs::remove_dir_all(dir).unwrap();
}
