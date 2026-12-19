//! `guid-port`: retire a cargo cell's `guid.c`, the `#include <initguid.h>` TU that instantiates
//! every `DEFINE_GUID` of the headers it includes.
//!
//! The values come from the OBJECT the C compiler emitted, on every built arch, read by
//! [`crate::guidlib::object_guids`]. They are never recalled or re-parsed from headers, and the
//! arches must agree byte for byte. Only the GUIDs the module still references are kept:
//!
//! - names its Rust body crate mentions (a word match over its `src/`, a superset; a name it
//!   needs and does not mention cannot exist, because the body is the only Rust that links), and
//! - names another C object of the same `<target>_shims` library leaves undefined.
//!
//! Each kept GUID is then either an engine GUID library's (a per-object `CRATES` crate that
//! defines the same name with the same bytes; it is linked as `engine:<lib>`, one archive member
//! per GUID, so nothing else comes with it), or generated into the body crate as
//! `src/guid_data.rs`. The same name with different bytes is an error, never a choice.
//!
//! `--write` makes the edits: the generated file and its `pub mod`, the TU out of the cell's
//! `c_from_compile_db` list and the CMake OBJECT library (both deleted, with the library's clib
//! recipes, when it was the last TU), and the engine libraries into each `link_order` line ahead
//! of `"body"`. Every edit matches an exact pattern or refuses: a cell this cannot read is
//! reported, not guessed at.
use crate::guidlib::Layout;
use crate::guidlib::{format_guid, object_data, CRATES};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const IMAGE_FILE_MACHINE_I386: u16 = 0x014c;
const IMAGE_SYM_CLASS_EXTERNAL: u8 = 2;

/// What one cell's `guid.c` becomes.
#[derive(Debug, Default)]
pub struct Plan {
    pub cell: String,
    pub shims: String,
    /// Repo-relative path of the GUID TU.
    pub tu: String,
    pub body: String,
    /// GUIDs the TU defines (all arches agree).
    pub defined: usize,
    /// Kept GUIDs an engine library supplies, by library.
    pub engine: BTreeMap<String, BTreeSet<String>>,
    /// Kept GUIDs (16 bytes) and DEVPROPKEYs (20) no library has: generated into the body.
    pub local: BTreeMap<String, Vec<u8>>,
    /// Other TUs of the same OBJECT library (they stay).
    pub other_tus: Vec<String>,
    /// Kept GUIDs the body crate already defines, with the C's bytes.
    pub in_body: BTreeSet<String>,
}

fn u16_at(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| format!("truncated at {o}"))
}

fn u32_at(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| format!("truncated at {o}"))
}

/// The external symbols a COFF object references but does not define (i386 names undecorated).
pub fn object_undefined(what: &str, obj: &[u8]) -> Result<BTreeSet<String>, String> {
    let machine = u16_at(obj, 0)?;
    if machine == 0 && u16_at(obj, 2)? == 0xffff {
        return Err(format!("{what}: bigobj COFF is not supported"));
    }
    let symtab = u32_at(obj, 8)? as usize;
    let nsyms = u32_at(obj, 12)? as usize;
    let strtab = symtab + nsyms * 18;
    let cstr = |b: &[u8]| {
        String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
            .into_owned()
    };
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < nsyms {
        let s = obj
            .get(symtab + i * 18..symtab + i * 18 + 18)
            .ok_or_else(|| format!("{what}: truncated symbol table"))?;
        let name = if u32_at(s, 0)? == 0 {
            let o = strtab + u32_at(s, 4)? as usize;
            obj.get(o..)
                .map(cstr)
                .ok_or_else(|| format!("{what}: string offset out of range"))?
        } else {
            cstr(&s[..8])
        };
        let secno = u16_at(s, 12)?;
        // Section 0 with value 0 is an undefined reference (a nonzero value is a COMMON).
        if secno == 0 && u32_at(s, 8)? == 0 && s[16] == IMAGE_SYM_CLASS_EXTERNAL {
            let plain = if machine == IMAGE_FILE_MACHINE_I386 {
                name.strip_prefix('_').unwrap_or(&name).to_string()
            } else {
                name
            };
            out.insert(plain);
        }
        i += 1 + s[17] as usize;
    }
    Ok(out)
}

/// The GUIDs of one generated per-object GUID crate's `defs.rs`, as rendered by
/// [`crate::guidlib::render`]: `pub static NAME: crate::Guid = crate::Guid { data1: .. };`.
pub fn parse_defs(text: &str) -> Result<BTreeMap<String, [u8; 16]>, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("pub static ") else {
            continue;
        };
        let (name, rest) = rest
            .split_once(':')
            .ok_or_else(|| format!("unreadable defs line: {line}"))?;
        let field = |key: &str| -> Result<&str, String> {
            let at = rest
                .find(&format!("{key}: "))
                .ok_or_else(|| format!("{name}: no {key}"))?
                + key.len()
                + 2;
            let tail = &rest[at..];
            let end = tail.find([',', ' ', ']']).unwrap_or(tail.len());
            Ok(&tail[..end])
        };
        let hex = |s: &str| -> Result<u64, String> {
            u64::from_str_radix(s.trim_start_matches("0x"), 16).map_err(|e| format!("{name}: {e}"))
        };
        let mut b = [0u8; 16];
        b[0..4].copy_from_slice(&(hex(field("data1")?)? as u32).to_le_bytes());
        b[4..6].copy_from_slice(&(hex(field("data2")?)? as u16).to_le_bytes());
        b[6..8].copy_from_slice(&(hex(field("data3")?)? as u16).to_le_bytes());
        let d4 = rest
            .split_once("data4: [")
            .and_then(|(_, t)| t.split_once(']'))
            .ok_or_else(|| format!("{name}: no data4"))?
            .0;
        let d4: Vec<u8> = d4
            .split(',')
            .map(|x| hex(x.trim()).map(|v| v as u8))
            .collect::<Result<_, _>>()?;
        if d4.len() != 8 {
            return Err(format!("{name}: data4 has {} bytes", d4.len()));
        }
        b[8..].copy_from_slice(&d4);
        out.insert(name.trim().to_string(), b);
    }
    Ok(out)
}

/// Every engine GUID library (per-object crates; the kernel's flat guids-rust is not one).
fn engine_libs(root: &Path) -> Result<Vec<(String, BTreeMap<String, [u8; 16]>)>, String> {
    let mut out = Vec::new();
    for c in CRATES.iter().filter(|c| c.layout == Layout::PerObject) {
        let p = crate::guidlib::defs_path(root, c);
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let lib = c.krate.trim_end_matches("-rust").to_string();
        out.push((lib, parse_defs(&text)?));
    }
    Ok(out)
}

/// One compile_commands entry: repo-relative source and build-relative object.
pub(crate) fn compile_entries(root: &Path, arch: &str) -> Result<Vec<(String, String)>, String> {
    let db = root.join(format!("build-{arch}/compile_commands.json"));
    let raw = std::fs::read(&db).map_err(|e| {
        format!(
            "{}: {e}\nfix: ./vibeos-cli build --arch {arch}",
            db.display()
        )
    })?;
    let json: serde_json::Value =
        serde_json::from_slice(&raw).map_err(|e| format!("{}: {e}", db.display()))?;
    let canon = "/tmp/vibeos/";
    let here = format!("{}/", root.display());
    let mut out = Vec::new();
    for e in json.as_array().ok_or("compile_commands is not an array")? {
        let file = e["file"].as_str().unwrap_or("");
        let file = file
            .strip_prefix(canon)
            .or_else(|| file.strip_prefix(here.as_str()))
            .unwrap_or(file)
            .to_string();
        let output = e["output"].as_str().unwrap_or("").replace('\\', "/");
        out.push((file, output));
    }
    Ok(out)
}

/// Identifiers (`[A-Za-z_][A-Za-z0-9_]*`) used anywhere in a crate's `src/`.
fn crate_words(src: &Path) -> Result<BTreeSet<String>, String> {
    let mut words = BTreeSet::new();
    let mut stack = vec![src.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                // The file this tool writes must not vouch for itself on a re-run.
                if p.file_name().is_some_and(|n| n == "guid_data.rs") {
                    continue;
                }
                let text =
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let mut cur = String::new();
                for c in text.chars().chain(std::iter::once(' ')) {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        cur.push(c);
                    } else if !cur.is_empty() {
                        words.insert(std::mem::take(&mut cur));
                    }
                }
            }
        }
    }
    Ok(words)
}

/// The cell's `c_from_compile_db("<shims>", &[...])` list and `rust_staticlib("<body>")`.
pub fn read_cell(build_rs: &str) -> Result<(String, Vec<String>, Option<String>), String> {
    let at = build_rs
        .find(".c_from_compile_db(\"")
        .ok_or("no c_from_compile_db: the cell compiles no C")?;
    let rest = &build_rs[at + ".c_from_compile_db(\"".len()..];
    let (shims, rest) = rest.split_once('"').ok_or("unreadable c_from_compile_db")?;
    let list = rest
        .split_once("&[")
        .and_then(|(_, t)| t.split_once(']'))
        .ok_or("unreadable c_from_compile_db list")?
        .0;
    let tus = list
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let body = build_rs
        .split_once(".rust_staticlib(\"")
        .and_then(|(_, t)| t.split_once('"'))
        .map(|(b, _)| b.to_string());
    Ok((shims.to_string(), tus, body))
}

/// A TU is a GUID TU when its file name says so (`guid.c`, `guid.cpp`, `*_guid.c`).
fn is_guid_tu(tu: &str) -> bool {
    let name = tu.rsplit('/').next().unwrap_or(tu);
    let stem = name.split('.').next().unwrap_or(name).to_ascii_lowercase();
    stem == "guid" || stem.ends_with("_guid") || stem == "guids"
}

/// The plan for one cell (`<name>-cargo`).
pub fn plan(root: &Path, arches: &[&str], cell: &str) -> Result<Plan, String> {
    let build_rs = root.join(format!("sdk/lib/rust/{cell}/build.rs"));
    let text =
        std::fs::read_to_string(&build_rs).map_err(|e| format!("{}: {e}", build_rs.display()))?;
    let (shims, tus, body) = read_cell(&text).map_err(|e| format!("{cell}: {e}"))?;
    let guid_tus: Vec<&String> = tus.iter().filter(|t| is_guid_tu(t)).collect();
    let tu = match guid_tus.as_slice() {
        [one] => (*one).clone(),
        [] => return Err(format!("{cell}: no GUID TU among {}", tus.join(", "))),
        _ => return Err(format!("{cell}: several GUID TUs; one at a time")),
    };
    let body = body.ok_or_else(|| {
        format!("{cell}: no Rust body (the module is still C; its {tu} goes when it flips)")
    })?;
    let other_tus: Vec<String> = tus.iter().filter(|t| **t != tu).cloned().collect();

    // The TU's GUIDs, per arch, and what the other TUs leave undefined.
    let mut defined: Option<(String, BTreeMap<String, Vec<u8>>)> = None;
    let mut wanted_by_c = BTreeSet::new();
    let mut read_any = false;
    for &arch in arches {
        let build = root.join(format!("build-{arch}"));
        if !build.join("compile_commands.json").is_file() {
            continue;
        }
        let entries = compile_entries(root, arch)?;
        let obj_of = |src: &str| -> Option<PathBuf> {
            entries
                .iter()
                .find(|(f, o)| f == src && o.contains(&format!("/{shims}.dir/")))
                .map(|(_, o)| build.join(o))
        };
        let Some(obj) = obj_of(&tu) else {
            // A TU an arch does not build (none of ours today) is not a disagreement.
            continue;
        };
        let bytes = std::fs::read(&obj).map_err(|e| {
            format!(
                "{}: {e}\nfix: ./vibeos-cli build --arch {arch}",
                obj.display()
            )
        })?;
        read_any = true;
        let mut map = BTreeMap::new();
        for (name, b) in object_data(&tu, &bytes, &[16, 20])? {
            if let Some(prev) = map.insert(name.clone(), b.clone()) {
                if prev != b {
                    return Err(format!("{tu} on {arch}: {name} defined twice, differently"));
                }
            }
        }
        match &defined {
            None => defined = Some((arch.to_string(), map)),
            Some((a0, m0)) => {
                if *m0 != map {
                    let diff = m0
                        .keys()
                        .chain(map.keys())
                        .find(|n| m0.get(*n) != map.get(*n))
                        .cloned()
                        .unwrap_or_default();
                    return Err(format!(
                        "{tu}: {a0} and {arch} disagree on {diff}: GUID data cannot differ by arch"
                    ));
                }
            }
        }
        for other in &other_tus {
            if let Some(o) = obj_of(other) {
                let b = std::fs::read(&o).map_err(|e| format!("{}: {e}", o.display()))?;
                wanted_by_c.extend(object_undefined(other, &b)?);
            }
        }
    }
    if !read_any {
        return Err(format!(
            "{cell}: {tu} has no compiled object on any of {} (fix: ./vibeos-cli build --arch amd64)",
            arches.join("/")
        ));
    }
    let (_, defined) = defined.expect("read_any");

    let words = crate_words(&root.join(format!("sdk/lib/rust/{body}/src")))?;
    let body_defs = crate_guid_defs(&root.join(format!("sdk/lib/rust/{body}/src")))?;
    let engines = engine_libs(root)?;
    let mut p = Plan {
        cell: cell.to_string(),
        shims,
        tu,
        body,
        defined: defined.len(),
        other_tus,
        ..Plan::default()
    };
    for (name, bytes) in &defined {
        if !words.contains(name) && !wanted_by_c.contains(name) {
            continue;
        }
        // The body already defines it (a translated INITGUID block): a second definition is a
        // duplicate symbol, and a different value is a translation bug to fix, not to choose.
        if let Some(b) = body_defs.get(name) {
            if b[..] != bytes[..] {
                return Err(format!(
                    "{name}: {} defines {} but {} defines {}",
                    p.tu,
                    format_guid(bytes[..16].try_into().expect("16")),
                    p.body,
                    format_guid(b)
                ));
            }
            p.in_body.insert(name.clone());
            continue;
        }
        let mut found = None;
        // A DEVPROPKEY is in no engine library; only a GUID can be another library's.
        for (lib, map) in engines.iter().filter(|_| bytes.len() == 16) {
            match map.get(name) {
                Some(b) if b[..] == bytes[..] => {
                    found = Some(lib.clone());
                    break;
                }
                Some(b) => {
                    return Err(format!(
                        "{name}: {} defines {} but engine:{lib} has {}",
                        p.tu,
                        format_guid(bytes[..16].try_into().expect("16")),
                        format_guid(b)
                    ))
                }
                None => {}
            }
        }
        match found {
            Some(lib) => {
                p.engine.entry(lib).or_default().insert(name.clone());
            }
            None => {
                p.local.insert(name.clone(), bytes.clone());
            }
        }
    }
    Ok(p)
}

/// The `#[no_mangle]` GUID statics a crate's `src/` already defines (other than the
/// `guid_data.rs` this tool writes), as `pub static NAME: T = T { Data1: 0x.., Data2: 0x..,
/// Data3: 0x.., Data4: [0x.., ...] }` on one line, by name.
fn crate_guid_defs(src: &Path) -> Result<BTreeMap<String, [u8; 16]>, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![src.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs")
                || p.file_name().is_some_and(|n| n == "guid_data.rs")
            {
                continue;
            }
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let mut prev = "";
            for l in text.lines() {
                if prev.trim() == "#[no_mangle]" {
                    if let Some((name, g)) = parse_guid_static(l) {
                        out.insert(name, g);
                    }
                }
                prev = l;
            }
        }
    }
    Ok(out)
}

/// `pub static NAME: T = T { Data1: 0x.., Data2: 0x.., Data3: 0x.., Data4: [..] };` (field
/// names in either case) as the 16 bytes `DEFINE_GUID` lays out.
pub fn parse_guid_static(l: &str) -> Option<(String, [u8; 16])> {
    let rest = l.trim().strip_prefix("pub static ")?;
    let (name, rest) = rest.split_once(':')?;
    let body = rest.split_once('{')?.1.split_once('}')?.0;
    let mut nums = Vec::new();
    for tok in
        body.split(|c: char| c == ',' || c == '[' || c == ']' || c == ':' || c.is_whitespace())
    {
        if let Some(h) = tok.strip_prefix("0x") {
            nums.push(u32::from_str_radix(h, 16).ok()?);
        }
    }
    if nums.len() != 11 {
        return None;
    }
    let mut g = [0u8; 16];
    g[..4].copy_from_slice(&nums[0].to_le_bytes());
    g[4..6].copy_from_slice(&(u16::try_from(nums[1]).ok()?).to_le_bytes());
    g[6..8].copy_from_slice(&(u16::try_from(nums[2]).ok()?).to_le_bytes());
    for i in 0..8 {
        g[8 + i] = u8::try_from(nums[3 + i]).ok()?;
    }
    Some((name.trim().to_string(), g))
}

/// The body crate's `src/guid_data.rs` for a plan's local GUIDs and DEVPROPKEYs.
pub fn render_local(p: &Plan) -> String {
    let keys = p.local.values().any(|b| b.len() == 20);
    let mut s = format!(
        "//! The GUIDs{keys} {cell} still needs from `{tu}` that no engine GUID library has,\n\
         //! generated by `tools/codegen guid-port {cell} --write` from the compiled object (identical\n\
         //! on every built arch). Do not edit: regenerate.\n\
         \n\
         /// Win32 `GUID`, the layout `DEFINE_GUID` emits.\n\
         #[repr(C)]\n\
         pub struct Guid {{\n    pub data1: u32,\n    pub data2: u16,\n    pub data3: u16,\n    pub data4: [u8; 8],\n}}\n",
        keys = if keys { " and DEVPROPKEYs" } else { "" },
        cell = p.cell,
        tu = p.tu
    );
    if keys {
        s += "\n/// devpropdef.h `DEVPROPKEY`: `{ DEVPROPGUID fmtid; DEVPROPID pid; }`, the layout\n\
              /// `DEFINE_DEVPROPKEY` emits.\n#[repr(C)]\npub struct DevPropKey {\n    pub fmtid: Guid,\n    pub pid: u32,\n}\n";
    }
    for (name, b) in &p.local {
        let guid = format!(
            "Guid {{ data1: 0x{:08x}, data2: 0x{:04x}, data3: 0x{:04x}, data4: [{}] }}",
            u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            u16::from_le_bytes([b[4], b[5]]),
            u16::from_le_bytes([b[6], b[7]]),
            b[8..16]
                .iter()
                .map(|x| format!("0x{x:02x}"))
                .collect::<Vec<_>>()
                .join(", "),
        );
        s += &if b.len() == 20 {
            let pid = u32::from_le_bytes([b[16], b[17], b[18], b[19]]);
            format!("\n#[no_mangle]\npub static {name}: DevPropKey = DevPropKey {{ fmtid: {guid}, pid: {pid} }};\n")
        } else {
            format!("\n#[no_mangle]\npub static {name}: Guid = {guid};\n")
        };
    }
    s
}

/// The cell's build.rs with `tu` out of the c_from_compile_db list (the call and its
/// `whole_c_objects` gone when it was the last), and `libs` into every link_order line.
pub fn edit_build_rs(text: &str, shims: &str, tu: &str, libs: &[String]) -> Result<String, String> {
    let call = format!(".c_from_compile_db(\"{shims}\", &[");
    let at = text.find(&call).ok_or("no c_from_compile_db call")?;
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[at..].find('\n').map_or(text.len(), |i| at + i + 1);
    let line = &text[line_start..line_end];
    let list_start = line.find("&[").ok_or("no list")? + 2;
    let list_end = line[list_start..].find(']').ok_or("no list end")? + list_start;
    let items: Vec<&str> = line[list_start..list_end]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let quoted = format!("\"{tu}\"");
    if !items.contains(&quoted.as_str()) {
        return Err(format!("{tu} is not in the c_from_compile_db list"));
    }
    let kept: Vec<&str> = items.into_iter().filter(|s| *s != quoted).collect();
    let mut out = String::new();
    out += &text[..line_start];
    if !kept.is_empty() {
        out += &line[..list_start];
        out += &kept.join(", ");
        out += &line[list_end..];
    }
    out += &text[line_end..];
    if kept.is_empty() {
        let whole = format!(".whole_c_objects(\"{shims}\")");
        if let Some(w) = out.find(&whole) {
            let s = out[..w].rfind('\n').map_or(0, |i| i + 1);
            let e = out[w..].find('\n').map_or(out.len(), |i| w + i + 1);
            if out[s..e].trim() != whole {
                return Err(format!("{whole} shares its line with other calls"));
            }
            out.replace_range(s..e, "");
        }
    }
    if libs.is_empty() {
        return Ok(out);
    }
    // Every `"<arch>" => &[ ... ]` arm of the link_order table gains the libraries before "body".
    let table = out
        .find("let link_order: &[&str] = match")
        .ok_or("no link_order table to add the engine GUID libraries to")?;
    let table_end = out[table..]
        .find("};")
        .ok_or("unterminated link_order table")?
        + table;
    let mut edited = String::new();
    let mut arms = 0;
    for l in out[table..table_end].split_inclusive('\n') {
        if l.contains("=> &[") {
            arms += 1;
            let mut l = l.to_string();
            for lib in libs.iter().rev() {
                let tok = format!("\"engine:{lib}\"");
                if l.contains(&tok) {
                    continue;
                }
                let mut at = l
                    .find("\"body\"")
                    .ok_or_else(|| format!("a link_order arm has no \"body\": {}", l.trim()))?;
                // Never inside a `--whole-archive` bracket around the body: that would link
                // every GUID of the library, not the referenced ones.
                let opener = "\"-Wl,--whole-archive\", ";
                if l[..at].ends_with(opener) {
                    at -= opener.len();
                }
                l.insert_str(at, &format!("{tok}, "));
            }
            edited += &l;
        } else {
            edited += l;
        }
    }
    if arms == 0 {
        return Err("the link_order table has no arch arms".into());
    }
    out.replace_range(table..table_end, &edited);
    Ok(out)
}

/// The module's CMakeLists.txt with `file` (relative to its directory) out of
/// `add_library(<shims> OBJECT ...)`. When it was the last source, the library goes too: its
/// one-line `target_*`/`add_dependencies` statements and its name in `EXTRA_DEPENDS`.
/// Returns the text and whether the library was deleted.
pub fn edit_cmake(text: &str, shims: &str, file: &str) -> Result<(String, bool), String> {
    // No trailing space: the sources may start on the next line (`OBJECT\n    a.c`).
    let head = format!("add_library({shims} OBJECT");
    let at = text
        .find(&head)
        .ok_or_else(|| format!("no `{head}...)` in the CMakeLists"))?;
    let close = text[at..].find(')').ok_or("unterminated add_library")? + at;
    let args: Vec<&str> = text[at + head.len()..close].split_whitespace().collect();
    if !args.contains(&file) {
        return Err(format!("{file} is not a source of {shims}"));
    }
    let kept: Vec<&str> = args.into_iter().filter(|a| *a != file).collect();
    if !kept.is_empty() {
        let mut out = text.to_string();
        out.replace_range(at..close, &format!("{head} {}", kept.join(" ")));
        return Ok((out, false));
    }
    // Each statement whose first argument is the library goes whole, to its balanced `)`,
    // except that its compile DEFINITIONS outlive it: they are how the module's C means to be
    // compiled, and with no C compiled in the directory any more the lint scanners' derived
    // probe (vibeos-lint `derived_argv`) rebuilds the C twin's command from the CMakeLists
    // alone. Dropping cdrom's `WDF_DEVICE_NO_WDMSEC_H` made every probe of its C fail.
    let mut out = String::new();
    let mut depth: Option<i32> = None;
    let mut defs_stmt: Option<String> = None;
    let carry = |stmt: &str| -> String {
        let inner =
            &stmt[stmt.find('(').map_or(0, |i| i + 1)..stmt.rfind(')').unwrap_or(stmt.len())];
        let words: Vec<&str> = inner
            .split_whitespace()
            .skip(1)
            .filter(|w| !matches!(*w, "PRIVATE" | "PUBLIC" | "INTERFACE"))
            .collect();
        let indent = &stmt[..stmt.len() - stmt.trim_start().len()];
        if words.is_empty() {
            return String::new();
        }
        format!(
            "{indent}# {shims}'s definitions, kept for the C twin's lint probe (no C compiles here now).\n\
             {indent}add_compile_definitions({})\n",
            words.join(" ")
        )
    };
    for l in text.split_inclusive('\n') {
        if let Some(d) = depth.as_mut() {
            *d += l.matches('(').count() as i32 - l.matches(')').count() as i32;
            if let Some(st) = defs_stmt.as_mut() {
                *st += l;
            }
            if *d <= 0 {
                depth = None;
                if let Some(st) = defs_stmt.take() {
                    out += &carry(&st);
                }
            }
            continue;
        }
        let t = l.trim_start();
        let names_lib = [
            "add_library(",
            "target_link_libraries(",
            "target_compile_definitions(",
            "target_compile_options(",
            "target_include_directories(",
            "add_dependencies(",
            "set_source_files_properties(",
        ]
        .iter()
        .any(|c| {
            t.strip_prefix(c)
                .is_some_and(|r| r.split_whitespace().next() == Some(shims))
        });
        if names_lib {
            let d = l.matches('(').count() as i32 - l.matches(')').count() as i32;
            let defs = t.starts_with("target_compile_definitions(");
            if d > 0 {
                depth = Some(d);
                if defs {
                    defs_stmt = Some(l.to_string());
                }
            } else if defs {
                out += &carry(l);
            }
            continue;
        }
        out += l;
    }
    if depth.is_some() {
        return Err(format!("a statement naming {shims} never closes"));
    }
    // An `if(...)` whose whole body was those statements is now an empty pair: drop it.
    loop {
        let lines: Vec<&str> = out.split_inclusive('\n').collect();
        let empty = (0..lines.len().saturating_sub(1)).find(|&i| {
            lines[i].trim_start().starts_with("if(") && lines[i + 1].trim() == "endif()"
        });
        let Some(i) = empty else { break };
        out = lines[..i].concat() + &lines[i + 2..].concat();
    }
    // Its name in an EXTRA_DEPENDS list (the cargo module's build dependency).
    let needle = format!(" {shims}");
    let mut res = String::new();
    for l in out.split_inclusive('\n') {
        if l.contains("EXTRA_DEPENDS") && l.contains(&needle) {
            res += &l.replacen(&needle, "", 1);
        } else {
            res += l;
        }
    }
    if res.contains(&format!("{shims} ")) || res.contains(&format!("{shims})")) {
        let line = res
            .lines()
            .find(|l| l.contains(shims) && !l.trim_start().starts_with('#'))
            .map(str::to_string);
        if let Some(line) = line {
            return Err(format!(
                "{shims} is still named after the edit: {}",
                line.trim()
            ));
        }
    }
    Ok((res, true))
}

/// `lib.rs` with `pub mod guid_data;` after its last top-level module DECLARATION (`mod x;`,
/// never the opening line of an inline `mod x {` block), else at the end.
pub fn add_mod_decl(lib: &str, cell: &str) -> String {
    let mut lines: Vec<&str> = lib.lines().collect();
    let is_decl = |l: &str| {
        (l.starts_with("pub mod ") || l.starts_with("mod "))
            && l.split("//").next().unwrap_or("").trim_end().ends_with(';')
    };
    let pos = lines
        .iter()
        .rposition(|l| is_decl(l))
        .map_or(lines.len(), |i| i + 1);
    let decl = format!("pub mod guid_data; // generated: tools/codegen guid-port {cell}");
    lines.insert(pos, &decl);
    lines.join("\n") + "\n"
}

/// The `.cmake` in `dir` whose function defines `add_library(${_target}_shims OBJECT ...)`.
pub(crate) fn template_cmake(root: &Path, dir: &str) -> Result<PathBuf, String> {
    let d = root.join(dir);
    let mut hits = Vec::new();
    for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|x| x == "cmake")
            && std::fs::read_to_string(&p).is_ok_and(|t| t.contains(TEMPLATE_HEAD))
        {
            hits.push(p);
        }
    }
    match hits.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(format!(
            "no CMakeLists `add_library(<shims> OBJECT ...)` and no {dir}/*.cmake with `{TEMPLATE_HEAD}`"
        )),
        _ => Err(format!("{dir} has more than one *.cmake with `{TEMPLATE_HEAD}`")),
    }
}

const TEMPLATE_HEAD: &str = "add_library(${_target}_shims OBJECT";

/// A versioned family's template with `${_srcdir}/<file>` commented out of its
/// `add_library(${_target}_shims OBJECT` list, in the `# replaced by Rust (<note>)` form the
/// cohab census reads. The source must stand alone on its line. Idempotent: every cell of the
/// family runs this on the same file, and the second finds the line already commented.
pub fn edit_cmake_template(text: &str, file: &str, note: &str) -> Result<String, String> {
    let at = text.find(TEMPLATE_HEAD).ok_or("no template add_library")?;
    let src = format!("${{_srcdir}}/{file}");
    let done = format!("# {src}  # replaced by Rust");
    let mut out = String::with_capacity(text.len());
    let (mut found, mut pos, mut in_list) = (false, 0usize, false);
    for l in text.split_inclusive('\n') {
        pos += l.len();
        if pos > at && !in_list && l.contains(TEMPLATE_HEAD) {
            in_list = true;
        } else if in_list && l.trim() == ")" {
            in_list = false;
        } else if in_list && l.trim() == src {
            let indent = &l[..l.len() - l.trim_start().len()];
            out += &format!("{indent}{done} ({note})\n");
            found = true;
            continue;
        } else if in_list && l.trim_start().starts_with(&done) {
            found = true;
        }
        out += l;
    }
    if !found {
        return Err(format!(
            "{src} is not a source of the ${{_target}}_shims template"
        ));
    }
    Ok(out)
}

/// Apply a plan to the tree.
pub fn write(root: &Path, p: &Plan) -> Result<Vec<PathBuf>, String> {
    let mut touched = Vec::new();
    let cell_dir = root.join(format!("sdk/lib/rust/{}", p.cell));
    let build_rs = cell_dir.join("build.rs");
    let text = std::fs::read_to_string(&build_rs).map_err(|e| e.to_string())?;
    let libs: Vec<String> = p.engine.keys().cloned().collect();
    let new_build = edit_build_rs(&text, &p.shims, &p.tu, &libs)?;

    let (dir, file) = p.tu.rsplit_once('/').ok_or("TU path has no directory")?;
    let mut cmake = root.join(dir).join("CMakeLists.txt");
    let mut ctext =
        std::fs::read_to_string(&cmake).map_err(|e| format!("{}: {e}", cmake.display()))?;
    let (new_cmake, lib_gone) = if ctext.contains(&format!("add_library({} OBJECT", p.shims)) {
        edit_cmake(&ctext, &p.shims, file)?
    } else {
        // A versioned family's targets come from one function in a `.cmake` beside the TU
        // (d3dx9_NN: d3dx9_36/d3dx9.cmake), so every cell of the family edits the same line.
        cmake = template_cmake(root, dir)?;
        ctext = std::fs::read_to_string(&cmake).map_err(|e| format!("{}: {e}", cmake.display()))?;
        let note = format!(
            "generated: tools/codegen guid-port {}, into the body's guid_data.rs",
            p.cell
        );
        (edit_cmake_template(&ctext, file, &note)?, false)
    };

    let lib_rs = root.join(format!("sdk/lib/rust/{}/src/lib.rs", p.body));
    let mut new_lib = None;
    if !p.local.is_empty() {
        let lt =
            std::fs::read_to_string(&lib_rs).map_err(|e| format!("{}: {e}", lib_rs.display()))?;
        if !lt.contains("mod guid_data;") {
            new_lib = Some(add_mod_decl(&lt, &p.cell));
        }
    }

    // Every edit computed; now write.
    std::fs::write(&build_rs, new_build).map_err(|e| e.to_string())?;
    touched.push(build_rs);
    std::fs::write(&cmake, new_cmake).map_err(|e| e.to_string())?;
    touched.push(cmake);
    if !p.local.is_empty() {
        let gd = root.join(format!("sdk/lib/rust/{}/src/guid_data.rs", p.body));
        std::fs::write(&gd, render_local(p)).map_err(|e| e.to_string())?;
        touched.push(gd);
        if let Some(t) = new_lib {
            std::fs::write(&lib_rs, t).map_err(|e| e.to_string())?;
            touched.push(lib_rs);
        }
    }
    if lib_gone {
        for arch in ["i386", "amd64", "arm64"] {
            let r = root.join(format!(
                "sdk/lib/rust/reactos-link/clibs/{arch}/{}.recipe",
                p.shims
            ));
            if r.is_file() {
                std::fs::remove_file(&r).map_err(|e| format!("{}: {e}", r.display()))?;
                touched.push(r);
            }
        }
    }
    Ok(touched)
}

/// Every cell whose c_from_compile_db list carries a GUID TU.
pub fn survey(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let dir = root.join("sdk/lib/rust");
    for e in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let p = e.map_err(|e| e.to_string())?.path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if !name.ends_with("-cargo") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(p.join("build.rs")) else {
            continue;
        };
        if let Ok((_, tus, _)) = read_cell(&text) {
            if tus.iter().any(|t| is_guid_tu(t)) {
                out.push(name);
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFS: &str = "mod GUID_X {\n    #[no_mangle]\n    pub static GUID_X: crate::Guid = crate::Guid { data1: 0x3a8d0384, data2: 0x6505, data3: 0x40ca, data4: [0xbc, 0x39, 0x56, 0xc1, 0x5f, 0x8c, 0x5f, 0xed] }; // x.c.obj\n}\n";

    #[test]
    fn defs_parse_to_the_bytes_define_guid_emits() {
        let m = parse_defs(DEFS).unwrap();
        let b = m["GUID_X"];
        assert_eq!(&b[0..4], &0x3a8d0384u32.to_le_bytes());
        assert_eq!(&b[4..6], &0x6505u16.to_le_bytes());
        assert_eq!(&b[8..], &[0xbc, 0x39, 0x56, 0xc1, 0x5f, 0x8c, 0x5f, 0xed]);
    }

    const CELL: &str = r#"    let link_order: &[&str] = match arch.as_str() {
        "x86" => &["engine:pseh", "import:ntoskrnl", "body", "engine:chkstk"],
        "x86_64" => &["import:ntoskrnl", "body"],
        _ => unreachable!(),
    };
    link
        .rust_staticlib("x-rust")
        .c_from_compile_db("x_shims", &["d/rust_varargs_shim.c", "d/guid.c"])
        .rc("d/x.rc", a, b, c)
"#;

    #[test]
    fn the_cell_is_read_and_the_guid_tu_found() {
        let (shims, tus, body) = read_cell(CELL).unwrap();
        assert_eq!(shims, "x_shims");
        assert_eq!(tus, ["d/rust_varargs_shim.c", "d/guid.c"]);
        assert_eq!(body.as_deref(), Some("x-rust"));
        assert!(is_guid_tu("d/guid.c") && is_guid_tu("v/guid.cpp") && !is_guid_tu("d/guidance.c"));
    }

    #[test]
    fn a_guid_tu_leaves_the_list_and_the_engine_library_joins_every_arm_before_body() {
        let out = edit_build_rs(CELL, "x_shims", "d/guid.c", &["wdmguid".into()]).unwrap();
        assert!(out.contains(r#".c_from_compile_db("x_shims", &["d/rust_varargs_shim.c"])"#));
        assert!(out.contains(r#""x86" => &["engine:pseh", "import:ntoskrnl", "engine:wdmguid", "body", "engine:chkstk"],"#));
        assert!(out.contains(r#""x86_64" => &["import:ntoskrnl", "engine:wdmguid", "body"],"#));
        // Idempotent on the table.
        let again = edit_build_rs(
            &out.replace(
                r#""d/rust_varargs_shim.c""#,
                r#""d/rust_varargs_shim.c", "d/guid.c""#,
            ),
            "x_shims",
            "d/guid.c",
            &["wdmguid".into()],
        )
        .unwrap();
        assert_eq!(again.matches("engine:wdmguid").count(), 2);
    }

    #[test]
    fn the_last_tu_takes_the_call_and_its_whole_c_objects_with_it() {
        let cell = "    link\n        .c_from_compile_db(\"y_shims\", &[\"d/guid.c\"])\n        .whole_c_objects(\"y_shims\")\n        .rc(x)\n";
        let out = edit_build_rs(cell, "y_shims", "d/guid.c", &[]).unwrap();
        assert_eq!(out, "    link\n        .rc(x)\n");
    }

    #[test]
    fn an_engine_library_goes_ahead_of_a_whole_archive_bracket_not_into_it() {
        let cell = CELL.replace(
            r#""import:ntoskrnl", "body""#,
            r#""-Wl,--whole-archive", "body", "-Wl,--no-whole-archive""#,
        );
        let out = edit_build_rs(&cell, "x_shims", "d/guid.c", &["uuid".into()]).unwrap();
        assert!(
            out.contains(r#""engine:uuid", "-Wl,--whole-archive", "body""#),
            "{out}"
        );
    }

    #[test]
    fn the_mod_declaration_goes_after_the_last_declaration_never_into_an_inline_block() {
        let lib =
            "pub mod types; // island\npub mod prelude;\n\npub mod aclui {\n    pub mod x;\n}\n";
        let out = add_mod_decl(lib, "aclui-cargo");
        assert!(
            out.starts_with("pub mod types; // island\npub mod prelude;\npub mod guid_data;"),
            "{out}"
        );
    }

    #[test]
    fn an_arm_without_body_refuses_rather_than_guessing_an_order() {
        let cell = CELL.replace(r#", "body"]"#, "]");
        assert!(edit_build_rs(&cell, "x_shims", "d/guid.c", &["uuid".into()]).is_err());
    }

    #[test]
    fn a_guid_the_body_already_defines_is_read_with_its_bytes() {
        let (n, g) = parse_guid_static("pub static GUID_X: GUID = GUID { Data1: 0x0af1d87e, Data2: 0xfcfe, Data3: 0x4188, Data4: [0xbd, 0xeb, 0xa7, 0x90, 0x64, 0x71, 0xcb, 0xe3] };").unwrap();
        assert_eq!(n, "GUID_X");
        assert_eq!(g[..4], [0x7e, 0xd8, 0xf1, 0x0a]);
        assert_eq!(g[15], 0xe3);
        assert!(parse_guid_static("    pub static GUID_X: GUID;").is_none());
    }
    #[test]
    fn a_versioned_template_comments_the_source_out_once() {
        let t = "function(f V)\n    add_library(${_target}_shims OBJECT\n        # ${_srcdir}/a.c  # replaced by Rust (x)\n        ${_srcdir}/guid.c\n        ${_srcdir}/rust_cohab_stub.c\n        )\nendfunction()\n";
        let o = edit_cmake_template(t, "guid.c", "generated: x_1").unwrap();
        assert!(o.contains("        # ${_srcdir}/guid.c  # replaced by Rust (generated: x_1)\n"));
        assert!(o.contains("        ${_srcdir}/rust_cohab_stub.c\n"));
        assert_eq!(
            edit_cmake_template(&o, "guid.c", "generated: x_2").unwrap(),
            o
        );
        assert!(edit_cmake_template(t, "other.c", "x").is_err());
    }
    #[test]
    fn cmake_keeps_the_other_sources_or_deletes_the_library_and_its_dependency() {
        let t = "add_library(x_shims OBJECT rust_varargs_shim.c guid.c)\ntarget_link_libraries(x_shims PRIVATE libntoskrnl)\nadd_cargo_module(x x-cargo x.sys\n    EXTRA_DEPENDS x_shims psdk)\n";
        let (o, gone) = edit_cmake(t, "x_shims", "guid.c").unwrap();
        assert!(!gone);
        assert!(o.starts_with("add_library(x_shims OBJECT rust_varargs_shim.c)\n"));
        let t1 = t.replace("rust_varargs_shim.c ", "");
        let (o, gone) = edit_cmake(&t1, "x_shims", "guid.c").unwrap();
        assert!(gone);
        assert_eq!(
            o,
            "add_cargo_module(x x-cargo x.sys\n    EXTRA_DEPENDS psdk)\n"
        );
    }

    #[test]
    fn a_multi_line_statement_naming_the_library_goes_to_its_balanced_paren() {
        let t = "add_library(x_shims OBJECT guid.c)\ntarget_compile_definitions(x_shims PRIVATE A\n    $<$<CONFIG:Debug>:B>)\nset(Y 1)\n";
        let (o, gone) = edit_cmake(t, "x_shims", "guid.c").unwrap();
        assert!(gone);
        assert_eq!(
            o,
            "# x_shims's definitions, kept for the C twin's lint probe (no C compiles here now).\n\
             add_compile_definitions(A $<$<CONFIG:Debug>:B>)\nset(Y 1)\n"
        );
        let guarded = "add_library(x_shims OBJECT guid.c)\nif(CLANG)\n    target_compile_options(x_shims PRIVATE -w)\nendif()\nset(Y 1)\n";
        assert_eq!(
            edit_cmake(guarded, "x_shims", "guid.c").unwrap().0,
            "set(Y 1)\n"
        );
        let open = "add_library(x_shims OBJECT guid.c)\ntarget_link_libraries(x_shims\n";
        assert!(edit_cmake(open, "x_shims", "guid.c").is_err());
    }

    /// cdrom: deleting the library with its definitions left the C twin unprobeable
    /// (`WDF_DEVICE_NO_WDMSEC_H` gone, so wdfdevice.h wanted wdmsec.h).
    #[test]
    fn the_last_tus_definitions_outlive_its_library() {
        let t = "add_library(x_shims OBJECT guid.c)\ntarget_compile_definitions(x_shims PRIVATE UNICODE _UNICODE)\nadd_cargo_module(x x-cargo x.sys)\n";
        let (o, gone) = edit_cmake(t, "x_shims", "guid.c").unwrap();
        assert!(gone);
        assert!(
            o.contains("add_compile_definitions(UNICODE _UNICODE)\n"),
            "{o}"
        );
        assert!(!o.contains("x_shims PRIVATE"), "{o}");
        // A definitions statement with nothing but a scope keyword carries nothing.
        let bare = t.replace("PRIVATE UNICODE _UNICODE", "PRIVATE");
        assert!(!edit_cmake(&bare, "x_shims", "guid.c")
            .unwrap()
            .0
            .contains("add_compile"));
    }

    #[test]
    fn edit_cmake_handles_sources_on_the_next_line() {
        let cml = "add_library(h_shims OBJECT\n    a.c\n    guid.c)\n";
        let (out, gone) = edit_cmake(cml, "h_shims", "guid.c").unwrap();
        assert!(!gone);
        assert!(out.contains("add_library(h_shims OBJECT a.c)"), "{out}");
        let (out, _) =
            edit_cmake("add_library(h_shims OBJECT a.c guid.c)\n", "h_shims", "a.c").unwrap();
        assert!(out.contains("add_library(h_shims OBJECT guid.c)"), "{out}");
    }
}
