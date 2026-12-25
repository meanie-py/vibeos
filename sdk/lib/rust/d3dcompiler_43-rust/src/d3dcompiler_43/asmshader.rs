//! asmshader.l + asmshader.y: the shader-assembly front end, over the hand-ported lexer and
//! parser in `asmshader-rust`. This module is what the two bison/flex TUs defined:
//! `asm_ctx`, `asmparser_message`, and `SlAssembleShader` (with `parse_asm_shader` folded
//! in), plus the `asmshader_rust::Backend` that drives `asm_ctx.funcs` exactly as the
//! grammar's actions did.
//!
//! The parser matches the C call for call (tests/differential.rs in that crate runs both on
//! Wine's asm tests and 300k mutants of them); where it deliberately differs from the C, the
//! crate docs list it (D1-D4).
use crate::d3dcompiler_43::asmparser::{
    create_ps10_parser, create_ps11_parser, create_ps12_parser, create_ps13_parser,
    create_ps14_parser, create_ps20_parser, create_ps2x_parser, create_ps30_parser,
    create_vs10_parser, create_vs11_parser, create_vs20_parser, create_vs2x_parser,
    create_vs30_parser,
};
use crate::d3dcompiler_43::bytecodewriter::SlDeleteShader;
use crate::d3dcompiler_43::utils::{compilation_message, debug_print_srcmod};
use crate::prelude::*;
use asmshader_rust::{Arg, Backend, Cmp, Op, Reg, SampType, SrcRegs, Status, Usage, Ver};

extern "C" {
    fn atoi(s: *const c_char) -> c_int;
    fn atof(s: *const c_char) -> f64;
}

/// `struct asm_parser asm_ctx;` (asmshader.y): the one parser context, also read by asmparser.
#[no_mangle]
pub static mut asm_ctx: asm_parser = unsafe { core::mem::zeroed() };

// void WINAPIV asmparser_message(struct asm_parser *ctx, const char *fmt, ...)
varargs_rust::va_entry!(asmparser_message => |a| -> () {
    let ctx = a.get(0) as *mut asm_parser;
    compilation_message(addr_of_mut!((*ctx).messages), a.get(1) as _, a.va(2) as _);
});

// The asmshader-rust enums are `#[repr(u32)]` in the C enums' order: pin each to its island
// value at both ends, so a reordered header fails the build instead of the shader.
const _: () = {
    core::assert!(Op::Nop as u32 == BWRITERSIO_NOP && Op::Phase as u32 == BWRITERSIO_PHASE);
    core::assert!(Op::TexLdd as u32 == BWRITERSIO_TEXLDD && Op::SetP as u32 == BWRITERSIO_SETP);
    core::assert!(
        Cmp::Gt as u32 == BWRITER_COMPARISON_GT && Cmp::Le as u32 == BWRITER_COMPARISON_LE
    );
    core::assert!(
        SampType::D1 as u32 == BWRITERSTT_1D && SampType::Volume as u32 == BWRITERSTT_VOLUME
    );
    core::assert!(
        asmshader_rust::RegType::Temp as u32 == BWRITERSPR_TEMP
            && asmshader_rust::RegType::Predicate as u32 == BWRITERSPR_PREDICATE
            && asmshader_rust::RegType::Label as u32 == BWRITERSPR_LABEL
    );
    core::assert!(
        asmshader_rust::SrcMod::None as u32 == BWRITERSPSM_NONE
            && asmshader_rust::SrcMod::Not as u32 == BWRITERSPSM_NOT
            && asmshader_rust::SrcMod::Comp as u32 == BWRITERSPSM_COMP
    );
    core::assert!(
        Usage::Position as u32 == bwriterdeclusage_BWRITERDECLUSAGE_POSITION
            && Usage::Sample as u32 == bwriterdeclusage_BWRITERDECLUSAGE_SAMPLE
    );
    core::assert!(asmshader_rust::WRITEMASK_ALL == BWRITERSP_WRITEMASK_ALL as u32);
    core::assert!(asmshader_rust::NOSWIZZLE == BWRITERVS_NOSWIZZLE as u32);
};

/// The grammar's actions, over `asm_ctx`.
struct Ctx;

fn ctx() -> *mut asm_parser {
    // SAFETY: only the address; every access below is a raw read or write through it.
    unsafe { addr_of_mut!(asm_ctx) }
}

/// The backend table `create_*_parser` installed: NULL only before the first create of the
/// process, where the C would call through NULL; the calls are skipped instead.
unsafe fn funcs() -> Option<&'static asmparser_backend> {
    (*ctx()).funcs.as_ref()
}

/// A NUL-terminated copy of a token for msvcrt's `atoi`/`atof` (flex NUL-terminates yytext
/// at the token's end): on the stack, or the heap for a token too long for it.
unsafe fn with_nul<R>(text: &[u8], f: impl FnOnce(*const c_char) -> R) -> R {
    let mut buf = [0u8; 128];
    if text.len() < buf.len() {
        buf[..text.len()].copy_from_slice(text);
        return f(buf.as_ptr().cast());
    }
    let p = malloc(text.len() + 1) as *mut u8;
    if p.is_null() {
        return f(b"\0".as_ptr().cast());
    }
    core::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
    *p.add(text.len()) = 0;
    let r = f(p.cast());
    free(p.cast());
    r
}

/// A parsed register as the C `struct shader_reg`. A relative register is `calloc`ed as
/// asmshader.y's `set_rel_reg` did: the instruction takes the pointer and `SlDeleteShader`
/// frees it.
unsafe fn shader_reg_of(r: &Reg) -> shader_reg {
    let mut out: shader_reg = core::mem::zeroed();
    out.type_ = r.ty as u32;
    out.regnum = r.regnum;
    out.srcmod = r.srcmod as u32;
    out.__bindgen_anon_1.swizzle = r.mask;
    if let Some(rel) = r.rel {
        let p = calloc(1, core::mem::size_of::<shader_reg>() as _) as *mut shader_reg;
        if !p.is_null() {
            (*p).type_ = rel.ty as u32;
            (*p).regnum = rel.regnum;
            (*p).__bindgen_anon_1.swizzle = rel.swizzle;
        }
        out.rel_reg = p;
    }
    out
}

impl Backend for Ctx {
    fn atoi(&mut self, digits: &[u8]) -> i32 {
        unsafe { with_nul(digits, |p| atoi(p)) }
    }
    fn atof(&mut self, text: &[u8]) -> f64 {
        unsafe { with_nul(text, |p| atof(p)) }
    }
    fn newline(&mut self) {
        unsafe { (*ctx()).line_no += 1 }
    }
    fn line(&self) -> u32 {
        unsafe { (*ctx()).line_no }
    }
    fn status(&mut self, s: Status) {
        let s = match s {
            Status::Warn => PARSE_WARN,
            Status::Err => PARSE_ERR,
        };
        unsafe { set_parse_status(addr_of_mut!((*ctx()).status), s) }
    }
    fn message(&mut self, fmt: &'static [u8], args: &[Arg]) {
        // The variadic declaration (prelude), not the va_entry! thunk defined above.
        use crate::prelude::asmparser_message as message;
        let (c, f) = (ctx(), fmt.as_ptr() as *const c_char);
        unsafe {
            match *args {
                [Arg::U(a)] => message(c, f, a),
                [Arg::U(a), Arg::U(b)] => message(c, f, a, b),
                [Arg::U(a), Arg::F(b)] => message(c, f, a, b),
                [Arg::U(a), Arg::S(b)] => message(c, f, a, b.as_ptr() as *const c_char),
                [Arg::U(a), Arg::SrcModName(m)] => message(c, f, a, debug_print_srcmod(m as u32)),
                _ => unreachable!("asmshader-rust passes no other message shape"),
            }
        }
    }
    fn shader_kind(&self) -> (bool, u32) {
        unsafe {
            match (*ctx()).shader.as_ref() {
                Some(s) => (s.type_ == ST_PIXEL, s.major_version as u32),
                None => (false, 0),
            }
        }
    }
    fn create(&mut self, v: Ver) {
        let create = match v {
            Ver::Vs10 => create_vs10_parser,
            Ver::Vs11 => create_vs11_parser,
            Ver::Vs20 => create_vs20_parser,
            Ver::Vs2x => create_vs2x_parser,
            Ver::Vs30 => create_vs30_parser,
            Ver::Ps10 => create_ps10_parser,
            Ver::Ps11 => create_ps11_parser,
            Ver::Ps12 => create_ps12_parser,
            Ver::Ps13 => create_ps13_parser,
            Ver::Ps14 => create_ps14_parser,
            Ver::Ps20 => create_ps20_parser,
            Ver::Ps2x => create_ps2x_parser,
            Ver::Ps30 => create_ps30_parser,
        };
        unsafe { create(ctx()) }
    }
    fn end(&mut self) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.end) {
                f(ctx())
            }
        }
    }
    fn coissue(&mut self) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.coissue) {
                f(ctx())
            }
        }
    }
    fn predicate(&mut self, p: &Reg) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.predicate) {
                let r = shader_reg_of(p);
                f(ctx(), &r)
            }
        }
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
        unsafe {
            let Some(f) = funcs().and_then(|f| f.instr) else {
                return;
            };
            let d = dst.map(|d| shader_reg_of(d));
            let s = srcs.map(|s| {
                let mut out: src_regs = core::mem::zeroed();
                for (o, r) in out.reg.iter_mut().zip(&s.reg[..s.count]) {
                    *o = shader_reg_of(r);
                }
                out.count = s.count as u32;
                out
            });
            f(
                ctx(),
                op as u32,
                modifier,
                shift,
                comp.map_or(BWRITER_COMPARISON_NONE, |c| c as u32),
                d.as_ref()
                    .map_or(core::ptr::null(), |d| d as *const shader_reg),
                s.as_ref()
                    .map_or(core::ptr::null(), |s| s as *const src_regs),
                expected,
            )
        }
    }
    fn dcl_input(&mut self, usage: Option<(Usage, u32)>, modifier: u32, reg: &Reg) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.dcl_input) {
                let (u, n) = usage.map_or((0, 0), |(u, n)| (u as u32, n));
                let r = shader_reg_of(reg);
                f(ctx(), u, n, modifier, &r)
            }
        }
    }
    fn dcl_output(&mut self, usage: Usage, num: u32, reg: &Reg) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.dcl_output) {
                let r = shader_reg_of(reg);
                f(ctx(), usage as u32, num, &r)
            }
        }
    }
    fn dcl_sampler(&mut self, t: Option<SampType>, modifier: u32, regnum: u32, line: u32) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.dcl_sampler) {
                f(
                    ctx(),
                    t.map_or(BWRITERSTT_UNKNOWN, |t| t as u32),
                    modifier,
                    regnum,
                    line,
                )
            }
        }
    }
    fn const_f(&mut self, reg: u32, x: f32, y: f32, z: f32, w: f32) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.constF) {
                f(ctx(), reg, x, y, z, w)
            }
        }
    }
    fn const_i(&mut self, reg: u32, x: i32, y: i32, z: i32, w: i32) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.constI) {
                f(ctx(), reg, x, y, z, w)
            }
        }
    }
    fn const_b(&mut self, reg: u32, x: bool) {
        unsafe {
            if let Some(f) = funcs().and_then(|f| f.constB) {
                f(ctx(), reg, x as BOOL)
            }
        }
    }
}

/// `SlAssembleShader` (asmshader.l) with `parse_asm_shader` (asmshader.y): parse `text` into a
/// new shader; on error free it and return NULL. `*messages` gets the diagnostics (NULL when
/// there are none), and the caller frees them.
#[no_mangle]
pub unsafe extern "C" fn SlAssembleShader(
    text: *const c_char,
    messages: *mut *mut c_char,
) -> *mut bwriter_shader {
    TRACE!("%p, %p\n", text, messages);
    let c = ctx();
    (*c).shader = core::ptr::null_mut();
    (*c).status = PARSE_SUCCESS;
    (*c).messages.size = 0;
    (*c).messages.capacity = 0;
    (*c).line_no = 1;

    let src = core::slice::from_raw_parts(text as *const u8, strlen(text) as usize);
    asmshader_rust::parse(src, &mut Ctx);

    let mut ret = core::ptr::null_mut();
    if (*c).status != PARSE_ERR {
        ret = (*c).shader;
    } else if !(*c).shader.is_null() {
        SlDeleteShader((*c).shader);
    }

    if !messages.is_null() {
        if (*c).messages.size != 0 {
            // Shrink the buffer to the used size
            *messages =
                realloc((*c).messages.string.cast(), (*c).messages.size as usize + 1).cast();
            if (*messages).is_null() {
                ERR!("Out of memory, no messages reported\n");
                free((*c).messages.string.cast());
            }
        } else {
            *messages = core::ptr::null_mut();
        }
    } else if (*c).messages.capacity != 0 {
        free((*c).messages.string.cast());
    }
    ret
}
