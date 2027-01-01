//! Rustc evidence for unsafe-census and project-wide Rust review.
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
    coverage: u8,
    unused: Sites,
    implicit: Sites,
    operations: BTreeMap<(usize, usize, &'static str, bool), u8>,
}

fn category(message: &str) -> &'static str {
    for (prefix, kind) in [
        ("dereference of raw pointer", "raw_deref"),
        ("use of mutable static", "mutable_static"),
        ("use of extern static", "extern_static"),
        ("access to union field", "union_field"),
        ("use of inline assembly", "asm"),
        ("call to unsafe function pointer", "function_pointer"),
        ("call to function with", "target_feature"),
    ] {
        if message.starts_with(prefix) {
            return kind;
        }
    }
    if message.starts_with("call to unsafe function") {
        let name = message.split('`').nth(1).unwrap_or_default();
        if name.is_empty() {
            return "function_pointer";
        }
        if name.starts_with("core::ptr::") || name.starts_with("std::ptr::") {
            return match name.rsplit("::").next().unwrap_or_default() {
                "offset" | "add" | "sub" | "offset_from" | "byte_add" | "byte_offset"
                | "byte_sub" => "pointer_offset",
                "read_volatile" | "write_volatile" => "volatile",
                "read" | "read_unaligned" => "pointer_read",
                "write" | "write_unaligned" | "write_bytes" => "pointer_write",
                "copy" | "copy_nonoverlapping" | "copy_to" | "copy_from" => "pointer_copy",
                "as_ref" | "as_mut" => "pointer_borrow",
                _ => "pointer_other",
            };
        }
        if name.starts_with("core::slice::") {
            return "slice_call";
        }
        if name.contains("::transmute") {
            return "transmute";
        }
        return "unsafe_call";
    }
    "other"
}
#[derive(Deserialize)]
struct Message {
    manifest_path: String,
    message: Diagnostic,
}
#[derive(Deserialize)]
struct Diagnostic {
    #[serde(default)]
    message: String,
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
    let mut path = fixes::norm(&s.file_name);
    if !files.contains_key(&path) {
        path = format!("sdk/lib/rust/{path}");
    }
    let Some(src) = files.get(&path) else {
        return Ok(());
    };
    let ev = data.entry(path.clone()).or_default();
    ev.coverage |= bit;
    match code.code.as_str() {
        "unused_unsafe" if !expanded && primary.next().is_none() => {
            if src.get(s.byte_start..s.byte_end) != Some("unsafe") {
                return Err(format!(
                    "source span drift in {path}, clear .cache/unsafe-lowering/target and rerun"
                ));
            }
            *ev.unused.entry(s.byte_start).or_default() |= bit;
        }
        "E0133" if msg.level == "warning" => {
            if src.get(s.byte_start..s.byte_end).is_none() {
                return Err(format!("invalid operation span in {path}"));
            }
            *ev.implicit.entry(s.byte_start).or_default() |= bit;
            *ev.operations
                .entry((s.byte_start, s.byte_end, category(&msg.message), expanded))
                .or_default() |= bit;
        }
        _ => {}
    }
    Ok(())
}

// Cargo can replay a successful check without emitting any warnings for a
// file. Only follow dep-info for artifacts actually reported by this invocation.
// A file-level hit never establishes that an individual cfg item compiled.
#[derive(Deserialize)]
struct Artifact {
    filenames: Vec<std::path::PathBuf>,
    manifest_path: std::path::PathBuf,
}

fn coverage(
    root: &Path,
    files: &BTreeMap<String, String>,
    data: &mut BTreeMap<String, Evidence>,
    bit: u8,
    artifact: Artifact,
) {
    let Some(package) = artifact
        .manifest_path
        .parent()
        .and_then(|p| p.strip_prefix(root).ok())
    else {
        return;
    };
    let base = if bit == HOST {
        package
    } else {
        Path::new("sdk/lib/rust")
    };
    for path in artifact.filenames {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !path.extension().is_some_and(|e| e == "rmeta") {
            continue;
        }
        let dep = path.with_file_name(format!("{}.d", stem.strip_prefix("lib").unwrap_or(stem)));
        let Ok(text) = fs::read_to_string(dep) else {
            continue;
        };
        for input in text
            .lines()
            .filter_map(|l| l.strip_suffix(':'))
            .filter(|s| s.ends_with(".rs"))
        {
            let input = Path::new(input);
            let file = if input.is_absolute() {
                input.strip_prefix(root).unwrap_or(input).to_owned()
            } else {
                base.join(input)
            };
            let name = fixes::norm(&file.to_string_lossy());
            if files.contains_key(&name) {
                data.entry(name).or_default().coverage |= bit;
            } else if let Some((path, _)) = files.get_key_value(&format!("sdk/lib/rust/{name}")) {
                data.entry(path.clone()).or_default().coverage |= bit;
            }
        }
    }
}

fn check_group(
    root: &Path,
    files: &BTreeMap<String, String>,
    data: &mut BTreeMap<String, Evidence>,
    tag: &str,
    bit: u8,
    manifest: &Path,
    options: &[&str],
) -> Result<(), String> {
    eprintln!("checking {tag}");
    let log = root.join(format!(".cache/unsafe-lowering/check-{tag}.log"));
    let mut child = Command::new("cargo")
        .current_dir(root)
        .args(["check", "--manifest-path"])
        .arg(manifest)
        .args([
            "--locked",
            "--offline",
            "--target-dir",
            if bit == HOST {
                ".cache/unsafe-lowering/host"
            } else {
                ".cache/unsafe-lowering/target"
            },
            "--release",
            "--message-format=json",
            "--jobs",
            "2",
        ])
        .args(options)
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env(
            "RUSTFLAGS",
            "--force-warn=unused-unsafe --force-warn=unsafe-op-in-unsafe-fn",
        )
        .stdout(Stdio::piped())
        .stderr(fs::File::create(&log).map_err(|e| e.to_string())?)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut failure = None;
    let mut complete = false;
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.contains("\"reason\":\"compiler-artifact\"") {
            let artifact = serde_json::from_str::<Artifact>(&line).map_err(|e| e.to_string())?;
            coverage(root, files, data, bit, artifact);
            continue;
        }
        if line.contains("\"reason\":\"build-finished\"") {
            complete =
                serde_json::from_str::<Value>(&line).map_err(|e| e.to_string())?["success"] == true;
        }
        if failure.is_some()
            || !line.contains("\"reason\":\"compiler-message\"")
            || !(line.contains("\"code\":\"E0133\"")
                || line.contains("\"code\":\"unused_unsafe\"")
                || line.contains("\"level\":\"error\""))
        {
            continue;
        }
        let recorded = serde_json::from_str::<Message>(&line)
            .map_err(|e| e.to_string())
            .and_then(|mut m| {
                if bit == HOST {
                    // Standalone host packages report paths relative to their manifest.
                    let Some(dir) = Path::new(&m.manifest_path)
                        .parent()
                        .and_then(|p| p.strip_prefix(root).ok())
                    else {
                        return Ok(());
                    };
                    for s in &mut m.message.spans {
                        s.file_name = dir.join(&s.file_name).to_string_lossy().into_owned();
                    }
                }
                record(m.message, bit, files, data)
            });
        if let Err(e) = recorded {
            failure = Some(e);
        }
    }
    if !child.wait().map_err(|e| e.to_string())?.success() || !complete || failure.is_some() {
        return Err(format!(
            "{tag} failed, see {}\n{}",
            log.display(),
            failure.unwrap_or_default()
        ));
    }
    Ok(())
}

const HOST: u8 = ALL + 1;
fn matrix(
    root: &Path,
    files: &BTreeMap<String, String>,
    project: bool,
) -> Result<BTreeMap<String, Evidence>, String> {
    let mut data = BTreeMap::new();
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    fs::create_dir_all(root.join(".cache/unsafe-lowering")).map_err(|e| e.to_string())?;
    let manifest = Path::new("sdk/lib/rust/Cargo.toml");
    if project {
        for base in ["tools", "tests"] {
            let mut manifests = Vec::new();
            for entry in fs::read_dir(root.join(base)).map_err(|e| e.to_string())? {
                let path = entry.map_err(|e| e.to_string())?.path();
                let manifest = path.join("Cargo.toml");
                // The gated oracle is a Windows binary run outside the host workspace.
                if manifest.is_file() && !path.ends_with("ntdll-gated-oracle") {
                    manifests.push(manifest);
                }
            }
            manifests.sort();
            for path in manifests {
                let tag = format!(
                    "host-{}",
                    path.parent()
                        .unwrap()
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                );
                check_group(
                    &root,
                    files,
                    &mut data,
                    &tag,
                    HOST,
                    &path,
                    if path.ends_with("usbxhci-host/Cargo.toml") {
                        &["--all-targets", "--target", "x86_64-pc-windows-msvc"]
                    } else {
                        &["--all-targets"]
                    },
                )?;
            }
        }
    }
    for (i, target) in TARGETS.iter().enumerate() {
        for smp in [false, true] {
            let tag = format!("{target}-{}", if smp { "smp" } else { "up" });
            let bit = 1 << (2 * i + usize::from(smp));
            let mut args = vec!["--target", *target, "--lib"];
            if project {
                // Loom and differential tests pull in std. Netstack enables the
                // virtio-drivers allocator, which vioblk explicitly builds without.
                check_group(
                    &root,
                    files,
                    &mut data,
                    &format!("{tag}-vioblk"),
                    bit,
                    manifest,
                    &["--target", target, "--lib", "-p", "vioblk-rust"],
                )?;
                args.extend([
                    "--workspace",
                    "--exclude",
                    "*-difftest*",
                    "--exclude",
                    "slist-loom",
                    "--exclude",
                    "vioblk-rust",
                    // These contain only generated RPC bodies and require the
                    // canonical CMake/widl build directory.
                    "--exclude",
                    "svcctl-stub",
                    "--exclude",
                    "lsa-stub",
                    "--exclude",
                    "sam-stub",
                    "--exclude",
                    "winreg-stub",
                ]);
            } else {
                args.extend(["-p", "kernel-rust", "-p", "win32k-rust", "-p", "hal-rust"]);
            }
            if *target == TARGETS[0] {
                args.extend(["--features", "hal-rust/apic"]);
            }
            // ARM64 boots through UEFI. FreeLDR defaults to x86 BIOS port I/O.
            if project && *target == TARGETS[2] {
                // drivers/base/kdgdb is an x86-only transport.
                args.extend(["--features", "freeldr-rust/uefi", "--exclude", "kdgdb-rust"]);
            }
            if smp {
                args.extend(["--features", "kernel-rust/smp,hal-rust/smp"]);
            }
            check_group(&root, files, &mut data, &tag, bit, manifest, &args)?;
        }
    }
    Ok(data)
}

fn project_files(root: &Path, files: &mut BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let result = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--", "*.rs"])
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    let mut skipped = Vec::new();
    for name in std::str::from_utf8(&result.stdout)
        .map_err(|e| e.to_string())?
        .split_terminator('\0')
    {
        let path = root.join(name);
        // Virtual Floppy Drive uses .rs for Windows resource scripts.
        if matches!(
            name,
            "modules/rosapps/applications/cmdutils/vfdcmd/vfdcmd.rs"
                | "modules/rosapps/lib/vfdlib/vfdlib.rs"
        ) {
            skipped.push(name.to_owned());
            continue;
        }
        if !path
            .symlink_metadata()
            .map_err(|e| format!("{name}: {e}"))?
            .is_file()
            || path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("bindgen_")
            || fixes::generated(&path)?
        {
            skipped.push(name.to_string());
            continue;
        }
        files.insert(
            name.to_string(),
            fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?,
        );
    }
    Ok(skipped)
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
    kinds: BTreeMap<&'static str, usize>,
    locations: BTreeMap<String, Vec<Location>>,
    include_sites: bool,
    project: bool,
}

#[derive(serde::Serialize)]
struct Location {
    line: usize,
    byte_column: usize,
    start: usize,
    end: usize,
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    access: Option<&'static str>,
    expansion: bool,
    config_mask: u8,
}

fn inventory(root: Node, src: &str, path: &str, ev: &Evidence, out: &mut Report) {
    let mut line = 1;
    let mut last = 0;
    let mut base = 0;
    for (&(start, end, kind, expansion), &config_mask) in &ev.operations {
        *out.kinds.entry(kind).or_default() += 1;
        if out.include_sites {
            for (i, b) in src.as_bytes()[last..start].iter().enumerate() {
                if *b == b'\n' {
                    line += 1;
                    base = last + i + 1;
                }
            }
            last = start;
            out.locations
                .entry(path.to_string())
                .or_default()
                .push(Location {
                    line,
                    byte_column: start - base + 1,
                    start,
                    end,
                    kind,
                    access: if kind == "raw_deref" && !expansion {
                        deref_usage(root, src, start, end)
                    } else {
                        None
                    },
                    expansion,
                    config_mask,
                });
        }
    }
}

// rustc includes the parentheses in the primary span of (*p).field.
// Start at the unary node so usage can follow the complete projected place.
fn deref_usage(root: Node, src: &str, start: usize, end: usize) -> Option<&'static str> {
    let mut n = root.named_descendant_for_byte_range(start, end)?;
    if n.byte_range() != (start..end) {
        return None;
    }
    while n.kind() == "parenthesized_expression" {
        n = n.named_child(0)?;
    }
    (n.kind() == "unary_expression" && src[n.byte_range()].starts_with('*')).then(|| usage(n, src))
}

// A null test and repeated dereferences of the same spelling are only a lead.
// This says nothing about dominance, alignment, aliases or even shadowing.
#[derive(Default)]
struct Body<'s> {
    checked: BTreeSet<&'s str>,
    derefs: BTreeMap<&'s str, BTreeMap<&'static str, usize>>,
    opaque: bool,
}

// Syntactic use only. In particular, a place used as a value might be
// implicitly borrowed. We cannot infer exclusivity from the AST.
fn usage(mut n: Node, src: &str) -> &'static str {
    while let Some(parent) = n.parent() {
        match parent.kind() {
            "parenthesized_expression" => (),
            "field_expression" if parent.child_by_field_name("value") == Some(n) => (),
            "index_expression" if parent.named_child(0) == Some(n) => (),
            "assignment_expression" if parent.child_by_field_name("left") == Some(n) => {
                return "store"
            }
            "compound_assignment_expr" if parent.child_by_field_name("left") == Some(n) => {
                return "update"
            }
            "reference_expression" => {
                if parent
                    .parent()
                    .filter(|args| args.kind() == "arguments")
                    .and_then(|args| args.parent())
                    .and_then(|call| call.child_by_field_name("function"))
                    .is_some_and(|f| src[f.byte_range()].rsplit("::").next() == Some("size_of_val"))
                {
                    return "size_of_val";
                }
                return "address";
            }
            "call_expression" if parent.child_by_field_name("function") == Some(n) => {
                return "callee"
            }
            _ => return "value",
        }
        n = parent;
    }
    "value"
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
                    *self
                        .derefs
                        .entry(&src[ptr.byte_range()])
                        .or_default()
                        .entry(usage(node, src))
                        .or_default() += 1;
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
            out.blocks.push(json!({"file":path,"line":n.start_position().row+1,"configs":mask.count_ones(),"config_mask":mask,"editable":edit.is_some()}));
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
                let mut kinds = BTreeMap::new();
                for (&(_, _, kind, _), _) in ev
                    .operations
                    .range((body.start_byte(), 0, "", false)..(body.end_byte(), 0, "", false))
                {
                    *kinds.entry(kind).or_insert(0usize) += 1;
                }
                let mut details = Body::default();
                details.inspect(body, src, &ev.implicit);
                let pointers: Vec<_> = details
                    .checked
                    .iter()
                    .filter(|p| {
                        details
                            .derefs
                            .get(**p)
                            .is_some_and(|uses| uses.values().sum::<usize>() >= 2)
                    })
                    .collect();
                let pointer_uses: BTreeMap<_, _> = pointers
                    .iter()
                    .map(|p| (**p, &details.derefs[**p]))
                    .collect();
                let class = if n.has_error() {
                    "parse_error"
                } else if !pointers.is_empty() {
                    "review_pointer"
                } else if ops > 0 {
                    "scope_ops"
                } else if details.opaque {
                    "inspect_body"
                } else if out.project && ev.coverage == 0 {
                    "unobserved"
                } else {
                    "review_contract"
                };
                out.functions.push(json!({"file":path,"line":n.start_position().row+1,"end_line":n.end_position().row+1,"name":&src[name.byte_range()],
                    "abi":src[m.byte_range()].contains("extern"),"implicit_sites":ops,"operations":kinds,"class":class,"pointers":pointers,"pointer_uses":pointer_uses}));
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
    project: bool,
) -> Result<(), String> {
    if edits.is_empty() {
        return Ok(());
    }
    let rust = if project {
        root.to_owned()
    } else {
        root.join("sdk/lib/rust")
    };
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
        matrix(root, &updated, project)?;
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
        .any(|x| !matches!(x.as_str(), "--json" | "--write" | "--project" | "--sites"))
    {
        return Err(
            "usage: tools/codegen unsafe-lower [--project] [--json [--sites]] [--write]".into(),
        );
    }
    let write = args.iter().any(|s| s == "--write");
    let project = args.iter().any(|s| s == "--project");
    let include_sites = args.iter().any(|s| s == "--sites");
    if include_sites && !args.iter().any(|s| s == "--json") {
        return Err("--sites requires --json".into());
    }
    let rust = root.join("sdk/lib/rust");
    let mut files = BTreeMap::new();
    let mut skipped = Vec::new();
    if project {
        skipped = project_files(root, &mut files)?;
    } else {
        for krate in unsafe_census::scope(&rust)? {
            if !krate.ends_with("-sys") {
                sources(&rust.join(krate).join("src"), &rust, &mut files)?;
            }
        }
    }
    let mut evidence = matrix(root, &files, project)?;
    let coverage: BTreeMap<_, _> = files
        .keys()
        .map(|name| (name, evidence.get(name).map_or(0, |e| e.coverage)))
        .collect();
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let mut boundaries = crate::unsafe_boundaries::Index::default();
    let mut report = Report {
        include_sites,
        project,
        ..Report::default()
    };
    for (path, src) in &files {
        let tree = crate::rust_syntax::parse(&mut parser, src)
            .ok_or_else(|| format!("parse failed: {path}"))?;
        if tree.root_node().has_error() {
            report.parse_errors.push(path.clone())
        }
        let ev = evidence.remove(path).unwrap_or_default();
        boundaries.add(tree.root_node(), src, path);
        inventory(tree.root_node(), src, path, &ev, &mut report);
        walk(tree.root_node(), src, path, &ev, &mut report);
    }
    report
        .functions
        .sort_by_key(|f| std::cmp::Reverse(f["implicit_sites"].as_u64().unwrap()));
    let boundaries = boundaries.finish();
    boundaries.annotate(&mut report.functions);
    let mut classes = BTreeMap::new();
    for f in &report.functions {
        *classes
            .entry(f["class"].as_str().unwrap())
            .or_insert(0usize) += 1;
    }
    let count: usize = report.edits.values().map(Vec::len).sum();
    if write {
        write_checked(root, &files, &report.edits, project)?
    }
    if args.iter().any(|s| s == "--json") {
        #[derive(serde::Serialize)]
        struct Output<'a> {
            targets: &'a [&'a str],
            boundaries: crate::unsafe_boundaries::Boundaries,
            files: usize,
            file_masks: BTreeMap<&'a String, u8>,
            skipped: Vec<String>,
            classes: BTreeMap<&'a str, usize>,
            functions: &'a [Value],
            unused_blocks: Vec<Value>,
            parse_errors: Vec<String>,
            eligible: usize,
            written: usize,
            operations: BTreeMap<&'static str, usize>,
            sites: BTreeMap<String, Vec<Location>>,
        }
        serde_json::to_writer(
            std::io::stdout().lock(),
            &Output {
                targets: &TARGETS,
                boundaries,
                files: files.len(),
                file_masks: coverage,
                skipped,
                classes,
                functions: &report.functions,
                unused_blocks: report.blocks,
                parse_errors: report.parse_errors,
                eligible: count,
                written: if write { count } else { 0 },
                operations: report.kinds,
                sites: report.locations,
            },
        )
        .map_err(|e| e.to_string())?;
        println!();
    } else {
        boundaries.print_summary();
        println!(
            "{} files, {} skipped, {} parse errors. Implicit compiler diagnostics: {:?}",
            files.len(),
            skipped.len(),
            report.parse_errors.len(),
            report.kinds
        );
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
            ..Evidence::default()
        };
        let mut report = Report::default();
        walk(tree.root_node(), src, "x.rs", &ev, &mut report);
        report
    }
    #[test]
    fn parenthesized_projection_access() {
        let src =
            "fn f(){(*a).field=(*b).field; (*c).field+=1; let _=core::mem::size_of_val(&*d);}";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let tree = crate::rust_syntax::parse(&mut p, src).unwrap();
        for (span, expected) in [
            ("(*a)", "store"),
            ("(*b)", "value"),
            ("(*c)", "update"),
            ("*d", "size_of_val"),
        ] {
            let start = src.find(span).unwrap();
            assert_eq!(
                deref_usage(tree.root_node(), src, start, start + span.len()),
                Some(expected)
            );
        }
    }
    #[test]
    fn pointer_access_modes() {
        let src =
            "unsafe fn f(p:*mut u32){if p.is_null(){return;} *p=1; *p+=2; let n=*p; let b=&*p;}";
        let report = classify(src, ALL);
        assert_eq!(
            report.functions[0]["pointer_uses"]["p"],
            json!({"store":1,"update":1,"value":1,"address":1})
        );
        assert!(report.edits.is_empty());
    }
    #[test]
    fn site_aggregation_preserves_distinct_operations_and_targets() {
        let src = "// µ\nunsafe fn f(p:*mut u32){*p=1;}";
        let files = BTreeMap::from([("sdk/lib/rust/x.rs".into(), src.into())]);
        let mut data = BTreeMap::new();
        let start = src.find("*p").unwrap();
        let diag = |message: &str| {
            serde_json::from_value::<Diagnostic>(json!({
            "level":"warning","message":message,"code":{"code":"E0133"},
            "spans":[{"file_name":"x.rs","byte_start":start,"byte_end":start+2,"is_primary":true}]
        })).unwrap()
        };
        for bit in [1, 2, 2] {
            record(
                diag("dereference of raw pointer is unsafe"),
                bit,
                &files,
                &mut data,
            )
            .unwrap();
        }
        record(
            diag("use of mutable static is unsafe"),
            2,
            &files,
            &mut data,
        )
        .unwrap();
        let path = "sdk/lib/rust/x.rs";
        let ev = &data[path];
        let mut report = Report {
            include_sites: true,
            ..Report::default()
        };
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let tree = crate::rust_syntax::parse(&mut p, src).unwrap();
        inventory(tree.root_node(), src, path, ev, &mut report);
        assert_eq!(ev.implicit.len(), 1);
        assert_eq!(report.locations[path].len(), 2);
        let loc = report.locations[path]
            .iter()
            .find(|s| s.kind == "raw_deref")
            .unwrap();
        assert_eq!(loc.access, Some("store"));
        assert_eq!(
            (loc.line, loc.byte_column, loc.config_mask),
            (2, start - 5, 3)
        );
        assert_eq!(
            category(
                "call to unsafe function `core::ptr::const_ptr::<impl *const T>::add` is unsafe"
            ),
            "pointer_offset"
        );
        assert_eq!(
            category("call to unsafe function `Driver::add` is unsafe"),
            "unsafe_call"
        );
        assert_eq!(category("unknown"), "other");
        assert!(classify("static S:[u8;1]=unsafe{[1]};", HOST)
            .edits
            .is_empty());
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
