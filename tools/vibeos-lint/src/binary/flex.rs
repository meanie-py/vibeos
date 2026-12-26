//! Post-link flexible-array bounds-panic reader, ported from tools/scan_flex_array_panic.py.
use crate::binary::{BinaryContext, CheckOutput};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What decides this module's per-binary findings (`BinaryContext::memo`).
fn memo_identity() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        crate::binary::rule_identity(&[("binary/flex.rs", include_bytes!("flex.rs"))])
    })
}

/// One binary's raw hits, memoized by content. `explain` output carries archive/image
/// detail, so it is never cached.
fn scan_file_memo(ctx: &BinaryContext, p: &Path, explain: bool) -> Result<Vec<Hit>, String> {
    if explain {
        return scan_file(ctx, p, true);
    }
    let v = ctx.memo(
        "scan_flex_array_panic",
        memo_identity(),
        &serde_json::json!({ "path": p }),
        || {
            Ok(serde_json::json!(scan_file(ctx, p, false)?
                .into_iter()
                .map(|h| serde_json::json!([h.symbol, h.context]))
                .collect::<Vec<_>>()))
        },
    )?;
    serde_json::from_value::<Vec<(String, Vec<String>)>>(v)
        .map(|hits| {
            hits.into_iter()
                .map(|(symbol, context)| Hit { symbol, context })
                .collect()
        })
        .map_err(|e| format!("findings cache for scan_flex_array_panic: {e}"))
}

const ARCHES: &[&str] = &["i386", "amd64", "arm64"];
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    symbol: String,
    context: Vec<String>,
}
#[derive(Default, Clone)]
struct Setup {
    length: Option<u64>,
    loc: Option<(String, i64)>,
    pushes: Vec<Option<u64>>,
    pending: Option<i64>,
    after_call: bool,
    page: Option<u64>,
}

#[derive(Clone, Default)]
struct Member {
    rdata: BTreeMap<i64, Vec<u8>>,
    syms: HashMap<String, (i64, u64)>,
}

#[derive(Clone, Default)]
struct ArchiveMembers {
    ordered: Vec<(String, Member)>,
}

impl ArchiveMembers {
    fn get(&self, name: &str) -> Option<&Member> {
        self.ordered.iter().find(|(n, _)| n == name).map(|(_, m)| m)
    }
    fn values(&self) -> impl Iterator<Item = &Member> {
        self.ordered.iter().map(|(_, m)| m)
    }
}

impl Member {
    fn section_of(&self, symbol: &str) -> Option<(&[u8], u64)> {
        if symbol == ".rdata" && self.rdata.len() == 1 {
            return self
                .rdata
                .values()
                .next()
                .map(|bytes| (bytes.as_slice(), 0));
        }
        let (section, value) = *self.syms.get(symbol)?;
        self.rdata
            .get(&section)
            .map(|bytes| (bytes.as_slice(), value))
    }
}

#[derive(Clone, Default)]
struct ImageRdata {
    base: u64,
    bytes: Vec<u8>,
}
fn rx(p: &str) -> &'static Regex {
    thread_local! {
        static PATTERNS: std::cell::RefCell<HashMap<String, &'static Regex>> =
            std::cell::RefCell::new(HashMap::new());
    }
    PATTERNS.with(|patterns| {
        *patterns
            .borrow_mut()
            .entry(p.to_owned())
            .or_insert_with(|| {
                Box::leak(Box::new(
                    crate::regexes::cached(p).expect("valid scanner regex"),
                ))
            })
    })
}

/// The name the allowlist has a symbol under. Only the new mangling says which copy of a
/// generic function it is (`function::<u16>`); an entry has always stood for all of them.
fn graded_name(symbol: String, arch: &str, decorated: bool) -> String {
    let name = crate::binary::normalize_symbol(symbol, arch, decorated);
    without_arguments(&name).to_owned()
}

/// A function's path without its own generic arguments, `krate::function::<u16>`'s last part.
fn without_arguments(name: &str) -> &str {
    let mut depth = 0;
    for (at, byte) in name.bytes().enumerate().rev() {
        match byte {
            // The `>` of `fn() -> u8` closes nothing.
            b'>' if at > 0 && name.as_bytes()[at - 1] == b'-' => {}
            b'>' => depth += 1,
            b'<' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return name[..at]
                .strip_suffix("::")
                .filter(|_| byte == b'<')
                .unwrap_or(name);
        }
    }
    name
}

fn hex(s: &str) -> Option<u64> {
    u64::from_str_radix(s, 16).ok()
}
fn parse_allowlist(path: &Path, arch: &str) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    let Ok(txt) = fs::read_to_string(path) else {
        return out;
    };
    for raw in txt.lines() {
        let l = raw.split('#').next().unwrap_or("").trim();
        if l.is_empty() {
            continue;
        }
        let mut line = l;
        if let Some(rest) = line.strip_prefix('@') {
            let Some((scope, r)) = rest.split_once(' ') else {
                continue;
            };
            if !scope.split(',').any(|a| a == arch) {
                continue;
            }
            line = r.trim();
        }
        let Some((c, s)) = line.split_once(':') else {
            continue;
        };
        out.insert((
            c.trim().to_owned(),
            graded_name(s.trim().to_owned(), arch, false),
        ));
    }
    out
}
fn is_graded(g: &BTreeSet<(String, String)>, c: &str, s: &str) -> bool {
    g.contains(&(c.to_owned(), s.to_owned())) || g.contains(&("*".into(), s.to_owned()))
}
fn declared_corpus(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("sdk/lib/rust");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("Cargo.toml").is_file())
        .collect::<Vec<_>>();
    paths.sort();
    let name = rx(r#"(?m)^\s*name\s*=\s*"([^"]+)""#);
    let mut out = Vec::new();
    for p in paths {
        let text = fs::read_to_string(p.join("Cargo.toml")).map_err(|e| e.to_string())?;
        if !text.contains("staticlib") {
            continue;
        }
        if let Some(c) = name.captures(&text) {
            out.push(c[1].to_owned());
        }
    }
    Ok(out)
}
fn artifact_index(build: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
    fn walk(dir: &Path, out: &mut BTreeMap<String, PathBuf>) -> Result<(), String> {
        let rd = match fs::read_dir(dir) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("cannot walk {}: {e}", dir.display())),
        };
        let mut entries = rd.filter_map(Result::ok).collect::<Vec<_>>();
        entries.sort_by_key(|e| e.file_name());
        let mut dirs = Vec::new();
        for e in entries {
            let p = e.path();
            let ty = e.file_type().map_err(|e| e.to_string())?;
            if ty.is_dir() {
                if !e.file_name().to_string_lossy().ends_with("-target") {
                    dirs.push(p);
                }
            } else {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("lib") && n.ends_with(".a") {
                    out.entry(n).or_insert(p);
                }
            }
        }
        // os.walk yields a directory before its lexically sorted descendants.
        for child in dirs {
            walk(&child, out)?;
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(build, &mut out)?;
    Ok(out)
}
/// Every image a cargo cell links, as (crate, the file in the build tree that ships). Ninja
/// tracks that file, so a missing one is built again; cargo's own copy under
/// sdk/lib/rust/target is a by-product no build step looks for. The one between them runs
/// only `pefixup`, which keeps code and symbols.
fn declared_images(build: &Path, arch: &str) -> Result<Vec<(String, PathBuf)>, String> {
    let p = build.join("build.ninja");
    if !p.is_file() {
        return Ok(vec![]);
    }
    let t = fs::read_to_string(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))?;
    images_in(&t, arch).map(|v| v.into_iter().map(|(c, rel)| (c, build.join(rel))).collect())
}

/// Whether a PE has a COFF symbol table. Without one nothing in it can be named or graded.
fn has_symbols(image: &Path) -> Result<bool, String> {
    use std::io::{Read, Seek, SeekFrom};
    let read = |f: &mut fs::File, at: u64| -> std::io::Result<u32> {
        let mut b = [0; 4];
        f.seek(SeekFrom::Start(at))?;
        f.read_exact(&mut b)?;
        Ok(u32::from_le_bytes(b))
    };
    fs::File::open(image)
        .and_then(|mut f| {
            let pe = u64::from(read(&mut f, 0x3c)?);
            Ok(read(&mut f, pe + 16)? != 0) // IMAGE_FILE_HEADER.NumberOfSymbols
        })
        .map_err(|e| format!("cannot read {}: {e}", image.display()))
}

fn images_in(ninja: &str, arch: &str) -> Result<Vec<(String, String)>, String> {
    let linked = Regex::new(&format!(
        r"sdk/lib/rust/target/(?:([A-Za-z0-9_-]+)-{a}-cargo-link|cell-link-v1-{a}-[0-9]+)/[A-Za-z0-9_.-]+/release/([A-Za-z0-9_.-]+)\.(?:exe|dll|sys|efi)\b",
        a = regex::escape(arch)
    ))
    .unwrap();
    let crate_re = rx(r" -p ([A-Za-z0-9_-]+-cargo) ");
    let mut found = BTreeMap::new();
    let mut statement = String::new();
    for line in ninja.lines().chain(["build :"]) {
        if line.starts_with("build ") && !statement.is_empty() {
            let named = crate_re.captures(&statement).map(|c| c[1].to_owned());
            for m in linked.captures_iter(&statement) {
                let Some(krate) = m
                    .get(1)
                    .map(|c| c.as_str().to_owned())
                    .or_else(|| named.clone())
                else {
                    continue;
                };
                let out = shipped(&statement, &m[2])?;
                // The boot loaders ship stripped, and keep a copy with symbols beside.
                let named = format!("{out}.unstripped");
                let kept = statement.lines().next().is_some_and(|l| {
                    l.split_whitespace()
                        .any(|w| w.trim_end_matches(':') == named)
                });
                found.insert(if kept { named } else { out }, krate);
            }
            statement.clear();
        }
        statement.push_str(line);
        statement.push('\n');
    }
    Ok(found.into_iter().map(|(rel, c)| (c, rel)).collect())
}

/// The output of `statement` that `bin` is published as: its only one, or the one of that
/// name (the keyboard layouts are linked by one statement). The copy with symbols that a boot
/// loader keeps does not count: freeldr's own output is `freeldr_pe.exe`.
fn shipped(statement: &str, bin: &str) -> Result<String, String> {
    let outputs: Vec<&str> = statement
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("build "))
        .and_then(|l| l.split([':', '|']).next())
        .unwrap_or_default()
        .split_whitespace()
        .filter(|o| !o.ends_with(".unstripped"))
        .collect();
    let named = || {
        outputs
            .iter()
            .find(|o| Path::new(o).file_stem().is_some_and(|s| s == bin))
    };
    match outputs.as_slice() {
        [one] => Some(one),
        _ => named(),
    }
    .map(|o| (*o).to_owned())
    .ok_or_else(|| format!("build.ninja: no output of the statement that links {bin} has its name"))
}

fn member_name(line: &str) -> Option<String> {
    rx(r"^(?:\S*\((?P<mem>[^)]+)\)|(?P<obj>\S+)):\s+file format ")
        .captures(line)
        .and_then(|c| c.name("mem").or_else(|| c.name("obj")))
        .map(|m| m.as_str().to_owned())
}

fn parse_dump_bytes(line: &str) -> Option<(u64, Vec<u8>)> {
    let c = rx(r"^\s*([0-9a-f]+)\s((?:[0-9a-f]{2,8}\s){1,4})\s").captures(line)?;
    let address = hex(&c[1])?;
    let text = c[2].split_whitespace().collect::<String>();
    if text.len() % 2 != 0 {
        return None;
    }
    let bytes = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    Some((address, bytes))
}

fn members(ctx: &BinaryContext, path: &Path) -> Result<ArchiveMembers, String> {
    let path_s = path.to_string_lossy().into_owned();
    let headers = ctx.command(&ctx.objdump(), &["-h".into(), path_s.clone()])?;
    let mut out: HashMap<String, Member> = HashMap::new();
    let mut order: HashMap<String, Vec<i64>> = HashMap::new();
    let mut names = BTreeSet::new();
    let mut member_order = Vec::new();
    let mut current = String::new();
    for line in headers.lines() {
        if let Some(name) = member_name(line) {
            current = name.clone();
            if !out.contains_key(&name) {
                member_order.push(name.clone());
            }
            out.entry(name.clone()).or_default();
            order.entry(name).or_default();
            continue;
        }
        if let Some(c) = rx(r"^\s*(\d+)\s+(\S+)\s+([0-9a-f]+)\s").captures(line) {
            let section = &c[2];
            if !current.is_empty()
                && (section == ".rdata" || section.starts_with(".rdata$"))
                && hex(&c[3]).is_some_and(|size| size != 0)
            {
                order
                    .entry(current.clone())
                    .or_default()
                    .push(c[1].parse::<i64>().unwrap_or(0) + 1);
                names.insert(section.to_owned());
            }
        }
    }

    let symbols = ctx.command(&ctx.objdump(), &["-t".into(), path_s.clone()])?;
    current.clear();
    for line in symbols.lines() {
        if let Some(name) = member_name(line) {
            current = name;
            continue;
        }
        if let Some(c) =
            rx(r"^\[\s*\d+\]\(sec\s+(-?\d+)\).*\s0x([0-9a-f]+)\s+(\S+)\s*$").captures(line)
        {
            if let (Ok(section), Some(value)) = (c[1].parse::<i64>(), hex(&c[2])) {
                if let Some(m) = out.get_mut(&current) {
                    m.syms.entry(c[3].to_owned()).or_insert((section, value));
                }
            }
        }
    }

    let mut args = Vec::new();
    for name in &names {
        args.push("-j".to_owned());
        args.push(name.clone());
    }
    args.push(path_s);
    let contents = if names.is_empty() {
        String::new()
    } else {
        let mut full = vec!["-s".to_owned()];
        full.extend(args);
        ctx.command(&ctx.objdump(), &full)?
    };
    let mut section_order: HashMap<String, usize> = HashMap::new();
    let mut raw: HashMap<String, BTreeMap<i64, Vec<u8>>> = HashMap::new();
    current.clear();
    let mut active: Option<(String, i64)> = None;
    for line in contents.lines() {
        if let Some(name) = member_name(line) {
            current = name;
            active = None;
            continue;
        }
        if line.starts_with("Contents of section ") {
            let nth = section_order.entry(current.clone()).or_default();
            let section_number = order.get(&current).and_then(|xs| xs.get(*nth)).copied();
            *nth += 1;
            active = section_number.map(|n| (current.clone(), n));
            if let Some((member, section)) = &active {
                raw.entry(member.clone())
                    .or_default()
                    .entry(*section)
                    .or_default();
            }
            continue;
        }
        if let (Some((member, section)), Some((_, bytes))) =
            (active.as_ref(), parse_dump_bytes(line))
        {
            raw.entry(member.clone())
                .or_default()
                .entry(*section)
                .or_default()
                .extend(bytes);
        }
    }
    for (name, rdata) in raw {
        if let Some(m) = out.get_mut(&name) {
            m.rdata = rdata;
        }
    }
    Ok(ArchiveMembers {
        ordered: member_order
            .into_iter()
            .filter_map(|name| out.remove(&name).map(|m| (name, m)))
            .collect(),
    })
}

fn path_candidates(blobs: &[&[u8]], length: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for blob in blobs {
        let mut start = None;
        for i in 0..=blob.len() {
            let printable = i < blob.len() && (b' '..=b'~').contains(&blob[i]);
            if printable && start.is_none() {
                start = Some(i);
            }
            if !printable {
                if let Some(begin) = start.take() {
                    let run = &blob[begin..i];
                    if run.len() >= 4
                        && run.len() == length
                        && run.windows(5).any(|w| w == b"/src/")
                        && run.ends_with(b".rs")
                    {
                        let name = String::from_utf8_lossy(run).into_owned();
                        if seen.insert(name.clone()) {
                            out.push(name);
                        }
                    }
                }
            }
        }
    }
    out
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}
fn resolve_location(
    member: &Member,
    reference: &(String, i64),
    ptr64: bool,
    others: &[Member],
) -> String {
    let mut selected = member;
    let mut found = selected.section_of(&reference.0);
    if found.is_none() && reference.0 != ".rdata" {
        for other in others {
            if let Some(data) = other.section_of(&reference.0) {
                selected = other;
                found = Some(data);
                break;
            }
        }
    }
    let Some((rdata, base)) = found else {
        return format!(
            "<location relocated against {}, defined in no member read>",
            reference.0
        );
    };
    let Some(off) = (base as i128 + reference.1 as i128)
        .try_into()
        .ok()
        .map(|v: usize| v)
    else {
        return String::new();
    };
    let (fptr, length, line, col) = if ptr64 {
        let (Some(f), Some(n), Some(l), Some(c)) = (
            read_u64(rdata, off),
            read_u64(rdata, off + 8),
            read_u32(rdata, off + 16),
            read_u32(rdata, off + 20),
        ) else {
            return String::new();
        };
        (f, n, l, c)
    } else {
        let (Some(f), Some(n), Some(l), Some(c)) = (
            read_u32(rdata, off),
            read_u32(rdata, off + 4),
            read_u32(rdata, off + 8),
            read_u32(rdata, off + 12),
        ) else {
            return String::new();
        };
        (f as u64, n as u64, l, c)
    };
    if !(1..=512).contains(&length) || !(1..1_000_000).contains(&line) {
        return String::new();
    }
    let len = length as usize;
    let add = fptr as i128;
    if add >= 0 && add + len as i128 <= rdata.len() as i128 {
        let name = &rdata[add as usize..add as usize + len];
        if name.windows(5).any(|w| w == b"/src/")
            && name.ends_with(b".rs")
            && name.is_ascii()
            && !name.contains(&0)
        {
            return format!("{}:{line}:{col}", String::from_utf8_lossy(name));
        }
    }
    let local_blobs = selected
        .rdata
        .values()
        .map(Vec::as_slice)
        .collect::<Vec<_>>();
    let mut candidates = path_candidates(&local_blobs, len);
    if candidates.is_empty() {
        let other_blobs = others
            .iter()
            .flat_map(|m| m.rdata.values().map(Vec::as_slice))
            .collect::<Vec<_>>();
        candidates = path_candidates(&other_blobs, len);
    }
    if candidates.len() == 1 {
        format!("{}:{line}:{col}", candidates[0])
    } else if !candidates.is_empty() {
        candidates.sort();
        format!(
            "AMBIGUOUS among {} — at :{line}:{col}",
            candidates.join(", ")
        )
    } else {
        format!("<unresolved file>:{line}:{col}")
    }
}

fn image_rdata(ctx: &BinaryContext, path: &Path) -> Result<ImageRdata, String> {
    let text = ctx.command(
        &ctx.objdump(),
        &[
            "-s".into(),
            "-j".into(),
            ".rdata".into(),
            path.to_string_lossy().into_owned(),
        ],
    )?;
    let mut image = ImageRdata::default();
    for line in text.lines() {
        if let Some((address, bytes)) = parse_dump_bytes(line) {
            if image.bytes.is_empty() {
                image.base = address;
            }
            image.bytes.extend(bytes);
        }
    }
    Ok(image)
}

fn resolve_va(image: &ImageRdata, va: u64, ptr64: bool) -> String {
    let Some(off) = va
        .checked_sub(image.base)
        .and_then(|n| usize::try_from(n).ok())
    else {
        return format!("<location at 0x{va:x}, outside .rdata>");
    };
    let (fptr, length, line, col) = if ptr64 {
        let (Some(f), Some(n), Some(l), Some(c)) = (
            read_u64(&image.bytes, off),
            read_u64(&image.bytes, off + 8),
            read_u32(&image.bytes, off + 16),
            read_u32(&image.bytes, off + 20),
        ) else {
            return format!("<location at 0x{va:x}, outside .rdata>");
        };
        (f, n, l, c)
    } else {
        let (Some(f), Some(n), Some(l), Some(c)) = (
            read_u32(&image.bytes, off),
            read_u32(&image.bytes, off + 4),
            read_u32(&image.bytes, off + 8),
            read_u32(&image.bytes, off + 12),
        ) else {
            return format!("<location at 0x{va:x}, outside .rdata>");
        };
        (f as u64, n as u64, l, c)
    };
    let foff = fptr
        .checked_sub(image.base)
        .and_then(|n| usize::try_from(n).ok());
    if (1..=512).contains(&length) {
        if let Some(foff) = foff {
            if let Some(name) = image.bytes.get(foff..foff + length as usize) {
                if name.is_ascii() {
                    return format!("{}:{line}:{col}", String::from_utf8_lossy(name));
                }
            }
        }
    }
    format!("<unresolved file>:{line}:{col}")
}
fn parse_num(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("$0x").or_else(|| s.strip_prefix("#0x")) {
        hex(h)
    } else if let Some(h) = s.strip_prefix("$0X") {
        hex(h)
    } else {
        None
    }
}
fn feed_i386(st: &mut Setup, line: &str, linked: bool) -> &'static str {
    if rx(r"\bpushl\s").is_match(line) {
        let v = rx(r"pushl\s+\$0x([0-9a-f]+)\s*(?:#.*)?$")
            .captures(line.trim_end())
            .and_then(|c| hex(&c[1]));
        st.pushes.push(v);
        if st.pushes.len() > 3 {
            st.pushes.remove(0);
        }
        return "";
    }
    if line.contains("panic_bounds_check") {
        if st.pushes.len() == 3 {
            st.length = st.pushes[1];
            st.loc = st.pushes[0].map(|x| (if linked { "@va" } else { ".rdata" }.into(), x as i64));
        }
        return "call";
    }
    if rx(r"pushl|calll|IMAGE_REL|movl|leal").is_match(line) {
        ""
    } else if line.trim().is_empty() {
        ""
    } else {
        "reset"
    }
}
fn feed_64(st: &mut Setup, line: &str, arch: &str, linked: bool) -> &'static str {
    if let Some(c) = rx(r"^\s+[0-9a-f]+:\s+(IMAGE_REL_\S+)\s+(\S+)\s*$").captures(line) {
        if st.after_call {
            return if c[2].contains("panic_bounds_check") {
                "call"
            } else {
                "reset"
            };
        }
        if st.pending.is_some() && (arch == "amd64" || c[1].ends_with("PAGEOFFSET_12A")) {
            st.loc = Some((c[2].into(), st.pending.unwrap()));
            st.pending = None;
        }
        return "";
    }
    if st.after_call {
        return "reset";
    }
    let parsed = if arch == "amd64" {
        rx(r"^\s*[0-9a-f]+:\s+(?:[0-9a-f]{2} )+\s*(\S+)\s*([^#]*?)\s*(?:#.*)?$").captures(line)
    } else {
        rx(r"^\s*[0-9a-f]+:\s+[0-9a-f]{8}\s+(\S+)\s*([^/]*?)\s*(?://.*)?$").captures(line)
    };
    let Some(c) = parsed else {
        return if line.trim().is_empty() { "" } else { "reset" };
    };
    let mn = &c[1];
    let ops = c[2].split(',').map(str::trim).collect::<Vec<_>>();
    let carry = if arch == "amd64" {
        [
            "movl", "movq", "movb", "movw", "leaq", "leal", "xorl", "xorq", "callq",
        ]
        .contains(&mn)
    } else {
        ["mov", "movz", "movk", "movn", "orr", "adrp", "add", "bl"].contains(&mn)
    };
    if !carry {
        return "reset";
    }
    if mn == "callq" || mn == "bl" {
        if line.contains("panic_bounds_check") {
            return "call";
        }
        st.after_call = true;
        return "";
    }
    if arch == "amd64" {
        if ops.len() < 2 {
            return "";
        }
        let dst = *ops.last().unwrap();
        let src = ops[0];
        if ["%edx", "%rdx", "%dx", "%dl"].contains(&dst) {
            st.length = if mn.starts_with("mov") {
                parse_num(src)
            } else {
                None
            };
        } else if mn.starts_with("lea") && dst == "%r8" && linked && line.contains("# 0x") {
            if let Some(v) = line
                .rsplit("# 0x")
                .next()
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(hex)
            {
                st.loc = Some(("@va".into(), v as i64));
            }
        } else if mn.starts_with("lea") && dst == "%r8" {
            if let Some(i) = src.find("(%rip)") {
                let d = &src[..i];
                st.pending = if d.is_empty() {
                    Some(0)
                } else {
                    d.strip_prefix("0x")
                        .and_then(hex)
                        .map(|x| x as i64)
                        .or_else(|| d.strip_prefix("-0x").and_then(hex).map(|x| -(x as i64)))
                };
            }
        }
    } else if let Some(dst) = ops.first() {
        if ["w1", "x1"].contains(dst) {
            let rhs = ops[1..].join(", ");
            st.length = if ["mov", "movz", "orr"].contains(&mn) {
                rx(r"(?:[wx]zr, )?#0x([0-9a-f]+)$")
                    .captures(&rhs)
                    .and_then(|c| hex(&c[1]))
            } else {
                None
            };
        } else if mn == "adrp" && *dst == "x2" && linked {
            st.page = ops
                .get(1)
                .and_then(|s| rx(r"0x([0-9a-f]+)").captures(s))
                .and_then(|c| hex(&c[1]));
        } else if mn == "adrp" && *dst == "x2" {
            st.page = ops
                .get(1)
                .and_then(|s| rx(r"0x([0-9a-f]+)").captures(s))
                .and_then(|c| hex(&c[1]));
        } else if mn == "add" && *dst == "x2" {
            st.pending = ops
                .last()
                .and_then(|s| s.strip_prefix("#0x"))
                .and_then(hex)
                .map(|v| v as i64);
            if linked {
                if let (Some(page), Some(offset)) = (st.page, st.pending) {
                    st.loc = Some(("@va".into(), (page as i64).wrapping_add(offset)));
                }
            }
        }
    }
    ""
}
/// The address an instruction line of a listing stands at.
fn line_address(line: &str) -> Option<u64> {
    hex(line.trim_start().split_once(':')?.0)
}

/// Where an unconditional direct jump goes.
fn jump_target(line: &str) -> Option<u64> {
    rx(r"\t(?:jmp|b)\s+0x([0-9a-f]+)\b")
        .captures(line)
        .and_then(|c| hex(&c[1]))
}

/// The state at the bounds-check call that the jump `line` leads to with the arguments set up
/// so far. Checks that share their call (Rust 1.100 merges them on i386) push their own
/// arguments and jump to it, or to a push before it.
fn through_jump(st: &Setup, line: &str, body: &[&str], arch: &str, linked: bool) -> Option<Setup> {
    let mut st = st.clone();
    let mut to = jump_target(line)?;
    for _ in 0..4 {
        let at = body.iter().position(|l| line_address(l) == Some(to))?;
        let (last, verdict) = body[at..].iter().find_map(|l| {
            let verdict = match arch {
                "i386" => feed_i386(&mut st, l, linked),
                _ => feed_64(&mut st, l, arch, linked),
            };
            (!verdict.is_empty()).then_some((l, verdict))
        })?;
        if verdict == "call" {
            return Some(st);
        }
        to = jump_target(last)?;
    }
    None
}

fn scan_listing_inner(
    listing: &str,
    arch: &str,
    linked: bool,
    explain: bool,
    members: &ArchiveMembers,
    image: &ImageRdata,
) -> Vec<Hit> {
    let sym_re = rx(r"^[0-9a-f]+ <(.+)>:$");
    let mut sym = "?".to_string();
    let mut st = Setup::default();
    let mut current_member = Member::default();
    let others = members.values().cloned().collect::<Vec<_>>();
    let mut window = Vec::<String>::new();
    let mut hits = Vec::new();
    let lines: Vec<&str> = listing.lines().collect();
    let mut body: &[&str] = &[];
    for (at, line) in lines.iter().copied().enumerate() {
        if let Some(name) = member_name(line) {
            sym = "?".into();
            st = Setup::default();
            current_member = members.get(&name).cloned().unwrap_or_default();
            window.clear();
            continue;
        }
        if let Some(c) = sym_re.captures(line) {
            sym = c[1].into();
            st = Setup::default();
            window.clear();
            let rest = &lines[at + 1..];
            let end = rest
                .iter()
                .position(|l| sym_re.is_match(l) || member_name(l).is_some());
            body = &rest[..end.unwrap_or(rest.len())];
            continue;
        }
        if explain {
            window.push(line.trim_end().to_owned());
            if window.len() > 14 {
                window.remove(0);
            }
        }
        let mut verdict = if arch == "i386" {
            feed_i386(&mut st, line, linked)
        } else {
            feed_64(&mut st, line, arch, linked)
        };
        if verdict == "reset" {
            if let Some(at_call) = through_jump(&st, line, body, arch, linked) {
                (st, verdict) = (at_call, "call");
            }
        }
        if verdict == "call" {
            if st.length == Some(1) {
                let mut context = Vec::new();
                if explain {
                    if let Some((kind, address)) = &st.loc {
                        let where_ = if kind == "@va" {
                            resolve_va(image, *address as u64, arch != "i386")
                        } else {
                            resolve_location(
                                &current_member,
                                &(kind.clone(), *address),
                                arch != "i386",
                                &others,
                            )
                        };
                        if !where_.is_empty() {
                            context.push(format!("    -> {where_}   (from the panic Location)"));
                        }
                    }
                    context.extend(window.iter().cloned());
                }
                hits.push(Hit {
                    symbol: sym.clone(),
                    context,
                });
            }
            st = Setup::default();
        } else if verdict == "reset" {
            st = Setup::default();
        }
    }
    hits
}
fn scan_listing(listing: &str, arch: &str) -> Vec<Hit> {
    scan_listing_inner(
        listing,
        arch,
        false,
        false,
        &ArchiveMembers::default(),
        &ImageRdata::default(),
    )
}
fn objdump(ctx: &BinaryContext, args: &[String]) -> Result<String, String> {
    let mut a = vec!["-dr".to_string()];
    a.extend_from_slice(args);
    ctx.command(&ctx.objdump(), &a)
}
fn scan_file(ctx: &BinaryContext, p: &Path, explain: bool) -> Result<Vec<Hit>, String> {
    let out = objdump(ctx, &[p.to_string_lossy().into_owned()])
        .map_err(|e| format!("objdump failed on {}: {e}", p.display()))?;
    let linked = p.extension().is_none_or(|e| !e.eq_ignore_ascii_case("a"));
    let archive = if explain && !linked {
        members(ctx, p)?
    } else {
        ArchiveMembers::default()
    };
    let image = if explain && linked {
        image_rdata(ctx, p)?
    } else {
        ImageRdata::default()
    };
    Ok(scan_listing_inner(
        &out, &ctx.arch, linked, explain, &archive, &image,
    ))
}
fn hard_fail(s: String) -> Result<CheckOutput, String> {
    Err(s)
}
fn run_internal(ctx: &BinaryContext, explain: Option<&str>) -> Result<CheckOutput, String> {
    if !ARCHES.contains(&ctx.arch.as_str()) {
        return hard_fail(format!(
            "invalid --arch {} (expected i386, amd64, or arm64)",
            ctx.arch
        ));
    }
    let tool = ctx.objdump();
    if crate::binary::executable(&tool).is_none() {
        return hard_fail(format!("MISSING TOOL: {tool}"));
    }
    if !ctx.build_dir.is_dir() {
        return hard_fail(format!(
            "MISSING BUILD: {}\nfix: ./vibeos-cli build --arch {}",
            ctx.build_dir.display(),
            ctx.arch
        ));
    }
    let corpus = declared_corpus(&ctx.root)?;
    let images = declared_images(&ctx.build_dir, &ctx.arch)?;
    let index = artifact_index(&ctx.build_dir)?;
    let (mut missing, mut gone) = (Vec::new(), Vec::new());
    let mut work = Vec::<(String, PathBuf)>::new();
    for crate_name in &corpus {
        let f = format!("lib{}.a", crate_name.replace('-', "_"));
        if let Some(p) = index.get(&f) {
            work.push((crate_name.clone(), p.clone()))
        } else {
            missing.push(crate_name.clone());
        }
    }
    for (c, p) in &images {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if !p.is_file() {
            gone.push(name.into_owned());
        } else if has_symbols(p)? {
            work.push((c.clone(), p.clone()));
        } else {
            gone.push(format!("{name}(no symbols)"));
        }
    }
    let blind = crate::binary::owed(ctx, "scan_flex_array_panic", &gone)?;
    let allow = parse_allowlist(&ctx.root.join("tools/flex_array_allowlist.txt"), &ctx.arch);
    // Match the legacy scanner's bounded parallel sweep; BinaryContext memoizes each
    // objdump extraction by its complete tool/input identity.
    let scanned = crate::width::pool(8)
        .build()
        .map_err(|e| e.to_string())?
        .install(|| {
            work.par_iter()
                .map(|(c, p)| {
                    scan_file_memo(ctx, p, explain.is_some()).map(|hits| {
                        hits.into_iter()
                            .map(|h| (c.clone(), graded_name(h.symbol, &ctx.arch, true), h.context))
                            .collect::<Vec<_>>()
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        })?;
    let rows = scanned.into_iter().flatten().collect::<Vec<_>>();
    let seen = rows
        .iter()
        .map(|(c, s, _)| (c.clone(), s.clone()))
        .collect::<BTreeSet<_>>();
    let mut stdout = String::new();
    if let Some(filter) = explain {
        for (c, s, context) in &rows {
            if (c.contains(filter) || s.contains(filter)) && !context.is_empty() {
                stdout.push_str(&format!("\n=== {c}: {s}\n"));
                for line in context {
                    stdout.push_str(&format!("    {line}\n"));
                }
            }
        }
    }
    let ungraded = seen
        .iter()
        .filter(|(c, s)| !is_graded(&allow, c, s))
        .cloned()
        .collect::<Vec<_>>();
    for (c, s) in &ungraded {
        stdout.push_str(&format!(
            "{c}: {s}: bounds check on a 1-element array (bindgen flexible array?)\n"
        ));
    }
    for (c, s) in seen.iter().filter(|(c, s)| is_graded(&allow, c, s)) {
        stdout.push_str(&format!(
            "{c}: {s}: GRADED OK (allowlisted) — a correct check; see its entry\n"
        ));
    }
    let symbols = seen
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<BTreeSet<_>>();
    let stale = allow
        .iter()
        .filter(|(c, s)| {
            if c == "*" {
                !symbols.contains(s.as_str())
            } else {
                !seen.contains(&(c.clone(), s.clone()))
            }
        })
        .cloned()
        .collect::<Vec<_>>();
    let mut stderr = String::new();
    // An entry can only be called stale by a reader that saw the images.
    let stale = if blind { Vec::new() } else { stale };
    if !stale.is_empty() {
        stderr.push_str(&format!("STALE ALLOWLIST ENTRIES on {} (no longer found — remove them, scope them to the arches that still have the site, or find out why the reader went blind): {}\n",ctx.arch,stale.iter().map(|(c,s)|format!("{c}: {s}")).collect::<Vec<_>>().join(", ")));
    }
    let modules = seen.iter().map(|(c, _)| c).collect::<BTreeSet<_>>().len();
    stderr.push_str(&format!("\n{}: {} site(s) in {} module(s); corpus {} staticlibs + {} cargo-linked images declared, {} not built\n",ctx.arch,seen.len(),modules,corpus.len(),images.len(),missing.len()+gone.len()));
    if !missing.is_empty() {
        missing.sort();
        stderr.push_str(&format!(
            "static libraries NOT BUILT (no coverage; most are never made): {}\n",
            missing.join(" ")
        ));
    }
    // This scanner is wired into the native post-link gate, whose invocation is the
    // equivalent of the legacy CLI's --lint mode.
    let rc = if !ungraded.is_empty() || !stale.is_empty() {
        1
    } else {
        0
    };
    Ok(CheckOutput {
        stdout,
        stderr,
        returncode: rc,
        coverage: None,
    }
    .reading(images.len() - gone.len(), gone))
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    run_internal(ctx, None)
}

pub fn explain(ctx: &BinaryContext, substring: &str) -> Result<CheckOutput, String> {
    run_internal(ctx, Some(substring))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_is_read_where_it_ships() {
        let ninja = "\
build base/calc/calc.exe | ${cmake_ninja_workdir}base/calc/calc.exe: CUSTOM_COMMAND x
  COMMAND = cargo build -p calc-cargo --bin calc && cp /tmp/vibeos/sdk/lib/rust/target/cell-link-v1-i386-40/i686-pc-windows-gnu/release/calc.exe y
build dll/a.acm/a.acm: CUSTOM_COMMAND x
  COMMAND = cargo build -p a_acm-cargo --bin a_acm && cp /x/sdk/lib/rust/target/cell-link-v1-i386-7/i686-pc-windows-gnu/release/a_acm.exe y
build kbd/kbdus.dll kbd/kbdgr.dll | z: CUSTOM_COMMAND x
  COMMAND = cargo build -p kbd-cargo && cp /x/sdk/lib/rust/target/cell-link-v1-i386-1/t/release/kbdgr.exe y && cp /x/sdk/lib/rust/target/cell-link-v1-i386-1/t/release/kbdus.exe y
build boot/loader_pe.efi boot/loader_pe.efi.unstripped | ${cmake_ninja_workdir}boot/loader_pe.efi ${cmake_ninja_workdir}boot/loader_pe.efi.unstripped: CUSTOM_COMMAND x
  COMMAND = cargo build -p loader-cargo --bin loader && cp /x/sdk/lib/rust/target/cell-link-v1-i386-3/t/release/loader.exe y
build other.exe: C x
  COMMAND = cp /x/sdk/lib/rust/target/cell-link-v1-amd64-1/t/release/other.exe y && cargo build -p other-cargo --release
";
        let row = |c: &str, p: &str| (c.to_owned(), p.to_owned());
        assert_eq!(
            images_in(ninja, "i386").unwrap(),
            [
                row("calc-cargo", "base/calc/calc.exe"),
                row("loader-cargo", "boot/loader_pe.efi.unstripped"),
                row("a_acm-cargo", "dll/a.acm/a.acm"),
                row("kbd-cargo", "kbd/kbdgr.dll"),
                row("kbd-cargo", "kbd/kbdus.dll"),
            ]
        );
        assert!(shipped("build a.dll b.dll: C x\n", "c").is_err());
    }
    #[test]
    fn a_stripped_image_is_not_a_read_one() {
        let p = std::env::temp_dir().join(format!("flex-symbols-{}.exe", std::process::id()));
        let mut pe = vec![0u8; 0x100];
        pe[0x3c] = 0x80;
        fs::write(&p, &pe).unwrap();
        assert!(!has_symbols(&p).unwrap());
        pe[0x90] = 7;
        fs::write(&p, &pe).unwrap();
        assert!(has_symbols(&p).unwrap());
        fs::write(&p, "MZ").unwrap();
        assert!(has_symbols(&p).is_err());
        let _ = fs::remove_file(p);
    }
    const FLEX:&str="\n00001000 <_Victim@8>:\n    1000: 68 70 05 00 00               \tpushl\t$0x570                  # imm = 0x570\n\t\t\t00001001:  IMAGE_REL_I386_DIR32\t.rdata\n    1005: 6a 01                        \tpushl\t$0x1\n    1007: 6a 01                        \tpushl\t$0x1\n    1009: e8 00 00 00 00               \tcalll\t0x100e\n\t\t\t0000100a:  IMAGE_REL_I386_REL32\t__ZN4core9panicking18panic_bounds_checkE\n";
    #[test]
    fn i386_middle_push_is_len() {
        assert_eq!(scan_listing(FLEX, "i386")[0].symbol, "_Victim@8");
    }
    #[test]
    fn unrelated_instruction_clears_setup() {
        let x = FLEX.replace(
            "1009: e8",
            "1008: 90                        \tnop\n    1009: e8",
        );
        assert!(scan_listing(&x, "i386").is_empty());
    }
    #[test]
    fn symbol_boundary_clears_setup() {
        let x="00001000 <Pusher>:\n 1000: 6a 01 pushl $0x1\n00002000 <Other>:\n 2000: e8 call\n relocation panic_bounds_check\n";
        assert!(scan_listing(x, "i386").is_empty());
    }
    #[test]
    fn register_arches_require_literal_length() {
        let x="0000000000001000 <Victim>:\n 1000: ba 01 00 00 00 \tmovl\t$0x1, %edx\n 100c: e8 00 00 00 00 \tcallq\t0x1011\n 100d: IMAGE_REL_AMD64_REL32 _ZN4core9panicking18panic_bounds_checkE\n";
        assert_eq!(scan_listing(x, "amd64").len(), 1);
        assert!(scan_listing(&x.replace("$0x1, %edx", "%eax, %edx"), "amd64").is_empty());
    }
    #[test]
    fn arm64_register_argument_uses_w1_and_branch_clears_setup() {
        let listing = "0000000000000000 <Victim>:\n 5f8: 52800021 \tmov\tw1, #0x1                // =1\n 5fc: 94000000 \tbl\t0x5fc <Victim+0x5fc>\n\t\t00000000000005fc:  IMAGE_REL_ARM64_BRANCH26\t_ZN4core9panicking18panic_bounds_checkE\n";
        assert_eq!(scan_listing(listing, "arm64").len(), 1);
        let blocked = listing.replace(
            "5fc: 94000000",
            "5fa: eb01001f \tcmp\tx0, x1\n 5fc: 94000000",
        );
        assert!(scan_listing(&blocked, "arm64").is_empty());
    }
    /// Rust 1.100's i386 ntdll, `format_ipv6`: checks that share one call.
    #[test]
    fn a_check_that_jumps_to_a_shared_call_is_found() {
        let listing = |to: &str| {
            format!(
                "7e093d00 <Victim>:\n\
                 7e093d45: 68 5c 29 0f 7e               \tpushl\t$0x7e0f295c\n\
                 7e093d4a: 57                           \tpushl\t%edi\n\
                 7e093d4b: 57                           \tpushl\t%edi\n\
                 7e093d4c: e8 ab d8 f7 ff               \tcalll\t0x7e0115fc <core::panicking::panic_bounds_check>\n\
                 7e093d51: 83 c4 0c                     \taddl\t$0xc, %esp\n\
                 7e093d54: 0f 0b                        \tud2\n\
                 7e093dae: 68 6c 29 0f 7e               \tpushl\t$0x7e0f296c\n\
                 7e093db3: 6a 01                        \tpushl\t$0x1\n\
                 7e093db5: 6a 01                        \tpushl\t$0x1\n\
                 7e093db7: eb 93                        \tjmp\t0x{to} <Victim+0x4cc>\n"
            )
        };
        let found = |l: &str| scan_listing(l, "i386").len();
        assert_eq!(found(&listing("7e093d4c")), 1);
        assert_eq!(found(&listing("7e093d51")), 0, "behind the call");
        assert_eq!(found(&listing("7e0aaaaa")), 0, "out of the function");
        assert_eq!(found(&listing("7e093db7")), 0, "to itself");
        let two = "7e093e00: e9 47 ff ff ff               \tjmp\t0x7e093d4c <Victim+0x4cc>\n";
        assert_eq!(
            found(&(listing("7e093e00") + two)),
            1,
            "through a second jump"
        );
    }
    #[test]
    fn i386_requires_middle_literal_and_only_panic_call() {
        let wrong_len = FLEX.replace("pushl\t$0x1\n    1007", "pushl\t$0x2\n    1007");
        assert!(scan_listing(&wrong_len, "i386").is_empty());
        let other = FLEX.replace("panic_bounds_check", "other_helper");
        assert!(scan_listing(&other, "i386").is_empty());
    }
    #[test]
    fn v0_symbol_drops_crate_disambiguator_and_llvm_suffix() {
        assert_eq!(
            graded_name(
                "__RNvNtCs6vQPevndiDL_7ex_rust7sysinfo26QSI_SystemNumaProcessorMap.llvm.42".into(),
                "i386",
                true
            ),
            "ex_rust::sysinfo::QSI_SystemNumaProcessorMap"
        );
    }
    #[test]
    fn cargo_image_corpus_comes_from_ninja_and_is_arch_scoped() {
        let d = std::env::temp_dir().join(format!("flex-ninja-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("build.ninja"), "build sdk/lib/rust/target/smss-cargo-amd64-cargo-link/x64/release/smss.exe: X\nbuild sdk/lib/rust/target/smss-cargo-i386-cargo-link/x86/release/smss.exe: X\n").unwrap();
        let got = declared_images(&d, "amd64").unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, "smss-cargo");
        assert!(got[0]
            .1
            .ends_with("smss-cargo-amd64-cargo-link/x64/release/smss.exe"));
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn wildcard_allowlist_grades_the_function_in_each_image() {
        let graded = BTreeSet::from([("*".into(), "network::pure::format_ipv6".into())]);
        let found = |s: &str| graded_name(s.into(), "i386", true);
        for (symbol, want) in [
            ("__ZN7network4pure11format_ipv617hb6081ba0f0486feeE", true),
            ("__RNvNtCs9hUOmQ8kXcA_7network4pure11format_ipv6", true),
            (
                "__RINvNtCs9hUOmQ8kXcA_7network4pure11format_ipv6tEB4_",
                true,
            ),
            ("__RINvNtCs9hUOmQ8kXcA_7network4pure5othertEB4_", false),
            ("__ZN7network4pure5other17hb6081ba0f0486feeE", false),
            ("__RNvNtCs9hUOmQ8kXcA_7network4pure5other", false),
        ] {
            assert_eq!(
                is_graded(&graded, "ntdll-cargo", &found(symbol)),
                want,
                "{symbol}"
            );
        }
    }
    #[test]
    fn arch_normalization_strips_hash_and_decoration() {
        assert_eq!(
            graded_name("__ZN3foo3bar17hb6081ba0f0486feeE@24".into(), "i386", true),
            "foo::bar"
        );
        let method = "_RNvMNtCs9hUOmQ8kXcA_4wire4ipv4NtB2_4Repr4emit";
        assert_eq!(
            graded_name(method.into(), "amd64", true),
            "wire::ipv4::Repr::emit"
        );
        for (name, want) in [
            ("a::Repr::emit::<&mut [u8]>", "a::Repr::emit"),
            ("a::call::<fn(u8) -> b::Vec<u8>>", "a::call"),
            (
                "<a::T<u8> as b::Of<c::U>>::get",
                "<a::T<u8> as b::Of<c::U>>::get",
            ),
            ("a::plain", "a::plain"),
            ("<a::T>", "<a::T>"),
            ("", ""),
        ] {
            assert_eq!(without_arguments(name), want);
        }
        assert_eq!(graded_name("_Private".into(), "amd64", true), "_Private");
        assert_eq!(
            graded_name("@ftGetFontUnicodeRanges@8".into(), "i386", true),
            "ftGetFontUnicodeRanges"
        );
        // Preserve the Python order: @N is stripped before .llvm.N, so this unusual
        // combined suffix is not silently normalized as a different spelling.
        assert_eq!(
            graded_name("__ZN4foo17habcdef0123456789E@8.llvm.2".into(), "i386", true),
            "_ZN4foo17habcdef0123456789E@8"
        );
    }
    #[test]
    fn allowlist_scope_and_normalized_names() {
        let p = std::env::temp_dir().join(format!("flex-allow-{}", std::process::id()));
        fs::write(
            &p,
            "everywhere-rust: Everywhere # x\n@amd64,arm64 wide-rust: _ZN4wide1fE\n",
        )
        .unwrap();
        assert_eq!(parse_allowlist(&p, "i386").len(), 1);
        assert_eq!(parse_allowlist(&p, "arm64").len(), 2);
        let _ = fs::remove_file(p);
    }
    #[test]
    fn corpus_prunes_target_dirs_and_first_hit() {
        let d = std::env::temp_dir().join(format!("flex-corpus-{}", std::process::id()));
        fs::create_dir_all(d.join("x")).unwrap();
        fs::create_dir_all(d.join("x-target/deep")).unwrap();
        fs::write(d.join("x/libx.a"), []).unwrap();
        fs::write(d.join("x-target/deep/libx.a"), []).unwrap();
        let got = artifact_index(&d).unwrap();
        assert_eq!(got["libx.a"], d.join("x/libx.a"));
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn explain_collects_window_only_when_requested_and_keeps_relocation_context() {
        let listing = FLEX.replace(
            "    1005: 6a 01",
            "    1004: 8d 3d 00 00 00 00            \tleal\t0x0, %edi\n\t\t\t00001005:  IMAGE_REL_I386_DIR32\t_ReparseBuffer_PathBuffer\n    1005: 6a 01",
        );
        let quiet = scan_listing(&listing, "i386");
        assert!(quiet[0].context.is_empty());
        let explained = scan_listing_inner(
            &listing,
            "i386",
            false,
            true,
            &ArchiveMembers::default(),
            &ImageRdata::default(),
        );
        assert!(explained[0]
            .context
            .iter()
            .any(|line| line.contains("_ReparseBuffer_PathBuffer")));
        let neighbor = format!(
            "00000900 <Neighbour>:\n\t\t\t00000901: IMAGE_REL_I386_DIR32 _NOT_THIS_ONE\n{}",
            FLEX.trim_start()
        );
        let got = scan_listing_inner(
            &neighbor,
            "i386",
            false,
            true,
            &ArchiveMembers::default(),
            &ImageRdata::default(),
        );
        assert!(!got[0]
            .context
            .iter()
            .any(|line| line.contains("_NOT_THIS_ONE")));
    }
    #[test]
    fn linked_location_resolves_filename_line_and_column() {
        let base = 0x14002f000u64;
        let name = b"win32k-rust/src/freetype.rs";
        let mut bytes = vec![0u8; 0x100];
        bytes[0x80..0x80 + name.len()].copy_from_slice(name);
        bytes[0x20..0x28].copy_from_slice(&(base + 0x80).to_le_bytes());
        bytes[0x28..0x30].copy_from_slice(&(name.len() as u64).to_le_bytes());
        bytes[0x30..0x34].copy_from_slice(&4694u32.to_le_bytes());
        bytes[0x34..0x38].copy_from_slice(&49u32.to_le_bytes());
        let image = ImageRdata { base, bytes };
        assert_eq!(
            resolve_va(&image, base + 0x20, true),
            "win32k-rust/src/freetype.rs:4694:49"
        );
        assert!(resolve_va(&image, base + 0x1000, true).contains("outside .rdata"));
    }
    #[test]
    fn archive_location_uses_its_member_section_and_relocation_addend() {
        let name = b"ks-rust/src/filter.rs";
        let mut rdata = vec![0u8; 0x80];
        rdata[0x40..0x40 + name.len()].copy_from_slice(name);
        rdata[0x10..0x14].copy_from_slice(&0x40u32.to_le_bytes());
        rdata[0x14..0x18].copy_from_slice(&(name.len() as u32).to_le_bytes());
        rdata[0x18..0x1c].copy_from_slice(&71u32.to_le_bytes());
        rdata[0x1c..0x20].copy_from_slice(&9u32.to_le_bytes());
        let member = Member {
            rdata: BTreeMap::from([(2, rdata)]),
            syms: HashMap::new(),
        };
        assert_eq!(
            resolve_location(&member, &(".rdata".into(), 0x10), false, &[]),
            "ks-rust/src/filter.rs:71:9"
        );
    }
    #[test]
    fn archive_location_declines_ambiguous_equal_length_paths() {
        let first = b"ks-rust/src/filter.rs";
        let second = b"ks-rust/src/swenum.rs";
        assert_eq!(first.len(), second.len());
        let mut loc = vec![0u8; 0x40];
        loc[4..8].copy_from_slice(&(first.len() as u32).to_le_bytes());
        loc[8..12].copy_from_slice(&71u32.to_le_bytes());
        loc[12..16].copy_from_slice(&9u32.to_le_bytes());
        let mut paths_a = vec![0u8; 0x40];
        paths_a[..first.len()].copy_from_slice(first);
        let mut paths_b = vec![0u8; 0x40];
        paths_b[..second.len()].copy_from_slice(second);
        let member = Member {
            rdata: BTreeMap::from([(2, loc), (3, paths_a), (4, paths_b)]),
            syms: HashMap::from([("location".into(), (2, 0))]),
        };
        let got = resolve_location(&member, &("location".into(), 0), false, &[]);
        assert!(got.contains("AMBIGUOUS among"), "{got}");
        assert!(got.contains("ks-rust/src/filter.rs"), "{got}");
        assert!(got.contains("ks-rust/src/swenum.rs"), "{got}");
    }
    #[test]
    fn archive_location_follows_thinlto_symbol_into_another_member() {
        let name = b"ks-rust/src/filter.rs";
        let mut rdata = vec![0u8; 0x80];
        rdata[0x40..0x40 + name.len()].copy_from_slice(name);
        rdata[0x10..0x14].copy_from_slice(&0x40u32.to_le_bytes());
        rdata[0x14..0x18].copy_from_slice(&(name.len() as u32).to_le_bytes());
        rdata[0x18..0x1c].copy_from_slice(&71u32.to_le_bytes());
        rdata[0x1c..0x20].copy_from_slice(&9u32.to_le_bytes());
        let owner = Member::default();
        let defining = Member {
            rdata: BTreeMap::from([(2, rdata)]),
            syms: HashMap::from([("anon.location".into(), (2, 0x10))]),
        };
        assert_eq!(
            resolve_location(&owner, &("anon.location".into(), 0), false, &[defining]),
            "ks-rust/src/filter.rs:71:9"
        );
    }
    #[test]
    fn absent_workspace_and_allowlist_are_empty_not_errors() {
        let d = std::env::temp_dir().join(format!("flex-empty-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        assert!(declared_corpus(&d).unwrap().is_empty());
        assert!(parse_allowlist(&d.join("missing.txt"), "arm64").is_empty());
        let _ = fs::remove_dir_all(d);
    }
}
