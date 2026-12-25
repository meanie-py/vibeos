//! `tools/codegen csr-layout`: the WoW64 CSR message table
//! (`sdk/lib/rust/wow64-rust/src/wow64/csr_layout.rs`).
//!
//! A 32-bit process's CSR messages reach a 64-bit csrss, so every request body with a
//! pointer-width field has to be widened on the way in and narrowed on the way out. The
//! table says how, per API: each leaf field's i386 and amd64 offset and its kind (a byte span
//! to copy, a HANDLE to sign-extend, a pointer or unsigned word to zero-extend, a signed
//! word to sign-extend, a guest code address the server must not run). wow64_manual.rs applies it; nothing there knows a struct.
//!
//! Every number comes from clang, never from a hand transcription: the C headers are
//! compiled for both targets with a cohab stub's own compile flags (this tree's
//! build-i386 and build-amd64), and `-fdump-record-layouts-complete` gives each field's
//! offset. Which struct an API takes comes from the servers that ship (`SERVERS`: csrsrv,
//! basesrv, consrv, usersrv): each dispatch table and the `Data.<member>` each handler (or
//! its `<handler>Impl`) reads. An API whose handler names no member is emitted OPAQUE and
//! copied verbatim; `every_dispatched_api_has_a_row` fails if any other row is. `committed_drift` regenerates the file and
//! fails on any difference, so a header change that moves a field cannot go unnoticed.
use crate::marshal::{probe, Record};
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::Path,
};

type R<T> = Result<T, String>;

pub const OUTPUT: &str = "sdk/lib/rust/wow64-rust/src/wow64/csr_layout.rs";
/// Any cohab stub is a plain user-mode DLL TU, so its flags carry the psdk/ndk include
/// order the subsystem headers need.
const FLAGS_TU: &str = "/rust_cohab_stub.c";

/// One CSR server: where its dispatch table and handlers live, and its message types.
pub struct Server {
    pub id: u32,
    /// `*_FIRST_API_NUMBER`: the table's first entry is API `(id << 16) | first`.
    pub first: u32,
    /// The Rust file holding the dispatch table, and the table's name.
    pub table_file: &'static str,
    pub table: &'static str,
    /// Directory whose `.rs` files hold the handlers.
    pub handlers: &'static str,
    /// The request message whose `Data` union carries each API's body.
    pub message: &'static str,
    /// The connection-info struct (`CsrClientConnectToServer`), if the server has one.
    pub connect: Option<&'static str>,
}

/// Every CSR server a WoW64 guest talks to. ServerId 0's API 0 is the connect itself,
/// which the runtime marshals through the `connect` rows, so it gets no API row.
pub const SERVERS: &[Server] = &[
    Server {
        id: 0,
        first: 0,
        table_file: "sdk/lib/rust/smss-csrss-rust/src/csrsrv/server.rs",
        table: "CsrServerApiDispatchTable",
        handlers: "sdk/lib/rust/smss-csrss-rust/src/csrsrv",
        message: "CSR_API_MESSAGE",
        connect: None,
    },
    Server {
        id: 1,
        first: 0,
        table_file: "sdk/lib/rust/smss-csrss-rust/src/basesrv/init.rs",
        table: "BaseServerApiDispatchTable",
        handlers: "sdk/lib/rust/smss-csrss-rust/src/basesrv",
        message: "BASE_API_MESSAGE",
        connect: Some("BASESRV_API_CONNECTINFO"),
    },
    Server {
        id: 2,
        first: 0x200,
        table_file: "sdk/lib/rust/winsrv-rust/src/consrv/init.rs",
        table: "ConsoleServerApiDispatchTable",
        handlers: "sdk/lib/rust/winsrv-rust/src/consrv",
        message: "CONSOLE_API_MESSAGE",
        connect: Some("CONSRV_API_CONNECTINFO"),
    },
    Server {
        id: 3,
        first: 0x400,
        table_file: "sdk/lib/rust/winsrv-rust/src/usersrv/init.rs",
        table: "UserServerApiDispatchTable",
        handlers: "sdk/lib/rust/winsrv-rust/src/usersrv",
        message: "USER_API_MESSAGE",
        connect: Some("USERCONNECT"), // USERSRV_API_CONNECTINFO is a #define for it
    },
];

const TU: &str = r#"
#define WIN32_NO_STATUS
#define _INC_WINDOWS
#define COM_NO_WINDOWS_H
#define NTOS_MODE_USER
#include <stdio.h>
#include <windef.h>
#include <winbase.h>
#include <winbase_undoc.h>
#include <wingdi.h>
#include <winreg.h>
#include <wincon.h>
#include <wincon_undoc.h>
#include <winuser.h>
#include <ndk/rtlfuncs.h>
#include <ndk/umfuncs.h>
#include <csr/csr.h>
#include <win/base.h>
#include <win/basemsg.h>
#include <win/console.h>
#include <win/conmsg.h>
#include <imm.h>
#include <immdev.h>
#include <imm32_undoc.h>
#include <undocuser.h>
#include <ntusrtyp.h>
#include <ntuser.h>
#include <win/winmsg.h>
CSR_API_MESSAGE vibeos_csr_layout_csr;
BASE_API_MESSAGE vibeos_csr_layout_base;
BASESRV_API_CONNECTINFO vibeos_csr_layout_base_conn;
CONSOLE_API_MESSAGE vibeos_csr_layout_msg;
CONSRV_API_CONNECTINFO vibeos_csr_layout_conn;
USER_API_MESSAGE vibeos_csr_layout_user;
USERSRV_API_CONNECTINFO vibeos_csr_layout_user_conn;
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Copy,
    Handle,
    Ptr,
    SWord,
    Code,
    /// A pointer to a struct whose layout differs: `Leaf::pointee` names it, and the
    /// rendered `len` is its index in CSR_POINTEES.
    PtrStruct,
}
impl Kind {
    fn konst(self) -> &'static str {
        match self {
            Kind::Copy => "CSR_COPY",
            Kind::Handle => "CSR_HANDLE",
            Kind::Ptr => "CSR_PTR",
            Kind::SWord => "CSR_SWORD",
            Kind::Code => "CSR_CODE",
            Kind::PtrStruct => "CSR_PTR_STRUCT",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub o32: usize,
    pub o64: usize,
    pub len: usize,
    pub kind: Kind,
    /// For `PtrStruct`: the pointee's record name.
    pub pointee: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub key: u32,
    pub name: String,
    pub size32: usize,
    pub size64: usize,
    /// Why the row is copied verbatim; None when `leaves` is the whole conversion.
    pub opaque: Option<String>,
    pub leaves: Vec<Leaf>,
}

/// Bytes of a non-pointer scalar, the same on both targets. A type missing here is a
/// generation error, never a guess.
fn scalar_size(t: &str) -> Option<usize> {
    Some(match t {
        "CHAR" | "UCHAR" | "BOOLEAN" | "BYTE" | "char" | "unsigned char" | "signed char" => 1,
        "WCHAR" | "SHORT" | "USHORT" | "WORD" | "short" | "unsigned short" | "LANGID"
        | "wchar_t" => 2,
        "INT" | "UINT" | "LONG" | "ULONG" | "DWORD" | "BOOL" | "NTSTATUS" | "COLORREF" | "LCID"
        | "int" | "unsigned int" | "long" | "unsigned long" | "FLOAT" | "float"
        | "CSR_API_NUMBER" | "ATOM" => 4,
        "LONGLONG" | "ULONGLONG" | "DWORD64" | "ULONG64" | "LONG64" | "long long"
        | "unsigned long long" | "double" => 8,
        _ if t.starts_with("enum ") => 4,
        _ => return None,
    })
}

/// A pointer-width integer that is not a pointer: (signed?).
fn word(t: &str) -> Option<bool> {
    match t {
        "ULONG_PTR" | "SIZE_T" | "DWORD_PTR" | "UINT_PTR" | "WPARAM" | "unsigned __int64" => {
            Some(false)
        }
        "LONG_PTR" | "INT_PTR" | "LPARAM" | "SSIZE_T" | "LRESULT" => Some(true),
        _ => None,
    }
}

fn is_handle(t: &str) -> bool {
    t == "HANDLE"
        || (t.len() > 1
            && t.starts_with('H')
            && t[1..]
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            && scalar_size(t).is_none())
}

fn is_pointer(t: &str) -> bool {
    t.contains('*')
        || ((t.starts_with('P') || t.starts_with("LP")) && scalar_size(t).is_none())
        || t.ends_with("_ROUTINE")
}

/// Strip `[N][M]...` and return (element type, count).
fn array_of(ctype: &str) -> (String, usize) {
    let re = Regex::new(r"\[(\d+)\]").unwrap();
    let mut n = 1usize;
    for c in re.captures_iter(ctype) {
        n *= c[1].parse::<usize>().unwrap_or(0);
    }
    let base = re.replace_all(ctype, "").trim().to_owned();
    let base = base
        .trim_start_matches("const ")
        .trim_start_matches("volatile ")
        .trim()
        .to_owned();
    (base, n)
}

/// Classify one leaf pair. `gap32`/`gap64` are the bytes up to the next field on each
/// target, used only to size a type the scalar list does not know: a struct (enum) whose
/// gap is the same on both targets holds nothing pointer-width, because a pointer would make
/// the amd64 gap the larger. Err = this field cannot be converted on its own.
/// `elem` is the element size of a struct type clang laid out identically on both targets.
fn leaf(
    ctype: &str,
    o32: usize,
    o64: usize,
    elem: Option<usize>,
    gap: Option<(usize, usize)>,
) -> R<Vec<Leaf>> {
    let (base, n) = array_of(ctype);
    if is_pointer(&base) || is_handle(&base) || word(&base).is_some() {
        let kind = if base.ends_with("_ROUTINE") {
            Kind::Code
        } else if is_handle(&base) {
            Kind::Handle
        } else if word(&base) == Some(true) {
            Kind::SWord
        } else {
            Kind::Ptr
        };
        return Ok((0..n)
            .map(|k| Leaf {
                o32: o32 + 4 * k,
                o64: o64 + 8 * k,
                len: 0,
                kind,
                pointee: None,
            })
            .collect());
    }
    if let Some(size) = scalar_size(&base).or(elem) {
        return Ok(vec![Leaf {
            o32,
            o64,
            len: size * n,
            kind: Kind::Copy,
            pointee: None,
        }]);
    }
    match gap {
        Some((g32, g64)) if g32 == g64 && g32 > 0 => Ok(vec![Leaf {
            o32,
            o64,
            len: g32,
            kind: Kind::Copy,
            pointee: None,
        }]),
        Some((g32, g64)) => Err(format!(
            "unknown type `{base}` spans {g32} bytes on i386, {g64} on amd64"
        )),
        None => Err(format!("unknown scalar type `{base}`")),
    }
}

/// The record a field type names, if it is a struct/union.
fn record<'a>(ctype: &str, db: &'a HashMap<String, Record>) -> Option<&'a Record> {
    crate::marshal::resolve_exact(ctype, db).and_then(|r| db.get(&r.name))
}

/// Flatten a record pair into leaves. Fields are walked in parallel: the two dumps of one
/// struct list the same members in the same order, and a mismatch is an error.
/// `pointees`: mark a pointer to a divergent struct as `PtrStruct` (a request body's
/// top-level fields only; a pointee's own pointers stay plain).
fn flatten(
    r32: &Record,
    r64: &Record,
    d32: &HashMap<String, Record>,
    d64: &HashMap<String, Record>,
    pointees: bool,
) -> R<Vec<Leaf>> {
    if r32.fields.len() != r64.fields.len() {
        return Err(format!(
            "{}: {} fields on i386, {} on amd64",
            r32.name,
            r32.fields.len(),
            r64.fields.len()
        ));
    }
    let f32 = &r32.fields;
    let f64 = &r64.fields;
    let mut out: Vec<Leaf> = vec![];
    let mut i = 0;
    while i < f32.len() {
        let (a, b) = (&f32[i], &f64[i]);
        if a.name != b.name || a.depth != b.depth {
            return Err(format!(
                "{}: field {i} is `{}` vs `{}`",
                r32.name, a.name, b.name
            ));
        }
        if a.is_bitfield {
            return Err(format!("{}: bitfield `{}`", r32.name, a.name));
        }
        // The subtree of this field: every following field deeper than it.
        let mut end = i + 1;
        while end < f32.len() && f32[end].depth > a.depth {
            end += 1;
        }
        let is_union = a.ctype.starts_with("union") || a.ctype.contains(" union ");
        let (_, count) = array_of(&a.ctype);
        if end > i + 1 {
            if count != 1 {
                // An array of structs: clang lists the element's fields once. Allowed only
                // when the element is the same bytes on both targets.
                let span32 = next_offset(f32, end, r32.size) - a.offset;
                let span64 = next_offset(f64, end, r64.size) - b.offset;
                if span32 != span64 || !same_subtree(f32, f64, i, end) {
                    return Err(format!("{}: array of divergent `{}`", r32.name, a.ctype));
                }
                out.push(Leaf {
                    o32: a.offset,
                    o64: b.offset,
                    len: span32,
                    kind: Kind::Copy,
                    pointee: None,
                });
            } else if is_union {
                let span32 = next_offset(f32, end, r32.size) - a.offset;
                let span64 = next_offset(f64, end, r64.size) - b.offset;
                if span32 != span64 || !same_subtree(f32, f64, i, end) {
                    return Err(format!(
                        "{}: union `{}` differs between targets",
                        r32.name, a.name
                    ));
                }
                out.push(Leaf {
                    o32: a.offset,
                    o64: b.offset,
                    len: span32,
                    kind: Kind::Copy,
                    pointee: None,
                });
            }
            // A plain nested struct: its own fields follow and are walked as leaves.
            i = if count != 1 || is_union { end } else { i + 1 };
            continue;
        }
        let gap = (
            next_offset(f32, i + 1, r32.size) - a.offset,
            next_offset(f64, i + 1, r64.size) - b.offset,
        );
        // A struct (or array of them) the dump did not expand, whose layout differs
        // between targets: flatten the element and repeat it at each target's stride.
        let (base, n) = array_of(&a.ctype);
        if plain_size(&base, d32, d64).is_none() {
            if let (Some(e32), Some(e64)) = (record(&base, d32), record(&base, d64)) {
                if !e32.name.starts_with("union") {
                    let one = flatten(e32, e64, d32, d64, false)
                        .map_err(|e| format!("{}.{}: {e}", r32.name, a.name))?;
                    for k in 0..n {
                        out.extend(one.iter().map(|l| Leaf {
                            o32: a.offset + k * e32.size + l.o32,
                            o64: b.offset + k * e64.size + l.o64,
                            ..l.clone()
                        }));
                    }
                    i += 1;
                    continue;
                }
            }
        }
        let mut leaves = leaf(
            &a.ctype,
            a.offset,
            b.offset,
            plain_size(&array_of(&a.ctype).0, d32, d64),
            Some(gap),
        )
        .map_err(|e| format!("{}.{}: {e}", r32.name, a.name))?;
        if let [l] = leaves.as_mut_slice() {
            if pointees && l.kind == Kind::Ptr {
                l.pointee = divergent_pointee(&a.ctype, d32, d64);
                if l.pointee.is_some() {
                    l.kind = Kind::PtrStruct;
                }
            }
        }
        out.extend(leaves);
        i += 1;
    }
    Ok(merge(out))
}

/// The size of a struct that is the same bytes on both targets: every leaf a copy at the
/// same offset, so copying the whole struct (padding included) is exact.
fn plain_size(
    t: &str,
    d32: &HashMap<String, Record>,
    d64: &HashMap<String, Record>,
) -> Option<usize> {
    let (r32, r64) = (record(t, d32)?, record(t, d64)?);
    let leaves = flatten(r32, r64, d32, d64, false).ok()?;
    (r32.size == r64.size
        && leaves
            .iter()
            .all(|l| l.kind == Kind::Copy && l.o32 == l.o64))
    .then_some(r32.size)
}

/// The record a pointer type points to, when that struct is not the same bytes on both
/// targets (a capture-buffer datum that must be widened, not copied).
fn divergent_pointee(
    ctype: &str,
    d32: &HashMap<String, Record>,
    d64: &HashMap<String, Record>,
) -> Option<String> {
    let r = crate::marshal::resolve_pointee(ctype, d32)?;
    crate::marshal::resolve_pointee(ctype, d64)?;
    plain_size(&r.name, d32, d64).is_none().then_some(r.name)
}

/// Offset where the subtree ending at `end` stops: the next field at the same or a
/// shallower depth, or the record end.
fn next_offset(f: &[crate::marshal::Field], end: usize, size: usize) -> usize {
    f.get(end).map_or(size, |x| x.offset)
}

/// Same field names, types and RELATIVE offsets on both targets.
fn same_subtree(
    f32: &[crate::marshal::Field],
    f64: &[crate::marshal::Field],
    i: usize,
    end: usize,
) -> bool {
    (i..end).all(|k| {
        f32[k].ctype == f64[k].ctype
            && f32[k].offset - f32[i].offset == f64[k].offset - f64[i].offset
            && !is_pointer(&array_of(&f32[k].ctype).0)
            && !is_handle(&array_of(&f32[k].ctype).0)
            && word(&array_of(&f32[k].ctype).0).is_none()
    })
}

/// Coalesce copies that are contiguous on both targets.
fn merge(leaves: Vec<Leaf>) -> Vec<Leaf> {
    let mut out: Vec<Leaf> = vec![];
    for l in leaves {
        if let Some(p) = out.last_mut() {
            if p.kind == Kind::Copy
                && l.kind == Kind::Copy
                && p.o32 + p.len == l.o32
                && p.o64 + p.len == l.o64
            {
                p.len += l.len;
                continue;
            }
        }
        out.push(l);
    }
    out
}

fn row(
    key: u32,
    name: String,
    ctype: &str,
    d32: &HashMap<String, Record>,
    d64: &HashMap<String, Record>,
    pointees: bool,
) -> R<Row> {
    let (Some(r32), Some(r64)) = (record(ctype, d32), record(ctype, d64)) else {
        return Err(format!("{name}: no layout for `{ctype}`"));
    };
    let (leaves, opaque) = match flatten(r32, r64, d32, d64, pointees) {
        Ok(l) => (l, None),
        Err(e) => (vec![], Some(e)),
    };
    Ok(Row {
        key,
        name,
        size32: r32.size,
        size64: r64.size,
        opaque,
        leaves,
    })
}

/// handler name -> the `Data.<member>`s it reads, over every `.rs` file of `dir`.
/// A function's body runs to the next item; `<handler>Impl` is looked up by the caller.
fn handler_members(root: &Path, dir: &str) -> R<HashMap<String, BTreeSet<String>>> {
    let fn_re = Regex::new(r"\bfn (\w+)\s*[<(]").unwrap();
    let next_re = Regex::new(r"\n(?:pub |unsafe |extern |#\[|fn )").unwrap();
    // rustfmt may break `(*m)\n    .Data\n    .X` across lines.
    let data_re = Regex::new(r"\.Data\s*\.\s*(\w+)").unwrap();
    let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut files: Vec<_> = fs::read_dir(root.join(dir))
        .map_err(|e| format!("{dir}: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for f in files {
        let t = crate::read(&f)?;
        for m in fn_re.captures_iter(&t) {
            let start = m.get(0).unwrap().end();
            let body_end = next_re
                .find(&t[start..])
                .map_or(t.len(), |x| start + x.start());
            let set: BTreeSet<String> = data_re
                .captures_iter(&t[start..body_end])
                .map(|c| c[1].to_owned())
                .collect();
            out.entry(m[1].to_owned()).or_default().extend(set);
        }
    }
    Ok(out)
}

/// A server's dispatch table, in API order (None = no handler). Entries are written
/// `Some(Handler)`, `None`, or `transmute::<..>(Handler)`.
pub fn dispatch(root: &Path, s: &Server) -> R<Vec<Option<String>>> {
    let t = crate::read(&root.join(s.table_file))?;
    let start = t
        .find(&format!("{}: [", s.table))
        .ok_or_else(|| format!("{}: no `{}` table", s.table_file, s.table))?;
    let body = &t[start..];
    let body = &body[body.find("= ").ok_or("dispatch table: no `=`")?..];
    let body = &body[body.find('[').ok_or("dispatch table: no `[`")? + 1..];
    // Entries hold no brackets, so the first `]` closes the list (a table built in an
    // `unsafe { [..] }` block has no `];`).
    let body = &body[..body.find(']').ok_or("dispatch table: no `]`")?];
    let re = Regex::new(r"Some\((\w+)\)|None|transmute::<[^>]*>\((\w+)\)").unwrap();
    let v: Vec<Option<String>> = re
        .captures_iter(body)
        .map(|c| c.get(1).or(c.get(2)).map(|m| m.as_str().to_owned()))
        .collect();
    // A literal length must match exactly; consrv's is a constant expression.
    let decl = Regex::new(&format!(r"{}: \[[^;]+; ([^\]]+)\]", s.table)).unwrap();
    let want = decl
        .captures(&t[start..])
        .ok_or_else(|| format!("{}: cannot read the table type", s.table))?;
    match want[1].trim().parse::<usize>() {
        Ok(n) if n != v.len() => {
            return Err(format!("{} parsed to {} of {n} entries", s.table, v.len()))
        }
        Err(_) if v.len() < 2 => {
            return Err(format!("{} parsed to only {} entries", s.table, v.len()))
        }
        _ => {}
    }
    Ok(v)
}

/// The API key of a server's `i`th dispatch entry: `CSR_CREATE_API_NUMBER`.
pub fn api_key(s: &Server, i: usize) -> u32 {
    (s.id << 16) | (s.first + i as u32)
}

/// The members of `message`'s `Data` union: name -> type.
fn data_members(message: &str, d32: &HashMap<String, Record>) -> R<HashMap<String, String>> {
    let msg = record(message, d32).ok_or_else(|| format!("no layout for {message}"))?;
    let data_at = msg
        .fields
        .iter()
        .position(|f| f.name == "Data")
        .ok_or_else(|| format!("{message} has no Data union"))?;
    let depth = msg.fields[data_at].depth + 1;
    let mut members: HashMap<String, String> = HashMap::new();
    for f in &msg.fields[data_at + 1..] {
        if f.depth < depth {
            break;
        }
        if f.depth == depth {
            members.insert(f.name.clone(), f.ctype.clone());
        }
    }
    Ok(members)
}

fn dump(root: &Path, arch: &str, width: usize) -> R<HashMap<String, Record>> {
    let build = root.join(format!("build-{arch}"));
    let mut flags = probe::extract_flags(root, &build, FLAGS_TU)?;
    flags.push(format!(
        "-I{}",
        root.join("sdk/include/reactos/subsys").display()
    ));
    // ntuser.h: USERSRV's connection info is win32k's USERCONNECT.
    flags.push(format!("-I{}", root.join("win32ss/include").display()));
    flags.push("-Wno-everything".into());
    probe::dump_expected(root, &flags, TU, width).map_err(|e| format!("{arch}: {e}"))
}

/// All rows: every server's APIs, then the connect-info rows (keyed by ServerId), then
/// the pointees.
pub fn rows(root: &Path) -> R<(Vec<Row>, Vec<Row>, Vec<Row>)> {
    let d32 = dump(root, "i386", 4)?;
    let d64 = dump(root, "amd64", 8)?;
    let mut apis = vec![];
    let mut connect = vec![];
    for s in SERVERS {
        let members = data_members(s.message, &d32)?;
        let reads = handler_members(root, s.handlers)?;
        for (i, h) in dispatch(root, s)?.into_iter().enumerate() {
            let key = api_key(s, i);
            let Some(h) = h else { continue };
            if key == 0 {
                continue; // CsrpClientConnect: the connect rows below
            }
            let mut used = reads.get(&h).cloned().unwrap_or_default();
            if used.is_empty() {
                used = reads.get(&format!("{h}Impl")).cloned().unwrap_or_default();
            }
            let used: Vec<String> = used
                .into_iter()
                .filter(|m| members.contains_key(m))
                .collect();
            match used.as_slice() {
                [m] => apis.push(row(
                    key,
                    format!("{h}: {m}"),
                    &members[m],
                    &d32,
                    &d64,
                    true,
                )?),
                [] => apis.push(Row {
                    key,
                    name: h.clone(),
                    size32: 0,
                    size64: 0,
                    opaque: Some("handler reads no Data member".into()),
                    leaves: vec![],
                }),
                many => {
                    return Err(format!(
                        "{h} reads several request members: {}",
                        many.join(", ")
                    ));
                }
            }
        }
        if let Some(c) = s.connect {
            connect.push(row(s.id, format!("connect: {c}"), c, &d32, &d64, false)?);
        }
    }
    // Every pointee a row names, in first-use order; a struct that cannot be split
    // makes the api that points at it opaque instead.
    let mut pointees: Vec<Row> = vec![];
    for r in apis.iter_mut() {
        let names: Vec<String> = r.leaves.iter().filter_map(|l| l.pointee.clone()).collect();
        for n in names {
            if pointees.iter().any(|p| p.name == n) {
                continue;
            }
            let p = row(0, n.clone(), &n, &d32, &d64, false)?;
            if let Some(why) = &p.opaque {
                r.opaque = Some(format!("pointee {n}: {why}"));
                r.leaves.clear();
                continue;
            }
            pointees.push(p);
        }
    }
    for (i, p) in pointees.iter_mut().enumerate() {
        p.key = i as u32;
    }
    Ok((apis, connect, pointees))
}

fn render_rows(out: &mut String, name: &str, rows: &[Row], pointees: &[Row]) {
    out.push_str(&format!("pub static {name}: &[CsrLayout] = &[\n"));
    for r in rows {
        let fields: Vec<String> = r
            .leaves
            .iter()
            .map(|l| {
                format!(
                    "CsrField {{ o32: {}, o64: {}, len: {}, kind: {} }}",
                    l.o32,
                    l.o64,
                    l.pointee.as_ref().map_or(l.len, |n| {
                        pointees
                            .iter()
                            .position(|p| &p.name == n)
                            .unwrap_or(usize::MAX)
                    }),
                    l.kind.konst()
                )
            })
            .collect();
        if let Some(why) = &r.opaque {
            out.push_str(&format!(
                "    // OPAQUE {:#010x} {}: {}\n",
                r.key, r.name, why
            ));
        }
        out.push_str(&format!(
            "    CsrLayout {{ key: {:#010x}, name: \"{}\", size32: {}, size64: {}, opaque: {}, fields: &[{}] }},\n",
            r.key,
            r.name,
            r.size32,
            r.size64,
            r.opaque.is_some(),
            fields.join(", ")
        ));
    }
    out.push_str("];\n");
}

pub fn render(root: &Path) -> R<String> {
    let (apis, connect, pointees) = rows(root)?;
    let mut out = String::from(
        "// GENERATED by `tools/codegen csr-layout` (tools/vibeos-codegen/src/csr_layout.rs) from\n\
         // clang's i386 and amd64 layouts of the CSR message headers and each CSR server's\n\
         // dispatch table. Do not edit; `committed_drift` fails when it is stale.\n\
         #![cfg_attr(rustfmt, rustfmt::skip)]\n\n\
         /// Copy `len` bytes.\npub const CSR_COPY: u8 = 0;\n\
         /// A HANDLE: sign-extend in, truncate out.\npub const CSR_HANDLE: u8 = 1;\n\
         /// A pointer or unsigned word: zero-extend in, truncate out.\npub const CSR_PTR: u8 = 2;\n\
         /// A signed word: sign-extend in, truncate out.\npub const CSR_SWORD: u8 = 3;\n\
         /// A guest code address (`*_ROUTINE`) the 64-bit server starts a thread at, which the\n\
         /// loader diverts to a guest thread: zero-extend in; the guest's own value is left\n\
         /// in place out.\n\
         pub const CSR_CODE: u8 = 4;\n\
         /// A pointer to a capture-buffer struct of another layout: CSR_POINTEES[len] widens\n\
         /// the datum it points at, and the pointer is re-aimed like CSR_PTR.\n\
         pub const CSR_PTR_STRUCT: u8 = 5;\n\n\
         #[derive(Clone, Copy)]\npub struct CsrField {\n    pub o32: u16,\n    pub o64: u16,\n    pub len: u16,\n    pub kind: u8,\n}\n\n\
         /// One request body. `key` is the API number (or the ServerId, for a connect row);\n\
         /// an `opaque` row is copied verbatim, and the runtime says so on serial.\n\
         #[derive(Clone, Copy)]\npub struct CsrLayout {\n    pub key: u32,\n    pub name: &'static str,\n    pub size32: u16,\n    pub size64: u16,\n    pub opaque: bool,\n    pub fields: &'static [CsrField],\n}\n\n",
    );
    out.push_str("/// The CSR APIs, by API number, ascending.\n");
    render_rows(&mut out, "CSR_APIS", &apis, &pointees);
    out.push_str("\n/// Connection info, by ServerId.\n");
    render_rows(&mut out, "CSR_CONNECT", &connect, &pointees);
    out.push_str(
        "\n/// Structs a CSR_PTR_STRUCT field points to, by index (`len`); `key` is the index.\n",
    );
    render_rows(&mut out, "CSR_POINTEES", &pointees, &pointees);
    Ok(out)
}

/// The runtime half, compiled here so its tests run on the host (wow64-rust only builds
/// for Windows targets): the committed table and the slice marshaller that applies it.
#[cfg(test)]
#[path = "../../../sdk/lib/rust/wow64-rust/src/wow64/csr_layout.rs"]
mod csr_layout;
#[cfg(test)]
#[path = "../../../sdk/lib/rust/wow64-rust/src/wow64/csr_marshal.rs"]
mod csr_marshal;
/// Same arrangement for advapi32's WoW64 narrowing of the SCM's byte-buffer replies
/// (another pointer-width layout table; advapi32-rust only builds for Windows targets).
#[cfg(test)]
#[allow(dead_code)] // its users are advapi32's reply sites
#[path = "../../../sdk/lib/rust/advapi32-rust/src/service/wow64.rs"]
mod scm_wow64;

#[cfg(test)]
mod tests {
    use super::*;

    /// The ratchet behind wow64's "NO payload marshaller" line: every api any server's
    /// dispatch table lists has a committed row, and a row is copied verbatim only when
    /// its handler reads no `Data` member (the generator names such a row by the handler
    /// alone, with no `: member`). A struct the generator cannot split fails here, not on
    /// a guest's serial log. Reads only source, so it runs without a build.
    #[test]
    fn every_dispatched_api_has_a_row() {
        use csr_layout::{CSR_APIS, CSR_CONNECT};
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        for s in SERVERS {
            let table = dispatch(&root, s).unwrap();
            for (i, h) in table.iter().enumerate() {
                let key = api_key(s, i);
                let Some(h) = h else { continue };
                if key == 0 {
                    continue;
                }
                let row = CSR_APIS.iter().find(|l| l.key == key).unwrap_or_else(|| {
                    panic!("{key:#x} {h}: no row (run `tools/codegen csr-layout`)")
                });
                assert!(
                    row.name == h || row.name.starts_with(&format!("{h}: ")),
                    "{key:#x}: row `{}` is not {h}'s (stale table)",
                    row.name
                );
                assert!(
                    !row.opaque || !row.name.contains(':'),
                    "{key:#x} {}: verbatim, but its handler reads the body",
                    row.name
                );
            }
            if s.connect.is_some() {
                assert!(
                    CSR_CONNECT.iter().any(|c| c.key == s.id && !c.opaque),
                    "ServerId {}: connection info has no field row",
                    s.id
                );
            }
        }
        // The two basesrv hand cases this table replaced, at their measured sizes.
        let size = |k| {
            CSR_APIS
                .iter()
                .find(|l| l.key == k)
                .map(|l| (l.size32, l.size64))
        };
        assert_eq!(size(0x10000), Some((140, 232)));
        assert_eq!(size(0x10001), Some((12, 24)));
    }
    #[test]
    fn kinds_follow_the_type_not_the_name() {
        let kind = |t| leaf(t, 4, 8, None, None).unwrap()[0].kind;
        assert_eq!(kind("HANDLE"), Kind::Handle);
        assert_eq!(kind("HWND"), Kind::Handle);
        assert_eq!(kind("PVOID"), Kind::Ptr);
        assert_eq!(kind("LPTHREAD_START_ROUTINE"), Kind::Code);
        assert_eq!(kind("ULONG_PTR"), Kind::Ptr);
        assert_eq!(kind("LONG_PTR"), Kind::SWord);
        assert_eq!(
            leaf("WCHAR[261]", 8, 8, None, None).unwrap(),
            vec![Leaf {
                o32: 8,
                o64: 8,
                len: 522,
                kind: Kind::Copy,
                pointee: None,
            }]
        );
        // An array of handles widens element by element.
        let h = |o32, o64| Leaf {
            o32,
            o64,
            len: 0,
            kind: Kind::Handle,
            pointee: None,
        };
        assert_eq!(
            leaf("HANDLE[2]", 20, 40, None, None).unwrap(),
            vec![h(20, 40), h(24, 48)]
        );
        // An unknown type is sized by its gap only when both targets agree.
        assert_eq!(
            leaf("CODE_TYPE", 8, 16, None, Some((4, 4))).unwrap()[0].len,
            4
        );
        assert!(leaf("CODE_TYPE", 8, 16, None, Some((4, 8))).is_err());
        assert!(leaf("MYSTERY", 0, 0, None, None).is_err());
        // A known pointer-free struct sizes an array of it, whatever padding follows.
        assert_eq!(
            leaf("INPUT_RECORD[5]", 16, 16, Some(20), Some((100, 104))).unwrap()[0].len,
            100
        );
    }
    #[test]
    fn contiguous_copies_merge_only_when_contiguous_on_both_targets() {
        let c = |o32, o64, len| Leaf {
            o32,
            o64,
            len,
            kind: Kind::Copy,
            pointee: None,
        };
        let h = Leaf {
            o32: 8,
            o64: 8,
            len: 0,
            kind: Kind::Handle,
            pointee: None,
        };
        assert_eq!(merge(vec![c(0, 0, 4), c(4, 4, 4)]), vec![c(0, 0, 8)]);
        assert_eq!(
            merge(vec![c(0, 0, 4), c(4, 8, 4)]),
            vec![c(0, 0, 4), c(4, 8, 4)]
        );
        assert_eq!(merge(vec![c(0, 0, 4), h.clone(), c(12, 16, 4)]).len(), 3);
    }
}
