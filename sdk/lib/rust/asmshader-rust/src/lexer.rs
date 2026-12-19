//! `asmshader.l`: the flex scanner. Flex takes the LONGEST match at each position and, between
//! rules matching the same length, the one listed first; [`Lexer::next`] tries every rule of
//! the `.l` in its order and keeps exactly that winner. Rules that return nothing (comments,
//! whitespace, preprocessor lines, newlines, a stray character) run their action and scan on.
use crate::{Arg, Backend, Cmp, SampType, Status, Usage, Ver};

/// The instruction keywords, in the `.l`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Kw {
    Add,
    Nop,
    Mov,
    Sub,
    Mad,
    Mul,
    Rcp,
    Rsq,
    Dp3,
    Dp4,
    Min,
    Max,
    Slt,
    Sge,
    Abs,
    Exp,
    Log,
    Expp,
    Logp,
    Dst,
    Lrp,
    Frc,
    Pow,
    Crs,
    Sgn,
    Nrm,
    Sincos,
    M4x4,
    M4x3,
    M3x4,
    M3x3,
    M3x2,
    Dcl,
    Def,
    Defb,
    Defi,
    Rep,
    Endrep,
    If,
    Else,
    Endif,
    Break,
    Breakp,
    Call,
    Callnz,
    Loop,
    Ret,
    Endloop,
    Label,
    Setp,
    Texldl,
    Lit,
    Mova,
    Cnd,
    Cmp,
    Dp2add,
    Texcoord,
    Texcrd,
    Texkill,
    Tex,
    Texld,
    Texbem,
    Texbeml,
    Texreg2ar,
    Texreg2gb,
    Texreg2rgb,
    Texm3x2pad,
    Texm3x2tex,
    Texm3x3pad,
    Texm3x3spec,
    Texm3x3vspec,
    Texm3x3tex,
    Texdp3tex,
    Texm3x2depth,
    Texdp3,
    Texm3x3,
    Texdepth,
    Bem,
    Dsx,
    Dsy,
    Texldp,
    Texldb,
    Texldd,
    Phase,
}

const KEYWORDS: &[(&str, Kw)] = &[
    ("add", Kw::Add),
    ("nop", Kw::Nop),
    ("mov", Kw::Mov),
    ("sub", Kw::Sub),
    ("mad", Kw::Mad),
    ("mul", Kw::Mul),
    ("rcp", Kw::Rcp),
    ("rsq", Kw::Rsq),
    ("dp3", Kw::Dp3),
    ("dp4", Kw::Dp4),
    ("min", Kw::Min),
    ("max", Kw::Max),
    ("slt", Kw::Slt),
    ("sge", Kw::Sge),
    ("abs", Kw::Abs),
    ("exp", Kw::Exp),
    ("log", Kw::Log),
    ("expp", Kw::Expp),
    ("logp", Kw::Logp),
    ("dst", Kw::Dst),
    ("lrp", Kw::Lrp),
    ("frc", Kw::Frc),
    ("pow", Kw::Pow),
    ("crs", Kw::Crs),
    ("sgn", Kw::Sgn),
    ("nrm", Kw::Nrm),
    ("sincos", Kw::Sincos),
    ("m4x4", Kw::M4x4),
    ("m4x3", Kw::M4x3),
    ("m3x4", Kw::M3x4),
    ("m3x3", Kw::M3x3),
    ("m3x2", Kw::M3x2),
    ("dcl", Kw::Dcl),
    ("def", Kw::Def),
    ("defb", Kw::Defb),
    ("defi", Kw::Defi),
    ("rep", Kw::Rep),
    ("endrep", Kw::Endrep),
    ("if", Kw::If),
    ("else", Kw::Else),
    ("endif", Kw::Endif),
    ("break", Kw::Break),
    ("breakp", Kw::Breakp),
    ("call", Kw::Call),
    ("callnz", Kw::Callnz),
    ("loop", Kw::Loop),
    ("ret", Kw::Ret),
    ("endloop", Kw::Endloop),
    ("label", Kw::Label),
    ("setp", Kw::Setp),
    ("texldl", Kw::Texldl),
    ("lit", Kw::Lit),
    ("mova", Kw::Mova),
    ("cnd", Kw::Cnd),
    ("cmp", Kw::Cmp),
    ("dp2add", Kw::Dp2add),
    ("texcoord", Kw::Texcoord),
    ("texcrd", Kw::Texcrd),
    ("texkill", Kw::Texkill),
    ("tex", Kw::Tex),
    ("texld", Kw::Texld),
    ("texbem", Kw::Texbem),
    ("texbeml", Kw::Texbeml),
    ("texreg2ar", Kw::Texreg2ar),
    ("texreg2gb", Kw::Texreg2gb),
    ("texreg2rgb", Kw::Texreg2rgb),
    ("texm3x2pad", Kw::Texm3x2pad),
    ("texm3x2tex", Kw::Texm3x2tex),
    ("texm3x3pad", Kw::Texm3x3pad),
    ("texm3x3spec", Kw::Texm3x3spec),
    ("texm3x3vspec", Kw::Texm3x3vspec),
    ("texm3x3tex", Kw::Texm3x3tex),
    ("texdp3tex", Kw::Texdp3tex),
    ("texm3x2depth", Kw::Texm3x2depth),
    ("texdp3", Kw::Texdp3),
    ("texm3x3", Kw::Texm3x3),
    ("texdepth", Kw::Texdepth),
    ("bem", Kw::Bem),
    ("dsx", Kw::Dsx),
    ("dsy", Kw::Dsy),
    ("texldp", Kw::Texldp),
    ("texldb", Kw::Texldb),
    ("texldd", Kw::Texldd),
    ("phase", Kw::Phase),
];

/// Register tokens. The ones the `.l` gives a number carry it in [`Tok::Reg`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R {
    Temp,
    Output,
    Input,
    ConstFloat,
    ConstInt,
    ConstBool,
    Texture,
    TexcrdOut,
    Sampler,
    OPos,
    OFog,
    OPts,
    VertexColor,
    FragColor,
    FragDepth,
    VPos,
    VFace,
    Address,
    Loop,
    Predicate,
    Label,
}

/// Output modifiers (`omodifier`), and `_x2` doubles as the source modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OMod {
    X2,
    X4,
    X8,
    D2,
    D4,
    D8,
    Sat,
    Pp,
    Centroid,
}

/// Source modifiers other than `_x2` (which is [`OMod::X2`], as in the `.l`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SMod {
    Bias,
    ScaleBias,
    Dz,
    Dw,
    Abs,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tok {
    Eof,
    Instr(Kw),
    Reg(R, u32),
    Ver(Ver),
    /// One of `. , - ( ) [ ] +`
    Punct(u8),
    Component(u32),
    OMod(OMod),
    Comp(Cmp),
    SMod(SMod),
    Not,
    /// `asmshader_lval.immval`: the C stores `atof`'s double into a float.
    Immval {
        val: f32,
        integer: bool,
    },
    Immbool(bool),
    Usage(Usage, u32),
    Samp(SampType),
}

/// What a rule matched: its token, or one of the token-less actions.
#[derive(Clone, Copy)]
enum Rule {
    Kw(Kw),
    /// A register: its kind and how many prefix bytes `atoi` skips (`None`: no number).
    Reg(R, Option<usize>),
    Ver(Ver),
    Punct(u8),
    Component,
    OMod(OMod),
    Comp(Cmp),
    Immval,
    Immbool(bool),
    SMod(SMod),
    Not,
    Usage(Usage, usize),
    Samp(SampType),
    Skip,
    Newline,
    Any,
}

fn digits(s: &[u8]) -> usize {
    s.iter().take_while(|c| c.is_ascii_digit()).count()
}

/// `prefix[0-9]*` (min 0) or `prefix[0-9]+` (min 1).
fn reg_len(s: &[u8], prefix: &str, min: usize) -> usize {
    match s.strip_prefix(prefix.as_bytes()) {
        Some(rest) => {
            let d = digits(rest);
            if d >= min {
                prefix.len() + d
            } else {
                0
            }
        }
        None => 0,
    }
}

fn lit(s: &[u8], l: &str) -> usize {
    if s.starts_with(l.as_bytes()) {
        l.len()
    } else {
        0
    }
}

/// `IMMVAL (([0-9]+\.?)|([0-9]*\.[0-9]+))(f)?`
fn immval_len(s: &[u8]) -> usize {
    let a = digits(s);
    // [0-9]+\.?
    let alt1 = if a > 0 {
        a + usize::from(s.get(a) == Some(&b'.'))
    } else {
        0
    };
    // [0-9]*\.[0-9]+
    let alt2 = if s.get(a) == Some(&b'.') {
        let b = digits(&s[a + 1..]);
        if b > 0 {
            a + 1 + b
        } else {
            0
        }
    } else {
        0
    };
    let base = alt1.max(alt2);
    if base == 0 {
        return 0;
    }
    base + usize::from(s.get(base) == Some(&b'f'))
}

/// Flex's choice at `s`: every rule of the `.l` in order, keeping the longest match and, on a
/// tie, the earlier rule.
fn longest(s: &[u8]) -> (usize, Rule) {
    let mut best = (0, Rule::Any);
    let mut push = |len: usize, r: Rule| {
        if len > best.0 {
            best = (len, r);
        }
    };
    for (k, kw) in KEYWORDS {
        push(lit(s, k), Rule::Kw(*kw));
    }
    push(reg_len(s, "r", 1), Rule::Reg(R::Temp, Some(1)));
    push(reg_len(s, "o", 0), Rule::Reg(R::Output, Some(1)));
    push(reg_len(s, "v", 0), Rule::Reg(R::Input, Some(1)));
    push(reg_len(s, "c", 0), Rule::Reg(R::ConstFloat, Some(1)));
    push(reg_len(s, "i", 1), Rule::Reg(R::ConstInt, Some(1)));
    push(reg_len(s, "b", 1), Rule::Reg(R::ConstBool, Some(1)));
    push(reg_len(s, "t", 1), Rule::Reg(R::Texture, Some(1)));
    push(reg_len(s, "oT", 1), Rule::Reg(R::TexcrdOut, Some(2)));
    push(reg_len(s, "s", 1), Rule::Reg(R::Sampler, Some(1)));
    push(lit(s, "oPos"), Rule::Reg(R::OPos, None));
    push(lit(s, "oFog"), Rule::Reg(R::OFog, None));
    push(lit(s, "oPts"), Rule::Reg(R::OPts, None));
    push(
        if s.starts_with(b"oD") && matches!(s.get(2), Some(b'0' | b'1')) {
            3
        } else {
            0
        },
        Rule::Reg(R::VertexColor, Some(2)),
    );
    push(reg_len(s, "oC", 1), Rule::Reg(R::FragColor, Some(2)));
    push(lit(s, "oDepth"), Rule::Reg(R::FragDepth, None));
    push(lit(s, "vPos"), Rule::Reg(R::VPos, None));
    push(lit(s, "vFace"), Rule::Reg(R::VFace, None));
    push(lit(s, "a0"), Rule::Reg(R::Address, None));
    push(lit(s, "aL"), Rule::Reg(R::Loop, None));
    push(lit(s, "p0"), Rule::Reg(R::Predicate, None));
    push(reg_len(s, "l", 1), Rule::Reg(R::Label, Some(1)));
    for (a, b, v) in [
        ("vs.1.0", "vs_1_0", Ver::Vs10),
        ("vs.1.1", "vs_1_1", Ver::Vs11),
        ("vs.2.0", "vs_2_0", Ver::Vs20),
        ("vs.2.x", "vs_2_x", Ver::Vs2x),
        ("vs.3.0", "vs_3_0", Ver::Vs30),
        ("ps.1.0", "ps_1_0", Ver::Ps10),
        ("ps.1.1", "ps_1_1", Ver::Ps11),
        ("ps.1.2", "ps_1_2", Ver::Ps12),
        ("ps.1.3", "ps_1_3", Ver::Ps13),
        ("ps.1.4", "ps_1_4", Ver::Ps14),
        ("ps.2.0", "ps_2_0", Ver::Ps20),
        ("ps.2.x", "ps_2_x", Ver::Ps2x),
        ("ps.3.0", "ps_3_0", Ver::Ps30),
    ] {
        push(lit(s, a).max(lit(s, b)), Rule::Ver(v));
    }
    push(lit(s, "."), Rule::Punct(b'.'));
    push(
        usize::from(matches!(
            s.first(),
            Some(b'x' | b'y' | b'z' | b'w' | b'r' | b'g' | b'b' | b'a')
        )),
        Rule::Component,
    );
    for (l, m) in [
        ("_x2", OMod::X2),
        ("_x4", OMod::X4),
        ("_x8", OMod::X8),
        ("_d2", OMod::D2),
        ("_d4", OMod::D4),
        ("_d8", OMod::D8),
        ("_sat", OMod::Sat),
        ("_pp", OMod::Pp),
        ("_centroid", OMod::Centroid),
    ] {
        push(lit(s, l), Rule::OMod(m));
    }
    for (l, c) in [
        ("_gt", Cmp::Gt),
        ("_lt", Cmp::Lt),
        ("_ge", Cmp::Ge),
        ("_le", Cmp::Le),
        ("_eq", Cmp::Eq),
        ("_ne", Cmp::Ne),
    ] {
        push(lit(s, l), Rule::Comp(c));
    }
    push(immval_len(s), Rule::Immval);
    push(lit(s, "true"), Rule::Immbool(true));
    push(lit(s, "false"), Rule::Immbool(false));
    for p in [b',', b'-', b'(', b')', b'[', b']', b'+'] {
        push(usize::from(s.first() == Some(&p)), Rule::Punct(p));
    }
    for (l, m) in [
        ("_bias", SMod::Bias),
        ("_bx2", SMod::ScaleBias),
        ("_dz", SMod::Dz),
        ("_dw", SMod::Dw),
        ("_abs", SMod::Abs),
    ] {
        push(lit(s, l), Rule::SMod(m));
    }
    push(lit(s, "!"), Rule::Not);
    for (p, u) in [
        ("_position", Usage::Position),
        ("_blendweight", Usage::BlendWeight),
        ("_blendindices", Usage::BlendIndices),
        ("_normal", Usage::Normal),
        ("_psize", Usage::PSize),
        ("_texcoord", Usage::TexCoord),
        ("_tangent", Usage::Tangent),
        ("_binormal", Usage::Binormal),
        ("_tessfactor", Usage::TessFactor),
        ("_positiont", Usage::PositionT),
        ("_color", Usage::Color),
        ("_fog", Usage::Fog),
        ("_depth", Usage::Depth),
        ("_sample", Usage::Sample),
    ] {
        push(reg_len(s, p, 0), Rule::Usage(u, p.len()));
    }
    for (l, t) in [
        ("_1d", SampType::D1),
        ("_2d", SampType::D2),
        ("_cube", SampType::Cube),
        ("_volume", SampType::Volume),
    ] {
        push(lit(s, l), Rule::Samp(t));
    }
    // PREPROCESSORDIRECTIVE #[^\n]*\n: the newline is part of it, and line_no is not bumped
    // ("TODO: update current line information" in the C).
    let line = |from: usize| s[from..].iter().take_while(|&&c| c != b'\n').count();
    push(
        if s.first() == Some(&b'#') {
            let l = 1 + line(1);
            if s.get(l) == Some(&b'\n') {
                l + 1
            } else {
                0
            }
        } else {
            0
        },
        Rule::Skip,
    );
    push(
        if s.starts_with(b"//") { 2 + line(2) } else { 0 },
        Rule::Skip,
    );
    push(
        if s.first() == Some(&b';') {
            1 + line(1)
        } else {
            0
        },
        Rule::Skip,
    );
    push(
        s.iter().take_while(|&&c| c == b' ' || c == b'\t').count(),
        Rule::Skip,
    );
    push(
        if s.first() == Some(&b'\n') {
            1
        } else if s.starts_with(b"\r\n") {
            2
        } else {
            0
        },
        Rule::Newline,
    );
    push(
        usize::from(s.first().is_some_and(|&c| c != b'\n')),
        Rule::Any,
    );
    best
}

pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    /// `src` is the text up to (not including) its NUL, as `yy_scan_string` reads it.
    pub fn new(src: &'a [u8]) -> Self {
        Lexer { src, pos: 0 }
    }

    /// `asmshader_lex()`.
    pub fn next<B: Backend>(&mut self, be: &mut B) -> Tok {
        loop {
            let s = &self.src[self.pos..];
            if s.is_empty() {
                return Tok::Eof;
            }
            let (len, rule) = longest(s);
            let text = &s[..len];
            self.pos += len;
            return match rule {
                Rule::Kw(k) => Tok::Instr(k),
                Rule::Reg(r, Some(skip)) => Tok::Reg(r, be.atoi(&text[skip..]) as u32),
                Rule::Reg(r, None) => Tok::Reg(r, 0),
                Rule::Ver(v) => Tok::Ver(v),
                Rule::Punct(p) => Tok::Punct(p),
                Rule::Component => Tok::Component(match text[0] {
                    b'x' | b'r' => 0,
                    b'y' | b'g' => 1,
                    b'z' | b'b' => 2,
                    _ => 3,
                }),
                Rule::OMod(m) => Tok::OMod(m),
                Rule::Comp(c) => Tok::Comp(c),
                Rule::Immval => Tok::Immval {
                    val: be.atof(text) as f32,
                    integer: !text.contains(&b'.') && !text.contains(&b'f'),
                },
                Rule::Immbool(b) => Tok::Immbool(b),
                Rule::SMod(m) => Tok::SMod(m),
                Rule::Not => Tok::Not,
                // `_position` alone is index 0; otherwise atoi of the digits after it.
                Rule::Usage(u, p) => Tok::Usage(
                    u,
                    if text.len() == p {
                        0
                    } else {
                        be.atoi(&text[p..]) as u32
                    },
                ),
                Rule::Samp(t) => Tok::Samp(t),
                Rule::Skip => continue,
                Rule::Newline => {
                    be.newline();
                    continue;
                }
                Rule::Any => {
                    let line = be.line();
                    be.message(
                        b"Line %u: Unexpected input %s\n\0",
                        &[Arg::U(line), Arg::S(&[text[0], 0])],
                    );
                    be.status(Status::Err);
                    continue;
                }
            };
        }
    }
}
