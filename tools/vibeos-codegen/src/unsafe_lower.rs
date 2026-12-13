//! Fresh rustc evidence for the implementation half of unsafe-census.
//! Only redundant, explicit blocks in static initializers are editable.
use crate::{rustc_suggestions as fixes, unsafe_census};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, Stdio},
};
use tree_sitter::{Node, Parser};

const TARGETS: [&str; 3] = [
    "i686-pc-windows-gnu",
    "x86_64-pc-windows-gnu",
    "aarch64-pc-windows-gnullvm",
];
const ALL: u8 = (1 << (TARGETS.len() * 2)) - 1;
type Sites = BTreeMap<usize, u8>;

#[derive(Default)]
struct Evidence {
    unused: Sites,
    implicit: Sites,
}
#[derive(Deserialize)]
struct Message {
    message: Diagnostic,
}
#[derive(Deserialize)]
struct Diagnostic {
    spans: Vec<Span>,
    code: Option<Code>,
    rendered: Option<String>,
    level: String,
}
#[derive(Deserialize)]
struct Code {
    code: String,
}
#[derive(Deserialize)]
struct Span {
    file_name: String,
    byte_start: usize,
    byte_end: usize,
    is_primary: bool,
    expansion: Option<serde::de::IgnoredAny>,
}

fn record(
    msg: Diagnostic,
    bit: u8,
    files: &BTreeMap<String, String>,
    data: &mut BTreeMap<String, Evidence>,
) -> Result<(), String> {
    if msg.level == "error" {
        return Err(msg.rendered.unwrap_or_else(|| "cargo check error".into()));
    }
    let Some(code) = msg.code else { return Ok(()) };
    let expanded = msg.spans.iter().any(|s| s.expansion.is_some());
    let mut primary = msg.spans.iter().filter(|s| s.is_primary);
    let Some(s) = primary.next() else {
        return Ok(());
    };
    let path = fixes::norm(&s.file_name);
    let Some(src) = files.get(&path) else {
        return Ok(());
    };
    let ev = data.entry(path.clone()).or_default();
    match code.code.as_str() {
        "unused_unsafe" if !expanded && primary.next().is_none() => {
            if src.get(s.byte_start..s.byte_end) != Some("unsafe") {
                return Err(format!(
                    "source span drift in {path}, clear .cache/unsafe-lowering/target and rerun"
                ));
            }
            *ev.unused.entry(s.byte_start).or_default() |= bit;
        }
        "E0133" => *ev.implicit.entry(s.byte_start).or_default() |= bit,
        _ => {}
    }
    Ok(())
}

fn matrix(
    root: &Path,
    files: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Evidence>, String> {
    let mut data = BTreeMap::new();
    let cache = root.join(".cache/unsafe-lowering");
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    for (i, target) in TARGETS.iter().enumerate() {
        for smp in [false, true] {
            let tag = format!("{target}-{}", if smp { "smp" } else { "up" });
            eprintln!("checking {tag}");
            let log = cache.join(format!("check-{tag}.log"));
            let mut cmd = Command::new("cargo");
            cmd.current_dir(root)
                .args([
                    "check",
                    "--manifest-path",
                    "sdk/lib/rust/Cargo.toml",
                    "--locked",
                    "--offline",
                    "--target-dir",
                    ".cache/unsafe-lowering/target",
                    "--target",
                    target,
                    "--release",
                    "--lib",
                    "-p",
                    "kernel-rust",
                    "-p",
                    "win32k-rust",
                    "-p",
                    "hal-rust",
                    "--message-format=json",
                    "--jobs",
                    "2",
                ])
                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                .env(
                    "RUSTFLAGS",
                    "--force-warn=unused-unsafe --force-warn=unsafe-op-in-unsafe-fn",
                )
                .stdout(Stdio::piped())
                .stderr(fs::File::create(&log).map_err(|e| e.to_string())?);
            // hal-link selects APIC on i386 unless the legacy PIC escape hatch is set.
            if *target == TARGETS[0] {
                cmd.args(["--features", "hal-rust/apic"]);
            }
            if smp {
                cmd.args(["--features", "kernel-rust/smp,hal-rust/smp"]);
            }
            let mut child = cmd.spawn().map_err(|e| e.to_string())?;
            let mut failure = None;
            let mut complete = false;
            for line in BufReader::new(child.stdout.take().unwrap()).lines() {
                let line = line.map_err(|e| e.to_string())?;
                if line.contains("\"reason\":\"build-finished\"") {
                    complete = serde_json::from_str::<Value>(&line).map_err(|e| e.to_string())?
                        ["success"]
                        == true;
                }
                if failure.is_some() || !line.contains("\"reason\":\"compiler-message\"") {
                    continue;
                }
                // Discard rendered source snippets and child notes as we stream.
                match serde_json::from_str::<Message>(&line)
                    .map_err(|e| e.to_string())
                    .and_then(|m| {
                        record(m.message, 1 << (2 * i + usize::from(smp)), files, &mut data)
                    }) {
                    Ok(()) => {}
                    Err(e) => failure = Some(e),
                }
            }
            if !child.wait().map_err(|e| e.to_string())?.success() || !complete || failure.is_some()
            {
                return Err(format!(
                    "{tag} failed, see {}\n{}",
                    log.display(),
                    failure.unwrap_or_default()
                ));
            }
        }
    }
    Ok(data)
}

fn sources(dir: &Path, rust: &Path, files: &mut BTreeMap<String, String>) -> Result<(), String> {
    for item in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let item = item.map_err(|e| e.to_string())?;
        let path = item.path();
        let kind = item.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            sources(&path, rust, files)?;
        } else if kind.is_file()
            && path.extension().is_some_and(|e| e == "rs")
            && !fixes::generated(&path)?
        {
            let name = path
                .strip_prefix(rust)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            files.insert(
                name,
                fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?,
            );
        }
    }
    Ok(())
}

// Do not remove a block used as a scope, or change the grouping of an
// expression. A single array or record expression already has delimiters.
fn static_edit(node: Node, src: &str) -> Option<fixes::Edit> {
    if node.kind() != "unsafe_block" || node.has_error() {
        return None;
    }
    let mut owner = node.parent()?;
    if owner.kind() == "arguments" {
        let call = owner.parent()?;
        if call.kind() != "call_expression" {
            return None;
        }
        owner = call.parent()?;
    }
    if owner.kind() != "static_item" || owner.has_error() {
        return None;
    }
    let block = node.named_child(0)?;
    if block.kind() != "block" || block.named_child_count() != 1 {
        return None;
    }
    let expr = block.named_child(0)?;
    if !matches!(expr.kind(), "array_expression" | "struct_expression") {
        return None;
    }
    let s = node.start_byte();
    let end = node.end_byte();
    let (start, _, _) = fixes::derive(src.as_bytes(), &(s, s + 6, "\0unused_unsafe".into()))?;
    if src[s + 6..expr.start_byte()].trim() != "{" || src[expr.end_byte()..end].trim() != "}" {
        return None;
    }
    // Keep interior tokens, comments and literals byte-for-byte.
    let gap = &src[block.start_byte() + 1..expr.start_byte()];
    if gap.starts_with('\n') && src[..start].ends_with(" = ") {
        return Some((
            start - 1,
            end,
            src[block.start_byte() + 1..expr.end_byte()].to_owned(),
        ));
    }
    Some((start, end, src[expr.byte_range()].to_owned()))
}

#[derive(Default)]
struct Report {
    functions: Vec<Value>,
    blocks: Vec<Value>,
    edits: BTreeMap<String, Vec<fixes::Edit>>,
    parse_errors: Vec<String>,
}

// A null test and repeated dereferences of the same spelling are only a lead.
// This says nothing about dominance, alignment, aliases or even shadowing.
#[derive(Default)]
struct Body<'s> {
    checked: BTreeSet<&'s str>,
    derefs: BTreeMap<&'s str, usize>,
    opaque: bool,
}

impl<'s> Body<'s> {
    fn inspect(&mut self, node: Node, src: &'s str, sites: &Sites) {
        match node.kind() {
            "macro_invocation" | "unsafe_block" | "function_item" | "attribute_item" => {
                self.opaque = true;
                return;
            }
            "call_expression" => {
                if let Some(f) = node.child_by_field_name("function") {
                    if let (Some(obj), Some(field)) = (
                        f.child_by_field_name("value"),
                        f.child_by_field_name("field"),
                    ) {
                        if obj.kind() == "identifier" && &src[field.byte_range()] == "is_null" {
                            self.checked.insert(&src[obj.byte_range()]);
                        }
                    }
                }
            }
            "unary_expression"
                if sites.contains_key(&node.start_byte())
                    && src[node.byte_range()].starts_with('*') =>
            {
                if let Some(ptr) = node.named_child(0).filter(|n| n.kind() == "identifier") {
                    *self.derefs.entry(&src[ptr.byte_range()]).or_default() += 1;
                }
            }
            _ => {}
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.inspect(child, src, sites);
        }
    }
}

fn walk(n: Node, src: &str, path: &str, ev: &Evidence, out: &mut Report) {
    if matches!(n.kind(), "macro_definition" | "token_tree") {
        return;
    }
    if n.kind() == "unsafe_block" {
        if let Some(&mask) = ev.unused.get(&n.start_byte()) {
            let edit = if mask == ALL {
                static_edit(n, src)
            } else {
                None
            };
            out.blocks.push(json!({"file":path,"line":n.start_position().row+1,"configs":mask.count_ones(),"editable":edit.is_some()}));
            if let Some(e) = edit {
                out.edits.entry(path.into()).or_default().push(e)
            }
        }
    }
    if n.kind() == "function_item" {
        let mut c = n.walk();
        let mods = n
            .named_children(&mut c)
            .find(|x| x.kind() == "function_modifiers");
        if let (Some(m), Some(body), Some(name)) = (
            mods,
            n.child_by_field_name("body"),
            n.child_by_field_name("name"),
        ) {
            if src[m.byte_range()]
                .split_whitespace()
                .any(|w| w == "unsafe")
            {
                let ops = ev.implicit.range(body.byte_range()).count();
                let mut details = Body::default();
                details.inspect(body, src, &ev.implicit);
                let pointers: Vec<_> = details
                    .checked
                    .iter()
                    .filter(|p| details.derefs.get(**p).copied().unwrap_or(0) >= 2)
                    .collect();
                let class = if n.has_error() {
                    "parse_error"
                } else if !pointers.is_empty() {
                    "review_pointer"
                } else if ops > 0 {
                    "scope_ops"
                } else if details.opaque {
                    "inspect_body"
                } else {
                    "review_contract"
                };
                out.functions.push(json!({"file":path,"line":n.start_position().row+1,"name":&src[name.byte_range()],
                    "abi":src[m.byte_range()].contains("extern"),"implicit_sites":ops,"class":class,"pointers":pointers}));
            }
        }
    }
    let mut c = n.walk();
    for child in n.named_children(&mut c) {
        walk(child, src, path, ev, out);
    }
}

fn write_checked(
    root: &Path,
    files: &BTreeMap<String, String>,
    edits: &BTreeMap<String, Vec<fixes::Edit>>,
) -> Result<(), String> {
    if edits.is_empty() {
        return Ok(());
    }
    let rust = root.join("sdk/lib/rust");
    let mut updated = files.clone();
    let mut written = Vec::new();
    let result = (|| {
        for (name, changes) in edits {
            let path = rust.join(name);
            let old = &files[name];
            if fs::read_to_string(&path).map_err(|e| e.to_string())? != *old {
                return Err(format!("{name} changed during scan"));
            }
            let new = String::from_utf8(fixes::apply_edits(old.as_bytes().to_vec(), changes))
                .map_err(|e| e.to_string())?;
            fs::write(&path, &new).map_err(|e| format!("{}: {e}", path.display()))?;
            written.push(name);
            updated.insert(name.clone(), new);
        }
        matrix(root, &updated)?;
        Ok(())
    })();
    if result.is_err() {
        for name in written {
            let path = rust.join(name);
            if fs::read_to_string(&path).ok().as_ref() == updated.get(name) {
                fs::write(&path, &files[name]).map_err(|e| format!("rollback {name}: {e}"))?;
            } else {
                eprintln!("concurrent edit: left {name} untouched");
            }
        }
    }
    result
}

pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    if args
        .iter()
        .any(|x| !matches!(x.as_str(), "--json" | "--write"))
    {
        return Err("usage: tools/codegen unsafe-lower [--json] [--write]".into());
    }
    let write = args.iter().any(|s| s == "--write");
    let rust = root.join("sdk/lib/rust");
    let mut files = BTreeMap::new();
    for krate in unsafe_census::scope(&rust)? {
        if !krate.ends_with("-sys") {
            sources(&rust.join(krate).join("src"), &rust, &mut files)?;
        }
    }
    let mut evidence = matrix(root, &files)?;
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let mut report = Report::default();
    for (path, src) in &files {
        let tree = parser
            .parse(src, None)
            .ok_or_else(|| format!("parse failed: {path}"))?;
        if tree.root_node().has_error() {
            report.parse_errors.push(path.clone())
        }
        walk(
            tree.root_node(),
            src,
            path,
            &evidence.remove(path).unwrap_or_default(),
            &mut report,
        );
    }
    report
        .functions
        .sort_by_key(|f| std::cmp::Reverse(f["implicit_sites"].as_u64().unwrap()));
    let mut classes = BTreeMap::new();
    for f in &report.functions {
        *classes
            .entry(f["class"].as_str().unwrap())
            .or_insert(0usize) += 1;
    }
    let count: usize = report.edits.values().map(Vec::len).sum();
    if write {
        write_checked(root, &files, &report.edits)?
    }
    if args.iter().any(|s| s == "--json") {
        println!(
            "{}",
            json!({"targets":TARGETS,"classes":classes,"functions":report.functions,"unused_blocks":report.blocks,"parse_errors":report.parse_errors,"eligible":count,"written":if write{count}else{0}})
        );
    } else {
        for b in &report.blocks {
            println!(
                "{}:{}  {}/6  {}",
                b["file"].as_str().unwrap(),
                b["line"],
                b["configs"],
                if b["editable"] == true {
                    "static initializer"
                } else {
                    "review"
                }
            );
        }
        println!(
            "{} unused blocks, {count} {}. Function review: {classes:?}. Use --json for locations.",
            report.blocks.len(),
            if write { "rewritten" } else { "eligible" }
        );
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn classify(src: &str, mask: u8) -> Report {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let tree = parser.parse(src, None).unwrap();
        assert!(!tree.root_node().has_error());
        let ev = Evidence {
            unused: src
                .match_indices("unsafe")
                .map(|(i, _)| (i, mask))
                .collect(),
            implicit: src.match_indices("*p").map(|(i, _)| (i, mask)).collect(),
        };
        let mut report = Report::default();
        walk(tree.root_node(), src, "x.rs", &ev, &mut report);
        report
    }
    #[test]
    fn only_agreed_static_aggregates() {
        let src = "/* ñ */ static X: S = S(unsafe { [1, /* keep */ 2] });";
        assert!(classify(src, ALL - 1).edits.is_empty());
        let edits = classify(src, ALL).edits;
        assert_eq!(
            fixes::apply_edits(src.as_bytes().to_vec(), &edits["x.rs"]),
            b"/* \xc3\xb1 */ static X: S = S([1, /* keep */ 2]);"
        );
        assert!(classify("static Y: R = unsafe { R { x: 1 } };", ALL)
            .edits
            .contains_key("x.rs"));
        for s in [
            "static Y: R = unsafe { /* note */ R { x: 1 } };",
            "static X: [u8;1] = unsafe { let x=1; [x] };",
            "fn f(){let x=unsafe { [1] };}",
            "macro_rules! m {()=>{unsafe { [1] }}}",
            "static X:u8 = unsafe {1+2};",
        ] {
            assert!(classify(s, ALL).edits.is_empty(), "{s}");
        }
    }
    #[test]
    fn pointers_and_contracts_are_review_only() {
        let src = r#"
unsafe fn read(p:*const u32){if p.is_null(){return;}let _=*p+*p;}
unsafe fn other(p:*const u32,q:*const u32){if q.is_null(){return;}let _=*p+*p;}
unsafe extern "system" fn set_len(n: usize)->usize {n}
unsafe fn hidden(){m!();}
"#;
        let report = classify(src, ALL);
        assert!(report.edits.is_empty());
        assert_eq!(report.functions[0]["pointers"], json!(["p"]));
        assert_eq!(report.functions[0]["class"], "review_pointer");
        assert_eq!(report.functions[1]["class"], "scope_ops");
        assert_eq!(report.functions[2]["class"], "review_contract");
        assert_eq!(report.functions[2]["abi"], true);
        assert_eq!(report.functions[3]["class"], "inspect_body");
    }
    #[test]
    fn diagnostics_reject_expansions_and_wrong_bytes() {
        let files = BTreeMap::from([("x.rs".into(), "unsafe { [1] }".into())]);
        let mut data = BTreeMap::new();
        let diag = |start: usize, expansion: Value| {
            serde_json::from_value::<Diagnostic>(json!({
            "level":"warning","code":{"code":"unused_unsafe"},
            "spans":[{"file_name":"x.rs","byte_start":start,"byte_end":start+6,"is_primary":true,"expansion":expansion}]
        })).unwrap()
        };
        record(
            diag(0, json!({"macro_decl_name":"m!"})),
            1,
            &files,
            &mut data,
        )
        .unwrap();
        assert!(data["x.rs"].unused.is_empty());
        assert!(record(diag(1, Value::Null), 1, &files, &mut data).is_err());
        record(diag(0, Value::Null), 2, &files, &mut data).unwrap();
        record(diag(0, Value::Null), 2, &files, &mut data).unwrap();
        assert_eq!(data["x.rs"].unused[&0], 2);
    }
}
