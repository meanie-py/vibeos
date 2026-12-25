//! The Rust parser against Wine's bison/flex C, on the host.
//!
//! The C oracle is built from the real `asmshader.y` / `asmshader.l` (system bison and flex)
//! with `tests/c/runner.c`, a mock backend that prints every backend call; [`Trace`] prints
//! the same lines from the Rust side. The inputs are every shader string in Wine's
//! `asm.c` tests, followed by deterministic mutations of them: malformed shader text is
//! untrusted input, so the error paths count as much as the happy path. An input where the
//! Rust parser reports one of its declared divergences (crate docs, D1-D4) is counted, not
//! compared.
//!
//! Skips (and says so) when bison, flex or cc is missing; `ASMSHADER_DIFF_ITERS` sets the
//! number of mutations (default 20000).
use asmshader_rust::{
    parse, Arg, Backend, Cmp, Divergence, Op, Reg, SampType, SrcRegs, Status, Usage, Ver,
};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REG_TYPES: [&str; 18] = [
    "TEMP",
    "INPUT",
    "CONST",
    "ADDR",
    "TEXTURE",
    "RASTOUT",
    "ATTROUT",
    "TEXCRDOUT",
    "OUTPUT",
    "CONSTINT",
    "COLOROUT",
    "DEPTHOUT",
    "SAMPLER",
    "CONSTBOOL",
    "LOOP",
    "MISCTYPE",
    "LABEL",
    "PREDICATE",
];
const SRCMODS: [&str; 14] = [
    "NONE", "NEG", "BIAS", "BIASNEG", "SIGN", "SIGNNEG", "COMP", "X2", "X2NEG", "DZ", "DW", "ABS",
    "ABSNEG", "NOT",
];

extern "C" {
    fn atoi(s: *const std::ffi::c_char) -> i32;
    fn atof(s: *const std::ffi::c_char) -> f64;
}

fn nul(b: &[u8]) -> Vec<u8> {
    let mut v = b.to_vec();
    v.push(0);
    v
}

/// The Rust twin of runner.c's mock backend.
#[derive(Default)]
struct Trace {
    out: String,
    line: u32,
    status: u32,
    pixel: bool,
    major: u32,
    diverged: Vec<Divergence>,
}

fn print_reg(o: &mut String, r: &Reg) {
    write!(o, " {}:{}", REG_TYPES[r.ty as usize], r.regnum).unwrap();
    if let Some(rel) = r.rel {
        write!(
            o,
            "[{}:{}.{:x}]",
            REG_TYPES[rel.ty as usize], rel.regnum, rel.swizzle
        )
        .unwrap();
    }
    write!(o, "/{}/{:x}", SRCMODS[r.srcmod as usize], r.mask).unwrap();
}

/// C's `%g`.
fn fmt_g(v: f64) -> String {
    if v == 0.0 {
        return if v.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    if !v.is_finite() {
        return if v.is_nan() {
            "nan".into()
        } else if v < 0.0 {
            "-inf".into()
        } else {
            "inf".into()
        };
    }
    let e = format!("{:.5e}", v);
    let (mant, exp) = e.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let strip = |s: &str| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if !(-4..6).contains(&exp) {
        format!(
            "{}e{}{:02}",
            strip(mant),
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    } else {
        strip(&format!("{:.*}", (5 - exp) as usize, v))
    }
}

fn printf(fmt: &[u8], args: &[Arg]) -> String {
    let fmt = &fmt[..fmt.iter().position(|&c| c == 0).unwrap_or(fmt.len())];
    let (mut o, mut i, mut a) = (String::new(), 0, args.iter());
    while i < fmt.len() {
        if fmt[i] == b'%' {
            i += 1;
            match (fmt[i], a.next().expect("too few args")) {
                (b'u', Arg::U(u)) => write!(o, "{u}").unwrap(),
                (b'f', Arg::F(f)) => write!(o, "{f:.6}").unwrap(),
                (b'g', Arg::F(f)) => o.push_str(&fmt_g(*f)),
                (b's', Arg::S(s)) => {
                    let s = &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())];
                    o.push_str(&String::from_utf8_lossy(s));
                }
                (b's', Arg::SrcModName(m)) => o.push_str(SRCMODS[*m as usize]),
                (c, arg) => panic!("format %{} with {arg:?}", c as char),
            }
        } else {
            o.push(fmt[i] as char);
        }
        i += 1;
    }
    o
}

impl Backend for Trace {
    fn atoi(&mut self, digits: &[u8]) -> i32 {
        unsafe { atoi(nul(digits).as_ptr().cast()) }
    }
    fn atof(&mut self, text: &[u8]) -> f64 {
        unsafe { atof(nul(text).as_ptr().cast()) }
    }
    fn newline(&mut self) {
        self.line += 1;
    }
    fn line(&self) -> u32 {
        self.line
    }
    fn status(&mut self, s: Status) {
        match s {
            Status::Err => self.status = 2,
            Status::Warn if self.status == 0 => self.status = 1,
            Status::Warn => {}
        }
    }
    fn message(&mut self, fmt: &'static [u8], args: &[Arg]) {
        let m = printf(fmt, args);
        self.out.push_str("msg ");
        self.out.push_str(&m);
    }
    fn shader_kind(&self) -> (bool, u32) {
        (self.pixel, self.major)
    }
    fn create(&mut self, v: Ver) {
        let (name, pixel, major) = match v {
            Ver::Vs10 => ("vs10", false, 1),
            Ver::Vs11 => ("vs11", false, 1),
            Ver::Vs20 => ("vs20", false, 2),
            Ver::Vs2x => ("vs2x", false, 2),
            Ver::Vs30 => ("vs30", false, 3),
            Ver::Ps10 => ("ps10", true, 1),
            Ver::Ps11 => ("ps11", true, 1),
            Ver::Ps12 => ("ps12", true, 1),
            Ver::Ps13 => ("ps13", true, 1),
            Ver::Ps14 => ("ps14", true, 1),
            Ver::Ps20 => ("ps20", true, 2),
            Ver::Ps2x => ("ps2x", true, 2),
            Ver::Ps30 => ("ps30", true, 3),
        };
        (self.pixel, self.major) = (pixel, major);
        writeln!(self.out, "create {name}").unwrap();
    }
    fn end(&mut self) {
        self.out.push_str("end\n");
    }
    fn coissue(&mut self) {
        self.out.push_str("coissue\n");
    }
    fn predicate(&mut self, p: &Reg) {
        self.out.push_str("predicate");
        print_reg(&mut self.out, p);
        self.out.push('\n');
    }
    fn instr(
        &mut self,
        op: Op,
        modifier: u32,
        shift: u32,
        comp: Option<Cmp>,
        dst: Option<&Reg>,
        srcs: Option<&SrcRegs>,
        expected: i32,
    ) {
        let o = &mut self.out;
        write!(
            o,
            "instr {} {} {} {}",
            op as u32,
            modifier,
            shift,
            comp.map_or(0, |c| c as u32)
        )
        .unwrap();
        match dst {
            Some(d) => print_reg(o, d),
            None => o.push_str(" -"),
        }
        match srcs {
            Some(s) => {
                write!(o, " n={}", s.count).unwrap();
                for r in &s.reg[..s.count] {
                    print_reg(o, r);
                }
            }
            None => o.push_str(" n=-"),
        }
        writeln!(o, " exp={expected}").unwrap();
    }
    fn dcl_input(&mut self, usage: Option<(Usage, u32)>, modifier: u32, reg: &Reg) {
        let (u, n) = usage.map_or((0, 0), |(u, n)| (u as u32, n));
        write!(self.out, "dcl_input {u} {n} {modifier}").unwrap();
        print_reg(&mut self.out, reg);
        self.out.push('\n');
    }
    fn dcl_output(&mut self, usage: Usage, num: u32, reg: &Reg) {
        write!(self.out, "dcl_output {} {num}", usage as u32).unwrap();
        print_reg(&mut self.out, reg);
        self.out.push('\n');
    }
    fn dcl_sampler(&mut self, t: Option<SampType>, modifier: u32, regnum: u32, line: u32) {
        let t = t.map_or(0, |t| t as u32);
        writeln!(self.out, "dcl_sampler {t} {modifier} {regnum} {line}").unwrap();
    }
    fn const_f(&mut self, reg: u32, x: f32, y: f32, z: f32, w: f32) {
        writeln!(
            self.out,
            "constF {reg} {:08x} {:08x} {:08x} {:08x}",
            x.to_bits(),
            y.to_bits(),
            z.to_bits(),
            w.to_bits()
        )
        .unwrap();
    }
    fn const_i(&mut self, reg: u32, x: i32, y: i32, z: i32, w: i32) {
        writeln!(self.out, "constI {reg} {x} {y} {z} {w}").unwrap();
    }
    fn const_b(&mut self, reg: u32, x: bool) {
        writeln!(self.out, "constB {reg} {}", x as i32).unwrap();
    }
    fn divergence(&mut self, d: Divergence) {
        self.diverged.push(d);
    }
}

fn rust_trace(src: &[u8]) -> (String, Vec<Divergence>) {
    // SlAssembleShader hands flex a C string: the text ends at its first NUL.
    let src = &src[..src.iter().position(|&c| c == 0).unwrap_or(src.len())];
    let mut t = Trace {
        line: 1,
        ..Trace::default()
    };
    parse(src, &mut t);
    writeln!(t.out, "status {}", t.status).unwrap();
    (t.out, t.diverged)
}

/// Read when the test runs: the artifact store refuses the crate if any of its files, tests
/// too, reads an undeclared variable at compile time.
fn manifest_dir() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR").unwrap().into()
}

fn repo_root() -> PathBuf {
    let mut p = manifest_dir();
    while !p
        .join("dll/directx/wine/d3dcompiler_43/asmshader.y")
        .exists()
    {
        assert!(p.pop(), "no repo root above the crate");
    }
    p
}

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn run(cmd: &mut Command) {
    let out = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(
        out.status.success(),
        "{cmd:?}:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The enums and register constants the grammar uses, cut from the real header so the
/// host build cannot drift from it.
fn extract_enums(header: &str) -> String {
    let mut o =
        String::from("/* generated by tests/differential.rs from d3dcompiler_private.h */\n");
    for name in [
        "shader_type",
        "parse_status",
        "bwriter_comparison_type",
        "bwritershader_instruction_opcode_type",
        "bwritershader_param_register_type",
        "bwritervs_rastout_offsets",
        "bwritershader_param_dstmod_type",
        "bwritersampler_texture_type",
        "bwritershader_param_srcmod_type",
        "bwriterdeclusage",
    ] {
        let start = header
            .find(&format!("enum {name}\n"))
            .unwrap_or_else(|| panic!("enum {name} not in the header"));
        let end = start + header[start..].find("};").unwrap() + 2;
        o.push_str(&header[start..end]);
        o.push('\n');
    }
    for l in header.lines() {
        let t = l.trim_start();
        if t.starts_with("#define BWRITERSP_WRITEMASK_")
            || t.starts_with("#define BWRITERVS_X_")
            || t.starts_with("#define BWRITERVS_Y_")
            || t.starts_with("#define BWRITERVS_Z_")
            || t.starts_with("#define BWRITERVS_W_")
            || t.starts_with("#define BWRITERVS_NOSWIZZLE")
            || t.starts_with("#define BWRITERVS_SWIZZLE_SHIFT")
        {
            o.push_str(l);
            o.push('\n');
        }
    }
    o
}

fn build_oracle(root: &Path, dir: &Path) -> PathBuf {
    let wine = root.join("dll/directx/wine/d3dcompiler_43");
    let here = manifest_dir().join("tests/c");
    std::fs::create_dir_all(dir).unwrap();
    let header = std::fs::read_to_string(wine.join("d3dcompiler_private.h")).unwrap();
    std::fs::write(dir.join("bwriter_enums.h"), extract_enums(&header)).unwrap();
    run(Command::new("bison")
        .arg("-d")
        .arg("-o")
        .arg(dir.join("asmshader.tab.c"))
        .arg(wine.join("asmshader.y")));
    run(Command::new("flex")
        .arg("-o")
        .arg(dir.join("asmshader.yy.c"))
        .arg(wine.join("asmshader.l")));
    let exe = dir.join("asmshader-oracle");
    run(Command::new("cc")
        .args(["-O1", "-w", "-o"])
        .arg(&exe)
        .arg("-I")
        .arg(dir)
        .arg("-I")
        .arg(&here)
        .arg(here.join("runner.c"))
        .arg(dir.join("asmshader.tab.c"))
        .arg(dir.join("asmshader.yy.c")));
    exe
}

/// Every string-literal group in a C file (adjacent literals concatenated).
fn c_strings(c: &[u8]) -> Vec<Vec<u8>> {
    let (mut out, mut cur, mut in_group, mut i) = (Vec::new(), Vec::new(), false, 0);
    while i < c.len() {
        match c[i] {
            b'"' => {
                i += 1;
                while c[i] != b'"' {
                    if c[i] == b'\\' {
                        i += 1;
                        cur.push(match c[i] {
                            b'n' => b'\n',
                            b'r' => b'\r',
                            b't' => b'\t',
                            b'0' => 0,
                            o => o,
                        });
                    } else {
                        cur.push(c[i]);
                    }
                    i += 1;
                }
                in_group = true;
            }
            b' ' | b'\t' | b'\n' | b'\r' => {}
            b'/' if c.get(i + 1) == Some(&b'*') => {
                i += 2;
                while !(c[i] == b'*' && c[i + 1] == b'/') {
                    i += 1;
                }
                i += 1;
            }
            b'\'' => {
                // a char literal: skip it whole so a '"' inside is not a string
                i += if c[i + 1] == b'\\' { 3 } else { 2 };
            }
            _ => {
                if in_group {
                    out.push(std::mem::take(&mut cur));
                    in_group = false;
                }
            }
        }
        i += 1;
    }
    out
}

struct Oracle {
    child: std::process::Child,
    out: BufReader<std::process::ChildStdout>,
}

impl Oracle {
    fn trace(&mut self, src: &[u8]) -> String {
        let src = &src[..src.iter().position(|&c| c == 0).unwrap_or(src.len())];
        let stdin = self.child.stdin.as_mut().unwrap();
        write!(stdin, "{}\n", src.len()).unwrap();
        stdin.write_all(src).unwrap();
        stdin.flush().unwrap();
        let mut t = Vec::new();
        loop {
            let mut line = Vec::new();
            let n = self.out.read_until(b'\n', &mut line).unwrap();
            assert!(
                n > 0,
                "the oracle died on {:?}",
                String::from_utf8_lossy(src)
            );
            if line == b"\x1e\n" {
                break;
            }
            t.extend_from_slice(&line);
        }
        String::from_utf8_lossy(&t).into_owned()
    }
}

/// xorshift64*: deterministic, so a failure reproduces from its iteration number.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Fragments a mutation splices in: every token class of the `.l` and its near misses.
const FRAGMENTS: &[&str] = &[
    "r0",
    "r12",
    "c",
    "c255",
    "i0",
    "b3",
    "t0",
    "s0",
    "o",
    "oT",
    "oT1",
    "oPos",
    "oFog",
    "oPts",
    "oD0",
    "oD2",
    "oC0",
    "oDepth",
    "v0",
    "v",
    "vPos",
    "vFace",
    "a0",
    "aL",
    "p0",
    "l0",
    "l",
    ".",
    ".x",
    ".xyzw",
    ".xzy",
    ".rgba",
    ".xxxxx",
    ".wzyx",
    ",",
    "-",
    "(",
    ")",
    "[",
    "]",
    "+",
    "!",
    "_x2",
    "_x4",
    "_d8",
    "_sat",
    "_pp",
    "_centroid",
    "_gt",
    "_ne",
    "_bias",
    "_bx2",
    "_dz",
    "_dw",
    "_abs",
    "_position",
    "_texcoord7",
    "_color1",
    "_1d",
    "_2d",
    "_cube",
    "_volume",
    "1",
    "1.",
    "1.0",
    ".5",
    "1f",
    "1e5",
    "2",
    "0",
    "-1",
    "4294967296",
    "1e40",
    "3.5",
    "true",
    "false",
    "\n",
    "\r\n",
    "\r",
    " ",
    "\t",
    "//c\n",
    "; c\n",
    "#line 3\n",
    "#",
    "\x01",
    "@",
    "\u{e9}",
    "mov",
    "add",
    "dcl",
    "def",
    "defi",
    "defb",
    "texld",
    "texkill",
    "tex",
    "texcoord",
    "setp",
    "if",
    "break",
    "rep",
    "loop",
    "call",
    "nop",
    "phase",
    "dcl_2d",
    "ps.2.0",
    "vs_3_0",
    "ps_1_4",
    "vs.1.1",
    "[a0.x]",
    "[aL+2]",
    "[1+a0.x+2]",
    "[-3]",
    "c[a0.x]",
    "1 - r0",
    "-r0_bx2",
    "(!p0.x)",
    "texldd",
    "sincos",
    "m3x3",
];

/// Every instruction keyword of the `.l`: Wine's asm.c never uses most of them.
const KEYWORDS: &[&str] = &[
    "add",
    "nop",
    "mov",
    "sub",
    "mad",
    "mul",
    "rcp",
    "rsq",
    "dp3",
    "dp4",
    "min",
    "max",
    "slt",
    "sge",
    "abs",
    "exp",
    "log",
    "expp",
    "logp",
    "dst",
    "lrp",
    "frc",
    "pow",
    "crs",
    "sgn",
    "nrm",
    "sincos",
    "m4x4",
    "m4x3",
    "m3x4",
    "m3x3",
    "m3x2",
    "dcl",
    "def",
    "defb",
    "defi",
    "rep",
    "endrep",
    "if",
    "else",
    "endif",
    "break",
    "breakp",
    "call",
    "callnz",
    "loop",
    "ret",
    "endloop",
    "label",
    "setp",
    "texldl",
    "lit",
    "mova",
    "cnd",
    "cmp",
    "dp2add",
    "texcoord",
    "texcrd",
    "texkill",
    "tex",
    "texld",
    "texbem",
    "texbeml",
    "texreg2ar",
    "texreg2gb",
    "texreg2rgb",
    "texm3x2pad",
    "texm3x2tex",
    "texm3x3pad",
    "texm3x3spec",
    "texm3x3vspec",
    "texm3x3tex",
    "texdp3tex",
    "texm3x2depth",
    "texdp3",
    "texm3x3",
    "texdepth",
    "bem",
    "dsx",
    "dsy",
    "texldp",
    "texldb",
    "texldd",
    "phase",
];

/// Shaders that reach every grammar rule at least once: each keyword with 0-5 operands and
/// with modifiers, and each `dcl`/`def`/flow-control form, under a vertex and a pixel version
/// of every major.
fn synthetic() -> Vec<Vec<u8>> {
    let operands = ["r0", "r1", "c2", "v3", "t1", "r5"];
    let forms = [
        "dcl_position v0",
        "dcl_texcoord3 v1.xy",
        "dcl_color o2.xyz",
        "dcl_psize o3",
        "dcl_centroid v2",
        "dcl_pp t0.xy",
        "dcl_x2 v0",
        "dcl_texcoord_x4 v0",
        "dcl_2d s0",
        "dcl_cube_pp s1",
        "dcl_volume_x2 s2",
        "dcl_1d v0",
        "dcl_2d o1",
        "dcl s3",
        "dcl_sat s3",
        "dcl_2d_centroid s4",
        "def c0, 1.0, -2, .5, 3.f",
        "def c1, 1e5, 0, 0, 0",
        "defi i0, 1, -2, 3, 4",
        "defi i1, 1.5, 2, 3, 4",
        "defb b0, true",
        "defb b1, false",
        "if b0",
        "if_gt r0.x, c0.y",
        "else",
        "endif",
        "break",
        "break_ne r0.x, r1.y",
        "breakp p0.x",
        "setp_ge p0, r0, r1",
        "rep i0",
        "endrep",
        "loop aL, i0",
        "endloop",
        "call l0",
        "callnz l1, b0",
        "callnz l1, !p0.x",
        "label l2",
        "ret",
        "texkill r0",
        "texkill t1.xyz",
        "tex t0",
        "tex_sat t0",
        "texcoord t1",
        "texdepth r5",
        "phase",
        "(p0) mov r0, r1",
        "(!p0.xy) add r0.x, r1, r2",
        "+mov r0.a, r1",
        "mov r0[a0.x], r1",
        "mov r0, c[a0.x + 3]",
        "mov r0, c[2 + a0.y]",
        "mov r0, c[1 + a0.x + 2]",
        "mov r0, c[3]",
        "mov r0, c[1-2+3]",
        "mov r0, c[aL]",
        "mov r0, -r1_bias",
        "mov r0, -r1_x2",
        "mov r0, -r1_dz",
        "mov r0, -r1_dw",
        "mov r0, -r1_abs.x",
        "mov r0, 1 - r1",
        "mov r0, 2 - r1",
        "mov r0, 1 - r1_bx2",
        "mov r0, 0.5 - r1_abs",
        "mov r0, !r1.x",
        "mov r0, r1_dz.xyz",
        "mov_sat_pp_x2 r0.xyzw, r1.wzyx",
        "mov_x2_d4 r0, r1",
        "mov r0.xzy, r1",
        "mov r0.xyzwx, r1",
        "mov r0, r1.xyzwx",
        "mov oPos, oFog",
        "mov oPts, oT1",
        "mov oD0, oC0",
        "mov oDepth, vPos",
        "mov vFace, aL",
        "mov c0, i0",
        "mov b0, s0",
        "mov a0, p0",
        "mov l0, l0",
        "mov r0, r1, r2, r3, r4, r5",
        "mov o, v",
        "mov c, c",
    ];
    let mut out = Vec::new();
    for ver in ["vs_1_1", "vs_2_0", "vs_3_0", "ps_1_4", "ps_2_0", "ps_3_0"] {
        let mut s = format!("{ver}\n");
        for k in KEYWORDS {
            for n in 0..=5 {
                let ops: Vec<&str> = operands[..n].to_vec();
                s.push_str(&format!("{k} {}\n", ops.join(", ")));
                out.push(format!("{ver}\n{k} {}\n", ops.join(", ")).into_bytes());
            }
            out.push(format!("{ver}\n{k}_sat_pp r0.xy, r1.x, -c2, v3_abs\n").into_bytes());
        }
        for f in forms {
            s.push_str(f);
            s.push('\n');
            out.push(format!("{ver}\n{f}\n").into_bytes());
        }
        out.push(s.into_bytes());
    }
    out
}

fn mutate(rng: &mut Rng, corpus: &[Vec<u8>]) -> Vec<u8> {
    let mut s = corpus[rng.below(corpus.len())].clone();
    for _ in 0..1 + rng.below(4) {
        let at = rng.below(s.len() + 1);
        match rng.below(6) {
            0 if !s.is_empty() => {
                let end = (at + 1 + rng.below(8)).min(s.len());
                s.drain(at.min(end)..end);
            }
            1 if !s.is_empty() => {
                let i = rng.below(s.len());
                s[i] = (rng.next() & 0x7f) as u8;
            }
            2 => {
                // splice a slice of another corpus entry
                let o = &corpus[rng.below(corpus.len())];
                let a = rng.below(o.len() + 1);
                let b = (a + rng.below(24)).min(o.len());
                s.splice(at..at, o[a..b].iter().copied());
            }
            3 => {
                let f = KEYWORDS[rng.below(KEYWORDS.len())].as_bytes();
                s.splice(at..at, f.iter().copied());
            }
            _ => {
                let f = FRAGMENTS[rng.below(FRAGMENTS.len())].as_bytes();
                s.splice(at..at, f.iter().copied());
            }
        }
    }
    s
}

#[test]
fn rust_parser_matches_the_bison_flex_c() {
    for tool in ["bison", "flex", "cc"] {
        if !have(tool) {
            eprintln!("SKIP: {tool} is not installed; the differential needs bison, flex and cc");
            return;
        }
    }
    let root = repo_root();
    let dir = std::env::current_exe().unwrap().with_file_name("asmshader-oracle");
    let exe = build_oracle(&root, &dir);
    let mut child = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let out = BufReader::new(child.stdout.take().unwrap());
    let mut oracle = Oracle { child, out };

    let mut asm_c = Vec::new();
    std::fs::File::open(root.join("modules/rostests/winetests/d3dcompiler_43/asm.c"))
        .unwrap()
        .read_to_end(&mut asm_c)
        .unwrap();
    let mut corpus: Vec<Vec<u8>> = c_strings(&asm_c)
        .into_iter()
        .filter(|s| s.starts_with(b"vs") || s.starts_with(b"ps"))
        .collect();
    assert!(corpus.len() > 100, "only {} shaders in asm.c", corpus.len());
    let synthetic = synthetic();
    let synthetic_len = synthetic.len();
    corpus.extend(synthetic);

    let iters: usize = std::env::var("ASMSHADER_DIFF_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20000);
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut compared, mut partial, mut errors, mut failures) =
        (0usize, 0usize, 0usize, Vec::new());
    let mut kinds = [0usize; 4];
    let mut corpus_diverged = Vec::new();
    let n_wine = corpus.len() - synthetic_len;
    let inputs = corpus.iter().cloned().enumerate().map(|(i, s)| (Err(i), s));
    let mutants = (0..iters).map(|i| (Ok(i), mutate(&mut rng, &corpus)));
    for (iter, src) in inputs.chain(mutants) {
        let (rs, div) = rust_trace(&src);
        let c = oracle.trace(&src);
        for d in &div {
            kinds[*d as usize] += 1;
        }
        let (rs_cmp, c_cmp) = if div.is_empty() {
            compared += 1;
            (rs.clone(), c.clone())
        } else {
            if matches!(iter, Err(i) if i < n_wine) {
                corpus_diverged.push((String::from_utf8_lossy(&src).into_owned(), div.clone()));
            }
            if div.contains(&Divergence::WritemaskOrder) {
                continue;
            }
            // D1, D2 and D4 change only operand values: the messages and the status must
            // still agree.
            partial += 1;
            let keep = |t: &str| {
                t.lines()
                    .filter(|l| l.starts_with("msg ") || l.starts_with("status "))
                    .map(|l| format!("{l}\n"))
                    .collect::<String>()
            };
            (keep(&rs), keep(&c))
        };
        if c.ends_with("status 2\n") {
            errors += 1;
        }
        if rs_cmp != c_cmp {
            failures.push(if failures.len() < 8 {
                format!(
                    "input {iter:?} {:?}\n--- C\n{c}--- Rust\n{rs}",
                    String::from_utf8_lossy(&src)
                )
            } else {
                String::new()
            });
        }
    }
    drop(oracle.child.stdin.take());
    let _ = oracle.child.wait();
    eprintln!(
        "asmshader differential: {} corpus + {iters} mutants; {compared} compared in full, \
         {partial} on messages+status only (D1/D2/D4), {errors} ending in an error, {} \
         mismatched; divergences D1..D4 = {kinds:?}",
        corpus.len(),
        failures.len()
    );
    for (src, div) in &corpus_diverged {
        eprintln!("  Wine asm.c shader on a declared divergence {div:?}: {src:?}");
    }
    assert!(
        failures.is_empty(),
        "{} mismatches; first:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn c_percent_g_matches_printf() {
    for (v, s) in [
        (1.0, "1"),
        (0.5, "0.5"),
        (2.5, "2.5"),
        (1e40, "1e+40"),
        (1e-5, "1e-05"),
        (123456.0, "123456"),
        (1234567.0, "1.23457e+06"),
        (0.0001, "0.0001"),
        (3.0, "3"),
    ] {
        assert_eq!(fmt_g(v), s, "{v}");
    }
}
