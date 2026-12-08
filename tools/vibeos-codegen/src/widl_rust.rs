//! Port of tools/widl_to_rust.py: translate a widl-generated RPC *server* stub
//! (`<iface>_s.c`) into Rust that builds the same `repr(C)` static graph against the
//! `midl-rt` crate, with no C.
//!
//! The server stub is almost entirely data: two NDR format strings, a graph of
//! cross-referencing `MIDL_STUB_DESC` / `MIDL_SERVER_INFO` / `RPC_SERVER_INTERFACE` /
//! `RPC_DISPATCH_TABLE` statics, function-address tables and the exported
//! `<iface>_v<M>_<m>_s_ifspec`. The only code is the bounded set of `ExprEval`
//! conformance routines, translated idiom by idiom; anything else HARD-FAILS, because a
//! wrong ExprEval is a silent runtime buffer-size corruption.
//!
//! External symbols take their exact per-arch link name from `nm` of the compiled C stub
//! object (i386 stdcall `@N` with by-value struct params is not worth re-deriving).
//!
//! The output was byte-identical to the Python's for all 30 translatable stubs in the tree
//! (10 interfaces x 3 arches; 2026-12-08), apart from the `@generated` line, which now names
//! this port. The `committed_drift` lint compares the `data/<stub>.<arch>.rs` fallbacks to it.
use regex::Regex;
use std::collections::{HashMap, HashSet};

pub struct Input<'a> {
    /// `<iface>_s.c`.
    pub c: &'a str,
    /// The companion `<iface>_s.h`, or "" (needed only by the named-type ExprEval idiom).
    pub header: &'a str,
    /// `nm` of the compiled `<iface>_s.c` object.
    pub nm: &'a str,
    pub arch: &'a str,
}

pub struct Output {
    pub rust: String,
    /// The Python's closing stderr line, minus the output path.
    pub iface: String,
    pub version: (u64, u64),
    pub routines: usize,
    pub proc_len: usize,
    pub type_len: usize,
}

type R<T> = Result<T, String>;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static widl_rust pattern")
}

/// Python `int(s, 0)`: `0x`/`0o`/`0b` prefixes, otherwise decimal (no leading zeros).
fn int0(s: &str) -> R<u64> {
    let t = s.trim();
    let bad = || format!("invalid literal for int() with base 0: {t:?}");
    let lower = t.to_ascii_lowercase();
    let (digits, radix) = if let Some(d) = lower.strip_prefix("0x") {
        (d, 16)
    } else if let Some(d) = lower.strip_prefix("0o") {
        (d, 8)
    } else if let Some(d) = lower.strip_prefix("0b") {
        (d, 2)
    } else {
        if t.len() > 1 && t.starts_with('0') && t.bytes().any(|b| b != b'0') {
            return Err(bad());
        }
        (t, 10)
    };
    let digits = digits.replace('_', "");
    u64::from_str_radix(&digits, radix).map_err(|_| bad())
}

fn strip_comments(text: &str) -> String {
    let t = re(r"(?s)/\*.*?\*/").replace_all(text, "");
    re(r"//[^\n]*").replace_all(&t, "").into_owned()
}

/// The balanced `{ ... }` beginning at the first `{` at or after `start`.
fn brace_block(text: &str, start: usize) -> R<&str> {
    let i = start + text[start..].find('{').ok_or("substring not found")?;
    let mut depth = 0i64;
    for (j, b) in text.bytes().enumerate().skip(i) {
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Ok(&text[i..=j]);
            }
        }
    }
    Err("unbalanced braces".into())
}

/// `block[1:-1]` of an ASCII-delimited block.
fn inner(block: &str) -> &str {
    if block.len() < 2 {
        return "";
    }
    &block[1..block.len() - 1]
}

fn parse_iface(c: &str) -> R<(String, u64, u64)> {
    let m = re(r"\b(\w+)_v(\d+)_(\d+)_s_ifspec\b")
        .captures(c)
        .ok_or("could not find <iface>_v<M>_<m>_s_ifspec")?;
    Ok((m[1].to_owned(), int0(&m[2])?, int0(&m[3])?))
}

type Guid = (u64, u64, u64, Vec<u64>);
type SyntaxId = (Guid, (u64, u64));

fn parse_syntax_id(m: &regex::Captures) -> R<SyntaxId> {
    let d4 = m[4]
        .split(',')
        .map(|x| int0(x.trim()))
        .collect::<R<Vec<_>>>()?;
    if d4.len() != 8 {
        return Err(format!(
            "syntax id data4 expected 8 bytes, got {}",
            d4.len()
        ));
    }
    Ok((
        (int0(&m[1])?, int0(&m[2])?, int0(&m[3])?, d4),
        (int0(&m[5])?, int0(&m[6])?),
    ))
}

fn parse_server_interface(c: &str, iface: &str) -> R<(SyntaxId, SyntaxId, u64, u64)> {
    let m = re(&format!(
        r"RPC_SERVER_INTERFACE\s+{iface}___RpcServerInterface\s*="
    ))
    .find(c)
    .ok_or("RPC_SERVER_INTERFACE not found")?;
    let block = brace_block(c, m.end())?;
    let syntax = re(concat!(
        r"\{\s*\{\s*(0x[0-9a-fA-F]+)\s*,\s*(0x[0-9a-fA-F]+)\s*,\s*(0x[0-9a-fA-F]+)\s*,",
        r"\s*\{([^}]*)\}\s*\}\s*,\s*\{\s*(\d+)\s*,\s*(\d+)\s*\}\s*\}"
    ));
    let ids = syntax.captures_iter(block).collect::<Vec<_>>();
    if ids.len() != 2 {
        return Err(format!(
            "expected 2 syntax identifiers, found {}",
            ids.len()
        ));
    }
    let interface_id = parse_syntax_id(&ids[0])?;
    let transfer = parse_syntax_id(&ids[1])?;
    // flags = last top-level scalar before the closing brace
    let stripped = strip_comments(block);
    let tail = stripped
        .trim_end()
        .trim_end_matches('}')
        .trim_end()
        .trim_end_matches(',');
    let last = tail.rsplit(',').next().unwrap_or("").trim();
    let flags = int0(if last.is_empty() { "0" } else { last })?;
    let pcount = match re(r"DispatchTable\s*,\s*(\d+)\s*,").captures(block) {
        Some(m) => int0(&m[1])?,
        None => 1,
    };
    Ok((interface_id, transfer, flags, pcount))
}

fn parse_protseq(c: &str, iface: &str) -> R<Vec<(String, String)>> {
    let Some(m) = re(&format!(
        r"\b{iface}__RpcProtseqEndpoint\s*\[\s*\]\s*\[\s*2\s*\]\s*="
    ))
    .find(c) else {
        return Ok(vec![]);
    };
    let block = brace_block(c, m.end())?;
    let strs = re(r#""((?:[^"\\]|\\.)*)""#);
    let mut rows = vec![];
    for row in re(r"\{\s*([^{}]*?)\s*\}").captures_iter(block) {
        let s = strs
            .captures_iter(&row[1])
            .map(|x| x[1].to_owned())
            .collect::<Vec<_>>();
        if s.len() == 2 {
            rows.push((s[0].clone(), s[1].clone()));
        }
    }
    Ok(rows)
}

fn parse_named_array(c: &str, decl: &str) -> R<Vec<String>> {
    let Some(m) = re(decl).find(c) else {
        return Ok(vec![]);
    };
    let stripped = strip_comments(brace_block(c, m.end())?);
    Ok(inner(&stripped)
        .split(',')
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect())
}

fn parse_u16_array(c: &str, name: &str) -> R<Vec<u64>> {
    let m = re(&format!(r"unsigned short\s+{name}\s*\[\s*\]\s*="))
        .find(c)
        .ok_or_else(|| format!("{name} not found"))?;
    let stripped = strip_comments(brace_block(c, m.end())?);
    inner(&stripped)
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| int0(t.trim()))
        .collect()
}

struct StubDesc {
    f_check_bounds: u64,
    version: u64,
    midl_version: u64,
    m_flags: u64,
    has_rundown: bool,
    has_expr: bool,
}

fn parse_stub_desc(c: &str, iface: &str) -> R<StubDesc> {
    let m = re(&format!(r"MIDL_STUB_DESC\s+{iface}_StubDesc\s*="))
        .find(c)
        .ok_or("MIDL_STUB_DESC definition not found")?;
    let block = brace_block(c, m.end())?;
    let grab = |anchor: &str| -> R<u64> {
        match re(&format!(r"(0x[0-9a-fA-F]+|\d+)\s*,\s*/\*[^*]*{anchor}")).captures(block) {
            Some(m) => int0(&m[1]),
            None => Ok(0),
        }
    };
    Ok(StubDesc {
        f_check_bounds: grab("bounds_check")?,
        version: grab("Ndr library version")?,
        midl_version: grab("MIDL Version")?,
        m_flags: grab("Flags")?,
        has_rundown: block.contains("RundownRoutines"),
        has_expr: block.contains("ExprEvalRoutines"),
    })
}

fn parse_dispatch(c: &str, iface: &str) -> R<(Vec<String>, Option<u64>)> {
    let m = re(&format!(
        r"RPC_DISPATCH_FUNCTION\s+{iface}_table\s*\[\s*\]\s*="
    ))
    .find(c)
    .ok_or("dispatch function table not found")?;
    let stripped = strip_comments(brace_block(c, m.end())?);
    let entries = inner(&stripped)
        .split(',')
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect();
    let mut count = None;
    if let Some(md) = re(&format!(
        r"RPC_DISPATCH_TABLE\s+{iface}_v\d+_\d+_DispatchTable\s*="
    ))
    .find(c)
    {
        let stripped = strip_comments(brace_block(c, md.end())?);
        count = Some(int0(
            inner(&stripped).split(',').next().unwrap_or("").trim(),
        )?);
    }
    Ok((entries, count))
}

fn parse_server_routines(c: &str, iface: &str) -> R<Vec<String>> {
    let m = re(&format!(
        r"SERVER_ROUTINE\s+{iface}_ServerRoutineTable\s*\[\s*\]\s*="
    ))
    .find(c)
    .ok_or("server routine table not found")?;
    let stripped = strip_comments(brace_block(c, m.end())?);
    Ok(re(r"\(\s*void\s*\*\s*\)\s*(\w+)")
        .captures_iter(inner(&stripped))
        .map(|m| m[1].to_owned())
        .collect())
}

/// Each external (undefined) symbol's BASE name → its exact link name. On
/// i686-pc-windows-gnu the toolchain PREPENDS `_` to an `extern "C"` `#[link_name]`, so
/// the link name keeps the `@N` suffix but drops the leading `_`.
fn decoration_map(nm: &str, arch: &str) -> HashMap<String, String> {
    let line_re = re(r"^\s*U\s+(\S+)$");
    let mut map = HashMap::new();
    for line in nm.lines() {
        let Some(m) = line_re.captures(line) else {
            continue;
        };
        let mut link = m[1].to_owned();
        if arch == "i386" && link.starts_with('_') {
            link.remove(0);
        }
        let base = link.split('@').next().unwrap_or("").to_owned();
        map.insert(base, link);
    }
    map
}

fn map_field_type(ctype: &str) -> &'static str {
    let t = ctype.trim();
    if let Some(base) = t.strip_suffix('*') {
        return if matches!(base.trim(), "DWORD" | "ULONG" | "LONG") {
            "*mut u32"
        } else {
            "*const core::ffi::c_void"
        };
    }
    match t {
        "LPDWORD" | "PDWORD" | "PULONG" | "LPLONG" | "PLONG" => "*mut u32",
        "DWORD" | "ULONG" | "LONG" | "UINT" | "INT" | "BOOL" => "u32",
        _ => "*const core::ffi::c_void",
    }
}

/// Exact widths for a `repr(C)` view of a real conformant type; anything unknown fails.
fn view_scalar(ctype: &str) -> Option<&'static str> {
    Some(match ctype {
        "BYTE" | "UCHAR" | "CHAR" | "CCHAR" | "BOOLEAN" => "u8",
        "WORD" | "USHORT" | "SHORT" | "WCHAR" => "u16",
        "DWORD" | "ULONG" | "LONG" | "UINT" | "INT" | "BOOL" | "HRESULT" => "u32",
        "ULONG64" | "LONGLONG" | "ULONGLONG" | "DWORD64" => "u64",
        // Raw C spellings — widl-generated headers emit these, whitespace-normalized.
        "char" | "signed char" | "unsigned char" => "u8",
        "short" | "short int" | "unsigned short" | "unsigned short int" => "u16",
        "int" | "unsigned" | "unsigned int" | "long" | "long int" | "unsigned long"
        | "unsigned long int" => "u32",
        "long long" | "unsigned long long" => "u64",
        _ => return None,
    })
}

fn synth_view_from_header(ty: &str, header: &str, fname: &str) -> R<Vec<(String, String)>> {
    let mut found = None;
    let ident = re(r"^\s*([A-Za-z_]\w*)");
    // `typedef struct NAME? {` — the Python's `(?=\{)` lookahead, with the brace consumed.
    for m in re(r"typedef\s+struct\s+\w*\s*\{").find_iter(header) {
        let open = m.end() - 1;
        let blk = brace_block(header, open)?;
        let after = &header[open + blk.len()..];
        if ident.captures(after).is_some_and(|t| &t[1] == ty) {
            found = Some(blk);
            break;
        }
    }
    let found = found
        .ok_or_else(|| format!("{fname}: ExprEval cast type {ty} not found in companion header"))?;
    let field = re(r"^(.+?)\s+([A-Za-z_]\w*)\s*(\[[^\]]*\])?$");
    let ws = re(r"\s+");
    let mut fields = vec![];
    for line in inner(found).split(';') {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains('*') {
            break; // a pointer field starts the conformant tail
        }
        let mm = field
            .captures(line)
            .ok_or_else(|| format!("{fname}: ExprEval view field unparseable {line:?}"))?;
        let ctype = ws.replace_all(mm[1].trim(), " ").into_owned();
        if mm.get(3).is_some() {
            break; // conformant/array tail
        }
        let rty = view_scalar(&ctype).ok_or_else(|| {
            format!(
                "{fname}: ExprEval view field {ctype} {} not a known scalar",
                &mm[2]
            )
        })?;
        fields.push((mm[2].to_owned(), rty.to_owned()));
    }
    if fields.is_empty() {
        return Err(format!(
            "{fname}: ExprEval view of {ty} has no leading scalar fields"
        ));
    }
    Ok(fields)
}

fn translate_expr_eval(body: &str, fname: &str, header: &str) -> R<String> {
    let (fields, stack_off): (Vec<(String, String)>, i64) =
        if let Some(ms) = re(r"struct\s+_PARAM_STRUCT\s*").find(body) {
            // (a) inline _PARAM_STRUCT — StackTop with no offset.
            let sblock = brace_block(body, ms.end())?;
            let field = re(r"^(.*?)([A-Za-z_]\w*)\s*$");
            let mut fields = vec![];
            for line in inner(sblock).split(';') {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let mm = field
                    .captures(line)
                    .filter(|m| !m[1].trim().is_empty())
                    .ok_or_else(|| format!("{fname}: bad param field {line:?}"))?;
                fields.push((mm[2].to_owned(), map_field_type(mm[1].trim()).to_owned()));
            }
            (fields, 0)
        } else {
            // (b) named-type cast over (StackTop [+-] N) — synthesize the view.
            let mi = re(concat!(
                r"(\w+)\s*\*\s*pS\s*=\s*\(\s*\w+\s*\*\s*\)\s*\(?\s*pStubMsg->StackTop",
                r"\s*(?:([+-])\s*(0x[0-9a-fA-F]+|\d+))?\s*\)?\s*;"
            ))
            .captures(body)
            .ok_or_else(|| {
                format!("{fname}: no _PARAM_STRUCT and no recognized named-type StackTop cast")
            })?;
            let off = match mi.get(3) {
                Some(n) => {
                    let v = int0(n.as_str())? as i64;
                    if mi.get(2).is_some_and(|s| s.as_str() == "-") {
                        -v
                    } else {
                        v
                    }
                }
                None => 0,
            };
            (synth_view_from_header(&mi[1], header, fname)?, off)
        };

    let inner_body = &body[..body.rfind('}').ok_or("substring not found")?];
    let top = inner_body.find("StackTop").ok_or("substring not found")?;
    let semi = top + inner_body[top..].find(';').ok_or("substring not found")?;
    let mut stmts = vec![];
    for stmt in inner_body[semi + 1..].split(';') {
        let s = stmt.trim();
        if !s.is_empty() {
            stmts.push(translate_expr_stmt(s, fname)?);
        }
    }
    let mut ps_init = "(*p_stub_msg).stack_top".to_owned();
    if stack_off != 0 {
        ps_init += &format!(".offset({stack_off})");
    }
    let rust_fields = fields
        .iter()
        .map(|(n, t)| format!("        {n}: {t},"))
        .collect::<Vec<_>>()
        .join("\n");
    let body_rs = stmts
        .iter()
        .map(|s| format!("    {s}"))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!(
        "unsafe extern \"system\" fn {fname}(p_stub_msg: *mut midl_rt::MIDL_STUB_MESSAGE) {{
    #[repr(C)]
    struct ParamStruct {{
{rust_fields}
    }}
    let ps = {ps_init} as *const ParamStruct;
    let _ = &ps;
{body_rs}
}}"
    ))
}

fn translate_expr_stmt(s: &str, fname: &str) -> R<String> {
    if let Some(m) = re(r"^pStubMsg->Offset\s*=\s*(\w+)$").captures(s) {
        return Ok(format!("(*p_stub_msg).offset = {};", int0(&m[1])?));
    }
    for pat in [
        r"^pStubMsg->MaxCount\s*=\s*\(\s*ULONG_PTR\s*\)\s*\((.*)\)$",
        r"^pStubMsg->MaxCount\s*=\s*\(\s*ULONG_PTR\s*\)\s*(.*)$",
    ] {
        if let Some(m) = re(pat).captures(s) {
            return Ok(format!(
                "(*p_stub_msg).max_count = ({}) as usize;",
                translate_rhs(m[1].trim(), fname)?
            ));
        }
    }
    Err(format!("{fname}: unhandled ExprEval statement {s:?}"))
}

fn strip_outer_parens(e: &str) -> &str {
    let mut e = e.trim();
    while e.starts_with('(') && e.ends_with(')') {
        let mut depth = 0i64;
        let mut wraps = true;
        for (i, ch) in e.char_indices() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth == 0 && i != e.len() - 1 {
                    wraps = false;
                    break;
                }
            }
        }
        if !wraps {
            break;
        }
        e = e[1..e.len() - 1].trim();
    }
    e
}

/// The LAST top-level binary operator in `ops`, skipping a leading unary one and the `-`
/// of a `->` arrow.
fn split_top_op(e: &str, ops: &str) -> Option<(usize, char)> {
    let mut depth = 0i64;
    let mut found = None;
    let bytes = e.as_bytes();
    for (i, ch) in e.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
        } else if depth == 0 && ops.contains(ch) && !e[..i].trim().is_empty() {
            if ch == '-' && bytes.get(i + 1) == Some(&b'>') {
                continue;
            }
            found = Some((i, ch));
        }
    }
    found
}

fn translate_rhs(e: &str, fname: &str) -> R<String> {
    // Every sub-expression is u32 so mixed-width field arithmetic cannot mismatch; the
    // MaxCount site casts to usize. Split at the lowest-binding operator first.
    let e = strip_outer_parens(e);
    if let Some(m) = re(r"^(.+?)\s*\?\s*(.+?)\s*:\s*(.+)$").captures(e) {
        let (cond, a, b) = (m[1].trim(), m[2].trim(), m[3].trim());
        let cm = re(r"^pS->(\w+)$")
            .captures(cond)
            .ok_or_else(|| format!("{fname}: unhandled ternary cond {cond:?}"))?;
        return Ok(format!(
            "if !(*ps).{}.is_null() {{ {} }} else {{ {} }}",
            &cm[1],
            translate_rhs(a, fname)?,
            translate_rhs(b, fname)?
        ));
    }
    for (ops, plus, minus) in [
        ("+-", "wrapping_add", "wrapping_sub"),
        ("*/", "wrapping_mul", "wrapping_div"),
    ] {
        if let Some((i, o)) = split_top_op(e, ops) {
            let f = if o == ops.chars().next().unwrap() {
                plus
            } else {
                minus
            };
            return Ok(format!(
                "({}).{f}({})",
                translate_rhs(&e[..i], fname)?,
                translate_rhs(&e[i + 1..], fname)?
            ));
        }
    }
    if let Some(m) = re(r"^\*\s*pS->(\w+)$").captures(e) {
        return Ok(format!("(*(*ps).{} as u32)", &m[1]));
    }
    if let Some(m) = re(r"^pS->(\w+)$").captures(e) {
        return Ok(format!("((*ps).{} as u32)", &m[1]));
    }
    if re(r"^(0x[0-9a-fA-F]+|\d+)$").is_match(e) {
        return Ok(format!("{}u32", int0(e)?));
    }
    Err(format!("{fname}: unhandled ExprEval expr {e:?}"))
}

fn parse_expr_evals(c: &str, header: &str) -> R<Vec<String>> {
    let mut out = vec![];
    let sig = re(r"static\s+void\s+__RPC_USER\s+(\w+)\s*\(\s*PMIDL_STUB_MESSAGE\s+pStubMsg\s*\)");
    for m in sig.captures_iter(c) {
        let fname = &m[1];
        let body = brace_block(c, m.get(0).unwrap().end())?;
        out.push(translate_expr_eval(body, fname, header)?);
    }
    Ok(out)
}

fn parse_format_string(c: &str, struct_type: &str, var: &str) -> R<Vec<u8>> {
    let m = re(&format!(r"{struct_type}\s+{var}\s*="))
        .find(c)
        .ok_or_else(|| format!("{var} not found"))?;
    let block = brace_block(c, m.end())?;
    let start = 1 + block[1..].find('{').ok_or("substring not found")?;
    let stripped = strip_comments(brace_block(block, start)?);
    let tok = re(concat!(
        r"NdrFcShort\(\s*(0x[0-9a-fA-F]+|\d+)\s*\)",
        r"|NdrFcLong\(\s*(0x[0-9a-fA-F]+|\d+)\s*\)",
        r"|(0x[0-9a-fA-F]+|\d+)"
    ));
    let mut out = vec![];
    for t in tok.captures_iter(inner(&stripped)) {
        if let Some(s) = t.get(1) {
            let v = int0(s.as_str())? & 0xFFFF_FFFF;
            out.extend([v as u8, (v >> 8) as u8]);
        } else if let Some(l) = t.get(2) {
            let v = int0(l.as_str())? & 0xFFFF_FFFF;
            out.extend([v as u8, (v >> 8) as u8, (v >> 16) as u8, (v >> 24) as u8]);
        } else if let Some(b) = t.get(3) {
            out.push((int0(b.as_str())? & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn fmt_bytes(b: &[u8]) -> String {
    b.chunks(16)
        .map(|chunk| {
            let s = chunk
                .iter()
                .map(|x| format!("0x{x:02x}"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("    {s},")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A C string literal's contents (widl already escaped backslashes) as a Rust byte
/// string with a NUL terminator.
fn cstr_bytes(s: &str) -> String {
    let out = s.replace("\\\\", "\\");
    let esc = out.replace('\\', "\\\\").replace('"', "\\\"");
    format!("b\"{esc}\\0\"")
}

fn guid_lit(g: &Guid) -> String {
    let d4 =
        g.3.iter()
            .map(|x| format!("0x{x:02x}"))
            .collect::<Vec<_>>()
            .join(", ");
    format!(
        "GUID {{ data1: 0x{:08x}, data2: 0x{:04x}, data3: 0x{:04x}, data4: [{d4}] }}",
        g.0, g.1, g.2
    )
}

fn sid_lit(sid: &SyntaxId) -> String {
    format!(
        "RPC_SYNTAX_IDENTIFIER {{ syntax_guid: {}, syntax_version: RPC_VERSION {{ major: {}, minor: {} }} }}",
        guid_lit(&sid.0),
        sid.1 .0,
        sid.1 .1
    )
}

fn ptr_items(names: &[String]) -> String {
    names
        .iter()
        .map(|n| format!("{n} as *const c_void"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn translate(input: &Input) -> R<Output> {
    let c = input.c;
    let deco = decoration_map(input.nm, input.arch);
    let (iface, maj, minr) = parse_iface(c)?;
    let (interface_id, transfer, flags, pcount) = parse_server_interface(c, &iface)?;
    let protseq = parse_protseq(c, &iface)?;
    let offset_table = parse_u16_array(c, &format!("{iface}_FormatStringOffsetTable"))?;
    let sd = parse_stub_desc(c, &iface)?;
    let (disp_entries, disp_count) = parse_dispatch(c, &iface)?;
    let routines = parse_server_routines(c, &iface)?;
    let rundowns = parse_named_array(c, r"NDR_RUNDOWN\s+RundownRoutines\s*\[\s*\]\s*=")?;
    let expr_names = parse_named_array(c, r"EXPR_EVAL\s+ExprEvalRoutines\s*\[\s*\]\s*=")?;
    let expr_funcs = parse_expr_evals(c, input.header)?;
    let proc_fmt = parse_format_string(c, "MIDL_PROC_FORMAT_STRING", "__MIDL_ProcFormatString")?;
    let type_fmt = parse_format_string(c, "MIDL_TYPE_FORMAT_STRING", "__MIDL_TypeFormatString")?;
    let disp_count = disp_count.unwrap_or(routines.len() as u64);

    let mut l: Vec<String> = vec![];
    let mut a = |s: String| l.push(s);
    a(
        "// @generated by tools/codegen widl-to-rust (vibeos-codegen widl_rust.rs) — DO NOT EDIT."
            .into(),
    );
    a("// Faithful Rust transliteration of the widl/MIDL server stub for the".into());
    a(format!(
        "// `{iface}` interface (v{maj}.{minr}). Builds the same repr(C) static"
    ));
    a("// graph against `midl-rt`; the rpcrt4 NDR engine walks it at dispatch.".into());
    a("// (crate-level allow attrs live in the stub crate's lib.rs — this file is".into());
    a("//  include!'d, where inner attributes are not permitted.)".into());
    a("use core::ffi::c_void;".into());
    a("use midl_rt::*;".into());
    a(String::new());

    // Externs, with the exact per-arch link name. As in the Python, only the server
    // routines seed `seen`, so a dispatch entry that is also a rundown is listed twice.
    let mut externals = routines.clone();
    externals.extend(rundowns.iter().cloned());
    let mut seen: HashSet<String> = routines.iter().cloned().collect();
    for e in &disp_entries {
        if e != "0" && seen.insert(e.clone()) {
            externals.push(e.clone());
        }
    }
    externals.extend(["MIDL_user_allocate".to_owned(), "MIDL_user_free".to_owned()]);
    a("extern \"C\" {".into());
    for name in &externals {
        let ln = deco.get(name).ok_or_else(|| {
            format!(
                "external symbol '{name}' not found in compiled stub object — cannot \
                 determine its link decoration"
            )
        })?;
        if ln != name {
            a(format!("    #[link_name = \"{ln}\"]"));
        }
        a(format!("    fn {name}();"));
    }
    a("}".into());
    a(String::new());

    for src in &expr_funcs {
        a(src.clone());
        a(String::new());
    }
    if !expr_names.is_empty() {
        a(format!(
            "static EXPR_EVAL_ROUTINES: PtrTable<{}> = PtrTable([{}]);",
            expr_names.len(),
            ptr_items(&expr_names)
        ));
    }
    if !rundowns.is_empty() {
        a(format!(
            "static RUNDOWN_ROUTINES: PtrTable<{}> = PtrTable([{}]);",
            rundowns.len(),
            ptr_items(&rundowns)
        ));
    }
    a(String::new());

    if !protseq.is_empty() {
        let rows = protseq
            .iter()
            .map(|(p, ep)| format!("[{}.as_ptr(), {}.as_ptr()]", cstr_bytes(p), cstr_bytes(ep)))
            .collect::<Vec<_>>()
            .join(", ");
        a(format!(
            "static PROTSEQ: ProtseqEndpoints<{}> = ProtseqEndpoints([{rows}]);",
            protseq.len()
        ));
    }
    a(String::new());

    for (name, fmt) in [
        ("PROC_FORMAT_STRING", &proc_fmt),
        ("TYPE_FORMAT_STRING", &type_fmt),
    ] {
        a(format!(
            "static {name}: MidlFormatString<{}> = MidlFormatString {{",
            fmt.len()
        ));
        a("    pad: 0,".into());
        a("    format: [".into());
        a(fmt_bytes(fmt));
        a("    ],".into());
        a("};".into());
    }
    a(String::new());

    let items = offset_table
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    a(format!(
        "static FMT_OFFSET: [u16; {}] = [{items}];",
        offset_table.len()
    ));
    a(String::new());

    a(format!(
        "static SERVER_ROUTINES: PtrTable<{}> = PtrTable([{}]);",
        routines.len(),
        ptr_items(&routines)
    ));
    let d_items = disp_entries
        .iter()
        .map(|e| {
            if e == "0" {
                "core::ptr::null()".to_owned()
            } else {
                format!("{e} as *const c_void")
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    a(format!(
        "static DISPATCH_FNS: PtrTable<{}> = PtrTable([{d_items}]);",
        disp_entries.len()
    ));
    a(String::new());

    a("static DISPATCH_TABLE: RPC_DISPATCH_TABLE = RPC_DISPATCH_TABLE {".into());
    a(format!("    dispatch_table_count: {disp_count},"));
    a("    dispatch_table: DISPATCH_FNS.0.as_ptr() as *const c_void,".into());
    a("    reserved: 0,".into());
    a("};".into());
    a(String::new());

    a("static RPC_SERVER_INTERFACE_: RPC_SERVER_INTERFACE = RPC_SERVER_INTERFACE {".into());
    a("    length: core::mem::size_of::<RPC_SERVER_INTERFACE>() as u32,".into());
    a(format!("    interface_id: {},", sid_lit(&interface_id)));
    a(format!("    transfer_syntax: {},", sid_lit(&transfer)));
    a("    dispatch_table: &DISPATCH_TABLE as *const _ as *const c_void,".into());
    a(format!("    rpc_protseq_endpoint_count: {pcount},"));
    a(if protseq.is_empty() {
        "    rpc_protseq_endpoint: core::ptr::null(),".into()
    } else {
        "    rpc_protseq_endpoint: &PROTSEQ as *const _ as *const c_void,".into()
    });
    a("    default_manager_epv: core::ptr::null(),".into());
    a("    interpreter_info: &SERVER_INFO as *const _ as *const c_void,".into());
    a(format!("    flags: {flags},"));
    a("};".into());
    a(String::new());

    a("static STUB_DESC: MIDL_STUB_DESC = MIDL_STUB_DESC {".into());
    a(
        "    rpc_interface_information: &RPC_SERVER_INTERFACE_ as *const _ as *const c_void,"
            .into(),
    );
    a("    pfn_allocate: MIDL_user_allocate as *const c_void,".into());
    a("    pfn_free: MIDL_user_free as *const c_void,".into());
    a("    implicit_handle_info: core::ptr::null(),".into());
    a(if sd.has_rundown && !rundowns.is_empty() {
        "    apfn_ndr_rundown_routines: RUNDOWN_ROUTINES.0.as_ptr() as *const c_void,".into()
    } else {
        "    apfn_ndr_rundown_routines: core::ptr::null(),".into()
    });
    a("    a_generic_binding_routine_pairs: core::ptr::null(),".into());
    a(if sd.has_expr && !expr_names.is_empty() {
        "    apfn_expr_eval: EXPR_EVAL_ROUTINES.0.as_ptr() as *const c_void,".into()
    } else {
        "    apfn_expr_eval: core::ptr::null(),".into()
    });
    a("    a_xmit_quintuple: core::ptr::null(),".into());
    a("    p_format_types: TYPE_FORMAT_STRING.format.as_ptr() as *const c_void,".into());
    a(format!("    f_check_bounds: {},", sd.f_check_bounds));
    a(format!("    version: 0x{:x},", sd.version));
    a("    p_malloc_free_struct: core::ptr::null(),".into());
    a(format!("    midl_version: 0x{:x},", sd.midl_version));
    a("    comm_fault_offsets: core::ptr::null(),".into());
    a("    a_user_marshal_quadruple: core::ptr::null(),".into());
    a("    notify_routine_table: core::ptr::null(),".into());
    a(format!("    m_flags: {},", sd.m_flags));
    a("    cs_routine_tables: core::ptr::null(),".into());
    a("    proxy_server_info: core::ptr::null(),".into());
    a("    p_expr_info: core::ptr::null(),".into());
    a("};".into());
    a(String::new());

    a("static SERVER_INFO: MIDL_SERVER_INFO = MIDL_SERVER_INFO {".into());
    a("    p_stub_desc: &STUB_DESC as *const _ as *const c_void,".into());
    a("    dispatch_table: SERVER_ROUTINES.0.as_ptr() as *const c_void,".into());
    a("    proc_string: PROC_FORMAT_STRING.format.as_ptr() as *const c_void,".into());
    a("    fmt_string_offset: FMT_OFFSET.as_ptr() as *const c_void,".into());
    a("    thunk_table: core::ptr::null(),".into());
    a("    p_transfer_syntax: core::ptr::null(),".into());
    a("    n_count: 0,".into());
    a("    p_syntax_info: core::ptr::null(),".into());
    a("};".into());
    a(String::new());

    a("#[no_mangle]".into());
    a(format!(
        "pub static {iface}_v{maj}_{minr}_s_ifspec: RpcIfHandle = \
         RpcIfHandle(&RPC_SERVER_INTERFACE_ as *const _ as *const c_void);"
    ));
    a(String::new());

    Ok(Output {
        rust: l.join("\n"),
        iface,
        version: (maj, minr),
        routines: routines.len(),
        proc_len: proc_fmt.len(),
        type_len: type_fmt.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int0_follows_python() {
        assert_eq!(int0("0x1F").unwrap(), 31);
        assert_eq!(int0("0").unwrap(), 0);
        assert_eq!(int0("00").unwrap(), 0);
        assert_eq!(int0("42").unwrap(), 42);
        assert!(int0("07").is_err());
        assert!(int0("").is_err());
    }

    #[test]
    fn operators_split_last_top_level_and_skip_arrows() {
        assert_eq!(split_top_op("pS->A - 4", "+-"), Some((6, '-')));
        assert_eq!(split_top_op("*pS->A", "*/"), None);
        assert_eq!(strip_outer_parens("((a) + (b))"), "(a) + (b)");
        assert_eq!(
            translate_rhs("(pS->AclSize - 8) / 2", "f").unwrap(),
            "((((*ps).AclSize as u32)).wrapping_sub(8u32)).wrapping_div(2u32)"
        );
        assert_eq!(
            translate_rhs("pS->Count ? *pS->Count : 0", "f").unwrap(),
            "if !(*ps).Count.is_null() { (*(*ps).Count as u32) } else { 0u32 }"
        );
    }

    #[test]
    fn i386_link_names_drop_only_the_leading_underscore() {
        let nm = "         U _NdrServerCall2@4\n         U _MIDL_user_free@4\n00000000 D _x\n";
        let m = decoration_map(nm, "i386");
        assert_eq!(m["NdrServerCall2"], "NdrServerCall2@4");
        let m = decoration_map("         U NdrServerCall2\n", "amd64");
        assert_eq!(m["NdrServerCall2"], "NdrServerCall2");
    }

    #[test]
    fn byte_strings_keep_windows_paths() {
        assert_eq!(cstr_bytes(r"\\pipe\\lsarpc"), r#"b"\\pipe\\lsarpc\0""#);
    }
}
