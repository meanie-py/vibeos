//! `asmshader.y`: the grammar as recursive descent with bison's actions. See the crate docs for
//! why every `peek` sits exactly where bison reads a lookahead, and for D1-D4.
//!
//! Each function is one nonterminal. `Err(())` means a syntax error was reported and the
//! parse is over (bison's YYABORT path: no error rules, no recovery).
use crate::lexer::{Kw, Lexer, OMod, SMod, Tok, R};
use crate::{
    Arg, Backend, Divergence, Op, Reg, RegType, RelReg, SrcMod, SrcRegs, Status, MAX_SRC_REGS,
    NOSWIZZLE, SRO_FOG, SRO_POINT_SIZE, SRO_POSITION, SWIZZLE_ERR, WRITEMASK_ALL,
};

type PResult<T> = Result<T, ()>;

/// `rel_reg`'s value.
#[derive(Clone, Copy)]
struct Rel {
    rel: Option<RelReg>,
    additional_offset: u32,
}

/// Parse `src` (the shader text up to its NUL) into `be`. `parse_asm_shader` resets the
/// context first; this is `asmshader_parse()`.
pub fn parse<B: Backend>(src: &[u8], be: &mut B) {
    let mut p = Parser {
        lex: Lexer::new(src),
        la: None,
        be,
    };
    let _ = p.shader();
}

struct Parser<'a, 'b, B: Backend> {
    lex: Lexer<'a>,
    /// The lookahead, once read.
    la: Option<Tok>,
    be: &'b mut B,
}

fn reg(ty: RegType, regnum: u32) -> Reg {
    Reg {
        ty,
        regnum,
        rel: None,
        srcmod: SrcMod::None,
        mask: 0,
    }
}

impl<B: Backend> Parser<'_, '_, B> {
    /// The float-to-integer conversion of an offset or `defi` value (D4).
    fn to_int(&mut self, v: f32) -> i32 {
        if !(v > -2147483649.0 && v < 2147483648.0) {
            self.be.divergence(Divergence::FloatToInt);
        }
        v as i32
    }

    fn peek(&mut self) -> Tok {
        match self.la {
            Some(t) => t,
            None => {
                let t = self.lex.next(self.be);
                self.la = Some(t);
                t
            }
        }
    }

    /// Consume the next token: the lookahead when one was peeked (every caller peeks first,
    /// so the lexer's side effects stay where bison has them), else a fresh one.
    fn bump(&mut self) -> Tok {
        match self.la.take() {
            Some(t) => t,
            None => self.lex.next(self.be),
        }
    }

    /// `yyerror("syntax error")`.
    fn syntax_error<T>(&mut self) -> PResult<T> {
        let line = self.be.line();
        self.be.message(
            b"Line %u: Error \"%s\" from bison\n\0",
            &[Arg::U(line), Arg::S(b"syntax error\0")],
        );
        self.be.status(Status::Err);
        Err(())
    }

    /// A required token: anything else is the syntax error.
    fn require(&mut self, t: Tok) -> PResult<()> {
        if self.peek() == t {
            self.bump();
            Ok(())
        } else {
            self.syntax_error()
        }
    }

    fn msg(&mut self, fmt: &'static [u8], status: Status) {
        let line = self.be.line();
        self.be.message(fmt, &[Arg::U(line)]);
        self.be.status(status);
    }

    fn msg_u(&mut self, fmt: &'static [u8], n: u32, status: Status) {
        let line = self.be.line();
        self.be.message(fmt, &[Arg::U(line), Arg::U(n)]);
        self.be.status(status);
    }

    // shader: version_marker instructions
    fn shader(&mut self) -> PResult<()> {
        match self.peek() {
            Tok::Ver(v) => {
                self.bump();
                self.be.create(v);
            }
            _ => return self.syntax_error(),
        }
        while matches!(self.peek(), Tok::Instr(_) | Tok::Punct(b'(' | b'+')) {
            self.complexinstr()?;
        }
        // bison's default reduction to `shader` runs end() on any lookahead; only then does
        // the accept state require the end of input.
        self.be.end();
        if self.peek() != Tok::Eof {
            return self.syntax_error();
        }
        Ok(())
    }

    // complexinstr: instruction | predicate instruction | '+' instruction
    fn complexinstr(&mut self) -> PResult<()> {
        match self.peek() {
            Tok::Punct(b'(') => {
                let pred = self.predicate()?;
                self.instruction()?;
                self.be.predicate(&pred);
            }
            Tok::Punct(b'+') => {
                self.bump();
                self.instruction()?;
                self.be.coissue();
            }
            _ => self.instruction()?,
        }
        Ok(())
    }

    // predicate: '(' REG_PREDICATE swizzle ')' | '(' SMOD_NOT REG_PREDICATE swizzle ')'
    fn predicate(&mut self) -> PResult<Reg> {
        self.bump();
        let srcmod = if self.peek() == Tok::Not {
            self.bump();
            SrcMod::Not
        } else {
            SrcMod::None
        };
        match self.peek() {
            Tok::Reg(R::Predicate, _) => {
                self.bump();
            }
            _ => return self.syntax_error(),
        }
        let sw = self.swizzle_checked()?;
        self.require(Tok::Punct(b')'))?;
        Ok(Reg {
            ty: RegType::Predicate,
            regnum: 0,
            rel: None,
            srcmod,
            mask: sw,
        })
    }

    fn instruction(&mut self) -> PResult<()> {
        let kw = match self.peek() {
            Tok::Instr(k) => k,
            _ => return self.syntax_error(),
        };
        self.bump();
        if let Some((op, n)) = standard(kw) {
            // INSTR omods dreg ',' sregs
            let (m, s) = self.omods();
            let d = self.dreg()?;
            self.require(Tok::Punct(b','))?;
            let srcs = self.sregs()?;
            self.be.instr(op, m, s, None, Some(&d), Some(&srcs), n);
            return Ok(());
        }
        match kw {
            Kw::Nop => self.be.instr(Op::Nop, 0, 0, None, None, None, 0),
            Kw::Endrep => self.be.instr(Op::EndRep, 0, 0, None, None, None, 0),
            Kw::Else => self.be.instr(Op::Else, 0, 0, None, None, None, 0),
            Kw::Endif => self.be.instr(Op::EndIf, 0, 0, None, None, None, 0),
            Kw::Ret => self.be.instr(Op::Ret, 0, 0, None, None, None, 0),
            Kw::Endloop => self.be.instr(Op::EndLoop, 0, 0, None, None, None, 0),
            Kw::Phase => self.be.instr(Op::Phase, 0, 0, None, None, None, 0),
            Kw::Rep | Kw::Breakp | Kw::Call | Kw::Callnz | Kw::Loop | Kw::Label => {
                let (op, n) = match kw {
                    Kw::Rep => (Op::Rep, 1),
                    Kw::Breakp => (Op::BreakP, 1),
                    Kw::Call => (Op::Call, 1),
                    Kw::Callnz => (Op::CallNz, 2),
                    Kw::Loop => (Op::Loop, 2),
                    _ => (Op::Label, 1),
                };
                let srcs = self.sregs()?;
                self.be.instr(op, 0, 0, None, None, Some(&srcs), n);
            }
            // INSTR_IF sregs | INSTR_IF comp sregs
            Kw::If => {
                if let Tok::Comp(c) = self.peek() {
                    self.bump();
                    let srcs = self.sregs()?;
                    self.be.instr(Op::IfC, 0, 0, Some(c), None, Some(&srcs), 2);
                } else {
                    let srcs = self.sregs()?;
                    self.be.instr(Op::If, 0, 0, None, None, Some(&srcs), 1);
                }
            }
            // INSTR_BREAK | INSTR_BREAK comp sregs
            Kw::Break => {
                if let Tok::Comp(c) = self.peek() {
                    self.bump();
                    let srcs = self.sregs()?;
                    self.be
                        .instr(Op::BreakC, 0, 0, Some(c), None, Some(&srcs), 2);
                } else {
                    self.be.instr(Op::Break, 0, 0, None, None, None, 0);
                }
            }
            // INSTR_SETP comp dreg ',' sregs
            Kw::Setp => {
                let c = match self.peek() {
                    Tok::Comp(c) => {
                        self.bump();
                        c
                    }
                    _ => return self.syntax_error(),
                };
                let d = self.dreg()?;
                self.require(Tok::Punct(b','))?;
                let srcs = self.sregs()?;
                self.be
                    .instr(Op::SetP, 0, 0, Some(c), Some(&d), Some(&srcs), 2);
            }
            // INSTR_TEXKILL dreg
            Kw::Texkill => {
                let d = self.dreg()?;
                self.be.instr(Op::TexKill, 0, 0, None, Some(&d), None, 0);
            }
            // INSTR_TEXCOORD / INSTR_TEX / INSTR_TEXDEPTH omods dreg
            Kw::Texcoord | Kw::Tex | Kw::Texdepth => {
                let op = match kw {
                    Kw::Texcoord => Op::TexCoord,
                    Kw::Tex => Op::Tex,
                    _ => Op::TexDepth,
                };
                let (m, s) = self.omods();
                let d = self.dreg()?;
                self.be.instr(op, m, s, None, Some(&d), None, 0);
            }
            Kw::Dcl => self.dcl()?,
            // INSTR_DEF REG_CONSTFLOAT ',' signed_float x4
            Kw::Def => {
                let r = match self.peek() {
                    Tok::Reg(R::ConstFloat, n) => {
                        self.bump();
                        n
                    }
                    _ => return self.syntax_error(),
                };
                let mut v = [0f32; 4];
                for x in &mut v {
                    self.require(Tok::Punct(b','))?;
                    *x = self.signed_float()?;
                }
                self.be.const_f(r, v[0], v[1], v[2], v[3]);
            }
            // INSTR_DEFI REG_CONSTINT ',' signed_integer x4
            Kw::Defi => {
                let r = match self.peek() {
                    Tok::Reg(R::ConstInt, n) => {
                        self.bump();
                        n
                    }
                    _ => return self.syntax_error(),
                };
                let mut v = [0i32; 4];
                for x in &mut v {
                    self.require(Tok::Punct(b','))?;
                    let v = self.signed_integer()?;
                    *x = self.to_int(v);
                }
                self.be.const_i(r, v[0], v[1], v[2], v[3]);
            }
            // INSTR_DEFB REG_CONSTBOOL ',' IMMBOOL
            Kw::Defb => {
                let r = match self.peek() {
                    Tok::Reg(R::ConstBool, n) => {
                        self.bump();
                        n
                    }
                    _ => return self.syntax_error(),
                };
                self.require(Tok::Punct(b','))?;
                let b = match self.peek() {
                    Tok::Immbool(b) => {
                        self.bump();
                        b
                    }
                    _ => return self.syntax_error(),
                };
                self.be.const_b(r, b);
            }
            _ => unreachable!("every keyword is a rule"),
        }
        Ok(())
    }

    fn shift_not_allowed(&mut self, shift: u32) {
        if shift != 0 {
            self.msg(b"Line %u: Shift modifier not allowed here\n\0", Status::Err);
        }
    }

    /// The `INSTR_DCL ...` alternatives.
    fn dcl(&mut self) -> PResult<()> {
        match self.peek() {
            // INSTR_DCL dclusage REG_OUTPUT [writemask]
            // INSTR_DCL dclusage omods dcl_inputreg [writemask]
            Tok::Usage(u, n) => {
                self.bump();
                if let Tok::Reg(R::Output, r) = self.peek() {
                    self.bump();
                    let wm = if self.peek() == Tok::Punct(b'.') {
                        self.writemask()?
                    } else {
                        WRITEMASK_ALL
                    };
                    let mut reg = reg(RegType::Output, r);
                    reg.mask = wm;
                    self.be.dcl_output(u, n, &reg);
                    return Ok(());
                }
                let (m, s) = self.omods();
                let mut reg = self.dcl_inputreg()?;
                reg.mask = if self.peek() == Tok::Punct(b'.') {
                    self.writemask()?
                } else {
                    WRITEMASK_ALL
                };
                self.shift_not_allowed(s);
                let (pixel, major) = self.be.shader_kind();
                if pixel && major == 2 {
                    self.msg(
                        b"Line %u: Declaration not supported in PS 2\n\0",
                        Status::Err,
                    );
                }
                self.be.dcl_input(Some((u, n)), m, &reg);
            }
            // INSTR_DCL sampdcl omods (REG_SAMPLER | dcl_inputreg | REG_OUTPUT)
            Tok::Samp(t) => {
                self.bump();
                let (m, s) = self.omods();
                match self.peek() {
                    Tok::Reg(R::Sampler, r) => {
                        self.bump();
                        self.shift_not_allowed(s);
                        let line = self.be.line();
                        self.be.dcl_sampler(Some(t), m, r, line);
                    }
                    Tok::Reg(R::Input | R::Texture, _) => {
                        self.bump();
                        self.msg(
                            b"Line %u: Sampler declarations of input regs is not valid\n\0",
                            Status::Warn,
                        );
                    }
                    Tok::Reg(R::Output, _) => {
                        self.bump();
                        self.msg(
                            b"Line %u: Sampler declarations of output regs is not valid\n\0",
                            Status::Warn,
                        );
                    }
                    _ => return self.syntax_error(),
                }
            }
            // INSTR_DCL omods dcl_inputreg [writemask] | INSTR_DCL omods REG_SAMPLER
            _ => {
                let (m, s) = self.omods();
                if let Tok::Reg(R::Sampler, r) = self.peek() {
                    self.bump();
                    self.shift_not_allowed(s);
                    if !self.be.shader_kind().0 {
                        self.msg(
                            b"Line %u: Declaration needs a sampler type\n\0",
                            Status::Err,
                        );
                    }
                    let line = self.be.line();
                    self.be.dcl_sampler(None, m, r, line);
                    return Ok(());
                }
                let mut reg = self.dcl_inputreg()?;
                reg.mask = if self.peek() == Tok::Punct(b'.') {
                    self.writemask()?
                } else {
                    WRITEMASK_ALL
                };
                self.shift_not_allowed(s);
                if !self.be.shader_kind().0 {
                    self.msg(b"Line %u: Declaration needs a semantic\n\0", Status::Err);
                }
                self.be.dcl_input(None, m, &reg);
            }
        }
        Ok(())
    }

    // dcl_inputreg: REG_INPUT | REG_TEXTURE
    fn dcl_inputreg(&mut self) -> PResult<Reg> {
        match self.peek() {
            Tok::Reg(R::Input, n) => {
                self.bump();
                Ok(reg(RegType::Input, n))
            }
            Tok::Reg(R::Texture, n) => {
                self.bump();
                Ok(reg(RegType::Texture, n))
            }
            _ => self.syntax_error(),
        }
    }

    // omods: /* empty */ | omods omodifier
    fn omods(&mut self) -> (u32, u32) {
        let (mut m, mut s) = (0u32, 0u32);
        while let Tok::OMod(o) = self.peek() {
            self.bump();
            let (om, os) = match o {
                OMod::X2 => (0, 1),
                OMod::X4 => (0, 2),
                OMod::X8 => (0, 3),
                OMod::D2 => (0, 15),
                OMod::D4 => (0, 14),
                OMod::D8 => (0, 13),
                OMod::Sat => (crate::DM_SATURATE, 0),
                OMod::Pp => (crate::DM_PARTIALPRECISION, 0),
                OMod::Centroid => (crate::DM_MSAMPCENTROID, 0),
            };
            m |= om;
            if s != 0 && os != 0 {
                self.msg(b"Line %u: More than one shift flag\n\0", Status::Err);
            } else {
                s |= os;
            }
        }
        (m, s)
    }

    // dreg: dreg_name rel_reg | dreg_name writemask
    fn dreg(&mut self) -> PResult<Reg> {
        let mut r = self.dreg_name()?;
        if self.peek() == Tok::Punct(b'.') {
            r.mask = self.writemask()?;
            r.rel = None;
        } else {
            let rel = self.rel_reg()?;
            r.mask = WRITEMASK_ALL;
            set_rel_reg(&mut r, rel);
        }
        r.srcmod = SrcMod::None;
        Ok(r)
    }

    fn dreg_name(&mut self) -> PResult<Reg> {
        let (r, n) = match self.peek() {
            Tok::Reg(r, n) => (r, n),
            _ => return self.syntax_error(),
        };
        self.bump();
        let bad = |p: &mut Self, fmt: &'static [u8]| {
            p.msg(fmt, Status::Warn);
            p.be.divergence(Divergence::InvalidRegister);
        };
        let bad_u = |p: &mut Self, fmt: &'static [u8]| {
            p.msg_u(fmt, n, Status::Warn);
            p.be.divergence(Divergence::InvalidRegister);
        };
        // D1: the invalid ones keep their real register below.
        Ok(match r {
            R::Temp => reg(RegType::Temp, n),
            R::Output => reg(RegType::Output, n),
            R::Input => reg(RegType::Input, n),
            R::ConstFloat => {
                bad_u(
                    self,
                    b"Line %u: Register c%u is not a valid destination register\n\0",
                );
                reg(RegType::Const, n)
            }
            R::ConstInt => {
                bad_u(
                    self,
                    b"Line %u: Register i%u is not a valid destination register\n\0",
                );
                reg(RegType::ConstInt, n)
            }
            R::ConstBool => {
                bad_u(
                    self,
                    b"Line %u: Register b%u is not a valid destination register\n\0",
                );
                reg(RegType::ConstBool, n)
            }
            R::Texture => reg(RegType::Texture, n),
            R::TexcrdOut => reg(RegType::TexcrdOut, n),
            R::Sampler => {
                bad_u(
                    self,
                    b"Line %u: Register s%u is not a valid destination register\n\0",
                );
                reg(RegType::Sampler, n)
            }
            R::OPos => reg(RegType::RastOut, SRO_POSITION),
            R::OPts => reg(RegType::RastOut, SRO_POINT_SIZE),
            R::OFog => reg(RegType::RastOut, SRO_FOG),
            R::VertexColor => reg(RegType::AttrOut, n),
            R::FragColor => reg(RegType::ColorOut, n),
            R::FragDepth => reg(RegType::DepthOut, 0),
            R::Predicate => reg(RegType::Predicate, 0),
            R::VPos => {
                bad(
                    self,
                    b"Line %u: Register vPos is not a valid destination register\n\0",
                );
                reg(RegType::MiscType, 0)
            }
            R::VFace => {
                bad(
                    self,
                    b"Line %u: Register vFace is not a valid destination register\n\0",
                );
                reg(RegType::MiscType, 1)
            }
            R::Address => reg(RegType::Addr, 0),
            R::Loop => {
                bad(
                    self,
                    b"Line %u: Register aL is not a valid destination register\n\0",
                );
                reg(RegType::Loop, 0)
            }
            // REG_LABEL is no dreg_name: a syntax error where a destination is required.
            R::Label => {
                self.la = Some(Tok::Reg(r, n));
                return self.syntax_error();
            }
        })
    }

    // writemask: '.' wm_components
    fn writemask(&mut self) -> PResult<u32> {
        self.bump();
        let c = match self.peek() {
            Tok::Component(c) => c,
            _ => return self.syntax_error(),
        };
        self.bump();
        let (mut wm, mut idx, mut last, first) = (1u32 << c, 1u32, c, c);
        while let Tok::Component(c) = self.peek() {
            self.bump();
            if wm != SWIZZLE_ERR && idx != 4 && c <= last && c > first {
                self.be.divergence(Divergence::WritemaskOrder);
            }
            if wm == SWIZZLE_ERR || idx == 4 || c <= last {
                wm = SWIZZLE_ERR;
            } else {
                wm |= 1 << c;
                idx += 1;
                last = c; // D3: the C leaves `last` at the first component
            }
        }
        if wm == SWIZZLE_ERR {
            self.msg(b"Line %u: Invalid writemask specified\n\0", Status::Err);
            Ok(WRITEMASK_ALL)
        } else {
            Ok(wm)
        }
    }

    // swizzle: /* empty */ | '.' sw_components
    fn swizzle(&mut self) -> u32 {
        if self.peek() != Tok::Punct(b'.') {
            return NOSWIZZLE;
        }
        self.bump();
        let c = match self.peek() {
            Tok::Component(c) => c,
            // '.' with no component: the swizzle rule cannot complete.
            _ => {
                let _ = self.syntax_error::<()>();
                return SWIZZLE_ERR_ABORT;
            }
        };
        self.bump();
        let (mut sw, mut idx) = (c, 1u32);
        while let Tok::Component(c) = self.peek() {
            self.bump();
            if idx == 4 {
                sw = SWIZZLE_ERR;
            } else {
                sw |= c << (2 * idx);
                idx += 1;
            }
        }
        if sw == SWIZZLE_ERR {
            self.msg(b"Line %u: Invalid swizzle\n\0", Status::Err);
            return NOSWIZZLE;
        }
        let last = (sw >> (2 * (idx - 1))) & 3;
        for i in idx..4 {
            sw |= last << (2 * i);
        }
        sw
    }

    // sregs: sreg | sregs ',' sreg
    fn sregs(&mut self) -> PResult<SrcRegs> {
        let first = self.sreg()?;
        let mut s = SrcRegs {
            reg: [first; MAX_SRC_REGS],
            count: 1,
        };
        while self.peek() == Tok::Punct(b',') {
            self.bump();
            let r = self.sreg()?;
            if s.count == MAX_SRC_REGS {
                self.msg(
                    b"Line %u: Too many source registers in this instruction\n\0",
                    Status::Err,
                );
            } else {
                s.reg[s.count] = r;
                s.count += 1;
            }
        }
        Ok(s)
    }

    fn sreg(&mut self) -> PResult<Reg> {
        match self.peek() {
            Tok::Punct(b'-') => {
                self.bump();
                let mut r = self.sreg_name()?;
                let rel = self.rel_reg()?;
                set_rel_reg(&mut r, rel);
                if let Some(m) = self.smod() {
                    // The swizzle reduces (and may complain) before the sreg action runs.
                    r.mask = self.swizzle_checked()?;
                    r.srcmod = match m {
                        SrcMod::Bias => SrcMod::BiasNeg,
                        SrcMod::X2 => SrcMod::X2Neg,
                        SrcMod::Sign => SrcMod::SignNeg,
                        SrcMod::Abs => SrcMod::AbsNeg,
                        SrcMod::Dz => {
                            self.msg(
                                b"Line %u: Incompatible source modifiers: NEG and DZ\n\0",
                                Status::Err,
                            );
                            SrcMod::None
                        }
                        _ => {
                            self.msg(
                                b"Line %u: Incompatible source modifiers: NEG and DW\n\0",
                                Status::Err,
                            );
                            SrcMod::None
                        }
                    };
                } else {
                    r.mask = self.swizzle_checked()?;
                    r.srcmod = SrcMod::Neg;
                }
                Ok(r)
            }
            // IMMVAL '-' sreg_name rel_reg [smod] swizzle: "1 - reg", D3DSPSM_COMP
            Tok::Immval { val, integer } => {
                self.bump();
                self.require(Tok::Punct(b'-'))?;
                let mut r = self.sreg_name()?;
                let rel = self.rel_reg()?;
                set_rel_reg(&mut r, rel);
                let one = val == 1.0 && integer;
                if let Some(m) = self.smod() {
                    let sw = self.swizzle_checked()?;
                    if !one {
                        self.msg(
                            b"Line %u: Only \"1 - reg\" is valid for D3DSPSM_COMP\n\0",
                            Status::Err,
                        );
                    } else {
                        let line = self.be.line();
                        self.be.message(
                            b"Line %u: Incompatible source modifiers: D3DSPSM_COMP and %s\n\0",
                            &[Arg::U(line), Arg::SrcModName(m)],
                        );
                        self.be.status(Status::Err);
                    }
                    // D2: the real register, not the IMMVAL token's bytes.
                    self.be.divergence(Divergence::CompWithModifier);
                    r.srcmod = SrcMod::Comp;
                    r.mask = sw;
                } else {
                    let sw = self.swizzle_checked()?;
                    if !one {
                        let line = self.be.line();
                        self.be.message(
                            b"Line %u: Only \"1 - reg\" is valid for D3DSPSM_COMP, %g - reg found\n\0",
                            &[Arg::U(line), Arg::F(val as f64)],
                        );
                        self.be.status(Status::Err);
                    }
                    r.srcmod = SrcMod::Comp;
                    r.mask = sw;
                }
                Ok(r)
            }
            // SMOD_NOT sreg_name swizzle
            Tok::Not => {
                self.bump();
                let mut r = self.sreg_name()?;
                r.rel = None;
                r.srcmod = SrcMod::Not;
                r.mask = self.swizzle_checked()?;
                Ok(r)
            }
            // sreg_name rel_reg [smod] swizzle
            _ => {
                let mut r = self.sreg_name()?;
                let rel = self.rel_reg()?;
                set_rel_reg(&mut r, rel);
                r.srcmod = self.smod().unwrap_or(SrcMod::None);
                r.mask = self.swizzle_checked()?;
                Ok(r)
            }
        }
    }

    /// `swizzle` where a '.' with no component after it is a syntax error.
    fn swizzle_checked(&mut self) -> PResult<u32> {
        match self.swizzle() {
            SWIZZLE_ERR_ABORT => Err(()),
            s => Ok(s),
        }
    }

    // smod: SMOD_BIAS | SHIFT_X2 | SMOD_SCALEBIAS | SMOD_DZ | SMOD_DW | SMOD_ABS
    fn smod(&mut self) -> Option<SrcMod> {
        let m = match self.peek() {
            Tok::SMod(SMod::Bias) => SrcMod::Bias,
            Tok::OMod(OMod::X2) => SrcMod::X2,
            Tok::SMod(SMod::ScaleBias) => SrcMod::Sign,
            Tok::SMod(SMod::Dz) => SrcMod::Dz,
            Tok::SMod(SMod::Dw) => SrcMod::Dw,
            Tok::SMod(SMod::Abs) => SrcMod::Abs,
            _ => return None,
        };
        self.bump();
        Some(m)
    }

    fn sreg_name(&mut self) -> PResult<Reg> {
        let (r, n) = match self.peek() {
            Tok::Reg(r, n) => (r, n),
            _ => return self.syntax_error(),
        };
        self.bump();
        let bad = |p: &mut Self, fmt: &'static [u8]| {
            p.msg(fmt, Status::Warn);
            p.be.divergence(Divergence::InvalidRegister);
        };
        let bad_u = |p: &mut Self, fmt: &'static [u8]| {
            p.msg_u(fmt, n, Status::Warn);
            p.be.divergence(Divergence::InvalidRegister);
        };
        // D1: the invalid ones keep their real register below.
        Ok(match r {
            R::Temp => reg(RegType::Temp, n),
            R::Output => {
                bad_u(
                    self,
                    b"Line %u: Register o%u is not a valid source register\n\0",
                );
                reg(RegType::Output, n)
            }
            R::Input => reg(RegType::Input, n),
            R::ConstFloat => reg(RegType::Const, n),
            R::ConstInt => reg(RegType::ConstInt, n),
            R::ConstBool => reg(RegType::ConstBool, n),
            R::Texture => reg(RegType::Texture, n),
            R::TexcrdOut => {
                bad_u(
                    self,
                    b"Line %u: Register oT%u is not a valid source register\n\0",
                );
                reg(RegType::TexcrdOut, n)
            }
            R::Sampler => reg(RegType::Sampler, n),
            R::OPos => {
                bad(
                    self,
                    b"Line %u: Register oPos is not a valid source register\n\0",
                );
                reg(RegType::RastOut, SRO_POSITION)
            }
            R::OFog => {
                bad(
                    self,
                    b"Line %u: Register oFog is not a valid source register\n\0",
                );
                reg(RegType::RastOut, SRO_FOG)
            }
            R::VertexColor => {
                bad_u(
                    self,
                    b"Line %u: Register oD%u is not a valid source register\n\0",
                );
                reg(RegType::AttrOut, n)
            }
            R::FragColor => {
                bad_u(
                    self,
                    b"Line %u: Register oC%u is not a valid source register\n\0",
                );
                reg(RegType::ColorOut, n)
            }
            R::FragDepth => {
                bad(
                    self,
                    b"Line %u: Register oDepth is not a valid source register\n\0",
                );
                reg(RegType::DepthOut, 0)
            }
            R::Predicate => reg(RegType::Predicate, 0),
            R::VPos => reg(RegType::MiscType, 0),
            R::VFace => reg(RegType::MiscType, 1),
            R::Address => reg(RegType::Addr, 0),
            R::Loop => reg(RegType::Loop, 0),
            R::Label => reg(RegType::Label, n),
            // oPts is no sreg_name: a syntax error where a source is required.
            R::OPts => {
                self.la = Some(Tok::Reg(r, n));
                return self.syntax_error();
            }
        })
    }

    // rel_reg: /* empty */ | '[' immsum ']' | '[' relreg_name swizzle ']'
    //   | '[' immsum '+' relreg_name swizzle ']' | '[' relreg_name swizzle '+' immsum ']'
    //   | '[' immsum '+' relreg_name swizzle '+' immsum ']'
    fn rel_reg(&mut self) -> PResult<Rel> {
        if self.peek() != Tok::Punct(b'[') {
            return Ok(Rel {
                rel: None,
                additional_offset: 0,
            });
        }
        self.bump();
        let mut offset: Option<f32> = None;
        let mut rel: Option<RelReg> = None;
        if self.is_relreg() {
            rel = Some(self.relreg_with_swizzle()?);
            if self.peek() == Tok::Punct(b'+') {
                self.bump();
                offset = Some(self.immsum()?);
            }
        } else {
            // immsum, then possibly '+' relreg_name swizzle ['+' immsum]
            let mut acc = self.signed_integer()?;
            loop {
                match self.peek() {
                    Tok::Punct(b'+') => {
                        self.bump();
                        if self.is_relreg() {
                            rel = Some(self.relreg_with_swizzle()?);
                            if self.peek() == Tok::Punct(b'+') {
                                self.bump();
                                acc += self.immsum()?;
                            }
                            break;
                        }
                        acc += self.signed_integer()?;
                    }
                    Tok::Punct(b'-') => {
                        self.bump();
                        acc -= self.signed_integer()?;
                    }
                    _ => break,
                }
            }
            offset = Some(acc);
        }
        self.require(Tok::Punct(b']'))?;
        // D4: through i32, so a negative offset wraps the same way on every arch.
        let additional_offset = match offset {
            Some(v) => self.to_int(v) as u32,
            None => 0,
        };
        Ok(Rel {
            rel,
            additional_offset,
        })
    }

    fn is_relreg(&mut self) -> bool {
        matches!(self.peek(), Tok::Reg(R::Address | R::Loop, _))
    }

    // relreg_name: REG_ADDRESS | REG_LOOP, then its swizzle
    fn relreg_with_swizzle(&mut self) -> PResult<RelReg> {
        let ty = match self.bump() {
            Tok::Reg(R::Address, _) => RegType::Addr,
            _ => RegType::Loop,
        };
        let swizzle = self.swizzle_checked()?;
        Ok(RelReg {
            ty,
            regnum: 0,
            swizzle,
        })
    }

    // immsum: signed_integer | immsum '+' signed_integer | immsum '-' signed_integer
    fn immsum(&mut self) -> PResult<f32> {
        let mut acc = self.signed_integer()?;
        loop {
            match self.peek() {
                Tok::Punct(b'+') => {
                    self.bump();
                    acc += self.signed_integer()?;
                }
                Tok::Punct(b'-') => {
                    self.bump();
                    acc -= self.signed_integer()?;
                }
                _ => return Ok(acc),
            }
        }
    }

    // signed_integer: IMMVAL | '-' IMMVAL (a float is an error, and its value is kept)
    fn signed_integer(&mut self) -> PResult<f32> {
        let neg = if self.peek() == Tok::Punct(b'-') {
            self.bump();
            true
        } else {
            false
        };
        let (val, integer) = match self.peek() {
            Tok::Immval { val, integer } => {
                self.bump();
                (val, integer)
            }
            _ => return self.syntax_error(),
        };
        if !integer {
            let line = self.be.line();
            self.be.message(
                b"Line %u: Unexpected float %f\n\0",
                &[Arg::U(line), Arg::F(val as f64)],
            );
            self.be.status(Status::Err);
        }
        Ok(if neg { -val } else { val })
    }

    // signed_float: IMMVAL | '-' IMMVAL
    fn signed_float(&mut self) -> PResult<f32> {
        let neg = if self.peek() == Tok::Punct(b'-') {
            self.bump();
            true
        } else {
            false
        };
        match self.peek() {
            Tok::Immval { val, .. } => {
                self.bump();
                Ok(if neg { -val } else { val })
            }
            _ => self.syntax_error(),
        }
    }
}

/// A [`Parser::swizzle`] result no real swizzle can be: the '.' had no component and the
/// syntax error is already reported.
const SWIZZLE_ERR_ABORT: u32 = 0xdead_0000;

/// `set_rel_reg`: the bracketed offset moves the register number, and only a real relative
/// register allocates `rel_reg`.
fn set_rel_reg(r: &mut Reg, rel: Rel) {
    r.regnum = r.regnum.wrapping_add(rel.additional_offset);
    r.rel = rel.rel;
}

/// The `INSTR omods dreg ',' sregs` rules: their opcode and expected source count.
fn standard(kw: Kw) -> Option<(Op, i32)> {
    Some(match kw {
        Kw::Add => (Op::Add, 2),
        Kw::Mov => (Op::Mov, 1),
        Kw::Sub => (Op::Sub, 2),
        Kw::Mad => (Op::Mad, 3),
        Kw::Mul => (Op::Mul, 2),
        Kw::Rcp => (Op::Rcp, 1),
        Kw::Rsq => (Op::Rsq, 1),
        Kw::Dp3 => (Op::Dp3, 2),
        Kw::Dp4 => (Op::Dp4, 2),
        Kw::Min => (Op::Min, 2),
        Kw::Max => (Op::Max, 2),
        Kw::Slt => (Op::Slt, 2),
        Kw::Sge => (Op::Sge, 2),
        Kw::Abs => (Op::Abs, 1),
        Kw::Exp => (Op::Exp, 1),
        Kw::Log => (Op::Log, 1),
        Kw::Logp => (Op::LogP, 1),
        Kw::Expp => (Op::ExpP, 1),
        Kw::Dst => (Op::Dst, 2),
        Kw::Lrp => (Op::Lrp, 3),
        Kw::Frc => (Op::Frc, 1),
        Kw::Pow => (Op::Pow, 2),
        Kw::Crs => (Op::Crs, 2),
        Kw::Sgn => (Op::Sgn, 3),
        Kw::Nrm => (Op::Nrm, 1),
        Kw::Sincos => (Op::SinCos, 1),
        Kw::M4x4 => (Op::M4x4, 2),
        Kw::M4x3 => (Op::M4x3, 2),
        Kw::M3x4 => (Op::M3x4, 2),
        Kw::M3x3 => (Op::M3x3, 2),
        Kw::M3x2 => (Op::M3x2, 2),
        Kw::Texldl => (Op::TexLdl, 2),
        Kw::Lit => (Op::Lit, 1),
        Kw::Mova => (Op::Mova, 1),
        Kw::Cnd => (Op::Cnd, 3),
        Kw::Cmp => (Op::Cmp, 3),
        Kw::Dp2add => (Op::Dp2Add, 3),
        // texcoord and texcrd share the same opcode
        Kw::Texcrd => (Op::TexCoord, 1),
        // texld shares tex's opcode; its one- and two-source forms are asmparser's business
        Kw::Texld => (Op::Tex, 2),
        Kw::Texldp => (Op::TexLdp, 2),
        Kw::Texldb => (Op::TexLdb, 2),
        Kw::Texbem => (Op::TexBem, 1),
        Kw::Texbeml => (Op::TexBemL, 1),
        Kw::Texreg2ar => (Op::TexReg2Ar, 1),
        Kw::Texreg2gb => (Op::TexReg2Gb, 1),
        Kw::Texreg2rgb => (Op::TexReg2Rgb, 1),
        Kw::Texm3x2pad => (Op::TexM3x2Pad, 1),
        Kw::Texm3x3pad => (Op::TexM3x3Pad, 1),
        Kw::Texm3x3spec => (Op::TexM3x3Spec, 2),
        Kw::Texm3x3vspec => (Op::TexM3x3VSpec, 1),
        Kw::Texm3x3tex => (Op::TexM3x3Tex, 1),
        Kw::Texdp3tex => (Op::TexDp3Tex, 1),
        Kw::Texm3x2depth => (Op::TexM3x2Depth, 1),
        Kw::Texm3x2tex => (Op::TexM3x2Tex, 1),
        Kw::Texdp3 => (Op::TexDp3, 1),
        Kw::Texm3x3 => (Op::TexM3x3, 1),
        Kw::Bem => (Op::Bem, 2),
        Kw::Dsx => (Op::Dsx, 1),
        Kw::Dsy => (Op::Dsy, 1),
        Kw::Texldd => (Op::TexLdd, 4),
        _ => return None,
    })
}
