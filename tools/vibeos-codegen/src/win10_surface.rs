//! `tools/codegen win10-surface`: line out the Windows 10 export surface as dormant stubs,
//! and rank what real programs need. Ported from `tools/win10_surface.py`, whose module
//! docstring explains the design (reference / stubs / forwards / verify / gap / gated); this
//! port is byte-identical to it on the real tree.
//!
//! What the Python got for free and this file spells out, because each one changes output:
//! * 3.12 `Path.rglob` ORDER ([`rglob`]), which decides a module's `specs[0]`;
//! * `os.walk` order for a corpus, and `source_walk`'s sorted, pruned walk for build dirs;
//! * latin-1 round-tripping of specs, so a rewrite never re-flows a byte it did not mean to;
//! * `str.splitlines` / `str.split` whitespace, Path ordering by components, and
//!   `Counter.most_common`'s first-seen tie order;
//! * `json.dumps(indent=1)` with ASCII escapes ([`PyJson`]);
//! * a LAZY PE reader ([`FileBytes`]): over /mnt/c (9p) a full read of every image made a
//!   corpus scan I/O-bound for 12+ minutes; the tables are a few pages.

use regex::Regex;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io;
use std::os::unix::fs::FileExt;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use vibeos_build::payload_pe::{export_version, spec_exports};

pub const TIER: &str = "0xA00";
pub const BEGIN: &str = "# BEGIN win10-surface stubs";
pub const END: &str = "# END win10-surface stubs";
pub const FWD_BEGIN: &str = "# BEGIN vista forwards";
pub const FWD_END: &str = "# END vista forwards";
const ARCHES: [&str; 3] = ["i386", "x86_64", "arm64"];
const MODULE_TREES: [&str; 8] = [
    "dll",
    "win32ss",
    "ntoskrnl",
    "hal",
    "drivers",
    "base",
    "subsystems",
    "sdk/lib",
];
const SCN_MEM_EXECUTE: u32 = 0x2000_0000;
const KEEP_FLAGS: [&str; 5] = ["-ret64", "-noname", "-private", "-norelay", "-register"];
const STAGED: [&str; 6] = [
    "boot", "bootcd", "livecd", "reactos", "syswow64", "sysamd64",
];
const IMAGE_SUFFIXES: [&str; 3] = [".exe", ".dll", ".sys"];

/// Who may implement a module's missing exports, in order of preference (see the Python's
/// PROVIDERS comment). Dict order is load-bearing: `forwards` prints in it.
fn providers() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("kernel32.dll", vec!["kernel32_vista", "advapi32"]),
        ("ntdll.dll", vec!["ntdll_vista"]),
        ("advapi32.dll", vec!["advapi32_vista"]),
        ("gdi32.dll", vec!["gdi32_vista"]),
        ("user32.dll", vec!["user32_vista"]),
        ("kernelbase.dll", vec!["kernel32", "advapi32"]),
        ("ws2_32.dll", vec!["ws2help"]),
    ]
}
const LINKS_BACK: [(&str, &str); 2] = [("ws2_32.dll", "ws2help"), ("kernel32.dll", "advapi32")];

/// Gated rows whose LINKED body does not do the job (the Python's NOT_A_BODY).
fn not_a_body(name: &str) -> Option<&'static str> {
    Some(match name {
        "D3DKMTOpenAdapterFromHdc" | "D3DKMTOpenAdapterFromDeviceName" => {
            "returns success without opening an adapter"
        }
        "D3DKMTGetProcessSchedulingPriorityClass" => "returns 1 and writes nothing",
        "D3DKMTSetProcessSchedulingPriorityClass"
        | "D3DKMTSharedPrimaryLockNotification"
        | "D3DKMTSharedPrimaryUnLockNotification" => {
            "returns 1, a success status, and does nothing"
        }
        "SHCreateItemInKnownFolder" => "returns E_NOTIMPL",
        "AddClipboardFormatListener" | "RemoveClipboardFormatListener" => {
            "fails without setting a last error"
        }
        "ConvertTrusteeToSid" => "the spec row's prototype is unknown",
        _ => return None,
    })
}

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("static regex"))
}

// --- Python text semantics -------------------------------------------------------------------

/// `str.isspace()`.
pub(crate) fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// `str.split()`.
pub(crate) fn py_split(s: &str) -> Vec<&str> {
    s.split(py_space).filter(|t| !t.is_empty()).collect()
}

fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r'
            | '\x0b'
            | '\x0c'
            | '\x1c'
            | '\x1d'
            | '\x1e'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// `str.splitlines(keepends)`.
pub(crate) fn splitlines(s: &str, keepends: bool) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if is_line_break(c) {
            let mut end = i + c.len_utf8();
            if c == '\r' && it.peek().is_some_and(|&(_, n)| n == '\n') {
                it.next();
                end += 1;
            }
            out.push(&s[start..if keepends { end } else { i }]);
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn to_latin1(s: &str) -> Result<Vec<u8>, String> {
    s.chars()
        .map(|c| u8::try_from(u32::from(c)).map_err(|_| format!("cannot encode {c:?} as latin-1")))
        .collect()
}

/// `read_text(errors="replace")`.
fn read_lossy(p: &Path) -> Result<String, String> {
    fs::read(p)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| io_err(&e, p))
}

fn io_err(e: &io::Error, p: &Path) -> String {
    format!("{}: {e}", p.display())
}

/// `f"{n:#x}"` for any Python int.
fn py_hex(n: i64) -> String {
    if n < 0 {
        format!("-{:#x}", n.unsigned_abs())
    } else {
        format!("{n:#x}")
    }
}

/// Sort key of a PosixPath: its string split on `/`.
pub(crate) fn path_key(p: &Path) -> Vec<String> {
    p.to_string_lossy().split('/').map(str::to_owned).collect()
}

/// `os.path.realpath(p)` (non-strict): symlinks resolved as far as the path exists, the
/// rest normalized lexically.
pub fn resolve(p: &Path) -> PathBuf {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let mut out = PathBuf::from("/");
    let mut exists = true;
    for c in abs.components() {
        match c {
            Component::RootDir | Component::Prefix(_) | Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(n) => {
                out.push(n);
                if exists {
                    match fs::canonicalize(&out) {
                        Ok(real) => out = real,
                        Err(_) => exists = false,
                    }
                }
            }
        }
    }
    out
}

/// `Counter.most_common()`: by count, ties in first-seen order.
fn most_common(items: impl IntoIterator<Item = String>) -> Vec<(String, usize)> {
    let mut order: Vec<(String, usize)> = vec![];
    for k in items {
        match order.iter_mut().find(|(x, _)| *x == k) {
            Some(e) => e.1 += 1,
            None => order.push((k, 1)),
        }
    }
    order.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    order
}

/// Python slice `xs[:n]` for a possibly negative n.
pub(crate) fn head<T>(xs: &[T], n: i64) -> &[T] {
    let len = xs.len() as i64;
    let end = if n < 0 { (len + n).max(0) } else { n.min(len) };
    &xs[..end as usize]
}

// --- json.dumps ------------------------------------------------------------------------------

/// A JSON value with Python dict order, for `json.dumps(..., indent=1)`.
pub enum PyJson {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<PyJson>),
    Obj(Vec<(String, PyJson)>),
    /// Already-formatted JSON (a float as Python reprs it).
    Raw(String),
}

fn json_str(s: &str) -> String {
    vibeos_build::json::dumps(&Value::String(s.into()), false)
}

impl PyJson {
    pub fn from_value(v: &Value) -> PyJson {
        match v {
            Value::Null => PyJson::Null,
            Value::Bool(b) => PyJson::Bool(*b),
            Value::Number(n) => PyJson::Int(n.as_i64().unwrap_or(0)),
            Value::String(s) => PyJson::Str(s.clone()),
            Value::Array(a) => PyJson::List(a.iter().map(PyJson::from_value).collect()),
            Value::Object(m) => PyJson::Obj(
                m.iter()
                    .map(|(k, v)| (k.clone(), PyJson::from_value(v)))
                    .collect(),
            ),
        }
    }

    /// `json.dumps(self, indent=1, sort_keys=sort)`.
    pub fn dumps(&self, sort: bool) -> String {
        self.dumps_indent(1, sort)
    }

    /// `json.dumps(self, indent=indent, sort_keys=sort)`.
    pub fn dumps_indent(&self, indent: usize, sort: bool) -> String {
        let mut out = String::new();
        self.write(&mut out, 0, indent, sort);
        out
    }

    fn write(&self, out: &mut String, depth: usize, indent: usize, sort: bool) {
        let pad = |n: usize| format!("\n{}", " ".repeat(n * indent));
        match self {
            PyJson::Null => out.push_str("null"),
            PyJson::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            PyJson::Int(n) => out.push_str(&n.to_string()),
            PyJson::Str(s) => out.push_str(&json_str(s)),
            PyJson::Raw(s) => out.push_str(s),
            PyJson::List(xs) if xs.is_empty() => out.push_str("[]"),
            PyJson::List(xs) => {
                out.push('[');
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&pad(depth + 1));
                    x.write(out, depth + 1, indent, sort);
                }
                out.push_str(&pad(depth));
                out.push(']');
            }
            PyJson::Obj(kv) if kv.is_empty() => out.push_str("{}"),
            PyJson::Obj(kv) => {
                let mut kv: Vec<&(String, PyJson)> = kv.iter().collect();
                if sort {
                    kv.sort_by(|a, b| a.0.cmp(&b.0));
                }
                out.push('{');
                for (i, (k, v)) in kv.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&pad(depth + 1));
                    out.push_str(&json_str(k));
                    out.push_str(": ");
                    v.write(out, depth + 1, indent, sort);
                }
                out.push_str(&pad(depth));
                out.push('}');
            }
        }
    }
}

// --- PE --------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Export {
    pub data: bool,
    pub forward: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pe {
    pub machine: String,
    pub exports: BTreeMap<String, Export>,
    pub noname: u64,
    /// dll (lower) -> names, in first-seen dll order (a later dll wins a name collision
    /// where `gated` builds its name -> dll map).
    pub imports: Vec<(String, Vec<String>)>,
}

impl Pe {
    fn add_imports(&mut self, dll: String, names: Vec<String>) {
        match self.imports.iter_mut().find(|(d, _)| *d == dll) {
            Some((_, ns)) => ns.extend(names),
            None => self.imports.push((dll, names)),
        }
    }
}

/// An image's bytes, read on demand.
pub trait Bytes {
    fn len(&self) -> u64;
    /// Up to `n` bytes at `off` (short at the end, empty past it), as a Python slice.
    fn slice(&self, off: u64, n: u64) -> Vec<u8>;
    /// `data.find(b"\0", off)`.
    fn find0(&self, off: u64) -> Option<u64>;
}

/// Bytes already in memory.
pub struct Mem<'a>(pub &'a [u8]);

impl Bytes for Mem<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn slice(&self, off: u64, n: u64) -> Vec<u8> {
        let l = self.0.len() as u64;
        let (a, b) = (off.min(l), off.saturating_add(n).min(l));
        self.0[a as usize..b as usize].to_vec()
    }
    fn find0(&self, off: u64) -> Option<u64> {
        if off > self.0.len() as u64 {
            return None;
        }
        self.0[off as usize..]
            .iter()
            .position(|&b| b == 0)
            .map(|i| off + i as u64)
    }
}

const PAGE: u64 = 1 << 16;

/// A file read a page at a time, each page once: the headers and tables of an image are a
/// few pages, and a full read of a 250 MB DLL over 9p is what made the Python mmap.
pub struct FileBytes {
    file: fs::File,
    len: u64,
    pages: RefCell<HashMap<u64, std::rc::Rc<Vec<u8>>>>,
}

impl FileBytes {
    pub fn open(p: &Path) -> io::Result<FileBytes> {
        let file = fs::File::open(p)?;
        let len = file.metadata()?.len();
        Ok(FileBytes {
            file,
            len,
            pages: RefCell::new(HashMap::new()),
        })
    }

    fn page(&self, n: u64) -> std::rc::Rc<Vec<u8>> {
        if let Some(p) = self.pages.borrow().get(&n) {
            return p.clone();
        }
        let start = n * PAGE;
        let mut buf = vec![0u8; PAGE.min(self.len.saturating_sub(start)) as usize];
        let mut got = 0;
        while got < buf.len() {
            match self.file.read_at(&mut buf[got..], start + got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        buf.truncate(got);
        let rc = std::rc::Rc::new(buf);
        self.pages.borrow_mut().insert(n, rc.clone());
        rc
    }
}

impl Bytes for FileBytes {
    fn len(&self) -> u64 {
        self.len
    }
    fn slice(&self, off: u64, n: u64) -> Vec<u8> {
        let end = off.saturating_add(n).min(self.len);
        let mut out = Vec::new();
        let mut at = off;
        while at < end {
            let page = self.page(at / PAGE);
            let lo = (at % PAGE) as usize;
            let hi = ((end - at / PAGE * PAGE).min(PAGE) as usize).min(page.len());
            if lo >= hi {
                break;
            }
            out.extend_from_slice(&page[lo..hi]);
            at += (hi - lo) as u64;
        }
        out
    }
    fn find0(&self, off: u64) -> Option<u64> {
        let mut at = off;
        while at < self.len {
            let page = self.page(at / PAGE);
            let lo = (at % PAGE) as usize;
            if lo >= page.len() {
                return None;
            }
            if let Some(i) = page[lo..].iter().position(|&b| b == 0) {
                return Some(at + i as u64);
            }
            at += (page.len() - lo) as u64;
        }
        None
    }
}

/// `struct.unpack_from` of `n` bytes at `off`: the bytes, or struct.error's message.
fn unpack(d: &dyn Bytes, off: i64, n: u64) -> Result<Vec<u8>, String> {
    let len = d.len();
    if off < 0 || off as u64 + n > len {
        return Err(format!(
            "truncated or malformed image: unpack_from requires a buffer of at least {} bytes for unpacking {n} bytes at offset {off} (actual buffer size is {len})",
            off + n as i64
        ));
    }
    Ok(d.slice(off as u64, n))
}

fn le(b: &[u8], at: usize, n: usize) -> u64 {
    b[at..at + n]
        .iter()
        .rev()
        .fold(0, |acc, &x| (acc << 8) | u64::from(x))
}

fn u16at(d: &dyn Bytes, off: i64) -> Result<u64, String> {
    Ok(le(&unpack(d, off, 2)?, 0, 2))
}
fn u32at(d: &dyn Bytes, off: i64) -> Result<u64, String> {
    Ok(le(&unpack(d, off, 4)?, 0, 4))
}

/// Exports (with data/forwarder classification) and imports (incl. delay-load). Errors are
/// the Python PEError's text.
pub fn read_pe(d: &dyn Bytes) -> Result<Pe, String> {
    if d.slice(0, 2) != b"MZ" {
        return Err("not an MZ image".into());
    }
    let pe = u32at(d, 0x3C)? as i64;
    if d.slice(pe as u64, 4) != b"PE\0\0" {
        return Err("no PE signature".into());
    }
    let h = unpack(d, pe + 4, 4)?;
    let (machine, nsect) = (le(&h, 0, 2), le(&h, 2, 2));
    let optsize = u16at(d, pe + 20)? as i64;
    let opt = pe + 24;
    let magic = u16at(d, opt)?;
    if magic != 0x10B && magic != 0x20B {
        return Err(format!("unknown optional-header magic {magic:#x}"));
    }
    let wide = magic == 0x20B;
    let image_base = if wide {
        le(&unpack(d, opt + 24, 8)?, 0, 8) as i64
    } else {
        u32at(d, opt + 28)? as i64
    };
    let ndirs = u32at(d, opt + if wide { 108 } else { 92 })?;
    let ddir = opt + if wide { 112 } else { 96 };
    let directory = |i: u64| -> Result<(i64, i64), String> {
        if i >= ndirs {
            return Ok((0, 0));
        }
        let b = unpack(d, ddir + 8 * i as i64, 8)?;
        Ok((le(&b, 0, 4) as i64, le(&b, 4, 4) as i64))
    };
    let mut sections = vec![];
    for i in 0..nsect as i64 {
        let sh = opt + optsize + 40 * i;
        let b = unpack(d, sh + 8, 16)?;
        let (vsize, va, rawsize, rawptr) =
            (le(&b, 0, 4), le(&b, 4, 4), le(&b, 8, 4), le(&b, 12, 4));
        let chars = u32at(d, sh + 36)? as u32;
        sections.push((va as i64, vsize.max(rawsize) as i64, rawptr as i64, chars));
    }
    let section = |rva: i64| {
        sections
            .iter()
            .find(|s| s.0 <= rva && rva < s.0 + s.1)
            .copied()
            .ok_or_else(|| format!("RVA {} is in no section", py_hex(rva)))
    };
    let off = |rva: i64| -> Result<i64, String> {
        let (va, _, raw, _) = section(rva)?;
        Ok(raw + (rva - va))
    };
    let cstr = |rva: i64| -> Result<String, String> {
        let o = off(rva)?;
        let end = d
            .find0(o as u64)
            .ok_or_else(|| format!("unterminated string at RVA {}", py_hex(rva)))?;
        Ok(latin1(&d.slice(o as u64, end - o as u64)))
    };
    let mut out = Pe {
        machine: match machine {
            0x14C => "i386".into(),
            0x8664 => "x86_64".into(),
            0xAA64 => "arm64".into(),
            m => format!("{m:#x}"),
        },
        ..Pe::default()
    };

    let (exp_rva, exp_size) = directory(0)?;
    if exp_rva != 0 {
        let e = off(exp_rva)?;
        let b = unpack(d, e + 20, 20)?;
        let (nfuncs, nnames) = (le(&b, 0, 4), le(&b, 4, 4));
        let (funcs, names, ords) = (
            le(&b, 8, 4) as i64,
            le(&b, 12, 4) as i64,
            le(&b, 16, 4) as i64,
        );
        let mut named = HashSet::new();
        for i in 0..nnames as i64 {
            let name = cstr(u32at(d, off(names)? + 4 * i)? as i64)?;
            let idx = u16at(d, off(ords)? + 2 * i)? as i64;
            named.insert(idx);
            let rva = u32at(d, off(funcs)? + 4 * idx)? as i64;
            let export = if exp_rva <= rva && rva < exp_rva + exp_size {
                Export {
                    data: false,
                    forward: Some(cstr(rva)?),
                }
            } else {
                let chars = section(rva).map(|s| s.3).unwrap_or(0);
                Export {
                    data: chars & SCN_MEM_EXECUTE == 0,
                    forward: None,
                }
            };
            out.exports.insert(name, export);
        }
        for i in 0..nfuncs as i64 {
            if !named.contains(&i) && u32at(d, off(funcs)? + 4 * i)? != 0 {
                out.noname += 1;
            }
        }
    }

    let (step, ordinal_bit) = if wide {
        (8i64, 1u64 << 63)
    } else {
        (4, 1 << 31)
    };
    let thunks = |rva: i64| -> Result<Vec<String>, String> {
        let mut names = vec![];
        let mut t = off(rva)?;
        loop {
            let v = le(&unpack(d, t, step as u64)?, 0, step as usize);
            if v == 0 {
                return Ok(names);
            }
            names.push(if v & ordinal_bit != 0 {
                format!("#{}", v & 0xFFFF)
            } else {
                cstr(((v & 0x7FFF_FFFF) + 2) as i64)?
            });
            t += step;
        }
    };

    let (imp_rva, _) = directory(1)?;
    if imp_rva != 0 {
        let mut p = off(imp_rva)?;
        loop {
            let b = unpack(d, p, 20)?;
            let (oft, name_rva, ft) = (
                le(&b, 0, 4) as i64,
                le(&b, 12, 4) as i64,
                le(&b, 16, 4) as i64,
            );
            if oft == 0 && name_rva == 0 && ft == 0 {
                break;
            }
            let dll = cstr(name_rva)?.to_lowercase();
            let names = thunks(if oft != 0 { oft } else { ft })?;
            out.add_imports(dll, names);
            p += 20;
        }
    }

    let (dly_rva, _) = directory(13)?;
    if dly_rva != 0 {
        let mut p = off(dly_rva)?;
        loop {
            let b = unpack(d, p, 20)?;
            let (attrs, name_rva, int_rva) =
                (le(&b, 0, 4), le(&b, 4, 4) as i64, le(&b, 16, 4) as i64);
            if name_rva == 0 && int_rva == 0 {
                break;
            }
            // Attribute bit 0 clear is the VC6-era layout: the fields are VAs, not RVAs.
            let rebase = if attrs & 1 != 0 { 0 } else { image_base };
            let dll = cstr(name_rva - rebase)?.to_lowercase();
            let names = thunks(int_rva - rebase)?;
            out.add_imports(dll, names);
            p += 32;
        }
    }
    Ok(out)
}

pub enum ReadError {
    Io(String),
    Pe(String),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadError::Io(e) | ReadError::Pe(e) => f.write_str(e),
        }
    }
}

pub fn read_pe_file(path: &Path) -> Result<Pe, ReadError> {
    let b = FileBytes::open(path).map_err(|e| ReadError::Io(io_err(&e, path)))?;
    read_pe(&b).map_err(ReadError::Pe)
}

// --- API sets --------------------------------------------------------------------------------

/// {api set name prefix (lower): default host dll (lower)} from schema v6.
pub fn read_apiset_schema(raw: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let data = &Mem(raw);
    let pe = u32at(data, 0x3C)? as i64;
    let nsect = u16at(data, pe + 6)? as i64;
    let optsize = u16at(data, pe + 20)? as i64;
    let mut base = None;
    for i in 0..nsect {
        let sh = pe + 24 + optsize + 40 * i;
        let name = data.slice(sh as u64, 8);
        let trimmed: &[u8] = {
            let mut n = name.len();
            while n > 0 && name[n - 1] == 0 {
                n -= 1;
            }
            &name[..n]
        };
        if trimmed == b".apiset" {
            base = Some(u32at(data, sh + 20)? as i64);
        }
    }
    let base = base.ok_or("no .apiset section")?;
    let h = unpack(data, base, 20)?;
    let (version, count, entry_off) = (le(&h, 0, 4), le(&h, 12, 4) as i64, le(&h, 16, 4) as i64);
    if version != 6 {
        return Err(format!(
            "api set schema v{version}; only v6 (Win10+) is understood"
        ));
    }
    let wstr = |o: i64, n: i64| -> Result<String, String> {
        let b = data.slice((base + o) as u64, n as u64);
        if b.len() % 2 != 0 {
            return Err("'utf-16-le' codec can't decode: truncated data".into());
        }
        let units: Vec<u16> = b
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16(&units).map_err(|e| e.to_string())
    };
    let mut out = BTreeMap::new();
    for i in 0..count {
        let e = unpack(data, base + entry_off + 24 * i, 24)?;
        let (name_off, hashed) = (le(&e, 4, 4) as i64, le(&e, 12, 4) as i64);
        let (value_off, value_count) = (le(&e, 16, 4) as i64, le(&e, 20, 4) as i64);
        let mut host = String::new();
        for j in 0..value_count {
            let v = unpack(data, base + value_off + 20 * j, 20)?;
            let (vn_len, vv_off, vv_len) =
                (le(&v, 8, 4), le(&v, 12, 4) as i64, le(&v, 16, 4) as i64);
            if vn_len == 0 || host.is_empty() {
                host = wstr(vv_off, vv_len)?;
            }
        }
        if !host.is_empty() {
            out.insert(wstr(name_off, hashed)?.to_lowercase(), host.to_lowercase());
        }
    }
    Ok(out)
}

/// The host DLL behind `api-ms-win-…` / `ext-ms-…` ("" when the schema has no entry), or
/// None if it is not an api set.
pub fn resolve_apiset(dll: &str, schema: &BTreeMap<String, String>) -> Option<String> {
    let lower = dll.to_lowercase();
    let stem = lower.strip_suffix(".dll").unwrap_or(&lower);
    if !(stem.starts_with("api-") || stem.starts_with("ext-")) {
        return None;
    }
    let prefix = stem.rsplit_once('-').map_or(stem, |(a, _)| a);
    Some(schema.get(prefix).cloned().unwrap_or_default())
}

/// {api set name (lower): host dll (lower)} from OUR loader's table.
pub fn read_ros_apisets(text: &str) -> BTreeMap<String, String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &R,
        r#"(?m)^\s*\{\s*RTL_CONSTANT_STRING\(L"([^"]+)"\),\s*RTL_CONSTANT_STRING\(L"([^"]*)"\)"#,
    );
    r.captures_iter(text)
        .map(|c| (c[1].to_lowercase(), c[2].to_lowercase()))
        .collect()
}

fn py_isdigit(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// The host our loader redirects api set `name` to: the exact row, else the last row that
/// differs only in the trailing minor version.
pub fn ros_apiset_host(name: &str, ros: &BTreeMap<String, String>) -> Option<String> {
    let lower = name.to_lowercase();
    let name = lower.strip_suffix(".dll").unwrap_or(&lower);
    if let Some(h) = ros.get(name) {
        return Some(h.clone());
    }
    let (stem, minor) = name.rsplit_once('-').unwrap_or(("", name));
    if !py_isdigit(minor) {
        return None;
    }
    // BTreeMap order is the Python's sorted().
    ros.iter()
        .filter(|(k, _)| {
            k.rsplit_once('-')
                .is_some_and(|(s, m)| s == stem && py_isdigit(m))
        })
        .last()
        .map(|(_, v)| v.clone())
}

// --- the tree --------------------------------------------------------------------------------

/// Python 3.12 `root.rglob(name)` for a literal `name`, in its order: the root, then every
/// directory's subdirectories as `Path.walk()` (preorder, symlinked dirs not entered) visits
/// their parents, each checked for a child called `name` by listing.
pub fn rglob(root: &Path, name: &str) -> Vec<PathBuf> {
    walk_dirs(root)
        .into_iter()
        .filter(|d| fs::read_dir(d).is_ok_and(|rd| rd.flatten().any(|e| e.file_name() == name)))
        .map(|d| d.join(name))
        .collect()
}

/// Python 3.12 `root.rglob(<wildcard>)`: the same directory order as [`rglob`], and within
/// each directory every entry `matches` accepts, in listing order.
pub fn rglob_match(root: &Path, matches: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out = vec![];
    for d in walk_dirs(root) {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            if matches(&e.file_name().to_string_lossy()) {
                out.push(d.join(e.file_name()));
            }
        }
    }
    out
}

/// The directories 3.12's recursive selector visits: the root, then each directory's
/// subdirectories as `Path.walk()` (preorder, symlinked dirs not entered) visits it.
fn walk_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![root.to_path_buf()];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        let children: Vec<PathBuf> = rd
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| d.join(e.file_name()))
            .collect();
        dirs.extend(children.iter().cloned());
        stack.extend(children.into_iter().rev());
    }
    dirs
}

fn read_strict(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| io_err(&e, p))
}

/// {module file name (lower): [spec]} from every literal `spec2def(<name> <spec>)` call, then
/// `<dir>.spec` beside a CMakeLists with no spec2def of its own.
pub fn module_specs(root: &Path) -> Result<BTreeMap<String, Vec<PathBuf>>, String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(&R, r"\bspec2def\(\s*([^\s$)]+)\s+([^\s$)]+\.spec)");
    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for top in MODULE_TREES {
        for cm in rglob(&root.join(top), "CMakeLists.txt") {
            let text = read_strict(&cm)?;
            let parent = cm.parent().unwrap_or(Path::new("/"));
            for m in r.captures_iter(&text) {
                let spec = resolve(&parent.join(&m[2]));
                if spec.is_file() {
                    let list = out.entry(m[1].to_lowercase()).or_default();
                    if !list.contains(&spec) {
                        list.push(spec);
                    }
                }
            }
        }
    }
    let known: HashSet<PathBuf> = out.values().flatten().cloned().collect();
    for top in MODULE_TREES {
        for cm in rglob(&root.join(top), "CMakeLists.txt") {
            let parent = cm.parent().unwrap_or(Path::new("/"));
            let dir = parent
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let spec = resolve(&parent.join(format!("{dir}.spec")));
            if spec.is_file() && !known.contains(&spec) && !read_strict(&cm)?.contains("spec2def") {
                out.entry(format!("{}.dll", dir.to_lowercase()))
                    .or_default()
                    .push(spec);
            }
        }
    }
    Ok(out)
}

fn py_int0(s: &str) -> Result<i64, String> {
    let bad = || format!("invalid literal for int() with base 0: {s:?}");
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return i64::from_str_radix(h, 16).map_err(|_| bad());
    }
    if s.len() > 1 && s.starts_with('0') && !s.bytes().all(|b| b == b'0') {
        return Err(bad());
    }
    s.parse().map_err(|_| bad())
}

/// Directories whose `add_subdirectory` the default build never reaches: behind
/// `if(DLL_EXPORT_VERSION GREATER_EQUAL X)` above `version`, or commented out.
pub fn unbuilt_dirs(version: u32, root: &Path) -> Result<HashSet<PathBuf>, String> {
    static IFV: OnceLock<Regex> = OnceLock::new();
    static SUB: OnceLock<Regex> = OnceLock::new();
    static IF: OnceLock<Regex> = OnceLock::new();
    static ELSE: OnceLock<Regex> = OnceLock::new();
    static ELSEIF: OnceLock<Regex> = OnceLock::new();
    static ENDIF: OnceLock<Regex> = OnceLock::new();
    let ifv = re(
        &IFV,
        r"(?i)^\s*if\s*\(\s*DLL_EXPORT_VERSION\s+GREATER_EQUAL\s+(0x[0-9A-Fa-f]+|\d+)\s*\)",
    );
    let sub = re(&SUB, r"^\s*(#\s*)?add_subdirectory\s*\(\s*([^\s$)]+)");
    let (if_, else_, elseif, endif) = (
        re(&IF, r"^\s*if\s*\("),
        re(&ELSE, r"^\s*else\s*\("),
        re(&ELSEIF, r"^\s*elseif\s*\("),
        re(&ENDIF, r"^\s*endif\s*\("),
    );
    let mut out = HashSet::new();
    for top in MODULE_TREES {
        for cm in rglob(&root.join(top), "CMakeLists.txt") {
            let parent = cm.parent().unwrap_or(Path::new("/"));
            let mut stack: Vec<Option<bool>> = vec![];
            let text = read_lossy(&cm)?;
            for line in splitlines(&text, false) {
                let sm = sub.captures(line);
                let code = if sm.is_some() {
                    line
                } else {
                    line.split('#').next().unwrap_or("")
                };
                if let Some(m) = ifv.captures(code) {
                    stack.push(Some(py_int0(&m[1])? > i64::from(version)));
                    continue;
                }
                if if_.is_match(code) {
                    stack.push(None);
                    continue;
                }
                if else_.is_match(code) && !stack.is_empty() {
                    if let Some(Some(b)) = stack.last_mut() {
                        *b = !*b;
                    }
                    continue;
                }
                if elseif.is_match(code) && !stack.is_empty() {
                    *stack.last_mut().expect("nonempty") = None;
                    continue;
                }
                if endif.is_match(code) && !stack.is_empty() {
                    stack.pop();
                    continue;
                }
                if let Some(sm) = sm {
                    if sm.get(1).is_some_and(|g| !g.as_str().is_empty())
                        || stack.iter().any(|g| *g == Some(true))
                    {
                        out.insert(resolve(&parent.join(&sm[2])));
                    }
                }
            }
        }
    }
    Ok(out)
}

pub fn strip_block(text: &str, begin: &str, end: &str) -> String {
    let r = Regex::new(&format!(
        r"(?s)\n?{}.*?{}\n?",
        regex::escape(begin),
        regex::escape(end)
    ))
    .expect("block regex");
    r.replace_all(text, regex::NoExpand("\n")).into_owned()
}

fn strip_both(text: &str) -> String {
    strip_block(&strip_block(text, BEGIN, END), FWD_BEGIN, FWD_END)
}

static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A temp file holding `text` (UTF-8, as Python's text-mode NamedTemporaryFile writes it),
/// removed on drop.
struct TempSpec(PathBuf);

impl TempSpec {
    fn new(text: &str) -> Result<TempSpec, String> {
        let n = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("win10-surface-{}-{n}.spec", std::process::id()));
        fs::write(&p, text).map_err(|e| io_err(&e, &p))?;
        Ok(TempSpec(p))
    }
}

impl Drop for TempSpec {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn exports_of(spec: &Path, arch: &str, version: u32) -> Result<BTreeMap<String, String>, String> {
    spec_exports(spec, arch, version).map_err(|e| e.message)
}

/// Every name the spec declares under ANY version or arch, generated block excluded.
pub fn declared_names(spec: &Path) -> Result<BTreeSet<String>, String> {
    let tmp = TempSpec::new(&strip_block(&read_lossy(spec)?, BEGIN, END))?;
    let mut names = BTreeSet::new();
    for a in ARCHES {
        names.extend(exports_of(&tmp.0, a, 0xFFF)?.into_keys());
    }
    Ok(names)
}

// --- reference -------------------------------------------------------------------------------

fn windows_files(win: &Path, module: &str) -> (Option<PathBuf>, Option<PathBuf>) {
    let (sys32, wow) = (win.join("System32"), win.join("SysWOW64"));
    let x64 = [sys32.join(module), sys32.join("drivers").join(module)]
        .into_iter()
        .find(|p| p.is_file());
    let x86 = Some(wow.join(module)).filter(|p| p.is_file());
    (x64, x86)
}

pub fn windows_build(win: &Path) -> Result<String, String> {
    let p = win.join("System32").join("ntoskrnl.exe");
    let data = fs::read(&p).map_err(|e| io_err(&e, &p))?;
    let sig = 0xFEEF04BDu32.to_le_bytes();
    let Some(at) = data.windows(4).position(|w| w == sig) else {
        return Ok("unknown".into());
    };
    let b = unpack(&Mem(&data), at as i64 + 8, 8)?;
    let (ms, ls) = (le(&b, 0, 4), le(&b, 4, 4));
    Ok(format!(
        "{}.{}.{}.{}",
        ms >> 16,
        ms & 0xFFFF,
        ls >> 16,
        ls & 0xFFFF
    ))
}

pub fn build_reference(win: &Path, root: &Path) -> Result<Value, String> {
    let mut mods = serde_json::Map::new();
    for module in module_specs(root)?.keys() {
        let (x64, x86) = windows_files(win, module);
        if x64.is_none() && x86.is_none() {
            continue;
        }
        let mut entry = serde_json::Map::new();
        for (tag, path) in [("x64", x64), ("x86", x86)] {
            let Some(path) = path else { continue };
            let pe = match read_pe_file(&path) {
                Ok(pe) => pe,
                Err(e) => {
                    eprintln!("win10_surface: skip {}: {e}", path.display());
                    continue;
                }
            };
            let exports: serde_json::Map<String, Value> = pe
                .exports
                .iter()
                .map(|(n, e)| {
                    (
                        n.clone(),
                        serde_json::json!({"data": e.data, "forward": e.forward}),
                    )
                })
                .collect();
            entry.insert(
                tag.into(),
                serde_json::json!({"exports": exports, "noname": pe.noname}),
            );
        }
        if !entry.is_empty() {
            mods.insert(module.clone(), Value::Object(entry));
        }
    }
    Ok(serde_json::json!({
        "windows": win.to_string_lossy(),
        "build": windows_build(win)?,
        "modules": mods,
    }))
}

/// A `sys.exit("...")`: the message on stderr, exit status 1.
pub struct Exit(pub String);

fn load_reference(path: &Path) -> Result<Value, Fail> {
    if !path.is_file() {
        return Err(Fail::Exit(format!(
            "win10_surface: no reference at {}\n  fix: python3 tools/win10_surface.py reference --windows /mnt/c/Windows",
            path.display()
        )));
    }
    serde_json::from_str(&fs::read_to_string(path).map_err(|e| io_err(&e, path))?)
        .map_err(|e| Fail::Err(format!("{}: {e}", path.display())))
}

fn exports_of_ref<'a>(r: &'a Value, tag: &str) -> Option<&'a serde_json::Map<String, Value>> {
    r.get(tag)?.get("exports")?.as_object()
}

// --- stubs -----------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub lines: Vec<String>,
    pub data: Vec<String>,
    pub skipped: Vec<String>,
}

fn name_ok(name: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"^[A-Za-z_?$@][A-Za-z0-9_?$@<>~.\-]*$").is_match(name)
}

pub fn plan_module(spec: &Path, mref: &Value) -> Result<Plan, String> {
    let declared = declared_names(spec)?;
    let empty = serde_json::Map::new();
    let x64 = exports_of_ref(mref, "x64").unwrap_or(&empty);
    let x86 = exports_of_ref(mref, "x86").unwrap_or(&empty);
    let have_x86 = mref.get("x86").is_some();
    let all: BTreeSet<&String> = x64.keys().chain(x86.keys()).collect();
    let mut plan = Plan {
        lines: vec![],
        data: vec![],
        skipped: vec![],
    };
    for name in all {
        if declared.contains(name.as_str()) {
            continue;
        }
        if !name_ok(name) {
            plan.skipped.push(name.clone());
            continue;
        }
        let info = x64.get(name).unwrap_or_else(|| &x86[name]);
        if info["data"] == true {
            plan.data.push(name.clone());
            continue;
        }
        let arch = if have_x86 && x64.contains_key(name) && !x86.contains_key(name) {
            " -arch=win64"
        } else if x86.contains_key(name) && !x64.contains_key(name) {
            " -arch=win32"
        } else {
            ""
        };
        let tail = match info["forward"].as_str() {
            Some(f) if !f.is_empty() => format!(" # -> {f}"),
            _ => String::new(),
        };
        plan.lines
            .push(format!("@ stub{arch} -version={TIER}+ {name}{tail}"));
    }
    Ok(plan)
}

pub fn render_block(plan: &Plan, build: &str) -> String {
    let mut out = vec![
        BEGIN.to_owned(),
        format!("# Generated by tools/win10_surface.py from Windows {build}; do not edit by hand."),
        "# Names that build exports and this spec does not declare. Dormant below".into(),
        format!(
            "# DLL_EXPORT_VERSION {TIER}; give a name a real line above and re-run to drop it."
        ),
    ];
    out.extend(plan.lines.iter().cloned());
    if !plan.data.is_empty() {
        out.push("# Data exports (need an `extern`, not a code stub):".into());
        out.extend(plan.data.iter().map(|n| format!("#   {n}")));
    }
    out.push(END.into());
    out.join("\n") + "\n"
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpecRow {
    pub kind: String,
    pub opts: Vec<String>,
    pub args: String,
    pub target: String,
}

/// {name: every row declaring it}, from spec text (comments stripped).
pub fn spec_rows(text: &str) -> BTreeMap<String, Vec<SpecRow>> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(&R, r"^([^(\s]+)(\([^)]*\))?");
    let mut out: BTreeMap<String, Vec<SpecRow>> = BTreeMap::new();
    for line in splitlines(text, false) {
        let toks = py_split(line.split('#').next().unwrap_or(""));
        if toks.len() < 3 || !(toks[0] == "@" || py_isdigit(toks[0])) {
            continue;
        }
        let kind = toks[1];
        let mut rest = &toks[2..];
        let mut opts = vec![];
        while let Some(t) = rest.first().filter(|t| t.starts_with('-')) {
            opts.push((*t).to_owned());
            rest = &rest[1..];
        }
        if rest.is_empty() {
            continue;
        }
        let joined = rest.join(" ");
        let Some(m) = r.captures(&joined) else {
            continue;
        };
        let end = m.get(0).expect("whole").end();
        let after = py_split(&joined[end..]);
        out.entry(m[1].to_owned()).or_default().push(SpecRow {
            kind: kind.to_owned(),
            opts,
            args: m.get(2).map_or("", |g| g.as_str()).to_owned(),
            target: after.first().map_or("", |s| s).to_owned(),
        });
    }
    out
}

fn stub_flag(opts: &[String]) -> bool {
    opts.iter().any(|o| o == "-stub" || o.starts_with("-stub="))
}

/// A row in the form the generator writes (see the Python's `_generated_row`).
fn generated_row(line: &str, begin: &str) -> bool {
    let rows = spec_rows(line);
    let Some((name, rs)) = rows.iter().next() else {
        return true;
    };
    if rs.is_empty() {
        return true;
    }
    if begin == BEGIN {
        return rs[0].opts.iter().any(|o| *o == format!("-version={TIER}+"));
    }
    Regex::new(&format!(r"\s\w+\.{}\s*(#.*)?$", regex::escape(name)))
        .expect("row regex")
        .is_match(line)
}

/// Rows of the block on disk that the new block drops while no row outside it declares the
/// name: an edit made INSIDE the block, which regenerating would silently revert.
pub fn hand_edits(old: &str, block: Option<&str>, begin: &str, end: &str) -> Vec<String> {
    let r = Regex::new(&format!(
        r"(?s){}(.*?){}",
        regex::escape(begin),
        regex::escape(end)
    ))
    .expect("block regex");
    let Some(m) = r.captures(old) else {
        return vec![];
    };
    let kept: HashSet<&str> = splitlines(block.unwrap_or(""), false).into_iter().collect();
    let outside = spec_rows(&strip_both(old));
    let mut edits = vec![];
    for line in splitlines(&m[1], false) {
        if kept.contains(line) || !line.starts_with('@') || generated_row(line, begin) {
            continue;
        }
        if !spec_rows(line).keys().any(|n| outside.contains_key(n)) {
            edits.push(line.to_owned());
        }
    }
    edits
}

/// Why a command stopped short.
pub enum Fail {
    /// `HandEditedBlock`: "error: ..." on stderr, exit status 2.
    HandEdited(String),
    /// `sys.exit(msg)`: msg on stderr, exit status 1.
    Exit(String),
    /// An uncaught exception in the Python: a traceback and exit status 1.
    Err(String),
}

impl From<String> for Fail {
    fn from(e: String) -> Fail {
        Fail::Err(e)
    }
}

/// Write (or remove, when block is None) the generated block, byte-preserving outside it.
/// True if the file changed.
pub fn apply_block(
    spec: &Path,
    block: Option<&str>,
    begin: &str,
    end: &str,
    force: bool,
) -> Result<bool, Fail> {
    let old = latin1(&fs::read(spec).map_err(|e| io_err(&e, spec))?);
    if !force {
        let edits = hand_edits(&old, block, begin, end);
        if !edits.is_empty() {
            return Err(Fail::HandEdited(format!(
                "{}: {} row(s) inside the generated block would be discarded:\n{}\n  Move each above the block as a real line (or pass --force to drop them).",
                spec.display(),
                edits.len(),
                edits.iter().map(|e| format!("    {e}")).collect::<Vec<_>>().join("\n")
            )));
        }
    }
    let pat = Regex::new(&format!(
        r"(?s)\n?{}.*?{}\n",
        regex::escape(begin),
        regex::escape(end)
    ))
    .expect("block regex");
    let new = match block {
        None => pat.replace_all(&old, "").into_owned(),
        Some(b) if pat.is_match(&old) => pat
            .replacen(&old, 1, regex::NoExpand(&format!("\n{b}")))
            .into_owned(),
        Some(b) => {
            let sep = if !old.is_empty() && !old.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            format!("{old}{sep}\n{b}")
        }
    };
    if new == old {
        return Ok(false);
    }
    fs::write(spec, to_latin1(&new)?).map_err(|e| io_err(&e, spec))?;
    Ok(true)
}

/// (module, spec, its reference), each spec once.
fn specs_for<'a>(
    modules: &'a BTreeMap<String, Vec<PathBuf>>,
    rref: &'a Value,
) -> Vec<(&'a str, &'a Path, &'a Value)> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for (module, specs) in modules {
        let Some(m) = rref["modules"].get(module) else {
            continue;
        };
        for spec in specs {
            if seen.insert(spec.clone()) {
                out.push((module.as_str(), spec.as_path(), m));
            }
        }
    }
    out
}

// --- vista forwards --------------------------------------------------------------------------

fn merged_exports(mref: &Value) -> BTreeMap<String, Value> {
    let mut win: BTreeMap<String, Value> = BTreeMap::new();
    for tag in ["x86", "x64"] {
        if let Some(e) = exports_of_ref(mref, tag) {
            win.extend(e.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
    }
    win
}

fn version_start(r: &str) -> Result<i64, String> {
    let s = r.split('-').next().unwrap_or("").trim_end_matches('+');
    let h = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    i64::from_str_radix(h, 16).map_err(|_| format!("invalid literal for int() with base 16: {s:?}"))
}

/// Exports that must be the module's own body: the module itself reads the state they change,
/// and a provider's copy has its own. ntdll's loader walks ntdll's list of DLL callbacks, so a
/// callback registered in ntdll_vista is never called.
const OWN_STATE: [(&str, &str); 2] = [
    ("ntdll.dll", "LdrRegisterDllNotification"),
    ("ntdll.dll", "LdrUnregisterDllNotification"),
];

/// Forward lines for every name Windows' `module` exports, our default build does not, and
/// a provider does (the first that has it).
pub fn plan_forwards(
    module: &str,
    spec: &Path,
    provs: &[(&str, PathBuf)],
    mref: &Value,
    version: u32,
) -> Result<Vec<String>, String> {
    let text = strip_both(&latin1(&fs::read(spec).map_err(|e| io_err(&e, spec))?));
    let rows = spec_rows(&text);
    let tmp = TempSpec::new(&text)?;
    let mut mine = BTreeMap::new();
    for a in ARCHES {
        mine.insert(a, exports_of(&tmp.0, a, version)?);
    }
    drop(tmp);
    let mut prov = vec![];
    for (pmod, pspec) in provs {
        let mut theirs = BTreeMap::new();
        for a in ARCHES {
            theirs.insert(a, exports_of(pspec, a, version)?);
        }
        let prows = spec_rows(&latin1(&fs::read(pspec).map_err(|e| io_err(&e, pspec))?));
        prov.push((*pmod, theirs, prows));
    }
    let win = merged_exports(mref);
    let mut lines = vec![];
    for (name, info) in &win {
        if info["data"] == true {
            continue;
        }
        let hit = prov.iter().find_map(|(pmod, theirs, prows)| {
            let arches: Vec<&str> = ARCHES
                .into_iter()
                .filter(|a| {
                    mine[a].get(name).map(String::as_str) != Some("ok")
                        && theirs[a].get(name).map(String::as_str) == Some("ok")
                })
                .collect();
            (!arches.is_empty()).then_some((*pmod, arches, prows))
        });
        let Some((vista_mod, arches, theirs_rows)) = hit else {
            continue;
        };
        if OWN_STATE.contains(&(module, name.as_str())) {
            return Err(format!(
                "{module}!{name} would be forwarded to {vista_mod}, but {module} uses the state \
                 it changes: export {module}'s own body in its .spec"
            ));
        }
        let real = |rs: Option<&Vec<SpecRow>>| -> Vec<SpecRow> {
            rs.into_iter()
                .flatten()
                .filter(|r| r.kind != "stub" && !stub_flag(&r.opts))
                .cloned()
                .collect()
        };
        let own = real(rows.get(name));
        let theirs_real = real(theirs_rows.get(name));
        let fallback = theirs_rows.get(name).cloned().unwrap_or_default();
        let sig = [own, theirs_real, fallback]
            .into_iter()
            .find(|v| !v.is_empty())
            .map(|v| v[0].clone())
            .ok_or_else(|| format!("IndexError: no row declares {name} in {vista_mod}"))?;
        let mut starts = vec![];
        for row in rows.get(name).into_iter().flatten() {
            for o in &row.opts {
                if let Some(v) = o.strip_prefix("-version=") {
                    for r in v.split(',') {
                        starts.push(version_start(r)?);
                    }
                }
            }
        }
        let until = starts.iter().min().map(|m| m - 1);
        if until.is_some_and(|u| u < i64::from(version)) {
            continue; // the module's own row already covers the default version
        }
        let mut opt = if arches.len() == ARCHES.len() {
            String::new()
        } else {
            format!(" -arch={}", arches.join(","))
        };
        if let Some(u) = until {
            opt += &format!(" -version=0x400-{}", py_hex(u));
        }
        let mut flags: String = sig
            .opts
            .iter()
            .filter(|o| KEEP_FLAGS.contains(&o.as_str()))
            .map(|o| format!(" {o}"))
            .collect();
        if LINKS_BACK.contains(&(module, vista_mod)) && !flags.contains("-private") {
            flags += " -private";
        }
        lines.push(format!(
            "@ {}{opt}{flags} {name}{} {vista_mod}.{name}",
            sig.kind, sig.args
        ));
    }
    Ok(lines)
}

pub fn render_forwards(module: &str, providers: &[&str], lines: &[String]) -> String {
    let mut out = vec![
        FWD_BEGIN.to_owned(),
        "# Generated by tools/win10_surface.py forwards; do not edit by hand. Exports Windows'"
            .into(),
        format!(
            "# {module} has and this build would not, forwarded to the implementation in {}.",
            providers.join(" / ")
        ),
        "# Each switches off where this spec's own row for the name takes over.".into(),
    ];
    out.extend(lines.iter().cloned());
    out.push(FWD_END.into());
    out.join("\n") + "\n"
}

// --- gated rows ------------------------------------------------------------------------------

/// `source_walk(root, exclude_prefixes)`: os.walk with dirs sorted and pruned (cargo
/// `target`, and any whose root-relative path starts with a prefix), files sorted. Errors
/// propagate: a missing tree is an incomplete check, not an empty one.
pub(crate) fn source_walk(root: &Path, excl: &[&str]) -> Result<Vec<(PathBuf, Vec<String>)>, String> {
    fs::metadata(root).map_err(|e| io_err(&e, root))?;
    if !root.is_dir() {
        return Err(format!("{}: Not a directory", root.display()));
    }
    if root.components().any(|c| c.as_os_str() == "target") {
        return Ok(vec![]);
    }
    let mut out = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(top) = stack.pop() {
        let mut dirs = vec![];
        let mut files = vec![];
        for e in fs::read_dir(&top).map_err(|e| io_err(&e, &top))? {
            let e = e.map_err(|e| io_err(&e, &top))?;
            let name = e.file_name().to_string_lossy().into_owned();
            // os.walk: is_dir() follows symlinks; a symlinked dir is listed, never entered.
            if fs::metadata(e.path()).is_ok_and(|m| m.is_dir()) {
                dirs.push(name);
            } else {
                files.push(name);
            }
        }
        let rel = top.strip_prefix(root).unwrap_or(Path::new(""));
        dirs.retain(|d| {
            let p = rel.join(d);
            let s = p.to_string_lossy();
            d != "target" && !excl.iter().any(|x| s.starts_with(x))
        });
        dirs.sort();
        files.sort();
        for d in dirs.iter().rev() {
            let p = top.join(d);
            if !fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
                stack.push(p);
            }
        }
        out.push((top, files));
    }
    Ok(out)
}

/// The image the link wrote for `module` in a build dir (not a staged copy).
pub fn built_image(build: &Path, module: &str) -> Result<Option<PathBuf>, String> {
    let mut staged = STAGED.to_vec();
    staged.sort();
    let mut hits: Vec<PathBuf> = source_walk(build, &staged)?
        .into_iter()
        .filter(|(parent, files)| {
            files.iter().any(|f| f == module)
                && !parent
                    .strip_prefix(build)
                    .unwrap_or(Path::new(""))
                    .components()
                    .any(|c| {
                        STAGED.contains(&c.as_os_str().to_string_lossy().to_lowercase().as_str())
                    })
        })
        .map(|(parent, _)| parent.join(module))
        .collect();
    hits.sort_by_key(|p| path_key(p));
    Ok(hits.into_iter().next())
}

type Sizes = BTreeMap<String, BTreeSet<Option<u64>>>;

fn defined_symbols(nm: &Path, image: &Path) -> Result<Sizes, Fail> {
    if !nm.is_file() {
        return Err(Fail::Exit(format!(
            "win10_surface: llvm-nm not found at {}",
            nm.display()
        )));
    }
    let out = std::process::Command::new(nm)
        .arg("--defined-only")
        .arg(image)
        .output()
        .map_err(|e| format!("{}: {e}", nm.display()))?;
    if !out.status.success() {
        return Err(Fail::Err(format!(
            "Command '[{}, '--defined-only', {}]' returned non-zero exit status {}.",
            nm.display(),
            image.display(),
            out.status.code().unwrap_or(-1)
        )));
    }
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(&R, r"^[_@]?(.+?)(?:@(\d+))?$");
    let mut names: Sizes = BTreeMap::new();
    let text = String::from_utf8_lossy(&out.stdout);
    for ln in splitlines(&text, false) {
        let parts = py_split(ln);
        if parts.len() >= 3 {
            let n = parts[parts.len() - 1];
            names.entry(n.to_owned()).or_default().insert(None);
            if let Some(m) = r.captures(n) {
                let size = m.get(2).and_then(|g| g.as_str().parse().ok());
                names.entry(m[1].to_owned()).or_default().insert(size);
            }
        }
    }
    Ok(names)
}

/// Whether a spec row's `-arch=`/`-i386` options export it on `arch`.
fn row_on_arch(opts: &[String], arch: &str) -> bool {
    let wide = if arch == "x86_64" || arch == "arm64" {
        "win64"
    } else {
        "win32"
    };
    for opt in opts {
        if let Some(list) = opt.strip_prefix("-arch=") {
            if !list.split(',').any(|a| {
                let bare = a.trim_start_matches('!');
                (bare == arch || bare == wide) != a.starts_with('!')
            }) {
                return false;
            }
        } else if opt == "-i386" && arch != "i386" {
            return false;
        }
    }
    true
}

/// The i386 `@N` a spec argument list decorates to.
pub fn stdcall_bytes(args: &str) -> u64 {
    py_split(args.trim_matches(|c| c == '(' || c == ')'))
        .into_iter()
        .map(|a| match a {
            "int64" | "double" => 8,
            "int128" => 16,
            _ => 4,
        })
        .sum()
}

#[derive(Debug)]
pub struct GatedRow {
    pub module: String,
    pub spec: PathBuf,
    pub name: String,
    pub row: SpecRow,
    pub arches: BTreeMap<String, String>,
    pub excluded: Option<&'static str>,
}

fn build_arch(build: &Path) -> Option<&'static str> {
    match build.file_name()?.to_str()? {
        "build-i386" => Some("i386"),
        "build-amd64" => Some("x86_64"),
        "build-arm64" => Some("arm64"),
        _ => None,
    }
}

type Facts = Option<(Sizes, HashMap<String, String>)>;

/// Every row Windows exports (code, not data) that the spec gates out of `version`.
pub fn survey_gated(
    root: &Path,
    builds: &[PathBuf],
    rref: &Value,
    version: u32,
) -> Result<Vec<GatedRow>, Fail> {
    let nm = root.join(".build-tools/llvm-mingw/bin/llvm-nm");
    let mut images: HashMap<(String, PathBuf), Facts> = HashMap::new();
    let modules = module_specs(root)?;
    let mut target_states: HashMap<(PathBuf, &str), BTreeMap<String, String>> = HashMap::new();
    let mut out = vec![];
    for (module, spec, mref) in specs_for(&modules, rref) {
        let win = merged_exports(mref);
        let text = strip_both(&latin1(&fs::read(spec).map_err(|e| io_err(&e, spec))?));
        let rows = spec_rows(&text);
        let mut states = BTreeMap::new();
        for a in ARCHES {
            states.insert(a, exports_of(spec, a, version)?);
        }
        for (name, rs) in &rows {
            if win.get(name).is_none_or(|w| w["data"] == true) {
                continue;
            }
            let real: Vec<&SpecRow> = rs
                .iter()
                .filter(|r| {
                    r.kind != "stub"
                        && !stub_flag(&r.opts)
                        && r.opts.iter().any(|o| o.starts_with("-version="))
                })
                .collect();
            if real.is_empty() {
                continue;
            }
            let mut arches = BTreeMap::new();
            for build in builds {
                let Some(arch) = build_arch(build) else {
                    continue;
                };
                if !states[arch]
                    .get(name)
                    .is_some_and(|s| s.starts_with("exported only"))
                {
                    continue;
                }
                // A name can have one row per arch: judge the row this arch builds.
                let row = real
                    .iter()
                    .find(|r| row_on_arch(&r.opts, arch))
                    .unwrap_or(&real[0]);
                let target = if row.target.is_empty() {
                    name.as_str()
                } else {
                    row.target.as_str()
                };
                let key = (module.to_owned(), build.clone());
                if !images.contains_key(&key) {
                    let facts = match built_image(build, module)? {
                        None => None,
                        Some(img) => {
                            let pe = read_pe_file(&img).map_err(|e| Fail::Err(e.to_string()))?;
                            let mut imported = HashMap::new();
                            for (d, ns) in &pe.imports {
                                for n in ns {
                                    imported.insert(n.clone(), d.to_lowercase());
                                }
                            }
                            Some((defined_symbols(&nm, &img)?, imported))
                        }
                    };
                    images.insert(key.clone(), facts);
                }
                let facts = &images[&key];
                let verdict = if target.contains('.') {
                    let (tmod, tname) = target.split_once('.').expect("has a dot");
                    let live = match modules.get(&format!("{}.dll", tmod.to_lowercase())) {
                        None => false,
                        Some(specs) if specs.is_empty() => false,
                        Some(specs) => {
                            let k = (specs[0].clone(), arch);
                            if !target_states.contains_key(&k) {
                                target_states
                                    .insert(k.clone(), exports_of(&specs[0], arch, version)?);
                            }
                            target_states[&k].get(tname).map(String::as_str) == Some("ok")
                        }
                    };
                    if live {
                        "forward".to_owned()
                    } else {
                        "forward-dead".to_owned()
                    }
                } else {
                    match facts {
                        None => "noimage".into(),
                        Some((_, imported)) if imported.contains_key(target) => {
                            format!("imported:{}", imported[target])
                        }
                        Some((defined, _)) if defined.contains_key(target) => {
                            // The body under this name may be ANOTHER function; i386's
                            // stdcall decoration is the size on record.
                            let sizes: BTreeSet<u64> =
                                defined[target].iter().flatten().copied().collect();
                            let want = stdcall_bytes(&row.args);
                            if arch == "i386"
                                && row.kind == "stdcall"
                                && !sizes.is_empty()
                                && !sizes.contains(&want)
                            {
                                let have: Vec<String> = sizes.iter().map(u64::to_string).collect();
                                format!("signature:@{}!=@{want}", have.join("/"))
                            } else {
                                "linked".into()
                            }
                        }
                        Some(_) => "absent".into(),
                    }
                };
                arches.insert(arch.to_owned(), verdict);
            }
            if !arches.is_empty() {
                out.push(GatedRow {
                    module: module.to_owned(),
                    spec: spec.to_path_buf(),
                    name: name.clone(),
                    row: real[0].clone(),
                    arches,
                    excluded: not_a_body(name),
                });
            }
        }
    }
    Ok(out)
}

/// `line` with its `-version=0xNNN+` removed, or None when the row is not that shape.
pub fn ungate_line(line: &str) -> Option<String> {
    static R: OnceLock<fancy_regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        fancy_regex::Regex::new(r"\s-version=0x([0-9A-Fa-f]+)\+(?=\s)").expect("static regex")
    });
    let (body, sep, comment) = match line.split_once('#') {
        Some((b, c)) => (b, "#", c),
        None => (line, "", ""),
    };
    let hits: Vec<_> = r.find_iter(body).flatten().collect();
    if hits.len() != 1 {
        return None;
    }
    let m = hits[0];
    Some(format!(
        "{}{}{sep}{comment}",
        &body[..m.start()],
        &body[m.end()..]
    ))
}

/// Ungate every row linked (or forwarding to a live export) on ALL the arches it is gated
/// on. Returns (rows changed, rows left for a human).
pub fn apply_ungate(rows: &[GatedRow]) -> Result<(usize, Vec<String>), String> {
    let mut by_spec: Vec<(&Path, Vec<&GatedRow>)> = vec![];
    for g in rows {
        let kinds: BTreeSet<&str> = g.arches.values().map(String::as_str).collect();
        if g.excluded.is_none()
            && (kinds == BTreeSet::from(["linked"]) || kinds == BTreeSet::from(["forward"]))
        {
            match by_spec.iter_mut().find(|(s, _)| *s == g.spec) {
                Some((_, gs)) => gs.push(g),
                None => by_spec.push((&g.spec, vec![g])),
            }
        }
    }
    let (mut changed, mut manual) = (0, vec![]);
    for (spec, gs) in by_spec {
        let text = latin1(&fs::read(spec).map_err(|e| io_err(&e, spec))?);
        let mut lines: Vec<String> = splitlines(&text, true)
            .into_iter()
            .map(str::to_owned)
            .collect();
        for g in gs {
            let pat = Regex::new(&format!(
                r"^\s*(@|\d+)\s+{}((\s+-\S+)*)\s+{}(\(|\s|$)",
                regex::escape(&g.row.kind),
                regex::escape(&g.name)
            ))
            .map_err(|e| e.to_string())?;
            let idx: Vec<usize> = lines
                .iter()
                .enumerate()
                .filter(|(_, ln)| pat.captures(ln).is_some_and(|m| m[2].contains("-version=")))
                .map(|(i, _)| i)
                .collect();
            let new = if idx.len() == 1 {
                ungate_line(&lines[idx[0]])
            } else {
                None
            };
            match new {
                None => manual.push(format!("{}!{}: {}", g.module, g.name, g.row.opts.join(" "))),
                Some(n) => {
                    lines[idx[0]] = n;
                    changed += 1;
                }
            }
        }
        fs::write(spec, to_latin1(&lines.concat())?).map_err(|e| io_err(&e, spec))?;
    }
    Ok((changed, manual))
}

// --- verify ----------------------------------------------------------------------------------

fn spec2def(
    binary: &Path,
    spec_text: &str,
    module: &str,
    arch: &str,
    version: &str,
) -> Result<Vec<u8>, String> {
    let n = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let t = std::env::temp_dir().join(format!("win10-surface-verify-{}-{n}", std::process::id()));
    fs::create_dir_all(&t).map_err(|e| io_err(&e, &t))?;
    let run = || -> Result<Vec<u8>, String> {
        fs::write(t.join("in.spec"), spec_text).map_err(|e| e.to_string())?;
        let out = std::process::Command::new(binary)
            .arg(format!("-n={module}"))
            .arg(format!("-a={arch}"))
            .arg(format!("-d={}", t.join("out.def").display()))
            .arg(format!("-s={}", t.join("out.rs").display()))
            .arg(format!("--version={version}"))
            .arg(t.join("in.spec"))
            .output()
            .map_err(|e| format!("{}: {e}", binary.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let err = err.trim_matches(py_space);
            let rc = out.status.code().unwrap_or_else(|| {
                use std::os::unix::process::ExitStatusExt;
                -out.status.signal().unwrap_or(0)
            });
            return Err(if err.is_empty() {
                format!("spec2def rc={rc}")
            } else {
                err.to_owned()
            });
        }
        let mut b = fs::read(t.join("out.def")).map_err(|e| e.to_string())?;
        b.push(0);
        b.extend(fs::read(t.join("out.rs")).map_err(|e| e.to_string())?);
        Ok(b)
    };
    let r = run();
    let _ = fs::remove_dir_all(&t);
    r
}

pub fn verify_spec(
    binary: &Path,
    module: &str,
    spec: &Path,
    default: &str,
) -> Result<Vec<String>, String> {
    let text = read_lossy(spec)?;
    if !text.contains(BEGIN) {
        return Ok(vec![]);
    }
    let mut problems = vec![];
    for arch in ARCHES {
        let check = || -> Result<Option<String>, String> {
            let mut p = None;
            if spec2def(binary, &text, module, arch, default)?
                != spec2def(
                    binary,
                    &strip_block(&text, BEGIN, END),
                    module,
                    arch,
                    default,
                )?
            {
                p = Some(format!(
                    "{}: {arch} output at {default} CHANGES (block not dormant)",
                    spec.display()
                ));
            }
            spec2def(binary, &text, module, arch, TIER)?;
            Ok(p)
        };
        match check() {
            Ok(Some(p)) => problems.push(p),
            Ok(None) => {}
            Err(e) => problems.push(format!("{}: {arch}: spec2def failed: {e}", spec.display())),
        }
    }
    Ok(problems)
}

// --- gap -------------------------------------------------------------------------------------

fn redist(dll: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"^(vcruntime|msvcp\d|msvcr\d|concrt|vcomp|vccorlib|mfc|d3dx|xinput1_[0-3]|xaudio2_[0-7])",
    )
    .is_match(dll)
}

/// (app, image) for every .exe/.dll/.sys under each root, in os.walk order; app is the
/// root's name plus the first path component below it.
pub fn iter_images(roots: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut out = vec![];
    for root in roots {
        let rname = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut stack = vec![root.clone()];
        while let Some(top) = stack.pop() {
            let Ok(rd) = fs::read_dir(&top) else { continue };
            let (mut dirs, mut files) = (vec![], vec![]);
            for e in rd {
                let Ok(e) = e else { break };
                if fs::metadata(e.path()).is_ok_and(|m| m.is_dir()) {
                    dirs.push(e.file_name());
                } else {
                    files.push(e.file_name());
                }
            }
            for f in files {
                let fs_ = f.to_string_lossy();
                let lower = fs_.to_lowercase();
                if IMAGE_SUFFIXES.iter().any(|s| lower.ends_with(s)) {
                    let p = top.join(&f);
                    let rel: Vec<_> = p
                        .strip_prefix(root)
                        .map(|r| r.components().collect())
                        .unwrap_or_default();
                    let app = if rel.len() > 1 {
                        format!("{rname}/{}", rel[0].as_os_str().to_string_lossy())
                    } else {
                        rname.clone()
                    };
                    out.push((app, p));
                }
            }
            for d in dirs.iter().rev() {
                let p = top.join(d);
                if !fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
                    stack.push(p);
                }
            }
        }
    }
    out
}

/// {name: ok | stub | arch | gated} for the HAND-WRITTEN spec (generated block removed).
fn classify(spec: &Path, arch: &str, version: u32) -> Result<BTreeMap<String, String>, String> {
    let tmp = TempSpec::new(&strip_block(
        &latin1(&fs::read(spec).map_err(|e| io_err(&e, spec))?),
        BEGIN,
        END,
    ))?;
    Ok(exports_of(&tmp.0, arch, version)?
        .into_iter()
        .map(|(n, st)| {
            let why = match st.as_str() {
                "ok" => "ok",
                "stub" => "stub",
                s if s.starts_with("not exported on") => "arch",
                _ => "gated",
            };
            (n, why.to_owned())
        })
        .collect())
}

type AppSets = BTreeMap<String, BTreeSet<String>>;

fn ranked(d: &AppSets) -> Vec<(String, Vec<String>)> {
    let mut v: Vec<(String, Vec<String>)> = d
        .iter()
        .map(|(k, a)| (k.clone(), a.iter().cloned().collect()))
        .collect();
    v.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    v
}

fn apps_json(apps: &[String]) -> PyJson {
    PyJson::List(apps.iter().map(|a| PyJson::Str(a.clone())).collect())
}

/// Rank every system import the corpus makes that our default build does not export.
pub fn gap(
    corpus: &[PathBuf],
    rref: &Value,
    schema: &BTreeMap<String, String>,
    root: &Path,
    ros: Option<BTreeMap<String, String>>,
) -> Result<PyJson, String> {
    let version = export_version(root).map_err(|e| e.message)?;
    let modules = module_specs(root)?;
    let unbuilt = unbuilt_dirs(version, root)?;
    let win = PathBuf::from(rref["windows"].as_str().unwrap_or(""));
    let images = iter_images(corpus);
    let mut private: BTreeMap<String, HashSet<String>> = BTreeMap::new();
    for (app, p) in &images {
        private.entry(app.clone()).or_default().insert(
            p.file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default(),
        );
    }
    let mut is_system: HashMap<String, bool> = HashMap::new();
    let mut need: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let mut why: HashMap<(String, String), String> = HashMap::new();
    let (mut missing_module, mut redists, mut apisets, mut unmapped) = (
        AppSets::new(),
        AppSets::new(),
        AppSets::new(),
        AppSets::new(),
    );
    let mut not_windows: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let mut win_names: HashMap<String, Option<HashSet<String>>> = HashMap::new();
    let ros = match ros {
        Some(r) => r,
        None => {
            let p = root.join("sdk/lib/apisets/apisets.table.c");
            if p.is_file() {
                read_ros_apisets(&read_strict(&p)?)
            } else {
                BTreeMap::new()
            }
        }
    };
    let mut unparsed = 0;
    let mut exports_cache: HashMap<(PathBuf, String), BTreeMap<String, String>> = HashMap::new();
    for (app, p) in &images {
        let Ok(pe) = read_pe_file(p) else {
            unparsed += 1;
            continue;
        };
        let arch = if ARCHES.contains(&pe.machine.as_str()) {
            pe.machine.as_str()
        } else {
            "x86_64"
        };
        for (dll0, names) in &pe.imports {
            let mut dll = dll0.clone();
            if private[app].contains(&dll) {
                continue;
            }
            if redist(&dll) {
                redists.entry(dll).or_default().insert(app.clone());
                continue;
            }
            let resolved = resolve_apiset(&dll, schema);
            let mut win_host = resolved
                .clone()
                .filter(|h| !h.is_empty())
                .unwrap_or_else(|| dll.clone());
            if !win_host.ends_with(".dll") {
                win_host += ".dll";
            }
            let on_windows = win_names
                .entry(win_host.clone())
                .or_insert_with(|| {
                    rref["modules"]
                        .get(&win_host)
                        .and_then(Value::as_object)
                        .map(|entry| {
                            entry
                                .values()
                                .filter_map(|t| t.get("exports").and_then(Value::as_object))
                                .flat_map(|e| e.keys().cloned())
                                .collect()
                        })
                })
                .clone();
            if resolved.is_some() {
                apisets.entry(dll.clone()).or_default().insert(app.clone());
                match ros_apiset_host(&dll, &ros).filter(|h| !h.is_empty()) {
                    None => {
                        unmapped.entry(dll).or_default().insert(app.clone());
                        continue;
                    }
                    Some(host) => {
                        dll = if host.ends_with(".dll") {
                            host
                        } else {
                            host + ".dll"
                        }
                    }
                }
            }
            let system = *is_system.entry(dll.clone()).or_insert_with(|| {
                let (a, b) = windows_files(&win, &dll);
                a.is_some() || b.is_some()
            });
            if !system {
                continue;
            }
            let specs = modules.get(&dll);
            let all_unbuilt = |specs: &Vec<PathBuf>| {
                specs.iter().all(|sp| {
                    sp.ancestors()
                        .skip(1)
                        .any(|parent| unbuilt.contains(parent))
                })
            };
            let Some(specs) = specs.filter(|s| !s.is_empty() && !all_unbuilt(s)) else {
                missing_module.entry(dll).or_default().insert(app.clone());
                continue;
            };
            let key = (specs[0].clone(), arch.to_owned());
            if !exports_cache.contains_key(&key) {
                exports_cache.insert(key.clone(), classify(&specs[0], arch, version)?);
            }
            let have = &exports_cache[&key];
            for n in names {
                if n.starts_with('#') {
                    continue;
                }
                if on_windows.as_ref().is_some_and(|w| !w.contains(n)) {
                    if have.get(n).map(String::as_str) != Some("ok") {
                        not_windows
                            .entry((dll.clone(), n.clone()))
                            .or_default()
                            .insert(app.clone());
                    }
                    continue;
                }
                let state = have.get(n).map_or("surface-only", String::as_str);
                if state != "ok" {
                    need.entry((dll.clone(), n.clone()))
                        .or_default()
                        .insert(app.clone());
                    why.insert((dll.clone(), n.clone()), state.to_owned());
                }
            }
        }
    }
    let mut fns: Vec<(&(String, String), &BTreeSet<String>)> = need.iter().collect();
    fns.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(b.0)));
    let mut nw: Vec<(&(String, String), &BTreeSet<String>)> = not_windows.iter().collect();
    nw.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(b.0)));
    let rank_json = |d: &AppSets| {
        PyJson::List(
            ranked(d)
                .into_iter()
                .map(|(k, a)| {
                    PyJson::Obj(vec![
                        ("dll".into(), PyJson::Str(k)),
                        ("apps".into(), apps_json(&a)),
                    ])
                })
                .collect(),
        )
    };
    let set_vec = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>();
    Ok(PyJson::Obj(vec![
        ("images".into(), PyJson::Int(images.len() as i64)),
        ("unparsed".into(), PyJson::Int(unparsed)),
        ("apps".into(), PyJson::Int(private.len() as i64)),
        (
            "missing_functions".into(),
            PyJson::List(
                fns.iter()
                    .map(|((d, f), a)| {
                        PyJson::Obj(vec![
                            ("dll".into(), PyJson::Str(d.clone())),
                            ("fn".into(), PyJson::Str(f.clone())),
                            (
                                "why".into(),
                                PyJson::Str(why[&(d.clone(), f.clone())].clone()),
                            ),
                            ("apps".into(), apps_json(&set_vec(a))),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "not_on_windows".into(),
            PyJson::List(
                nw.iter()
                    .map(|((d, f), a)| {
                        PyJson::Obj(vec![
                            ("dll".into(), PyJson::Str(d.clone())),
                            ("fn".into(), PyJson::Str(f.clone())),
                            ("apps".into(), apps_json(&set_vec(a))),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("missing_modules".into(), rank_json(&missing_module)),
        ("redistributables".into(), rank_json(&redists)),
        ("apiset_imports".into(), rank_json(&apisets)),
        (
            "apiset_unmapped".into(),
            PyJson::List(
                ranked(&unmapped)
                    .into_iter()
                    .map(|(k, a)| {
                        let host = resolve_apiset(&k, schema).unwrap_or_default();
                        PyJson::Obj(vec![
                            ("dll".into(), PyJson::Str(k)),
                            ("apps".into(), apps_json(&a)),
                            ("windows_host".into(), PyJson::Str(host)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
}

// --- CLI -------------------------------------------------------------------------------------

#[derive(Default)]
struct Args {
    reference: Option<String>,
    cmd: String,
    windows: Option<String>,
    apply: bool,
    force: bool,
    top: Option<i64>,
    show: Option<i64>,
    check: Option<Vec<String>>,
    spec2def: Option<String>,
    json: Option<String>,
    verbose: bool,
    positional: Vec<String>,
}

const USAGE: &str = "usage: win10_surface.py [-h] [--reference REFERENCE]\n                        {reference,stubs,forwards,verify,gap,gated} ...";

fn help() -> String {
    format!(
        "{USAGE}\n\nLine out the Windows 10 export surface as dormant stubs, and rank what real programs need.\n\n\
positional arguments:\n  {{reference,stubs,forwards,verify,gap,gated}}\n    reference           read a Windows install's export tables\n    stubs               line out missing exports as dormant spec stubs\n    forwards            forward gated exports to the *_vista DLLs\n    verify              prove every generated block is dormant and generates\n    gap                 rank what a corpus of programs imports that we lack\n    gated               gated rows whose body is already linked: export them\n\n\
options:\n  -h, --help            show this help message and exit\n  --reference REFERENCE\n                        reference JSON (default ~/.cache/vibeos/win10-surface/reference.json)\n"
    )
}

enum Parsed {
    Run(Args),
    Help(String),
}

pub(crate) fn py_int(s: &str) -> Option<i64> {
    s.trim_matches(py_space).replace('_', "").parse().ok()
}

/// argparse for this tool: options by unique prefix, `--opt=value`, nargs="+" lists.
fn parse(argv: &[String]) -> Result<Parsed, String> {
    let mut a = Args::default();
    let mut i = 0;
    // (long name, takes a value) per parser level.
    let main_opts: &[(&str, bool)] = &[("--help", false), ("--reference", true)];
    let pick = |opts: &[(&'static str, bool)],
                arg: &str|
     -> Result<(&'static str, bool, Option<String>), String> {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_owned())),
            _ => (arg, None),
        };
        if let Some(&(n, v)) = opts.iter().find(|(n, _)| *n == flag) {
            return Ok((n, v, inline));
        }
        let hits: Vec<&(&str, bool)> = opts
            .iter()
            .filter(|(n, _)| flag.starts_with("--") && n.starts_with(flag))
            .collect();
        match hits.as_slice() {
            [(n, v)] => Ok((n, *v, inline)),
            [] => Err(format!("unrecognized arguments: {arg}")),
            many => Err(format!(
                "ambiguous option: {flag} could match {}",
                many.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
            )),
        }
    };
    let value = |i: &mut usize, name: &str, inline: Option<String>| -> Result<String, String> {
        if let Some(v) = inline {
            return Ok(v);
        }
        *i += 1;
        argv.get(*i)
            .filter(|v| !v.starts_with('-') || v.len() == 1)
            .cloned()
            .ok_or_else(|| format!("argument {name}: expected one argument"))
    };
    while i < argv.len() {
        let arg = &argv[i];
        if arg == "-h" {
            return Ok(Parsed::Help(help()));
        }
        if arg.starts_with('-') && arg.len() > 1 {
            let (name, _, inline) = pick(main_opts, arg)?;
            if name == "--help" {
                return Ok(Parsed::Help(help()));
            }
            a.reference = Some(value(&mut i, "--reference", inline)?);
            i += 1;
            continue;
        }
        break;
    }
    let Some(cmd) = argv.get(i) else {
        return Err("the following arguments are required: cmd".into());
    };
    let sub: &[(&str, bool)] = match cmd.as_str() {
        "reference" => &[("--help", false), ("--windows", true)],
        "stubs" => &[("--help", false), ("--apply", false), ("--force", false), ("--top", true)],
        "forwards" => &[
            ("--help", false),
            ("--apply", false),
            ("--force", false),
            ("--show", true),
            ("--check", true),
        ],
        "verify" => &[("--help", false), ("--spec2def", true)],
        "gap" => &[("--help", false), ("--json", true), ("--top", true)],
        "gated" => &[("--help", false), ("--apply", false), ("--verbose", false)],
        other => {
            return Err(format!(
                "argument cmd: invalid choice: '{other}' (choose from 'reference', 'stubs', 'forwards', 'verify', 'gap', 'gated')"
            ))
        }
    };
    a.cmd = cmd.clone();
    i += 1;
    let mut positional_done = false;
    while i < argv.len() {
        let arg = argv[i].clone();
        if arg == "-h" {
            return Ok(Parsed::Help(format!(
                "usage: win10_surface.py {} [-h] ...\n",
                a.cmd
            )));
        }
        if arg == "-v" && a.cmd == "gated" {
            a.verbose = true;
            i += 1;
            continue;
        }
        if arg.starts_with('-') && arg.len() > 1 {
            let (name, _, inline) = pick(sub, &arg)?;
            match name {
                "--help" => {
                    return Ok(Parsed::Help(format!(
                        "usage: win10_surface.py {} [-h] ...\n",
                        a.cmd
                    )))
                }
                "--apply" => a.apply = true,
                "--force" => a.force = true,
                "--verbose" => a.verbose = true,
                "--windows" => a.windows = Some(value(&mut i, name, inline)?),
                "--spec2def" => a.spec2def = Some(value(&mut i, name, inline)?),
                "--json" => a.json = Some(value(&mut i, name, inline)?),
                "--top" | "--show" => {
                    let v = value(&mut i, name, inline)?;
                    let n = py_int(&v)
                        .ok_or_else(|| format!("argument {name}: invalid int value: '{v}'"))?;
                    if name == "--top" {
                        a.top = Some(n)
                    } else {
                        a.show = Some(n)
                    }
                }
                "--check" => {
                    // nargs="+": an inline `--check=X` is the whole list; otherwise the
                    // run of following non-option words.
                    let mut list: Vec<String> = inline.into_iter().collect();
                    if list.is_empty() {
                        while argv
                            .get(i + 1)
                            .is_some_and(|v| !(v.starts_with('-') && v.len() > 1))
                        {
                            i += 1;
                            list.push(argv[i].clone());
                        }
                    }
                    if list.is_empty() {
                        return Err("argument --check: expected at least one argument".into());
                    }
                    a.check = Some(list);
                }
                _ => unreachable!(),
            }
            i += 1;
            continue;
        }
        // A positional: gap's corpus / gated's builds take one contiguous run.
        if !matches!(a.cmd.as_str(), "gap" | "gated") || positional_done {
            return Err(format!("unrecognized arguments: {arg}"));
        }
        while i < argv.len() && !(argv[i].starts_with('-') && argv[i].len() > 1) {
            a.positional.push(argv[i].clone());
            i += 1;
        }
        positional_done = true;
    }
    if matches!(a.cmd.as_str(), "gap" | "gated") && a.positional.is_empty() {
        let what = if a.cmd == "gap" { "corpus" } else { "builds" };
        return Err(format!("the following arguments are required: {what}"));
    }
    Ok(Parsed::Run(a))
}

fn rel(root: &Path, p: &Path) -> Result<String, String> {
    p.strip_prefix(root)
        .map(|r| r.display().to_string())
        .map_err(|_| {
            format!(
                "'{}' is not in the subpath of '{}'",
                p.display(),
                root.display()
            )
        })
}

fn ref_path(a: &Args) -> PathBuf {
    match &a.reference {
        Some(r) => PathBuf::from(r),
        None => cache_dir().join("reference.json"),
    }
}

fn cache_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache/vibeos/win10-surface")
}

fn cmd_reference(root: &Path, a: &Args) -> Result<u8, Fail> {
    let win = PathBuf::from(a.windows.as_deref().unwrap_or("/mnt/c/Windows"));
    let r = build_reference(&win, root)?;
    let out = ref_path(a);
    if let Some(p) = out.parent() {
        fs::create_dir_all(p).map_err(|e| io_err(&e, p))?;
    }
    fs::write(&out, PyJson::from_value(&r).dumps(true)).map_err(|e| io_err(&e, &out))?;
    let mods = r["modules"].as_object().expect("built as an object");
    let n: usize = mods
        .values()
        .map(|m| exports_of_ref(m, "x64").map_or(0, |e| e.len()))
        .sum();
    println!(
        "reference: Windows {}, {} modules we build, {n} x64 exports -> {}",
        r["build"].as_str().unwrap_or(""),
        mods.len(),
        out.display()
    );
    Ok(0)
}

fn cmd_stubs(root: &Path, a: &Args) -> Result<u8, Fail> {
    let rref = load_reference(&ref_path(a))?;
    let build = rref["build"].as_str().unwrap_or("").to_owned();
    let modules = module_specs(root)?;
    let (mut stubs, mut data, mut skipped, mut specs, mut changed) = (0, 0, 0, 0, 0);
    let mut rows = vec![];
    for (module, spec, mref) in specs_for(&modules, &rref) {
        let plan = plan_module(spec, mref)?;
        let block =
            (!plan.lines.is_empty() || !plan.data.is_empty()).then(|| render_block(&plan, &build));
        let ch = if a.apply {
            apply_block(spec, block.as_deref(), BEGIN, END, a.force)?
        } else {
            false
        };
        stubs += plan.lines.len();
        data += plan.data.len();
        skipped += plan.skipped.len();
        specs += usize::from(block.is_some());
        changed += usize::from(ch);
        let r = rel(root, spec)?;
        rows.push((
            plan.lines.len(),
            module.to_owned(),
            path_key(Path::new(&r)),
            r,
            plan.data.len(),
        ));
    }
    rows.sort_by(|x, y| (y.0, &y.1, &y.2, y.4).cmp(&(x.0, &x.1, &x.2, x.4)));
    for (n, module, _, spec, nd) in head(&rows, a.top.unwrap_or(40)) {
        if *n > 0 || *nd > 0 {
            println!("  {n:6} stubs  {nd:4} data  {module:<24} {spec}");
        }
    }
    let verb = if a.apply {
        "wrote"
    } else {
        "would write (dry run; --apply to write)"
    };
    println!(
        "{verb}: {stubs} stubs + {data} data exports across {specs} specs ({changed} changed); {skipped} names spec2def cannot tokenize skipped; reference Windows {build}"
    );
    Ok(0)
}

fn find_in_build(build: &str, name: &str) -> Option<PathBuf> {
    rglob(Path::new(build), name)
        .into_iter()
        .find(|p| !p.components().any(|c| c.as_os_str() == "CMakeFiles"))
}

/// Follow every forward `start` exports to a real body; problems are cycles and dead ends.
pub fn check_forward_chains(
    dlls: &mut BTreeMap<String, Pe>,
    start: &str,
    load: &mut dyn FnMut(&str) -> Option<Pe>,
) -> Vec<String> {
    let mut problems = vec![];
    let exports: Vec<(String, Export)> = dlls[start]
        .exports
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for (name, exp) in exports {
        let Some(mut cur) = exp.forward.clone() else {
            continue;
        };
        let mut seen: HashSet<(String, String)> = HashSet::from([(start.to_owned(), name.clone())]);
        loop {
            let (m, f) = cur.split_once('.').unwrap_or((cur.as_str(), ""));
            let key = (format!("{}.dll", m.to_lowercase()), f.to_owned());
            if !dlls.contains_key(&key.0) {
                if let Some(pe) = load(&key.0) {
                    dlls.insert(key.0.clone(), pe);
                }
            }
            let Some(pe) = dlls
                .get(&key.0)
                .filter(|pe| pe.exports.contains_key(&key.1))
            else {
                problems.push(format!(
                    "{start}!{name}: forward chain ends at missing {cur}"
                ));
                break;
            };
            if seen.contains(&key) {
                problems.push(format!("{start}!{name}: forward CYCLE through {cur}"));
                break;
            }
            let next = pe.exports[&key.1].forward.clone();
            seen.insert(key);
            match next {
                Some(n) if !n.is_empty() => cur = n,
                _ => break,
            }
        }
    }
    problems
}

fn cmd_forwards_check(builds: &[String]) -> Result<u8, Fail> {
    let mut bad = 0;
    let provs = providers();
    let mut names: BTreeSet<String> = BTreeSet::new();
    for (m, ps) in &provs {
        names.insert((*m).to_owned());
        names.extend(ps.iter().map(|p| format!("{p}.dll")));
    }
    for build in builds {
        let mut found = BTreeMap::new();
        for n in &names {
            let Some(hit) = find_in_build(build, n) else {
                return Err(Fail::Exit(format!(
                    "win10_surface: no {n} under {build}; fix: ./vibeos-cli build"
                )));
            };
            found.insert(
                n.clone(),
                read_pe_file(&hit).map_err(|e| Fail::Err(e.to_string()))?,
            );
        }
        let mut load_err = None;
        let mut load = |n: &str| -> Option<Pe> {
            let hit = find_in_build(build, n)?;
            match read_pe_file(&hit) {
                Ok(pe) => Some(pe),
                Err(e) => {
                    load_err.get_or_insert(e.to_string());
                    None
                }
            }
        };
        let mut problems = vec![];
        for (m, _) in &provs {
            problems.extend(check_forward_chains(&mut found, m, &mut load));
        }
        if let Some(e) = load_err {
            return Err(Fail::Err(e));
        }
        let fwd: usize = provs
            .iter()
            .map(|(m, _)| {
                found[*m]
                    .exports
                    .values()
                    .filter(|e| e.forward.as_deref().is_some_and(|f| !f.is_empty()))
                    .count()
            })
            .sum();
        for p in &problems {
            println!("  {build}: {p}");
        }
        println!(
            "check {build}: {fwd} forwards followed to a body, {} problems",
            problems.len()
        );
        bad += problems.len();
    }
    Ok(u8::from(bad > 0))
}

fn cmd_forwards(root: &Path, a: &Args) -> Result<u8, Fail> {
    if let Some(builds) = &a.check {
        return cmd_forwards_check(builds);
    }
    let rref = load_reference(&ref_path(a))?;
    let modules = module_specs(root)?;
    let version = export_version(root).map_err(|e| e.message)?;
    let first = |m: &str| -> Result<PathBuf, String> {
        modules
            .get(m)
            .and_then(|s| s.first())
            .cloned()
            .ok_or_else(|| format!("KeyError: '{m}'"))
    };
    let mut total = 0;
    for (module, names) in providers() {
        let spec = first(module)?;
        let provs: Vec<(&str, PathBuf)> = names
            .iter()
            .map(|p| Ok((*p, first(&format!("{p}.dll"))?)))
            .collect::<Result<_, String>>()?;
        let mref = rref["modules"]
            .get(module)
            .ok_or_else(|| format!("KeyError: '{module}'"))?;
        let lines = plan_forwards(module, &spec, &provs, mref, version)?;
        let block = (!lines.is_empty()).then(|| render_forwards(module, &names, &lines));
        let changed = if a.apply {
            apply_block(&spec, block.as_deref(), FWD_BEGIN, FWD_END, a.force)?
        } else {
            false
        };
        total += lines.len();
        println!(
            "  {:4} forwards  {module:<14} -> {:<18} {}{}",
            lines.len(),
            names.join("/"),
            rel(root, &spec)?,
            if changed { "  (changed)" } else { "" }
        );
        for ln in head(&lines, a.show.unwrap_or(0)) {
            println!("        {ln}");
        }
    }
    let verb = if a.apply {
        "wrote"
    } else {
        "would write (dry run; --apply to write)"
    };
    println!(
        "{verb}: {total} forwards. Then re-run `stubs --apply` so the dormant block drops them."
    );
    Ok(0)
}

fn cmd_verify(root: &Path, a: &Args) -> Result<u8, Fail> {
    let binary = a
        .spec2def
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("build-amd64/host-tools/bin/spec2def"));
    if !binary.is_file() {
        return Err(Fail::Exit(format!(
            "win10_surface: no spec2def at {}\n  fix: ./vibeos-cli build --arch amd64",
            binary.display()
        )));
    }
    let default = format!("{:#x}", export_version(root).map_err(|e| e.message)?);
    let (mut problems, mut checked, mut seen) = (vec![], 0, HashSet::new());
    for (module, specs) in module_specs(root)? {
        for spec in specs {
            if !seen.contains(&spec) && read_lossy(&spec)?.contains(BEGIN) {
                seen.insert(spec.clone());
                checked += 1;
                problems.extend(verify_spec(&binary, &module, &spec, &default)?);
            }
        }
    }
    for p in &problems {
        println!("{p}");
    }
    println!(
        "verify: {checked} specs with a generated block, {} problems (dormant at {default}, generates at {TIER})",
        problems.len()
    );
    Ok(u8::from(!problems.is_empty()))
}

fn cmd_gap(root: &Path, a: &Args) -> Result<u8, Fail> {
    let rref = load_reference(&ref_path(a))?;
    let win = PathBuf::from(rref["windows"].as_str().unwrap_or(""));
    let schema_path = win.join("System32").join("apisetschema.dll");
    let schema =
        read_apiset_schema(&fs::read(&schema_path).map_err(|e| io_err(&e, &schema_path))?)?;
    let corpus: Vec<PathBuf> = a.positional.iter().map(PathBuf::from).collect();
    let res = gap(&corpus, &rref, &schema, root, None)?;
    if let Some(j) = &a.json {
        fs::write(j, res.dumps(false)).map_err(|e| format!("{j}: {e}"))?;
    }
    let PyJson::Obj(kv) = &res else {
        unreachable!()
    };
    let get = |k: &str| &kv.iter().find(|(x, _)| x == k).expect("built above").1;
    let int = |k: &str| match get(k) {
        PyJson::Int(n) => *n,
        _ => 0,
    };
    let list = |k: &str| match get(k) {
        PyJson::List(v) => v.as_slice(),
        _ => &[],
    };
    let field = |r: &PyJson, k: &str| -> String {
        match r {
            PyJson::Obj(kv) => match kv.iter().find(|(x, _)| x == k).map(|(_, v)| v) {
                Some(PyJson::Str(s)) => s.clone(),
                _ => String::new(),
            },
            _ => String::new(),
        }
    };
    let apps = |r: &PyJson| -> Vec<String> {
        match r {
            PyJson::Obj(kv) => match kv.iter().find(|(x, _)| x == "apps").map(|(_, v)| v) {
                Some(PyJson::List(v)) => v
                    .iter()
                    .filter_map(|x| {
                        if let PyJson::Str(s) = x {
                            Some(s.clone())
                        } else {
                            None
                        }
                    })
                    .collect(),
                _ => vec![],
            },
            _ => vec![],
        }
    };
    let build = rref["build"].as_str().unwrap_or("");
    let top = a.top.unwrap_or(40);
    println!(
        "gap: {} images across {} apps ({} unparsed), reference Windows {build}",
        int("images"),
        int("apps"),
        int("unparsed")
    );
    let fns = list("missing_functions");
    let by_why = most_common(fns.iter().map(|r| field(r, "why")));
    println!(
        "functions our default build does not export: {} ({}), by apps importing them:",
        fns.len(),
        by_why
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    for r in head(fns, top) {
        println!(
            "  {:4}  {:<12}  {}!{}",
            apps(r).len(),
            field(r, "why"),
            field(r, "dll"),
            field(r, "fn")
        );
    }
    let nw = list("not_on_windows");
    println!(
        "imports Windows {build} does not export either (delay-loads or dead code; not our gap): {}",
        nw.len()
    );
    for r in head(nw, top) {
        println!(
            "  {:4}  {}!{}  ({})",
            apps(r).len(),
            field(r, "dll"),
            field(r, "fn"),
            apps(r).join(", ")
        );
    }
    for (title, key) in [
        ("Windows modules we do not build", "missing_modules"),
        (
            "redistributables (VC++/DirectX runtimes, not OS surface)",
            "redistributables",
        ),
        (
            "api-set names imported (our loader redirects them)",
            "apiset_imports",
        ),
        (
            "api-set names our loader cannot resolve (no row in apisets.table.c)",
            "apiset_unmapped",
        ),
    ] {
        let rows = list(key);
        println!("{title}: {}", rows.len());
        for r in head(rows, top) {
            println!("  {:4}  {}", apps(r).len(), field(r, "dll"));
        }
    }
    Ok(0)
}

fn cmd_gated(root: &Path, a: &Args) -> Result<u8, Fail> {
    let rref = load_reference(&ref_path(a))?;
    let builds: Vec<PathBuf> = a.positional.iter().map(|b| resolve(Path::new(b))).collect();
    let version = export_version(root).map_err(|e| e.message)?;
    let rows = survey_gated(root, &builds, &rref, version)?;
    let mut tally = vec![];
    for g in &rows {
        let kinds: BTreeSet<&str> = g.arches.values().map(String::as_str).collect();
        let verdict = if let Some(x) = g.excluded {
            format!("excluded ({x})")
        } else if kinds.len() == 1 {
            kinds
                .iter()
                .next()
                .expect("one")
                .split(':')
                .next()
                .unwrap_or("")
                .to_owned()
        } else {
            format!(
                "mixed {}",
                g.arches
                    .iter()
                    .map(|(a, k)| format!("{a}={k}"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        let key = verdict.split(" (").next().unwrap_or("");
        tally.push(py_split(key).first().map_or("", |s| s).to_owned());
        if a.verbose || !verdict.starts_with("linked") {
            println!("  {verdict:<40} {}!{}", g.module, g.name);
        }
    }
    println!(
        "gated rows Windows exports: {}",
        most_common(tally)
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if a.apply {
        let (changed, manual) = apply_ungate(&rows)?;
        println!("ungated {changed} rows; left for a human: {}", manual.len());
        for m in manual {
            println!("    {m}");
        }
    }
    Ok(0)
}

/// `tools/codegen win10-surface ARGS`: the Python's `main()`.
pub fn cli(root: &Path, argv: &[String]) -> u8 {
    let a = match parse(argv) {
        Ok(Parsed::Run(a)) => a,
        Ok(Parsed::Help(h)) => {
            print!("{h}");
            return 0;
        }
        Err(e) => {
            eprintln!("{USAGE}\nwin10_surface.py: error: {e}");
            return 2;
        }
    };
    let r = match a.cmd.as_str() {
        "reference" => cmd_reference(root, &a),
        "stubs" => cmd_stubs(root, &a),
        "forwards" => cmd_forwards(root, &a),
        "verify" => cmd_verify(root, &a),
        "gap" => cmd_gap(root, &a),
        _ => cmd_gated(root, &a),
    };
    match r {
        Ok(rc) => rc,
        Err(Fail::HandEdited(e)) => {
            eprintln!("error: {e}");
            2
        }
        Err(Fail::Exit(e)) => {
            eprintln!("{e}");
            1
        }
        Err(Fail::Err(e)) => {
            eprintln!("win10_surface: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    //! Ported from tools/test_win10_surface.py: every case is a way the tool would line out
    //! the WRONG stubs quietly (a data export as code, a missed forwarder or delay-load, a
    //! name declared twice, the block reading itself back as declared, a re-flowed spec).
    use super::*;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(tag: &str) -> Tmp {
            let n = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let p =
                std::env::temp_dir().join(format!("w10s-test-{tag}-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
        fn write(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // --- a minimal PE32+ builder ---

    const TEXT: u32 = 0x1000;
    const RDATA: u32 = 0x2000;
    const OPT_SIZE: usize = 240;

    #[derive(Default)]
    struct Rdata(Vec<u8>);
    impl Rdata {
        fn put(&mut self, b: &[u8], align: usize) -> u32 {
            while self.0.len() % align != 0 {
                self.0.push(0);
            }
            let rva = RDATA + self.0.len() as u32;
            self.0.extend_from_slice(b);
            rva
        }
        fn cstr(&mut self, s: &str) -> u32 {
            let mut b = s.as_bytes().to_vec();
            b.push(0);
            self.put(&b, 2)
        }
    }

    fn le32(xs: &[u32]) -> Vec<u8> {
        xs.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    fn build_pe(rd: &Rdata, dirs: &[(usize, u32, u32)], extra: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
        let mut sections: Vec<(Vec<u8>, u32, Vec<u8>, u32)> = vec![
            (b".text".to_vec(), TEXT, vec![0xC3; 0x100], 0x6000_0020),
            (b".rdata".to_vec(), RDATA, rd.0.clone(), 0x4000_0040),
        ];
        let mut va = 0x3000 + 0x1000 * ((rd.0.len() as u32 + 0xFFF) / 0x1000);
        for (name, body) in extra {
            sections.push((name.to_vec(), va, body.clone(), 0x4000_0040));
            va += 0x1000 * ((body.len() as u32 + 0xFFF) / 0x1000).max(1);
        }
        let mut opt = vec![0u8; OPT_SIZE];
        opt[0..2].copy_from_slice(&0x20Bu16.to_le_bytes());
        opt[24..32].copy_from_slice(&0x1_8000_0000u64.to_le_bytes());
        opt[108..112].copy_from_slice(&16u32.to_le_bytes());
        for &(i, rva, size) in dirs {
            opt[112 + 8 * i..120 + 8 * i].copy_from_slice(&le32(&[rva, size]));
        }
        let mut hdr = b"MZ".to_vec();
        hdr.resize(0x3C, 0);
        hdr.extend(0x80u32.to_le_bytes());
        hdr.resize(0x80, 0);
        hdr.extend(b"PE\0\0");
        hdr.extend(0x8664u16.to_le_bytes());
        hdr.extend((sections.len() as u16).to_le_bytes());
        hdr.extend(le32(&[0, 0, 0]));
        hdr.extend((OPT_SIZE as u16).to_le_bytes());
        hdr.extend(0x2022u16.to_le_bytes());
        hdr.extend(&opt);
        for (name, sva, body, chars) in &sections {
            let mut n = name.clone();
            n.resize(8, 0);
            hdr.extend(n);
            hdr.extend(le32(&[body.len() as u32, *sva, body.len() as u32, *sva]));
            hdr.extend([0u8; 12]);
            hdr.extend(chars.to_le_bytes());
        }
        let mut img = hdr;
        img.resize(TEXT as usize, 0);
        for (_, sva, body, _) in &sections {
            img.resize(*sva as usize, 0);
            img.extend(body);
        }
        img
    }

    /// Imports of `dll` by name (and one ordinal), plus optional delay import and exports.
    fn import_pe(rd: &mut Rdata, dll: &str, names: &[&str], ordinal: Option<u64>) -> u32 {
        let mut thunks: Vec<u64> = names
            .iter()
            .map(|n| {
                let mut b = vec![0u8, 0];
                b.extend(n.as_bytes());
                b.push(0);
                u64::from(rd.put(&b, 2))
            })
            .collect();
        if let Some(o) = ordinal {
            thunks.push((1 << 63) | o);
        }
        thunks.push(0);
        let tb: Vec<u8> = thunks.iter().flat_map(|t| t.to_le_bytes()).collect();
        let thunk = rd.put(&tb, 8);
        let name = rd.cstr(dll);
        let mut d = le32(&[thunk, 0, 0, name, thunk]);
        d.extend([0u8; 20]);
        rd.put(&d, 8)
    }

    fn sample_pe() -> Vec<u8> {
        let mut rd = Rdata::default();
        let data_var = rd.put(&[0x2a, 0, 0, 0], 8);
        let imp = import_pe(&mut rd, "KERNEL32.dll", &["CreateFileW"], Some(7));
        // Delay import (RVA-based, attrs=1): USER32!MessageBoxW.
        let dhint = rd.put(b"\0\0MessageBoxW\0", 2);
        let dthunk = rd.put(
            &[u64::from(dhint).to_le_bytes(), 0u64.to_le_bytes()].concat(),
            8,
        );
        let u32name = rd.cstr("USER32.dll");
        let mut dly = le32(&[1, u32name, 0, dthunk, dthunk, 0, 0, 0]);
        dly.extend([0u8; 32]);
        let dly = rd.put(&dly, 8);
        // Exports, contiguous so the forwarder string falls INSIDE the directory.
        let base = (rd.0.len() + 7) & !7;
        let exp_rva = RDATA + base as u32;
        let (funcs, names, ords) = (exp_rva + 40, exp_rva + 56, exp_rva + 68);
        let strs = exp_rva + 76;
        let (mut blob, mut offs) = (vec![], vec![]);
        for s in ["t.dll", "CodeFn", "DataVar", "Fwd", "NTDLL.RtlFoo"] {
            offs.push(strs + blob.len() as u32);
            blob.extend(s.as_bytes());
            blob.push(0);
        }
        let mut exp = le32(&[0, 0]);
        exp.extend([0u8; 4]);
        exp.extend(le32(&[offs[0], 1, 4, 3, funcs, names, ords]));
        exp.extend(le32(&[TEXT, data_var, offs[4], TEXT + 0x10]));
        exp.extend(le32(&[offs[1], offs[2], offs[3]]));
        exp.extend([0u8, 0, 1, 0, 2, 0, 0, 0]);
        exp.extend(blob);
        assert_eq!(rd.put(&exp, 8), exp_rva);
        build_pe(
            &rd,
            &[(0, exp_rva, exp.len() as u32), (1, imp, 40), (13, dly, 64)],
            &[],
        )
    }

    #[test]
    fn exports_classify_code_data_forward_and_noname() {
        let pe = read_pe(&Mem(&sample_pe())).unwrap();
        assert_eq!(pe.machine, "x86_64");
        assert_eq!(
            pe.exports["CodeFn"],
            Export {
                data: false,
                forward: None
            }
        );
        assert!(
            pe.exports["DataVar"].data,
            "an RVA in a non-executable section is a variable"
        );
        assert_eq!(pe.exports["Fwd"].forward.as_deref(), Some("NTDLL.RtlFoo"));
        assert_eq!(pe.noname, 1);
    }

    #[test]
    fn imports_include_ordinals_and_delay_loads() {
        let pe = read_pe(&Mem(&sample_pe())).unwrap();
        assert_eq!(
            pe.imports[0],
            (
                "kernel32.dll".into(),
                vec!["CreateFileW".into(), "#7".into()]
            )
        );
        assert_eq!(
            pe.imports[1],
            ("user32.dll".into(), vec!["MessageBoxW".into()]),
            "delay-loads are needs too"
        );
    }

    #[test]
    fn the_lazy_file_reader_agrees_with_memory() {
        let t = Tmp::new("lazy");
        let p = t.0.join("s.dll");
        fs::write(&p, sample_pe()).unwrap();
        assert_eq!(read_pe_file(&p).ok(), read_pe(&Mem(&sample_pe())).ok());
    }

    #[test]
    fn truncated_image_is_an_error_not_a_crash() {
        assert!(read_pe(&Mem(&sample_pe()[..0x200])).is_err());
    }

    fn schema_pe(entries: &[(&str, &[(&str, &str)])]) -> Vec<u8> {
        let count = entries.len() as u32;
        let entry_off = 28u32;
        let values_off = entry_off + 24 * count;
        let nvalues: u32 = entries.iter().map(|(_, v)| v.len() as u32).sum();
        let strings_off = values_off + 20 * nvalues;
        let mut strings: Vec<u8> = vec![];
        let mut wstr = |s: &str| {
            let o = strings_off + strings.len() as u32;
            let b: Vec<u8> = s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
            strings.extend(&b);
            (o, b.len() as u32)
        };
        let (mut ents, mut vals) = (vec![], vec![]);
        let mut vi = 0;
        for (name, values) in entries {
            let (no, nl) = wstr(name);
            ents.extend(le32(&[
                0,
                no,
                nl,
                nl - 4,
                values_off + 20 * vi,
                values.len() as u32,
            ]));
            for (importer, host) in *values {
                let (io, il) = if importer.is_empty() {
                    (0, 0)
                } else {
                    wstr(importer)
                };
                let (ho, hl) = wstr(host);
                vals.extend(le32(&[0, io, il, ho, hl]));
                vi += 1;
            }
        }
        let mut body = le32(&[6, 0, 0, count, entry_off, 0, 0]);
        body.extend(ents);
        body.extend(vals);
        body.extend(strings);
        build_pe(&Rdata::default(), &[], &[(b".apiset", body)])
    }

    #[test]
    fn apiset_resolves_every_minor_revision_to_the_default_host() {
        let schema = read_apiset_schema(&schema_pe(&[
            ("api-ms-win-core-file-l1-2-0", &[("", "kernelbase.dll")]),
            ("api-ms-win-crt-runtime-l1-1-0", &[("", "ucrtbase.dll")]),
        ]))
        .unwrap();
        assert_eq!(
            resolve_apiset("API-MS-Win-Core-File-L1-2-1.dll", &schema).as_deref(),
            Some("kernelbase.dll")
        );
        assert_eq!(
            resolve_apiset("api-ms-win-crt-runtime-l1-1-0.dll", &schema).as_deref(),
            Some("ucrtbase.dll")
        );
        assert_eq!(
            resolve_apiset("api-ms-win-core-nonexistent-l1-1-0.dll", &schema).as_deref(),
            Some("")
        );
        assert_eq!(resolve_apiset("kernel32.dll", &schema), None);
    }

    const SPEC: &str = "@ stdcall Declared(long)\n@ stdcall -version=0x600+ GatedVista(ptr)\n@ stub -arch=i386 OnlyI386\n";

    fn fnv(forward: Option<&str>, data: bool) -> Value {
        serde_json::json!({"data": data, "forward": forward})
    }

    fn refs(x64: &[(&str, Value)], x86: Option<&[(&str, Value)]>) -> Value {
        let obj = |xs: &[(&str, Value)]| -> serde_json::Map<String, Value> {
            xs.iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect()
        };
        let mut r = serde_json::json!({"x64": {"exports": obj(x64), "noname": 0}});
        if let Some(x) = x86 {
            r["x86"] = serde_json::json!({"exports": obj(x), "noname": 0});
        }
        r
    }

    #[test]
    fn plan_skips_every_declared_spelling_and_tags_arches() {
        let t = Tmp::new("plan");
        let spec = t.write("t.spec", SPEC);
        let mut x64: Vec<(&str, Value)> = ["Declared", "GatedVista", "OnlyI386", "Both", "Only64"]
            .iter()
            .map(|n| (*n, fnv(None, false)))
            .collect();
        x64.push(("Fwd", fnv(Some("NTDLL.RtlFwd"), false)));
        x64.push(("Var", fnv(None, true)));
        let x86: Vec<(&str, Value)> = ["Declared", "Both", "Only32"]
            .iter()
            .map(|n| (*n, fnv(None, false)))
            .collect();
        let plan = plan_module(&spec, &refs(&x64, Some(&x86))).unwrap();
        let by: BTreeMap<&str, &str> = plan
            .lines
            .iter()
            .map(|l| {
                (
                    *py_split(l.split('#').next().unwrap()).last().unwrap(),
                    l.as_str(),
                )
            })
            .collect();
        assert_eq!(
            by.keys().copied().collect::<Vec<_>>(),
            ["Both", "Fwd", "Only32", "Only64"],
            "declared names are never redone"
        );
        assert_eq!(by["Both"], "@ stub -version=0xA00+ Both");
        assert_eq!(by["Only64"], "@ stub -arch=win64 -version=0xA00+ Only64");
        assert_eq!(by["Only32"], "@ stub -arch=win32 -version=0xA00+ Only32");
        assert_eq!(
            by["Fwd"],
            "@ stub -arch=win64 -version=0xA00+ Fwd # -> NTDLL.RtlFwd"
        );
        assert_eq!(
            plan.data,
            ["Var"],
            "a variable is listed for an extern, never stubbed as code"
        );
    }

    #[test]
    fn no_x86_reference_means_no_arch_guess() {
        let t = Tmp::new("nox86");
        let spec = t.write("t.spec", SPEC);
        let plan = plan_module(&spec, &refs(&[("KeNew", fnv(None, false))], None)).unwrap();
        assert_eq!(plan.lines, ["@ stub -version=0xA00+ KeNew"]);
    }

    fn apply(spec: &Path, block: Option<&str>) -> bool {
        apply_block(spec, block, BEGIN, END, false).ok().unwrap()
    }

    #[test]
    fn rerun_does_not_count_its_own_block_as_declared() {
        let t = Tmp::new("rerun");
        let spec = t.write("t.spec", SPEC);
        let r = refs(&[("New", fnv(None, false))], None);
        let plan = plan_module(&spec, &r).unwrap();
        assert!(apply(&spec, Some(&render_block(&plan, "10.0.1"))));
        let again = plan_module(&spec, &r).unwrap();
        assert_eq!(again.lines, plan.lines);
        assert!(
            !apply(&spec, Some(&render_block(&again, "10.0.1"))),
            "idempotent"
        );
    }

    #[test]
    fn a_hand_edit_inside_the_block_is_refused_not_reverted() {
        // Editing a dormant row in place reads as done in the diff, and the next
        // regeneration restores the stub. Refuse instead.
        let t = Tmp::new("hand");
        let spec = t.write("t.spec", SPEC);
        let r = refs(&[("New", fnv(None, false))], None);
        apply(
            &spec,
            Some(&render_block(&plan_module(&spec, &r).unwrap(), "10.0.1")),
        );
        let text = fs::read_to_string(&spec).unwrap();
        let stub = text
            .lines()
            .find(|l| l.ends_with(" New"))
            .unwrap()
            .to_owned();
        fs::write(
            &spec,
            text.replace(&stub, "@ stdcall New() other.Elsewhere"),
        )
        .unwrap();
        let block = render_block(&plan_module(&spec, &r).unwrap(), "10.0.1");
        match apply_block(&spec, Some(&block), BEGIN, END, false) {
            Err(Fail::HandEdited(m)) => assert!(m.contains("New"), "{m}"),
            _ => panic!("a hand edit inside the block must be refused"),
        }
        assert!(apply_block(&spec, Some(&block), BEGIN, END, true)
            .ok()
            .unwrap());
        // The documented route: the real line moves above the block, and the stub leaves.
        let text = fs::read_to_string(&spec).unwrap();
        fs::write(&spec, format!("@ stdcall New() other.Elsewhere\n{text}")).unwrap();
        apply(
            &spec,
            Some(&render_block(&plan_module(&spec, &r).unwrap(), "10.0.1")),
        );
    }

    fn plan(lines: &[&str]) -> Plan {
        Plan {
            lines: lines.iter().map(|s| (*s).to_owned()).collect(),
            data: vec![],
            skipped: vec![],
        }
    }

    #[test]
    fn writer_preserves_the_hand_written_part_byte_for_byte() {
        for original in [
            &b"@ stdcall A()\n\n\n\n"[..],
            b"@ stdcall A()",
            b"@ stdcall A() # caf\xe9\n",
        ] {
            let t = Tmp::new("bytes");
            let spec = t.0.join("t.spec");
            fs::write(&spec, original).unwrap();
            apply(
                &spec,
                Some(&render_block(&plan(&["@ stub -version=0xA00+ B"]), "10")),
            );
            assert!(
                fs::read(&spec).unwrap().starts_with(original),
                "never re-flowed"
            );
            apply(&spec, None);
            let restored = fs::read(&spec).unwrap();
            let mut nl = original.to_vec();
            nl.push(b'\n');
            assert!(restored == original || restored == nl, "{restored:?}");
        }
    }

    #[test]
    fn writer_leaves_a_spec_with_nothing_to_add_untouched() {
        let t = Tmp::new("untouched");
        let spec = t.write("t.spec", "@ stdcall A()\n\n\n");
        assert!(!apply(&spec, None));
        assert_eq!(fs::read(&spec).unwrap(), b"@ stdcall A()\n\n\n");
    }

    #[test]
    fn verify_accepts_a_dormant_block_and_rejects_a_live_line() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Some(bin) = ["amd64", "i386", "arm64"]
            .iter()
            .map(|a| repo.join(format!("build-{a}/host-tools/bin/spec2def")))
            .find(|p| p.is_file())
        else {
            eprintln!("skip: no built spec2def (./vibeos-cli build --arch amd64)");
            return;
        };
        let t = Tmp::new("verify");
        let spec = t.write("t.spec", SPEC);
        apply(
            &spec,
            Some(&render_block(
                &plan(&["@ stub -version=0xA00+ Dormant"]),
                "10",
            )),
        );
        assert_eq!(
            verify_spec(&bin, "t.dll", &spec, "0x502").unwrap(),
            Vec::<String>::new()
        );
        apply(&spec, Some(&render_block(&plan(&["@ stub Live"]), "10")));
        let p = verify_spec(&bin, "t.dll", &spec, "0x502").unwrap();
        assert!(
            !p.is_empty() && p.iter().all(|p| p.contains("not dormant")),
            "{p:?}"
        );
    }

    #[test]
    fn gap_says_why_a_name_is_missing() {
        // `gated` means the work may already exist behind a newer -version.
        let t = Tmp::new("why");
        let spec = t.write(
            "t.spec",
            "@ stdcall Live(long)\n@ stdcall -version=0x600+ Vista(ptr)\n@ stub OldStub\n@ stdcall -arch=i386 X86Only()\n",
        );
        apply(
            &spec,
            Some(&render_block(
                &plan(&["@ stub -version=0xA00+ Lined"]),
                "10",
            )),
        );
        let got = classify(&spec, "x86_64", 0x502).unwrap();
        let want: BTreeMap<String, String> = [
            ("Live", "ok"),
            ("Vista", "gated"),
            ("OldStub", "stub"),
            ("X86Only", "arch"),
        ]
        .iter()
        .map(|(a, b)| ((*a).into(), (*b).into()))
        .collect();
        assert_eq!(
            got, want,
            "a name only in the generated block is surface-only to gap"
        );
    }

    #[test]
    fn gap_reports_names_windows_lacks_apart_from_our_gap() {
        // Cheat Engine imports kernel32!AccessCheck, which Windows' kernel32 does not export
        // either. Counting it as our gap sends someone to add an export Windows never had.
        // A real tree, image and Windows dir rather than the Python's five monkeypatches.
        let t = Tmp::new("gap");
        t.write(
            "sdk/cmake/config.cmake",
            "set(DLL_EXPORT_VERSION \"0x502\")\n",
        );
        t.write("dll/k/CMakeLists.txt", "spec2def(k.dll k.spec)\n");
        t.write("dll/k/k.spec", "@ stdcall Have()\n");
        t.write("win/System32/k.dll", "");
        let mut rd = Rdata::default();
        let imp = import_pe(&mut rd, "k.dll", &["Have", "Missing", "NotOnWindows"], None);
        let app = t.0.join("corpus/App/a.exe");
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::write(&app, build_pe(&rd, &[(1, imp, 40)], &[])).unwrap();
        let rref = serde_json::json!({
            "windows": t.0.join("win"),
            "modules": {"k.dll": refs(&[("Have", fnv(None, false)), ("Missing", fnv(None, false))], None)},
        });
        let res = gap(
            &[t.0.join("corpus")],
            &rref,
            &BTreeMap::new(),
            &t.0,
            Some(BTreeMap::new()),
        )
        .unwrap();
        let json = res.dumps(false);
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["images"], 1);
        assert_eq!(
            v["missing_functions"],
            serde_json::json!([{"dll": "k.dll", "fn": "Missing", "why": "surface-only", "apps": ["corpus/App"]}])
        );
        assert_eq!(
            v["not_on_windows"],
            serde_json::json!([{"dll": "k.dll", "fn": "NotOnWindows", "apps": ["corpus/App"]}])
        );
    }

    #[test]
    fn redistributables_never_swallow_os_modules() {
        for (dll, want) in [
            ("msvcrt.dll", false),
            ("msvcp_win.dll", false),
            ("msvcr120.dll", true),
            ("msvcp140.dll", true),
            ("vcruntime140_1.dll", true),
            ("d3dx9_43.dll", true),
        ] {
            assert_eq!(redist(dll), want, "{dll}");
        }
    }

    #[test]
    fn ros_apiset_table_reads_rows_and_skips_commented_ones() {
        let text = "    { RTL_CONSTANT_STRING(L\"api-ms-win-crt-runtime-l1-1-0\"), RTL_CONSTANT_STRING(L\"ucrtbase.dll\"), APISET_WIN10 },\n    // { RTL_CONSTANT_STRING(L\"api-ms-win-audiocore-pal-l1-1-0\"), RTL_CONSTANT_STRING(L\"\"), APISET_WIN81 },\n";
        let got = read_ros_apisets(text);
        assert_eq!(
            got.into_iter().collect::<Vec<_>>(),
            [(
                "api-ms-win-crt-runtime-l1-1-0".to_owned(),
                "ucrtbase.dll".to_owned()
            )]
        );
    }

    fn names_ref(names: &[&str]) -> Value {
        refs(
            &names
                .iter()
                .map(|n| (*n, fnv(None, false)))
                .collect::<Vec<_>>(),
            None,
        )
    }

    #[test]
    fn forwards_cover_exactly_where_the_module_row_does_not() {
        let t = Tmp::new("fwd");
        let m = t.write(
            "k.spec",
            "@ stdcall -version=0x600+ Gated(ptr)\n@ stdcall -arch=arm64 ArmOnly(ptr) other.ArmOnly\n@ stdcall Live(long)\n@ stdcall -version=0xA00+ Newer(ptr)\n",
        );
        let v = t.write(
            "kv.spec",
            "@ stdcall Gated(ptr)\n@ stdcall ArmOnly(ptr)\n@ stdcall Live(long)\n@ stdcall Absent(long long)\n@ stdcall Newer(ptr)\n@ stdcall NotOnWindows()\n",
        );
        let lines = plan_forwards(
            "k.dll",
            &m,
            &[("kv", v)],
            &names_ref(&["Gated", "ArmOnly", "Live", "Absent", "Newer"]),
            0x502,
        )
        .unwrap();
        assert_eq!(
            lines,
            [
                "@ stdcall Absent(long long) kv.Absent",
                "@ stdcall -arch=i386,x86_64 ArmOnly(ptr) kv.ArmOnly",
                "@ stdcall -version=0x400-0x5ff Gated(ptr) kv.Gated",
                "@ stdcall -version=0x400-0x9ff Newer(ptr) kv.Newer",
            ],
            "Live is exported already, and Windows does not export NotOnWindows"
        );
    }

    #[test]
    fn a_forward_of_a_call_whose_state_the_module_uses_is_refused() {
        let t = Tmp::new("state");
        let name = "LdrRegisterDllNotification";
        let v = t.write("v.spec", &format!("@ stdcall {name}(long ptr ptr ptr)\n"));
        let plan = |file: &str, row: String| {
            let m = t.write(file, &row);
            plan_forwards(
                "ntdll.dll",
                &m,
                &[("v", v.clone())],
                &names_ref(&[name]),
                0x502,
            )
        };
        let gated = plan(
            "gated.spec",
            format!("@ stdcall -version=0x600+ {name}(long ptr ptr ptr)\n"),
        );
        assert!(gated.unwrap_err().contains("own body"));
        let own = plan("own.spec", format!("@ stdcall {name}(long ptr ptr ptr)\n"));
        assert!(own.unwrap().is_empty());
    }

    #[test]
    fn the_first_provider_that_has_a_name_wins() {
        let t = Tmp::new("first");
        let m = t.write("kb.spec", "@ stdcall Mine()\n");
        let a = t.write("a.spec", "@ stdcall Both(ptr)\n");
        let b = t.write("b.spec", "@ stdcall Both(ptr)\n@ stdcall OnlyB(long)\n");
        let lines = plan_forwards(
            "kb.dll",
            &m,
            &[("a", a), ("b", b)],
            &names_ref(&["Both", "OnlyB"]),
            0x502,
        )
        .unwrap();
        assert_eq!(
            lines,
            [
                "@ stdcall Both(ptr) a.Both",
                "@ stdcall OnlyB(long) b.OnlyB"
            ]
        );
    }

    #[test]
    fn two_generated_blocks_stay_put_when_either_is_rewritten() {
        let t = Tmp::new("two");
        let spec = t.write("t.spec", "@ stdcall Live(long)\n");
        let stubs = render_block(&plan(&["@ stub -version=0xA00+ X"]), "10");
        let fwds = render_forwards("t.dll", &["tv"], &["@ stdcall Y() tv.Y".into()]);
        apply(&spec, Some(&stubs));
        apply_block(&spec, Some(&fwds), FWD_BEGIN, FWD_END, false)
            .ok()
            .unwrap();
        let first = fs::read(&spec).unwrap();
        // The first version re-appended, swapped the blocks, and staled every build's media.
        assert!(!apply(&spec, Some(&stubs)));
        assert!(!apply_block(&spec, Some(&fwds), FWD_BEGIN, FWD_END, false)
            .ok()
            .unwrap());
        assert_eq!(fs::read(&spec).unwrap(), first);
    }

    fn pe_of(exports: &[(&str, Option<&str>)]) -> Pe {
        Pe {
            machine: "x86_64".into(),
            exports: exports
                .iter()
                .map(|(n, f)| {
                    (
                        (*n).to_owned(),
                        Export {
                            data: false,
                            forward: f.map(str::to_owned),
                        },
                    )
                })
                .collect(),
            ..Pe::default()
        }
    }

    #[test]
    fn forward_chains_follow_renames_and_catch_cycles_and_dead_ends() {
        let mut k = pe_of(&[
            ("Precise", Some("kv.Precise")),
            ("Loop", Some("kv.Loop")),
            ("Dead", Some("kv.Missing")),
        ]);
        k.exports.insert(
            "Coarse".into(),
            Export {
                data: false,
                forward: None,
            },
        );
        let mut dlls: BTreeMap<String, Pe> = [
            ("k.dll".into(), k),
            (
                "kv.dll".into(),
                pe_of(&[("Precise", Some("k.Coarse")), ("Loop", Some("k.Loop"))]),
            ),
        ]
        .into();
        let p = check_forward_chains(&mut dlls, "k.dll", &mut |_| None);
        assert_eq!(
            p,
            [
                "k.dll!Dead: forward chain ends at missing kv.Missing",
                "k.dll!Loop: forward CYCLE through k.Loop"
            ],
            "Precise leaves and re-enters k under another name, which is fine"
        );
    }

    #[test]
    fn forward_chains_load_a_module_outside_the_set() {
        let mut dlls: BTreeMap<String, Pe> = [(
            "k.dll".into(),
            pe_of(&[("Ver", Some("version.Ver")), ("Gone", Some("version.Gone"))]),
        )]
        .into();
        let mut asked = vec![];
        let p = check_forward_chains(&mut dlls, "k.dll", &mut |n| {
            asked.push(n.to_owned());
            (n == "version.dll").then(|| pe_of(&[("Ver", None)]))
        });
        assert_eq!(
            p,
            ["k.dll!Gone: forward chain ends at missing version.Gone"]
        );
        assert_eq!(asked, ["version.dll"], "loaded once, then cached");
    }

    #[test]
    fn ros_apiset_host_ignores_only_the_trailing_minor_version() {
        let ros: BTreeMap<String, String> = [
            ("api-ms-win-core-realtime-l1-1-0".into(), "a.dll".into()),
            ("api-ms-win-core-realtime-l1-1-2".into(), "b.dll".into()),
        ]
        .into();
        assert_eq!(
            ros_apiset_host("API-MS-Win-Core-Realtime-L1-1-0.dll", &ros).as_deref(),
            Some("a.dll")
        );
        assert_eq!(
            ros_apiset_host("api-ms-win-core-realtime-l1-1-1.dll", &ros).as_deref(),
            Some("b.dll")
        );
        assert_eq!(
            ros_apiset_host("api-ms-win-core-realtime-l1-2-0.dll", &ros),
            None
        );
    }

    #[test]
    fn ungate_line_drops_only_a_plain_version_floor() {
        assert_eq!(
            ungate_line("@ stdcall -version=0x600+ -arch=x86_64 F(ptr) G # note\n").as_deref(),
            Some("@ stdcall -arch=x86_64 F(ptr) G # note\n")
        );
        // A range or a list is a deliberate window, not a floor: a human decides.
        assert_eq!(ungate_line("@ stdcall -version=0x600-0x601 F(ptr)\n"), None);
        assert_eq!(
            ungate_line("@ stdcall -version=0x502,0x600+ F(ptr)\n"),
            None
        );
    }

    #[test]
    fn stdcall_bytes_is_the_i386_decoration() {
        assert_eq!(stdcall_bytes("(ptr long)"), 8);
        assert_eq!(stdcall_bytes("(int64 ptr double)"), 20);
        assert_eq!(stdcall_bytes("()"), 0);
    }

    #[test]
    fn apply_ungate_touches_only_rows_linked_everywhere() {
        let t = Tmp::new("ungate");
        let spec = t.write(
            "t.spec",
            "@ stdcall -version=0x600+ Linked(ptr)\n@ stdcall -version=0x600+ Partly(ptr)\n@ stdcall -version=0x600+ Excluded(ptr)\n",
        );
        let rows = spec_rows(&fs::read_to_string(&spec).unwrap());
        let g = |name: &str, arches: &[(&str, &str)], excluded: Option<&'static str>| GatedRow {
            module: "t.dll".into(),
            spec: spec.clone(),
            name: name.into(),
            row: rows[name][0].clone(),
            arches: arches
                .iter()
                .map(|(a, b)| ((*a).into(), (*b).into()))
                .collect(),
            excluded,
        };
        let (changed, manual) = apply_ungate(&[
            g("Linked", &[("i386", "linked"), ("x86_64", "linked")], None),
            g(
                "Partly",
                &[("i386", "signature:@4!=@8"), ("x86_64", "linked")],
                None,
            ),
            g("Excluded", &[("i386", "linked")], Some("returns E_NOTIMPL")),
        ])
        .unwrap();
        assert_eq!((changed, manual), (1, vec![]));
        assert_eq!(
            fs::read_to_string(&spec)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            [
                "@ stdcall Linked(ptr)",
                "@ stdcall -version=0x600+ Partly(ptr)",
                "@ stdcall -version=0x600+ Excluded(ptr)"
            ]
        );
    }

    #[test]
    fn a_forward_to_a_provider_that_links_back_is_private() {
        // ws2help links ws2_32's import library: a forward that landed in that library
        // would collide with ws2help's own definition at ws2help's link.
        let t = Tmp::new("private");
        let m = t.write("ws2_32.spec", "@ stdcall -version=0x600+ WahX(ptr)\n");
        let p = t.write("ws2help.spec", "@ stdcall WahX(ptr)\n");
        let r = serde_json::json!({"x64": {"exports": {"WahX": {"data": false}}}});
        let lines = plan_forwards("ws2_32.dll", &m, &[("ws2help", p)], &r, 0x502).unwrap();
        assert_eq!(
            lines,
            ["@ stdcall -version=0x400-0x5ff -private WahX(ptr) ws2help.WahX"]
        );
    }

    #[test]
    fn module_specs_finds_a_module_built_through_a_cmake_function() {
        let t = Tmp::new("specs");
        t.write(
            "dll/plain/CMakeLists.txt",
            "spec2def(plain.dll plain.spec)\n",
        );
        let plain = t.write("dll/plain/plain.spec", "@ stdcall A()\n");
        t.write(
            "dll/d3dcompiler_47/CMakeLists.txt",
            "add_d3dcompiler_target(47)\n",
        );
        let d3d = t.write(
            "dll/d3dcompiler_47/d3dcompiler_47.spec",
            "@ stdcall D3DCompile()\n",
        );
        let specs = module_specs(&t.0).unwrap();
        assert_eq!(specs["plain.dll"], [fs::canonicalize(plain).unwrap()]);
        assert_eq!(
            specs["d3dcompiler_47.dll"],
            [fs::canonicalize(d3d).unwrap()]
        );
    }

    #[test]
    fn unbuilt_dirs_reads_version_gates_and_commented_subdirs() {
        let t = Tmp::new("unbuilt");
        t.write(
            "dll/win32/CMakeLists.txt",
            "add_subdirectory(always)\n#add_subdirectory(commented)\nif(ARCH STREQUAL \"amd64\")\n    add_subdirectory(archonly)\nendif()\nif(DLL_EXPORT_VERSION GREATER_EQUAL 0x600)\n    add_subdirectory(vista)\nelse()\n    add_subdirectory(xponly)\nendif()\n",
        );
        let names = |v| -> BTreeSet<String> {
            unbuilt_dirs(v, &t.0)
                .unwrap()
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        assert_eq!(
            names(0x502),
            BTreeSet::from(["commented".into(), "vista".into()])
        );
        assert_eq!(
            names(0x600),
            BTreeSet::from(["commented".into(), "xponly".into()])
        );
    }

    #[test]
    fn rglob_is_python_3_12_order() {
        // root first, then each directory's children as walk() visits their parents: the
        // order that decides a module's specs[0].
        let t = Tmp::new("rglob");
        for d in ["a/x", "a/y", "b"] {
            t.write(&format!("{d}/CMakeLists.txt"), "");
        }
        t.write("CMakeLists.txt", "");
        t.write("a/CMakeLists.txt", "");
        let got: Vec<String> = rglob(&t.0, "CMakeLists.txt")
            .iter()
            .map(|p| {
                p.strip_prefix(&t.0)
                    .unwrap()
                    .parent()
                    .unwrap()
                    .display()
                    .to_string()
            })
            .collect();
        // a and b are root's children; a/x and a/y follow (in listing order of each level).
        assert_eq!(got[0], "");
        assert_eq!(got.len(), 5);
        let i = |s: &str| got.iter().position(|g| g == s).unwrap();
        assert!(
            i("a") < i("a/x") && i("b") < i("a/x") && i("a") < i("a/y"),
            "{got:?}"
        );
    }

    #[test]
    fn json_matches_python_indent_one() {
        let j = PyJson::Obj(vec![
            (
                "b".into(),
                PyJson::List(vec![PyJson::Int(1), PyJson::Str("é\"".into())]),
            ),
            ("a".into(), PyJson::Obj(vec![])),
            ("c".into(), PyJson::List(vec![])),
        ]);
        assert_eq!(
            j.dumps(false),
            "{\n \"b\": [\n  1,\n  \"\\u00e9\\\"\"\n ],\n \"a\": {},\n \"c\": []\n}"
        );
        assert!(j.dumps(true).starts_with("{\n \"a\": {}"));
    }
}
