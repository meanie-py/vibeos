//! spec2def: a `.spec` export table to a `.def` file, stub bodies and asm stubs.
//!
//! A port of `sdk/tools/spec2def/spec2def.c`. Its output must stay byte-identical:
//! `.def` files feed dlltool and the linker for every module, so a stray difference is an
//! ABI change. Where the C is odd but its output depends on it, this port keeps the
//! behaviour and says so:
//!
//! * The C reads `char` as SIGNED (x86), so a byte >= 0x80 is "<= ','" and counts as a
//!   separator ([`is_separator`]).
//! * Names are `(pointer, length)` views into the whole source buffer, and some scans
//!   (`ScanToken`) run past the view up to the next separator. [`Str`] keeps the rest of the
//!   buffer, NUL-terminated, so those scans see what the C sees.
//! * `NextLine` pairs `"\n\r"`, not `"\r\n"`.
//! * The export counter (`nNumber`, which names C++ stubs `stub_function<N>`) advances on
//!   EVERY line, comments and skipped exports included.
//! * `PrintName` in its forwarding-dot branch takes the length from `strTarget`, whichever
//!   string it prints. A negative length then prints up to the NUL, as `%.*s` does.
//! * An unknown `-a=` keeps the x86 rules but without the `_` symbol prefix.
//!
//! One place it deliberately differs: the C formats asm stub labels (`-l=`) into a
//! `char[128]`, so a long C++-mangled name (vssapi's i386 `?Initialize@CVssWriter@@...`)
//! overflows it and glibc aborts the tool. This port writes the whole label.

use std::fmt::Write as _;

const FL_PRIVATE: u32 = 1;
const FL_STUB: u32 = 2;
const FL_NONAME: u32 = 4;
const FL_ORDINAL: u32 = 8;
const FL_NORELAY: u32 = 16;
const FL_RET64: u32 = 32;
const FL_REGISTER: u32 = 64;
const FL_IMPSYM: u32 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cc {
    Stdcall,
    Cdecl,
    Fastcall,
    Thiscall,
    Extern,
    Stub,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arg {
    Long,
    Ptr,
    Str,
    Wstr,
    Dbl,
    Int64,
    Int128,
    Float,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arch {
    X86,
    Amd64,
    Ia64,
    Arm,
    Arm64,
    Ppc,
}

const OLE_PRIVATE_EXPORTS: &[&[u8]] = &[
    b"DllCanUnloadNow",
    b"DllGetClassObject",
    b"DllGetClassFactoryFromClassString",
    b"DllGetDocumentation",
    b"DllInitialize",
    b"DllInstall",
    b"DllRegisterServer",
    b"DllRegisterServerEx",
    b"DllRegisterServerExW",
    b"DllUnload",
    b"DllUnregisterServer",
    b"RasCustomDeleteEntryNotify",
    b"RasCustomDial",
    b"RasCustomDialDlg",
    b"RasCustomEntryDlg",
];

/// The options spec2def.c reads from its command line.
#[derive(Clone, Debug)]
pub struct Options {
    /// `-n=`: the DLL name. `None` derives it from the spec file name, as the C does.
    pub dll_name: Option<String>,
    /// `-a=`: i386, x86_64, ia64, arm, arm64 or ppc (case-insensitive); default i386.
    pub arch: String,
    /// `--version=0x`: the OS version exports are filtered against; default 0x502.
    pub version: u32,
    /// `--implib`
    pub implib: bool,
    /// `--ms`
    pub ms: bool,
    /// `--dbg`
    pub dbg: bool,
    /// `--no-private-warnings`
    pub no_private_warnings: bool,
    /// `--with-tracing` (requires stubs, and the C form of them)
    pub tracing: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            dll_name: None,
            arch: "i386".into(),
            version: 0x502,
            implib: false,
            ms: false,
            dbg: false,
            no_private_warnings: false,
            tracing: false,
        }
    }
}

/// What the C prints while parsing: `INFO` lines on stdout, `WARNING` lines on stderr.
#[derive(Default, Debug)]
pub struct Diagnostics {
    pub stdout: String,
    pub stderr: String,
}

/// A parse or ordinal error: the full text the C prints to stderr before exiting nonzero.
#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.trim_end())
    }
}
impl std::error::Error for Error {}

/// The C's `(buf, len)`: `buf` is the rest of a NUL-terminated buffer from the start of the
/// string, so scans past `len` see what the C sees.
#[derive(Clone, Copy, Debug)]
struct Str<'a> {
    buf: &'a [u8],
    len: i64,
}

impl<'a> Str<'a> {
    fn at(&self, i: usize) -> u8 {
        self.buf.get(i).copied().unwrap_or(0)
    }
}

#[derive(Clone, Debug)]
struct Export<'a> {
    name: Str<'a>,
    target: Option<Str<'a>>,
    cc: Cc,
    ordinal: i32,
    stack_bytes: i32,
    args: Vec<Arg>,
    flags: u32,
    number: i32,
    version_included: bool,
    stub_value: Option<Str<'a>>,
}

fn sc(c: u8) -> i8 {
    c as i8
}

/// `IsSeparator`, on a SIGNED char.
fn is_separator(c: u8) -> bool {
    let c = sc(c);
    (c <= b',' as i8 && c != b'$' as i8 && c != b'#' as i8) || (c >= b':' as i8 && c < b'?' as i8)
}

fn at(buf: &[u8], i: usize) -> u8 {
    buf.get(i).copied().unwrap_or(0)
}

/// `CompareToken`: `comparand` is a prefix of the token at `pos`, and the token ends there
/// unless the comparand itself ends in a separator (`-arch=`).
fn compare_token(buf: &[u8], pos: usize, comparand: &[u8]) -> bool {
    for (i, c) in comparand.iter().enumerate() {
        if at(buf, pos + i) != *c {
            return false;
        }
    }
    if let Some(last) = comparand.last() {
        if is_separator(*last) {
            return true;
        }
    }
    is_separator(at(buf, pos + comparand.len()))
}

/// `ScanToken`: the offset of `chr` before the next separator, if any.
fn scan_token(buf: &[u8], chr: u8) -> Option<usize> {
    let mut i = 0;
    while !is_separator(at(buf, i)) {
        if at(buf, i) == chr {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn next_line(buf: &[u8], mut pc: usize) -> usize {
    while at(buf, pc) != 0 {
        if at(buf, pc) == b'\n' && at(buf, pc + 1) == b'\r' {
            return pc + 2;
        } else if at(buf, pc) == b'\n' {
            return pc + 1;
        }
        pc += 1;
    }
    pc
}

fn token_length(buf: &[u8], mut pc: usize) -> usize {
    let mut n = 0;
    while !is_separator(at(buf, pc)) {
        pc += 1;
        n += 1;
    }
    n
}

/// `NextToken`: `None` at end of line or a comment.
fn next_token(buf: &[u8], mut pc: usize) -> Option<usize> {
    while !is_separator(at(buf, pc)) {
        pc += 1;
    }
    while at(buf, pc) == b' ' || at(buf, pc) == b'\t' {
        pc += 1;
    }
    match at(buf, pc) {
        b'\n' | b'\r' | 0 | b'#' | b';' => None,
        _ => Some(pc),
    }
}

/// `StubValueExpr`: the C/Rust expression for a `-stub=` value, if it is one we accept.
fn stub_value_expr(v: &[u8]) -> Option<String> {
    for (name, expr) in [
        (&b"E_NOTIMPL"[..], "0x80004001"),
        (b"STATUS_NOT_IMPLEMENTED", "0xC0000002"),
        (b"FALSE", "0"),
        (b"NULL", "0"),
    ] {
        if v == name {
            return Some(expr.into());
        }
    }
    let len = v.len();
    if len == 0 || len >= 32 {
        return None;
    }
    let mut i = usize::from(v[0] == b'-');
    if i + 2 < len && v[i] == b'0' && (v[i + 1] == b'x' || v[i + 1] == b'X') {
        if !v[i + 2..].iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
    } else {
        if i == len {
            return None;
        }
        while i < len {
            if !v[i].is_ascii_digit() {
                return None;
            }
            i += 1;
        }
    }
    Some(String::from_utf8_lossy(v).into_owned())
}

/// `%.*s`: at most `len` bytes, stopping at a NUL; a negative precision means "no limit".
fn bytes_of(buf: &[u8], len: i64) -> &[u8] {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    if len < 0 {
        &buf[..end]
    } else {
        &buf[..end.min(len as usize)]
    }
}

fn str_of(s: &Str) -> Vec<u8> {
    bytes_of(s.buf, s.len).to_vec()
}

/// strtoul(.., 16): whitespace, a sign, an optional 0x, hex digits. Returns the value and
/// the position after it (the start position when nothing converts).
fn strtoul16(buf: &[u8], start: usize) -> (u32, usize) {
    let mut p = start;
    while matches!(at(buf, p), b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        p += 1;
    }
    let neg = match at(buf, p) {
        b'-' => {
            p += 1;
            true
        }
        b'+' => {
            p += 1;
            false
        }
        _ => false,
    };
    if at(buf, p) == b'0'
        && matches!(at(buf, p + 1), b'x' | b'X')
        && at(buf, p + 2).is_ascii_hexdigit()
    {
        p += 2;
    }
    let digits = p;
    let mut v: u64 = 0;
    let mut overflow = false;
    while at(buf, p).is_ascii_hexdigit() {
        let d = (at(buf, p) as char).to_digit(16).unwrap() as u64;
        v = v * 16 + d;
        if v > u32::MAX as u64 {
            overflow = true;
        }
        p += 1;
    }
    if p == digits {
        return (0, start);
    }
    // unsigned long is 64-bit on the Linux host; the C then stores it in an unsigned.
    let v = if overflow { u64::MAX } else { v };
    let v = if neg { v.wrapping_neg() } else { v };
    (v as u32, p)
}

/// atoi: whitespace, a sign, decimal digits.
fn atoi(buf: &[u8], mut p: usize) -> i32 {
    while matches!(at(buf, p), b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        p += 1;
    }
    let neg = match at(buf, p) {
        b'-' => {
            p += 1;
            true
        }
        b'+' => {
            p += 1;
            false
        }
        _ => false,
    };
    let mut v: i64 = 0;
    while at(buf, p).is_ascii_digit() {
        v = (v * 10 + (at(buf, p) - b'0') as i64).min(i64::from(i32::MAX) + 1);
        p += 1;
    }
    (if neg { -v } else { v }) as i32
}

struct Ctx<'o> {
    opts: &'o Options,
    arch: Arch,
    arch_string: Vec<u8>,
    arch_string2: &'static [u8],
    underscore: &'static str,
    dll_name: String,
    source_name: String,
}

impl<'o> Ctx<'o> {
    fn new(opts: &'o Options, spec_path: &str) -> Result<Self, Error> {
        let lower = opts.arch.to_ascii_lowercase();
        let (arch, underscore) = match lower.as_str() {
            "i386" => (Arch::X86, "_"),
            "x86_64" => (Arch::Amd64, ""),
            "ia64" => (Arch::Ia64, ""),
            "arm" => (Arch::Arm, ""),
            "arm64" => (Arch::Arm64, ""),
            "ppc" => (Arch::Ppc, ""),
            _ => (Arch::X86, ""),
        };
        let arch_string2: &[u8] = if matches!(arch, Arch::Amd64 | Arch::Ia64 | Arch::Arm64) {
            b"win64"
        } else {
            b"win32"
        };
        let dll_name = match &opts.dll_name {
            Some(n) => n.clone(),
            None => {
                let base = spec_path
                    .rsplit_once('\\')
                    .or_else(|| spec_path.rsplit_once('/'))
                    .map_or(spec_path, |(_, b)| b);
                let stem = base.split('.').next().unwrap_or("");
                if stem.len() >= 40 - 5 {
                    return Err(Error(format!("name too long: {base}\n")));
                }
                format!("{stem}.dll")
            }
        };
        Ok(Self {
            opts,
            arch,
            arch_string: opts.arch.as_bytes().to_vec(),
            arch_string2,
            underscore,
            dll_name,
            source_name: spec_path.to_string(),
        })
    }

    fn fatal(
        &self,
        src: &[u8],
        line_no: usize,
        line: usize,
        pc: Option<usize>,
        errorlen: usize,
        msg: &str,
    ) -> Error {
        let len = src[line..]
            .iter()
            .position(|&b| b == b'\r' || b == b'\n' || b == 0)
            .unwrap_or(src.len() - line);
        let (pc, errorlen) = match pc {
            Some(p) => (p, errorlen),
            None => ((line + len).saturating_sub(1), 1),
        };
        let errorpos = pc.saturating_sub(line);
        let mut out = format!(
            "ERROR: ({}:{}:{}): {msg}\n",
            self.source_name, line_no, errorpos
        );
        out += &format!("> {}\n", String::from_utf8_lossy(&src[line..line + len]));
        let errorlen = if errorlen == 0 {
            token_length(src, pc)
        } else {
            errorlen
        };
        out += &" ".repeat(errorpos + 2);
        out += &"~".repeat(errorlen);
        out.push('\n');
        Error(out)
    }

    fn parse<'a>(&self, src: &'a [u8], diag: &mut Diagnostics) -> Result<Vec<Export<'a>>, Error> {
        let mut exports = Vec::new();
        let mut number = 0i32;
        let mut line = 0usize;
        let mut line_no = 1usize;
        while at(src, line) != 0 {
            let cur = line;
            let this_line = line_no;
            line = next_line(src, line);
            line_no += 1;
            number += 1;
            let fatal =
                |pc: Option<usize>, n: usize, m: &str| self.fatal(src, this_line, cur, pc, n, m);
            let mut pc = cur;
            let mut flags = 0u32;
            let mut stub_value: Option<Str<'a>> = None;
            let mut version_included = true;
            while at(src, pc) == b' ' || at(src, pc) == b'\t' {
                pc += 1;
            }
            if matches!(at(src, pc), b'\r' | b'\n' | b';' | b'#') {
                continue;
            }
            if at(src, pc) == 0 {
                return Ok(exports);
            }
            let ordinal: i32;
            if at(src, pc) == b'@' {
                ordinal = -1;
            } else if at(src, pc).is_ascii_digit() {
                let mut end = pc;
                let mut v: i64 = 0;
                while at(src, end).is_ascii_digit() {
                    v = (v * 10 + (at(src, end) - b'0') as i64).min(i64::MAX / 16);
                    end += 1;
                }
                if at(src, end) != b' ' && at(src, end) != b'\t' {
                    return Err(fatal(Some(end), 0, "Unexpected character(s) after ordinal"));
                }
                if !(0..=0xFFFE).contains(&v) {
                    return Err(fatal(Some(pc), 0, "Invalid value for ordinal"));
                }
                ordinal = v as i32;
                if !self.opts.implib {
                    flags |= FL_ORDINAL;
                }
            } else {
                return Err(fatal(Some(pc), 0, "Expected '@' or ordinal"));
            }
            pc = next_token(src, pc).ok_or_else(|| fatal(None, 1, "Unexpected end of line"))?;
            let mut cc = if compare_token(src, pc, b"stdcall") {
                Cc::Stdcall
            } else if compare_token(src, pc, b"cdecl") || compare_token(src, pc, b"varargs") {
                Cc::Cdecl
            } else if compare_token(src, pc, b"fastcall") {
                Cc::Fastcall
            } else if compare_token(src, pc, b"thiscall") {
                Cc::Thiscall
            } else if compare_token(src, pc, b"extern") {
                Cc::Extern
            } else if compare_token(src, pc, b"stub") {
                Cc::Stub
            } else {
                return Err(fatal(Some(pc), 0, "Invalid calling convention"));
            };
            let mut pc_opt = next_token(src, pc);
            if pc_opt.is_none() {
                return Err(fatal(None, 1, "Unexpected end of line"));
            }
            let mut included = true;
            // `while (*pc == '-')` with pc possibly NULL after NextToken: the C would crash
            // reading it; every real spec has a name after its options.
            loop {
                let Some(p) = pc_opt else { break };
                pc = p;
                if at(src, pc) != b'-' {
                    break;
                }
                if compare_token(src, pc, b"-arch=") {
                    included = false;
                    pc += 5;
                    loop {
                        pc += 1;
                        let mut negated = false;
                        if at(src, pc) == b'!' {
                            negated = true;
                            pc += 1;
                        }
                        let matched = compare_token(src, pc, &self.arch_string)
                            || compare_token(src, pc, self.arch_string2);
                        if matched != negated {
                            included = true;
                        }
                        while sc(at(src, pc)) > b',' as i8 {
                            pc += 1;
                        }
                        if at(src, pc) != b',' {
                            break;
                        }
                    }
                } else if compare_token(src, pc, b"-i386") {
                    if self.arch != Arch::X86 {
                        included = false;
                    }
                } else if compare_token(src, pc, b"-version=") {
                    let start = pc + 9;
                    version_included = false;
                    pc += 8;
                    loop {
                        pc += 1;
                        if at(src, pc) == b'0' && at(src, pc + 1) == b'x' {
                            pc += 2;
                        }
                        let (version, p) = strtoul16(src, pc);
                        pc = p;
                        let mut endversion = version;
                        if at(src, pc) == b'+' {
                            endversion = 0xFFF;
                            pc += 1;
                        } else if at(src, pc) == b'-' {
                            pc += 1;
                            if at(src, pc) == b'0' && at(src, pc + 1) == b'x' {
                                pc += 2;
                            }
                            let (e, p) = strtoul16(src, pc);
                            endversion = e;
                            pc = p;
                        }
                        if version > endversion {
                            return Err(fatal(
                                Some(start),
                                pc.saturating_sub(start),
                                "Invalid version range",
                            ));
                        }
                        if self.opts.version >= version && self.opts.version <= endversion {
                            version_included = true;
                        }
                        while sc(at(src, pc)) > b',' as i8 {
                            pc += 1;
                        }
                        if at(src, pc) != b',' {
                            break;
                        }
                    }
                } else if compare_token(src, pc, b"-dbg") {
                    if !self.opts.dbg {
                        included = false;
                    }
                } else if compare_token(src, pc, b"-private") {
                    flags |= FL_PRIVATE;
                } else if compare_token(src, pc, b"-noname") {
                    flags |= FL_ORDINAL | FL_NONAME;
                } else if compare_token(src, pc, b"-impsym") {
                    flags |= FL_IMPSYM;
                } else if compare_token(src, pc, b"-ordinal") {
                    flags |= FL_ORDINAL;
                    if self.opts.implib && !self.opts.ms {
                        flags |= FL_NONAME;
                    }
                } else if compare_token(src, pc, b"-stub=") {
                    let v = pc + 6;
                    let mut len = 0;
                    while !matches!(at(src, v + len), 0 | b' ' | b'\t' | b'\r' | b'\n') {
                        len += 1;
                    }
                    if stub_value_expr(&src[v..v + len]).is_none() {
                        return Err(fatal(
                            Some(v),
                            len,
                            "-stub= wants a number, E_NOTIMPL, STATUS_NOT_IMPLEMENTED, FALSE or NULL",
                        ));
                    }
                    flags |= FL_STUB;
                    stub_value = Some(Str {
                        buf: &src[v..],
                        len: len as i64,
                    });
                    pc = v;
                } else if compare_token(src, pc, b"-stub") {
                    flags |= FL_STUB;
                } else if compare_token(src, pc, b"-norelay") {
                    flags |= FL_NORELAY;
                } else if compare_token(src, pc, b"-ret64") {
                    flags |= FL_RET64;
                } else if compare_token(src, pc, b"-register") {
                    flags |= FL_REGISTER;
                } else if compare_token(src, pc, b"-import") {
                } else {
                    let n = token_length(src, pc);
                    let _ = writeln!(
                        diag.stdout,
                        "INFO: {} line {}: Ignored option: '{}'",
                        self.source_name,
                        this_line,
                        String::from_utf8_lossy(&src[pc..pc + n])
                    );
                }
                pc_opt = next_token(src, pc);
            }
            if !included {
                continue;
            }
            let Some(p) = pc_opt else {
                return Err(fatal(None, 1, "Unexpected end of line"));
            };
            pc = p;
            let mut name = Str {
                buf: &src[pc..],
                len: token_length(src, pc) as i64,
            };
            if name.len == 1 && name.at(0) == b'@' {
                flags |= FL_ORDINAL | FL_NONAME;
            }
            let mut stack_bytes = 0i32;
            let mut args: Vec<Arg> = Vec::new();
            pc_opt = next_token(src, pc);
            if pc_opt.is_none() && cc != Cc::Extern && cc != Cc::Stub {
                return Err(fatal(None, 1, "Unexpected end of line"));
            }
            if let (Some(p), true) = (pc_opt, cc != Cc::Extern) {
                pc = p;
                if at(src, pc) != b'(' {
                    return Err(fatal(Some(pc), 0, "Expected '('"));
                }
                pc += 1;
                while at(src, pc) == b' ' || at(src, pc) == b'\t' {
                    pc += 1;
                }
                while sc(at(src, pc)) >= b'0' as i8 {
                    let (bytes, arg) = if compare_token(src, pc, b"long") {
                        (4, Arg::Long)
                    } else if compare_token(src, pc, b"double") {
                        (8, Arg::Dbl)
                    } else if compare_token(src, pc, b"ptr") {
                        (4, Arg::Ptr)
                    } else if compare_token(src, pc, b"str") {
                        (4, Arg::Str)
                    } else if compare_token(src, pc, b"wstr") {
                        (4, Arg::Wstr)
                    } else if compare_token(src, pc, b"int64") {
                        (8, Arg::Int64)
                    } else if compare_token(src, pc, b"int128") {
                        (16, Arg::Int128)
                    } else if compare_token(src, pc, b"float") {
                        (4, Arg::Float)
                    } else {
                        return Err(fatal(Some(pc), 0, "Unrecognized type"));
                    };
                    stack_bytes += bytes;
                    args.push(arg);
                    pc = next_token(src, pc)
                        .ok_or_else(|| fatal(None, 1, "Unexpected end of line"))?;
                }
                if at(src, pc) != b')' {
                    return Err(fatal(Some(pc), 0, "Expected ')'"));
                }
                pc += 1;
                pc_opt = next_token(src, pc);
            }
            if let (Some(v), Cc::Stub) = (stub_value, cc) {
                let off = src.len() - v.buf.len();
                return Err(fatal(
                    Some(off),
                    v.len as usize,
                    "-stub= needs a calling convention and the argument list",
                ));
            }
            if cc == Cc::Stub {
                if !args.is_empty() {
                    cc = Cc::Stdcall;
                    flags |= FL_STUB;
                }
                if name.at(0) != b'?' {
                    if let Some(p) = scan_token(name.buf, b'@') {
                        if (p as i64) < name.len {
                            name.len = p as i64;
                            if name.len < 1 {
                                let off = src.len() - name.buf.len() + p;
                                return Err(fatal(Some(off), 1, "Unexpected @"));
                            }
                            stack_bytes = atoi(name.buf, p + 1);
                            let n = stack_bytes / 4;
                            cc = Cc::Stdcall;
                            flags |= FL_STUB;
                            args = vec![Arg::Long; n.max(0) as usize];
                        }
                    }
                }
            }
            let target = match pc_opt {
                Some(p) => {
                    if let Some(extra) = next_token(src, p) {
                        return Err(fatal(
                            Some(extra),
                            0,
                            "Excess token(s) at end of definition",
                        ));
                    }
                    flags |= FL_NORELAY;
                    Some(Str {
                        buf: &src[p..],
                        len: token_length(src, p) as i64,
                    })
                }
                None => None,
            };
            if flags & FL_ORDINAL != 0 && ordinal == -1 {
                return Err(fatal(pc_opt, 0, "Ordinal export without ordinal"));
            }
            if flags & FL_IMPSYM != 0 && target.is_none() {
                return Err(fatal(pc_opt, 1, "Import symbol without target"));
            }
            if !self.opts.ms {
                let not_private = !self.opts.no_private_warnings && flags & FL_PRIVATE == 0;
                let has_ordinal = flags & FL_ORDINAL != 0;
                if not_private || has_ordinal {
                    let n = bytes_of(name.buf, name.len);
                    if OLE_PRIVATE_EXPORTS.iter().any(|o| *o == n) {
                        let n = String::from_utf8_lossy(n);
                        if not_private {
                            let _ = writeln!(
                                diag.stderr,
                                "WARNING: {} line {}: Exported symbol '{}' should be PRIVATE",
                                self.source_name, this_line, n
                            );
                        }
                        if has_ordinal {
                            let _ = writeln!(
                                diag.stderr,
                                "WARNING: {} line {}: exported symbol '{}' should not be assigned an ordinal",
                                self.source_name, this_line, n
                            );
                        }
                    }
                }
            }
            exports.push(Export {
                name,
                target,
                cc,
                ordinal,
                stack_bytes,
                args,
                flags,
                number,
                version_included,
                stub_value,
            });
        }
        Ok(exports)
    }
}

fn apply_ordinals(exports: &mut [Export]) -> Result<(), Error> {
    let mut used = vec![false; 65536];
    let mut first_ordinal: u16 = 0xFFFF;
    let mut first_index: u16 = 0;
    for (i, e) in exports.iter().enumerate() {
        if e.flags & FL_ORDINAL != 0 && e.version_included {
            let o = e.ordinal as u16 as usize;
            if used[o] {
                return Err(Error(format!(
                    "Found duplicate ordinal: {}\nerror: could not apply ordinals!\n",
                    e.ordinal as u32
                )));
            }
            used[o] = true;
            if (e.ordinal as u16) < first_ordinal {
                first_ordinal = e.ordinal as u16;
                first_index = i as u16;
            }
        }
    }
    if first_ordinal != 0xFFFF && first_ordinal > first_index {
        first_ordinal -= first_index;
    } else {
        first_ordinal = 1;
    }
    let mut j = first_ordinal;
    for e in exports.iter_mut() {
        if e.flags & FL_ORDINAL == 0 && e.version_included {
            while used[j as usize] {
                j = j.wrapping_add(1);
            }
            e.ordinal = j as i32;
            used[j as usize] = true;
        }
    }
    Ok(())
}

struct Out(Vec<u8>);

impl Out {
    fn s(&mut self, s: &str) {
        self.0.extend_from_slice(s.as_bytes());
    }
    fn b(&mut self, b: &[u8]) {
        self.0.extend_from_slice(b);
    }
}

impl Ctx<'_> {
    fn print_name(&self, out: &mut Out, e: &Export, pstr: Str, deco: bool) {
        let ordinal_name;
        let (mut name, mut len): (&[u8], i64) = (pstr.buf, pstr.len);
        if len == 1 && at(name, 0) == b'@' {
            ordinal_name = format!("ordinal{}\0", e.ordinal);
            name = ordinal_name.as_bytes();
            len = ordinal_name.len() as i64 - 1;
        }
        if self.arch != Arch::X86 {
            if let Some(p) = scan_token(name, b'@') {
                if (p as i64) < len && at(name, 0) == b'_' {
                    name = &name[1..];
                    len = p as i64 - 1;
                }
            }
            out.b(bytes_of(name, len));
        } else if deco && matches!(e.cc, Cc::Stdcall | Cc::Fastcall) {
            let is_cpp = at(name, 0) == b'?';
            if let Some(dot) = scan_token(name, b'.') {
                len = dot as i64;
                out.b(bytes_of(name, len));
                out.s(".");
                name = &name[dot + 1..];
                len = e.target.map_or(0, |t| t.len) - len - 1;
            }
            match scan_token(name, b'@') {
                Some(p) if (p as i64) < len => {
                    if !self.opts.ms && !is_cpp && e.cc == Cc::Stdcall {
                        name = &name[1..];
                        len -= 1;
                    }
                    out.b(bytes_of(name, len));
                }
                _ => {
                    if self.opts.ms || e.cc != Cc::Stdcall {
                        out.s(if e.cc == Cc::Fastcall { "@" } else { "_" });
                    }
                    out.b(bytes_of(name, len));
                    out.s(&format!("@{}", e.stack_bytes));
                }
            }
        } else if deco && e.cc == Cc::Cdecl && self.opts.ms {
            out.s("_");
            out.b(bytes_of(name, len));
        } else {
            out.b(bytes_of(name, len));
        }
    }

    fn def_line_ms(&self, out: &mut Out, e: &Export) {
        self.print_name(out, e, e.name, false);
        if self.opts.implib {
            out.s("=_stub_");
            self.print_name(out, e, e.name, false);
        } else if let Some(t) = e.target {
            if e.name.at(0) != b'?' {
                out.s("=");
                if self.arch == Arch::X86
                    && scan_token(e.name.buf, b'@').is_some()
                    && scan_token(t.buf, b'@').is_none()
                    && matches!(e.cc, Cc::Stdcall | Cc::Fastcall)
                {
                    self.print_name(out, e, t, true);
                } else {
                    out.b(&str_of(&t));
                }
            }
        } else if (e.flags & FL_STUB != 0 || e.cc == Cc::Stub) && e.name.at(0) == b'?' {
            out.s(&format!("=stub_function{}", e.number));
        } else if self.opts.tracing
            && e.flags & FL_NORELAY == 0
            && e.cc == Cc::Stdcall
            && e.name.at(0) != b'?'
        {
            out.s("=$relaytrace$");
            out.b(&str_of(&e.name));
        }
    }

    fn def_line_gcc(&self, out: &mut Out, e: &Export) {
        let mut tracing = false;
        self.print_name(out, e, e.name, self.opts.implib);
        if let Some(t) = e.target {
            let external = scan_token(t.buf, b'.').is_some();
            out.s(if e.flags & FL_IMPSYM != 0 { "==" } else { "=" });
            self.print_name(out, e, t, !external);
        } else if (e.flags & FL_STUB != 0 || e.cc == Cc::Stub) && e.name.at(0) == b'?' {
            out.s(&format!("=stub_function{}", e.number));
        } else if self.opts.tracing
            && e.flags & FL_NORELAY == 0
            && e.cc == Cc::Stdcall
            && e.name.at(0) != b'?'
        {
            out.s("=");
            let mut buf = b"$relaytrace$".to_vec();
            buf.extend_from_slice(&str_of(&e.name));
            buf.push(0);
            let t = Str {
                buf: &buf,
                len: e.name.len + 12,
            };
            self.print_name(out, e, t, true);
            tracing = true;
        }
        if self.arch == Arch::X86
            && e.name.at(0) != b'?'
            && matches!(e.cc, Cc::Stdcall | Cc::Fastcall)
        {
            if self.opts.implib {
                if let Some(p) = scan_token(e.name.buf, b'@') {
                    if e.name.len > 1 && (p as i64) < e.name.len {
                        out.s("==");
                        out.b(&str_of(&e.name));
                    }
                }
            } else if e.target.is_none() && !tracing {
                out.s("=");
                self.print_name(out, e, e.name, true);
            }
        }
    }

    fn def_line(&self, out: &mut Out, e: &Export) {
        if self.opts.implib && e.flags & FL_PRIVATE != 0 {
            return;
        }
        if e.flags & FL_IMPSYM != 0 && (!self.opts.implib || self.opts.ms) {
            return;
        }
        if self.opts.ms
            && !self.opts.implib
            && e.cc == Cc::Extern
            && e.target.is_some_and(|t| scan_token(t.buf, b'.').is_some())
        {
            return;
        }
        out.s(" ");
        if self.opts.ms {
            self.def_line_ms(out, e);
        } else {
            self.def_line_gcc(out, e);
        }
        if e.flags & FL_ORDINAL != 0 || !self.opts.implib {
            out.s(&format!(" @{}", e.ordinal));
        }
        if e.flags & FL_NONAME != 0 {
            out.s(" NONAME");
        }
        if e.flags & FL_PRIVATE != 0 {
            out.s(" PRIVATE");
        } else if e.cc == Cc::Extern {
            out.s(" DATA");
        }
        out.s("\n");
    }

    fn stub_line_c(&self, out: &mut Out, e: &Export) {
        let name = str_of(&e.name);
        let dll = &self.dll_name;
        if self.opts.ms && e.cc == Cc::Extern {
            if let Some(t) = e.target {
                if scan_token(t.buf, b'.').is_some() {
                    out.s(&format!(
                        "#pragma comment(linker,\"/export:{}",
                        self.underscore
                    ));
                    out.b(&name);
                    out.s("=");
                    out.b(&str_of(&t));
                    out.s(",DATA\")\n\n");
                    return;
                }
            }
        }
        let mut relay = false;
        if e.cc != Cc::Stub && e.flags & FL_STUB == 0 {
            if !self.opts.tracing
                || e.cc != Cc::Stdcall
                || e.flags & FL_NORELAY != 0
                || e.name.at(0) == b'?'
            {
                return;
            }
            relay = true;
        }
        let mut in_prototype = relay;
        if relay {
            out.s("extern ");
        }
        loop {
            if e.flags & FL_REGISTER != 0 {
                out.s("void ");
            } else if e.flags & FL_RET64 != 0 {
                out.s("__int64 ");
            } else {
                out.s("int ");
            }
            if self.arch == Arch::X86 && e.cc == Cc::Stdcall {
                out.s("__stdcall ");
            }
            if e.name.at(0) == b'?' {
                out.s(&format!("stub_function{}(", e.number));
            } else if !relay || in_prototype {
                out.b(&name);
                out.s("(");
            } else {
                out.s("$relaytrace$");
                out.b(&name);
                out.s("(");
            }
            for (i, a) in e.args.iter().enumerate() {
                if i != 0 {
                    out.s(", ");
                }
                out.s(match a {
                    Arg::Long => "long",
                    Arg::Ptr => "void*",
                    Arg::Str => "char*",
                    Arg::Wstr => "wchar_t*",
                    Arg::Dbl => "double",
                    Arg::Int64 => "__int64",
                    Arg::Int128 => "MyInt128",
                    Arg::Float => "float",
                });
                out.s(&format!(" a{i}"));
            }
            if in_prototype {
                out.s(");\n\n");
                in_prototype = false;
                continue;
            }
            break;
        }
        out.s(")\n{\n");
        if !relay {
            if e.stub_value.is_some_and(|v| v.len != 0) {
                out.s("\tstatic int logged;\n\tif (!logged && (logged = 1))\n\t");
            }
            out.s(&format!("\tDbgPrint(\"WARNING: calling stub {dll}!"));
            out.b(&name);
            out.s("(");
        } else {
            if e.flags & FL_REGISTER != 0 {
            } else if e.flags & FL_RET64 != 0 {
                out.s("\t__int64 retval;\n");
            } else {
                out.s("\tint retval;\n");
            }
            out.s(&format!("\tif (TRACE_ON(relay))\n\t\tDPRINTF(\"{dll}: "));
            out.b(&name);
            out.s("(");
        }
        for (i, a) in e.args.iter().enumerate() {
            if i != 0 {
                out.s(",");
            }
            out.s(match a {
                Arg::Long => "0x%lx",
                Arg::Ptr => "0x%p",
                Arg::Str => "'%s'",
                Arg::Wstr => "'%ws'",
                Arg::Dbl => "%f",
                Arg::Int64 => "0x%\"PRIx64\"",
                Arg::Int128 => "0x%\"PRIx64\"-0x%\"PRIx64\"",
                Arg::Float => "%f",
            });
        }
        out.s(")\\n\"");
        for (i, a) in e.args.iter().enumerate() {
            out.s(", ");
            match a {
                Arg::Int128 => out.s(&format!("a{i}.lower, a{i}.upper")),
                _ => out.s(&format!("a{i}")),
            }
        }
        out.s(");\n");
        if e.cc == Cc::Stub {
            out.s(&format!(
                "\t__wine_spec_unimplemented_stub(\"{dll}\", __FUNCTION__);\n"
            ));
        } else if relay {
            if e.flags & FL_REGISTER != 0 {
                out.s("\t");
            } else {
                out.s("\tretval = ");
            }
            out.b(&name);
            out.s("(");
            for i in 0..e.args.len() {
                if i != 0 {
                    out.s(", ");
                }
                out.s(&format!("a{i}"));
            }
            out.s(");\n");
        }
        let stub_value = e.stub_value.filter(|v| v.len != 0);
        if let (false, Some(v), true) = (relay, stub_value, e.flags & FL_REGISTER == 0) {
            let expr = stub_value_expr(bytes_of(v.buf, v.len)).unwrap_or_default();
            let ty = if e.flags & FL_RET64 != 0 {
                "__int64"
            } else {
                "int"
            };
            out.s(&format!("\treturn ({ty}){expr};\n}}\n\n"));
        } else if !relay {
            out.s("\treturn 0;\n}\n\n");
        } else if e.flags & FL_REGISTER == 0 {
            let fmt = if e.flags & FL_RET64 != 0 {
                "0x%\"PRIx64\""
            } else {
                "0x%lx"
            };
            out.s(&format!("\tif (TRACE_ON(relay))\n\t\tDPRINTF(\"{dll}: "));
            out.b(&name);
            out.s(&format!(": retval = {fmt}\\n\", retval);\n"));
            out.s("\treturn retval;\n}\n\n");
        }
    }

    fn rust_bytes(out: &mut Out, b: &[u8]) {
        for &c in b {
            if c == b'"' || c == b'\\' {
                out.0.push(b'\\');
            }
            out.0.push(c);
        }
    }

    fn stub_line_rs(&self, out: &mut Out, e: &Export) {
        if e.cc != Cc::Stub && e.flags & FL_STUB == 0 {
            return;
        }
        let name = str_of(&e.name);
        let dll = &self.dll_name;
        let ret = if e.flags & FL_REGISTER != 0 {
            ""
        } else if e.flags & FL_RET64 != 0 {
            " -> i64"
        } else {
            " -> i32"
        };
        out.s("#[export_name = \"");
        if e.name.at(0) == b'?' {
            out.s(&format!("stub_function{}", e.number));
        } else {
            Self::rust_bytes(out, &name);
        }
        let abi = if self.arch == Arch::X86 && e.cc == Cc::Stdcall {
            "stdcall"
        } else {
            "C"
        };
        out.s(&format!(
            "\"]\npub unsafe extern \"{abi}\" fn stub_{}(",
            e.number
        ));
        for (i, a) in e.args.iter().enumerate() {
            if i != 0 {
                out.s(", ");
            }
            out.s(&format!("a{i}: "));
            out.s(match a {
                Arg::Long => "i32",
                Arg::Ptr => "*mut u8",
                Arg::Str => "*const u8",
                Arg::Wstr => "*const u16",
                Arg::Dbl => "f64",
                Arg::Int64 => "i64",
                Arg::Int128 => "MyInt128",
                Arg::Float => "f32",
            });
        }
        out.s(&format!("){ret} {{\n"));
        let logged = e.stub_value.is_some_and(|v| v.len != 0);
        if logged {
            out.s("    static LOGGED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);\n    if !LOGGED.swap(true, core::sync::atomic::Ordering::Relaxed) {\n    ");
        }
        out.s(&format!("    DbgPrint(b\"WARNING: calling stub {dll}!"));
        Self::rust_bytes(out, &name);
        out.s("(");
        let x86 = self.arch == Arch::X86;
        for (i, a) in e.args.iter().enumerate() {
            if i != 0 {
                out.s(",");
            }
            out.s(match a {
                Arg::Long => "0x%lx",
                Arg::Ptr => "0x%p",
                Arg::Str => "'%s'",
                Arg::Wstr => "'%ws'",
                Arg::Dbl => "%f",
                Arg::Int64 => "0x%I64x",
                Arg::Int128 => "0x%I64x-0x%I64x",
                Arg::Float if x86 => "<f32 0x%x>",
                Arg::Float => "%f",
            });
        }
        out.s(")\\n\\0\".as_ptr()");
        for (i, a) in e.args.iter().enumerate() {
            match a {
                Arg::Int128 => out.s(&format!(", a{i}.lower, a{i}.upper")),
                Arg::Float if x86 => out.s(&format!(", a{i}.to_bits()")),
                Arg::Float => out.s(&format!(", a{i} as f64")),
                _ => out.s(&format!(", a{i}")),
            }
        }
        out.s(");\n");
        if logged {
            out.s("    }\n");
        }
        if e.cc == Cc::Stub {
            out.s(&format!("    unimplemented(b\"{dll}\\0\", b\""));
            if e.name.at(0) == b'?' {
                out.s(&format!("stub_function{}", e.number));
            } else {
                Self::rust_bytes(out, &name);
            }
            out.s("\\0\");\n");
        }
        match e.stub_value.filter(|v| v.len != 0) {
            Some(v) if e.flags & FL_REGISTER == 0 => {
                let expr = stub_value_expr(bytes_of(v.buf, v.len)).unwrap_or_default();
                if expr.starts_with('-') {
                    out.s(&format!("    {expr}\n"));
                } else {
                    let ty = if e.flags & FL_RET64 != 0 {
                        "i64"
                    } else {
                        "i32"
                    };
                    out.s(&format!("    {expr}u64 as {ty}\n"));
                }
            }
            _ if e.flags & FL_REGISTER == 0 => out.s("    0\n"),
            _ => {}
        }
        out.s("}\n\n");
    }

    fn asm_header(&self, out: &mut Out) {
        out.s("; File generated automatically, do not edit!\n\n");
        match self.arch {
            Arch::X86 => out.s(".586\n.model flat\n.code\n"),
            Arch::Amd64 => out.s(".code\n"),
            Arch::Arm | Arch::Arm64 => out.s("    AREA |.text|,ALIGN=2,CODE,READONLY\n\n"),
            _ => {}
        }
    }

    fn asm_stub_line(&self, out: &mut Out, e: &Export) -> Result<(), Error> {
        let name = str_of(&e.name);
        let n = String::from_utf8_lossy(&name);
        let label = if e.name.len == 1 && e.name.at(0) == b'@' {
            format!("{}_stub_ordinal{}", self.underscore, e.ordinal)
        } else if self.arch != Arch::X86 {
            match scan_token(e.name.buf, b'@') {
                Some(p) if (p as i64) < e.name.len && e.name.at(0) == b'_' => {
                    format!(
                        "_stub_{}",
                        String::from_utf8_lossy(bytes_of(&e.name.buf[1..], p as i64 - 1))
                    )
                }
                _ => format!("_stub_{n}"),
            }
        } else {
            match e.cc {
                Cc::Stdcall => format!("__stub_{n}@{}", e.stack_bytes),
                Cc::Fastcall => format!("@_stub_{n}@{}", e.stack_bytes),
                _ => format!("__stub_{n}"),
            }
        };
        if matches!(self.arch, Arch::Arm | Arch::Arm64) {
            out.s(&format!("\tEXPORT |{label}| [FUNC]\n|{label}|\n"));
        } else {
            out.s(&format!("PUBLIC {label}\n{label}: nop\n"));
        }
        Ok(())
    }

    fn print_name_or_imp(&self, out: &mut Out, e: &Export, s: Str, imp: bool) {
        if imp {
            out.s("__imp_");
        }
        self.print_name(out, e, s, true);
    }

    fn implib_asm_line(&self, out: &mut Out, e: &Export) {
        if e.flags & FL_IMPSYM == 0 {
            return;
        }
        let t = e.target.expect("impsym has a target");
        for imp in [false, true] {
            if matches!(self.arch, Arch::Arm | Arch::Arm64) {
                out.s("    IMPORT ");
                self.print_name_or_imp(out, e, e.name, imp);
                out.s(", WEAK ");
                self.print_name_or_imp(out, e, t, imp);
                out.s("\n");
            } else {
                out.s("    EXTERN ");
                self.print_name_or_imp(out, e, t, imp);
                out.s(":PROC\n    ALIAS <");
                self.print_name_or_imp(out, e, e.name, imp);
                out.s("> = <");
                self.print_name_or_imp(out, e, t, imp);
                out.s(">\n");
            }
        }
    }
}

/// Which outputs to produce. `stubs_rust` picks the Rust form (the C picks it by a `.rs`
/// suffix on `-s=`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Wanted {
    pub def: bool,
    pub stubs: bool,
    pub stubs_rust: bool,
    pub lib_stub: bool,
    pub implib_alias: bool,
}

/// Everything spec2def writes, as bytes.
#[derive(Default, Debug)]
pub struct Output {
    pub def: Option<Vec<u8>>,
    pub stubs: Option<Vec<u8>>,
    pub lib_stub: Option<Vec<u8>>,
    pub implib_alias: Option<Vec<u8>>,
    pub diagnostics: Diagnostics,
}

/// Run spec2def on `source` (the spec file's bytes); `spec_path` names it in messages and,
/// without `-n=`, gives the DLL name.
pub fn generate(
    source: &[u8],
    spec_path: &str,
    opts: &Options,
    want: Wanted,
) -> Result<Output, Error> {
    if want.stubs_rust && opts.tracing {
        return Err(Error(
            "error: --with-tracing has no Rust stub form\n".into(),
        ));
    }
    let ctx = Ctx::new(opts, spec_path)?;
    // The C reads into a buffer of the file's size + 1 and NUL-terminates it: a NUL inside
    // the file ends the source there.
    let mut src = source.to_vec();
    src.push(0);
    let mut out = Output::default();
    let mut exports = ctx.parse(&src, &mut out.diagnostics)?;
    apply_ordinals(&mut exports)?;
    let included = || exports.iter().filter(|e| e.version_included);
    if want.def {
        let mut o = Out(Vec::new());
        o.s(&format!(
            "; File generated automatically, do not edit!\n\nNAME {}\n\nEXPORTS\n",
            ctx.dll_name
        ));
        for e in included() {
            ctx.def_line(&mut o, e);
        }
        out.def = Some(o.0);
    }
    if want.stubs {
        let mut o = Out(Vec::new());
        if want.stubs_rust {
            o.s(RUST_STUB_HEADER);
        } else {
            o.s("/* This file is autogenerated, do not edit. */\n\n#include <stubs.h>\n");
            if opts.tracing {
                o.s("#include <wine/debug.h>\n#include <inttypes.h>\nWINE_DECLARE_DEBUG_CHANNEL(relay);\n");
            }
            o.s("\n");
        }
        for e in included() {
            if want.stubs_rust {
                ctx.stub_line_rs(&mut o, e);
            } else {
                ctx.stub_line_c(&mut o, e);
            }
        }
        out.stubs = Some(o.0);
    }
    if want.lib_stub {
        let mut o = Out(Vec::new());
        ctx.asm_header(&mut o);
        for e in included() {
            ctx.asm_stub_line(&mut o, e)?;
        }
        o.s("\n    END\n");
        out.lib_stub = Some(o.0);
    }
    if want.implib_alias {
        let mut o = Out(Vec::new());
        ctx.asm_header(&mut o);
        for e in included() {
            ctx.implib_asm_line(&mut o, e);
        }
        o.s("\n    END\n");
        out.implib_alias = Some(o.0);
    }
    Ok(out)
}

const RUST_STUB_HEADER: &str = "// This file is autogenerated by spec2def, do not edit.\n\
#![no_std]\n\
#![allow(dead_code, unused_variables, non_snake_case)]\n\
\n\
#[repr(C)]\n\
pub struct MyInt128 { pub lower: i64, pub upper: i64 }\n\
\n\
#[repr(C)]\n\
struct ExceptionRecord {\n\
\x20   code: u32,\n\
\x20   flags: u32,\n\
\x20   record: *mut ExceptionRecord,\n\
\x20   address: *mut u8,\n\
\x20   parameters: u32,\n\
\x20   information: [usize; 15],\n\
}\n\
\n\
extern \"C\" {\n\
\x20   fn DbgPrint(format: *const u8, ...) -> u32;\n\
}\n\
extern \"system\" {\n\
\x20   fn RtlRaiseException(record: *mut ExceptionRecord);\n\
}\n\
\n\
// stubs.h's __wine_spec_unimplemented_stub: EXCEPTION_WINE_STUB, noncontinuable,\n\
// with the module and function names as its two parameters.\n\
unsafe fn unimplemented(module: &[u8], function: &[u8]) {\n\
\x20   let mut record = ExceptionRecord {\n\
\x20       code: 0x80000100,\n\
\x20       flags: 0x01,\n\
\x20       record: core::ptr::null_mut(),\n\
\x20       address: core::ptr::null_mut(),\n\
\x20       parameters: 2,\n\
\x20       information: [0; 15],\n\
\x20   };\n\
\x20   record.information[0] = module.as_ptr() as usize;\n\
\x20   record.information[1] = function.as_ptr() as usize;\n\
\x20   RtlRaiseException(&mut record);\n\
}\n\n";

#[cfg(test)]
mod tests {
    use super::*;

    fn def(spec: &str, arch: &str, implib: bool) -> String {
        let opts = Options {
            dll_name: Some("x.dll".into()),
            arch: arch.into(),
            implib,
            ..Default::default()
        };
        let out = generate(
            spec.as_bytes(),
            "x.spec",
            &opts,
            Wanted {
                def: true,
                ..Default::default()
            },
        )
        .unwrap();
        String::from_utf8(out.def.unwrap()).unwrap()
    }

    #[test]
    fn a_high_byte_is_a_separator_as_on_signed_char() {
        assert!(is_separator(0x80));
        assert!(is_separator(b','));
        assert!(!is_separator(b'$'));
        assert!(is_separator(b'='));
        assert!(!is_separator(b'?'));
    }

    #[test]
    fn stdcall_exports_get_decorated_forwarders_on_i386_only() {
        let spec = "@ stdcall Foo(long ptr)\n";
        assert_eq!(def(spec, "i386", false), "; File generated automatically, do not edit!\n\nNAME x.dll\n\nEXPORTS\n Foo=Foo@8 @1\n");
        assert_eq!(
            def(spec, "x86_64", false),
            "; File generated automatically, do not edit!\n\nNAME x.dll\n\nEXPORTS\n Foo @1\n"
        );
        assert!(def(spec, "i386", true).ends_with(" Foo@8\n"));
    }

    #[test]
    fn ordinals_fill_around_fixed_ones() {
        let d = def("@ cdecl a()\n5 cdecl b()\n@ cdecl c()\n", "x86_64", false);
        assert!(d.contains(" a @4\n b @5\n c @6\n"), "{d}");
    }

    #[test]
    fn a_bad_line_is_an_error_naming_its_place() {
        let opts = Options::default();
        let e = generate(
            b"@ bogus Foo()\n",
            "x.spec",
            &opts,
            Wanted {
                def: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(
            e.0.starts_with("ERROR: (x.spec:1:2): Invalid calling convention"),
            "{}",
            e.0
        );
    }
}
