//! The D3D shader-assembly front end of d3dcompiler: Wine's `asmshader.l` (flex) and
//! `asmshader.y` (bison), hand-ported. [`lexer`] is the flex scanner; [`parser`] is the bison
//! grammar as recursive descent with the same actions. What the actions do to the assembler
//! (create the shader, add instructions, declarations and constants, report messages) goes
//! through [`Backend`]; d3dcompiler_43-rust implements it over `struct asm_parser`, and the host
//! differential test implements it as a trace.
//!
//! # Matching bison, not just the grammar
//!
//! The grammar is LALR(1) with no conflicts (bison 3.8: 560 states, none reported), and it has
//! no `error` rules, so the first syntax error ends the parse with
//! `Line N: Error "syntax error" from bison`. What makes a recursive-descent port observably
//! identical is *when* things happen, because the lexer has side effects: a newline bumps
//! `line_no`, which every message prints, and a stray character emits "Unexpected input".
//!
//! - bison reads a lookahead token only in a state that needs one to decide. A state whose
//!   only action is a reduction ("consistent") reduces, and runs the action, without reading.
//!   Here a construct peeks only where it has an optional continuation, and otherwise finishes
//!   and runs its action without touching the next token.
//! - bison's default reductions run a construct's action even when the lookahead is about to
//!   be a syntax error; the error is found only in a state that must shift. Here a construct
//!   completes when the next token does not continue it, and only a *required* token fails.
//!   For example, junk after the last instruction still runs `end()` before the error.
//!
//! # Where this does not copy the C (each is a declared divergence in the differential test)
//!
//! - D1. An invalid register as an operand (`mov c0, r0`; `add r0, oPos, r1`): the C warns, then
//!   its action leaves `$$` as bison's default `$1`, the token's semantic value read as a
//!   `struct shader_reg`, so the register's NUMBER becomes its TYPE and the rest is whatever
//!   earlier tokens left in `asmshader_lval`. Here the register keeps its real type and number
//!   and the warning stands, so the backend's own checks see a real register.
//! - D2. `1 - reg` with another source modifier: the C reports the error and passes the IMMVAL
//!   token's bytes as the register. Here it passes the real register; the status is ERR either way.
//! - D3. A writemask is meant to be in x, y, z, w order (`if($2 <= $1.last) error`), but the C
//!   never updates `last` after the first component, so `.xzy` is accepted as `.xyz`. Here
//!   `last` tracks the last component, so `.xzy` is "Invalid writemask specified".
//! - D4. Float-to-integer conversions: a relative offset (`c[-1]`) and a `defi` value. The C
//!   converts float to `uint32_t`/`int`, which is undefined for negative/out-of-range values and
//!   differs by arch (x86 wraps, arm64 saturates to 0). Here the value converts to `i32` (Rust's
//!   saturating cast) and an offset wraps from there, so `c5[-1]` is c4 on every arch.
#![cfg_attr(not(test), no_std)]

pub mod lexer;
pub mod parser;

pub use parser::parse;

/// `enum parse_status` values the actions raise (`set_parse_status` keeps the worst).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Warn,
    Err,
}

/// The shader model the version token selects (`create_<v>_parser`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ver {
    Vs10,
    Vs11,
    Vs20,
    Vs2x,
    Vs30,
    Ps10,
    Ps11,
    Ps12,
    Ps13,
    Ps14,
    Ps20,
    Ps2x,
    Ps30,
}

/// `enum bwritershader_param_register_type`, the members the grammar produces.
///
/// Every enum here is `#[repr(u32)]` with the C enum's values (same members, same order), so
/// `as u32` is the C value; d3dcompiler_43-rust asserts each against its bindgen constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum RegType {
    Temp,
    Input,
    Const,
    Addr,
    Texture,
    RastOut,
    AttrOut,
    TexcrdOut,
    Output,
    ConstInt,
    ColorOut,
    DepthOut,
    Sampler,
    ConstBool,
    Loop,
    MiscType,
    Label,
    Predicate,
}

/// `enum bwritershader_param_srcmod_type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SrcMod {
    None,
    Neg,
    Bias,
    BiasNeg,
    Sign,
    SignNeg,
    Comp,
    X2,
    X2Neg,
    Dz,
    Dw,
    Abs,
    AbsNeg,
    Not,
}

/// `enum bwriter_comparison_type` (0, "none", is `None` at the call).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Cmp {
    Gt = 1,
    Eq,
    Ge,
    Lt,
    Ne,
    Le,
}

/// `enum bwriterdeclusage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Usage {
    Position,
    BlendWeight,
    BlendIndices,
    Normal,
    PSize,
    TexCoord,
    Tangent,
    Binormal,
    TessFactor,
    PositionT,
    Color,
    Fog,
    Depth,
    Sample,
}

/// `enum bwritersampler_texture_type` (`BWRITERSTT_UNKNOWN` is `None` at the call).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SampType {
    D1 = 1,
    D2,
    Cube,
    Volume,
}

/// The `BWRITERSIO_*` opcode an instruction rule passes to `instr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
#[repr(u32)]
pub enum Op {
    Nop,
    Mov,
    Add,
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
    Exp,
    Log,
    Lit,
    Dst,
    Lrp,
    Frc,
    M4x4,
    M4x3,
    M3x4,
    M3x3,
    M3x2,
    Call,
    CallNz,
    Loop,
    Ret,
    EndLoop,
    Label,
    Dcl,
    Pow,
    Crs,
    Sgn,
    Abs,
    Nrm,
    SinCos,
    Rep,
    EndRep,
    If,
    IfC,
    Else,
    EndIf,
    Break,
    BreakC,
    Mova,
    DefB,
    DefI,
    TexCoord,
    TexKill,
    Tex,
    TexBem,
    TexBemL,
    TexReg2Ar,
    TexReg2Gb,
    TexM3x2Pad,
    TexM3x2Tex,
    TexM3x3Pad,
    TexM3x3Tex,
    TexM3x3Spec,
    TexM3x3VSpec,
    ExpP,
    LogP,
    Cnd,
    Def,
    TexReg2Rgb,
    TexDp3Tex,
    TexM3x2Depth,
    TexDp3,
    TexM3x3,
    TexDepth,
    Cmp,
    Bem,
    Dp2Add,
    Dsx,
    Dsy,
    TexLdd,
    SetP,
    TexLdl,
    BreakP,
    TexLdp,
    TexLdb,
    Phase,
}

/// The relative-addressing half of a register (`reg->rel_reg`, allocated by `set_rel_reg`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelReg {
    pub ty: RegType,
    pub regnum: u32,
    pub swizzle: u32,
}

/// `struct shader_reg`. `mask` is the union's writemask (a destination) or swizzle (a source).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reg {
    pub ty: RegType,
    pub regnum: u32,
    pub rel: Option<RelReg>,
    pub srcmod: SrcMod,
    pub mask: u32,
}

/// `MAX_SRC_REGS`.
pub const MAX_SRC_REGS: usize = 4;
/// `BWRITERSP_WRITEMASK_ALL`.
pub const WRITEMASK_ALL: u32 = 0xf;
/// `BWRITERVS_NOSWIZZLE`: x, y, z, w in order, two bits each.
pub const NOSWIZZLE: u32 = 0xe4;
/// `SWIZZLE_ERR`.
pub const SWIZZLE_ERR: u32 = !0;
/// `BWRITERSPDM_*`, the instruction modifier bits.
pub const DM_SATURATE: u32 = 1;
pub const DM_PARTIALPRECISION: u32 = 2;
pub const DM_MSAMPCENTROID: u32 = 4;
/// `BWRITERSRO_*`, the rasterizer-output register numbers.
pub const SRO_POSITION: u32 = 0;
pub const SRO_FOG: u32 = 1;
pub const SRO_POINT_SIZE: u32 = 2;

/// `struct src_regs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SrcRegs {
    pub reg: [Reg; MAX_SRC_REGS],
    pub count: usize,
}

/// One argument of a message, in the order its format string reads them.
#[derive(Clone, Copy, Debug)]
pub enum Arg<'a> {
    /// `%u`
    U(u32),
    /// `%g` / `%f` (a C float promoted to double)
    F(f64),
    /// `%s`, NUL-terminated
    S(&'a [u8]),
    /// `%s` of `debug_print_srcmod(m)`
    SrcModName(SrcMod),
}

/// What the grammar's actions and the lexer do to the outside world.
pub trait Backend {
    /// msvcrt `atoi` over exactly these bytes (flex's `atoi(yytext + n)`: yytext ends at the
    /// token, so the backend NUL-terminates a copy; the source text past it must not be read).
    fn atoi(&mut self, digits: &[u8]) -> i32;
    /// msvcrt `atof` over exactly an IMMVAL token's bytes (NUL-terminated by the backend:
    /// "1e5" lexes as IMMVAL "1" then "e5", and atof must see "1").
    fn atof(&mut self, text: &[u8]) -> f64;
    /// `asm_ctx.line_no++` (the lexer's NEWLINE rule).
    fn newline(&mut self);
    /// `asm_ctx.line_no`.
    fn line(&self) -> u32;
    /// `set_parse_status(&asm_ctx.status, s)`.
    fn status(&mut self, s: Status);
    /// `asmparser_message(&asm_ctx, fmt, args...)`. `fmt` is the C's format, NUL-terminated.
    fn message(&mut self, fmt: &'static [u8], args: &[Arg]);
    /// Whether `asm_ctx.shader` is a pixel shader, and its major version.
    fn shader_kind(&self) -> (bool, u32);

    fn create(&mut self, v: Ver);
    fn end(&mut self);
    fn coissue(&mut self);
    fn predicate(&mut self, reg: &Reg);
    #[allow(clippy::too_many_arguments)]
    fn instr(
        &mut self,
        op: Op,
        modifier: u32,
        shift: u32,
        comp: Option<Cmp>,
        dst: Option<&Reg>,
        srcs: Option<&SrcRegs>,
        expected: i32,
    );
    /// `usage` `None` is the C's literal `0, 0` (a declaration with no semantic).
    fn dcl_input(&mut self, usage: Option<(Usage, u32)>, modifier: u32, reg: &Reg);
    fn dcl_output(&mut self, usage: Usage, num: u32, reg: &Reg);
    fn dcl_sampler(&mut self, samp: Option<SampType>, modifier: u32, regnum: u32, line: u32);
    fn const_f(&mut self, reg: u32, x: f32, y: f32, z: f32, w: f32);
    fn const_i(&mut self, reg: u32, x: i32, y: i32, z: i32, w: i32);
    fn const_b(&mut self, reg: u32, x: bool);
    /// The parser took a path where it deliberately differs from the C (crate docs, D1-D4).
    /// Only the differential test listens.
    fn divergence(&mut self, _d: Divergence) {}
}

/// The crate docs' D1-D4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divergence {
    /// An invalid register as an operand keeps its real type and number.
    InvalidRegister,
    /// `1 - reg` with another source modifier passes the real register.
    CompWithModifier,
    /// An out-of-order writemask the C would accept.
    WritemaskOrder,
    /// A float-to-integer conversion outside `i32`.
    FloatToInt,
}
