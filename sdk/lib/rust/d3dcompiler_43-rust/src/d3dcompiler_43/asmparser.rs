use crate::d3dcompiler_43::bytecodewriter::add_constB;
use crate::d3dcompiler_43::bytecodewriter::add_constF;
use crate::d3dcompiler_43::bytecodewriter::add_constI;
use crate::d3dcompiler_43::bytecodewriter::add_instruction;
use crate::d3dcompiler_43::bytecodewriter::alloc_instr;
use crate::d3dcompiler_43::utils::debug_print_comp;
use crate::d3dcompiler_43::utils::debug_print_dstmod;
use crate::d3dcompiler_43::utils::debug_print_dstreg;
use crate::d3dcompiler_43::utils::debug_print_opcode;
use crate::d3dcompiler_43::utils::debug_print_shift;
use crate::d3dcompiler_43::utils::debug_print_srcmod;
use crate::d3dcompiler_43::utils::debug_print_srcreg;
use crate::d3dcompiler_43::bytecodewriter::record_declaration;
use crate::d3dcompiler_43::bytecodewriter::record_sampler;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut vs_1_reg_allowed: [allowed_reg_type; 8] = [
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 12 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: !(0 as ::core::ffi::c_uint),
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_ADDR as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_RASTOUT as ::core::ffi::c_int as uint32_t,
        count: 3 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_ATTROUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXCRDOUT as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut vs_2_reg_allowed: [allowed_reg_type; 13] = [
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 12 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: !(0 as ::core::ffi::c_uint),
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_ADDR as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTBOOL as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTINT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LOOP as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LABEL as ::core::ffi::c_int as uint32_t,
        count: 2048 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_PREDICATE as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_RASTOUT as ::core::ffi::c_int as uint32_t,
        count: 3 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_ATTROUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXCRDOUT as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut vs_3_reg_allowed: [allowed_reg_type; 12] = [
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: !(0 as ::core::ffi::c_uint),
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_ADDR as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTBOOL as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTINT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LOOP as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LABEL as ::core::ffi::c_int as uint32_t,
        count: 2048 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_PREDICATE as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_SAMPLER as ::core::ffi::c_int as uint32_t,
        count: 4 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_OUTPUT as ::core::ffi::c_int as uint32_t,
        count: 12 as ::core::ffi::c_uint,
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut ps_1_0123_reg_allowed: [allowed_reg_type; 5] = [
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXTURE as ::core::ffi::c_int as uint32_t,
        count: 4 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut ps_1_4_reg_allowed: [allowed_reg_type; 5] = [
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 6 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXTURE as ::core::ffi::c_int as uint32_t,
        count: 6 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut ps_2_0_reg_allowed: [allowed_reg_type; 10] = [
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTINT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTBOOL as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_SAMPLER as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXTURE as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_COLOROUT as ::core::ffi::c_int as uint32_t,
        count: 4 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_DEPTHOUT as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut ps_2_x_reg_allowed: [allowed_reg_type; 12] = [
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTINT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTBOOL as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_PREDICATE as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_SAMPLER as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEXTURE as ::core::ffi::c_int as uint32_t,
        count: 8 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LABEL as ::core::ffi::c_int as uint32_t,
        count: 2048 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_COLOROUT as ::core::ffi::c_int as uint32_t,
        count: 4 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_DEPTHOUT as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut ps_3_reg_allowed: [allowed_reg_type; 13] = [
    allowed_reg_type {
        type_: BWRITERSPR_INPUT as ::core::ffi::c_int as uint32_t,
        count: 10 as ::core::ffi::c_uint,
        reladdr: (TRUE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_TEMP as ::core::ffi::c_int as uint32_t,
        count: 32 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONST as ::core::ffi::c_int as uint32_t,
        count: 224 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTINT as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_CONSTBOOL as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_PREDICATE as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_SAMPLER as ::core::ffi::c_int as uint32_t,
        count: 16 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_MISCTYPE as ::core::ffi::c_int as uint32_t,
        count: 2 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LOOP as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_LABEL as ::core::ffi::c_int as uint32_t,
        count: 2048 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_COLOROUT as ::core::ffi::c_int as uint32_t,
        count: 4 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: BWRITERSPR_DEPTHOUT as ::core::ffi::c_int as uint32_t,
        count: 1 as ::core::ffi::c_uint,
        reladdr: (FALSE as i32),
    },
    allowed_reg_type {
        type_: !(0 as uint32_t),
        count: 0 as ::core::ffi::c_uint,
        reladdr: 0,
    },
];

static mut parser_vs_1: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_vs_1
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_vs_1
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_unsupported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_vs_2: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_vs_2
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_vs_2
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_supported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_vs_3: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_vs_3
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_vs_3
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_supported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_ps_1_0123: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_ps_1_0123
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_ps_1_0123
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_unsupported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_supported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_ps_1_4: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_ps_1_4
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_ps_1_4
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_unsupported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_supported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_ps_2: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_ps_2
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_ps_2
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_unsupported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input_ps_2
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_ps_2_x: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_ps_2_x
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_ps_2_x
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_supported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input_ps_2
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

static mut parser_ps_3: asmparser_backend = unsafe {
    asmparser_backend {
        constF: Some(
            asmparser_constF
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                    ::core::ffi::c_float,
                ) -> (),
        ),
        constI: Some(
            asmparser_constI
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        constB: Some(
            asmparser_constB as unsafe extern "C" fn(*mut asm_parser, uint32_t, BOOL) -> (),
        ),
        dstreg: Some(
            asmparser_dstreg_ps_3
                as unsafe extern "C" fn(*mut asm_parser, *mut instruction, *const shader_reg) -> (),
        ),
        srcreg: Some(
            asmparser_srcreg_ps_3
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    *mut instruction,
                    ::core::ffi::c_int,
                    *const shader_reg,
                ) -> (),
        ),
        predicate: Some(
            asmparser_predicate_supported
                as unsafe extern "C" fn(*mut asm_parser, *const shader_reg) -> (),
        ),
        coissue: Some(asmparser_coissue_unsupported as unsafe extern "C" fn(*mut asm_parser) -> ()),
        dcl_output: Some(
            asmparser_dcl_output_unsupported
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_input: Some(
            asmparser_dcl_input
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    *const shader_reg,
                ) -> (),
        ),
        dcl_sampler: Some(
            asmparser_dcl_sampler
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        end: Some(asmparser_end as unsafe extern "C" fn(*mut asm_parser) -> ()),
        instr: Some(
            asmparser_instr
                as unsafe extern "C" fn(
                    *mut asm_parser,
                    uint32_t,
                    uint32_t,
                    uint32_t,
                    bwriter_comparison_type,
                    *const shader_reg,
                    *const src_regs,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(asmshader) / WINE_DECLARE_DEBUG_CHANNEL(parsed_shader):
// debug-channel macros, no Rust equivalent emitted.

// BWRITERSP_WRITEMASK_0 / BWRITERSP_WRITEMASK_1 (from d3d9 headers)

pub const OT0_REG: u32 = 0;
pub const OT1_REG: u32 = 1;
pub const OT2_REG: u32 = 2;
pub const OT3_REG: u32 = 3;
pub const OT4_REG: u32 = 4;
pub const OT5_REG: u32 = 5;
pub const OT6_REG: u32 = 6;
pub const OT7_REG: u32 = 7;
pub const OPOS_REG: u32 = 8;
pub const OFOG_REG: u32 = 9;
pub const OFOG_WRITEMASK: u32 = BWRITERSP_WRITEMASK_0;
pub const OPTS_REG: u32 = 9;
pub const OPTS_WRITEMASK: u32 = BWRITERSP_WRITEMASK_1;
pub const OD0_REG: u32 = 10;
pub const OD1_REG: u32 = 11;

pub const C0_VARYING: u32 = 0;
pub const C1_VARYING: u32 = 1;
pub const T0_VARYING: u32 = 2;
pub const T1_VARYING: u32 = 3;
pub const T2_VARYING: u32 = 4;
pub const T3_VARYING: u32 = 5;
pub const T4_VARYING: u32 = 6;
pub const T5_VARYING: u32 = 7;
pub const T6_VARYING: u32 = 8;
pub const T7_VARYING: u32 = 9;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct allowed_reg_type {
    pub type_: u32,
    pub count: core::ffi::c_uint,
    pub reladdr: BOOL,
}

unsafe extern "C" fn asmparser_end(This: *mut asm_parser) {
    TRACE!("Finalizing shader\n");
}

unsafe extern "C" fn asmparser_constF(parser: *mut asm_parser, reg: u32, x: f32, y: f32, z: f32, w: f32) {
    if (*parser).shader.is_null() {
        return;
    }
    WINE_TRACE_!(__wine_dbch_parsed_shader, "def c%u, %f, %f, %f, %f\n", reg, x, y, z, w);
    if add_constF((*parser).shader, reg, x, y, z, w) == 0 {
        ERR!("Out of memory.\n");
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_constB(parser: *mut asm_parser, reg: uint32_t, x: BOOL) {
    if (*parser).shader.is_null() {
        return;
    }
    WINE_TRACE_!(__wine_dbch_parsed_shader, "def b%u, %s\n", reg, if x != 0 { b"true\0".as_ptr() } else { b"false\0".as_ptr() } as *const ::core::ffi::c_char);
    if add_constB((*parser).shader, reg, x) == 0 {
        ERR!("Out of memory.\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_constI(
    parser: *mut asm_parser,
    reg: uint32_t,
    x: i32,
    y: i32,
    z: i32,
    w: i32,
) {
    if (*parser).shader.is_null() {
        return;
    }
    WINE_TRACE_!(__wine_dbch_parsed_shader, "def i%u, %d, %d, %d, %d\n", reg, x, y, z, w);
    if add_constI((*parser).shader, reg, x, y, z, w) == 0 {
        ERR!("Out of memory.\n");
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_dcl_output(
    parser: *mut asm_parser,
    usage: uint32_t,
    num: uint32_t,
    reg: *const shader_reg,
) {
    if (*parser).shader.is_null() {
        return;
    }
    if (*(*parser).shader).type_ == ST_PIXEL {
        asmparser_message(
            parser,
            b"Line %u: Output register declared in a pixel shader\n\0" as *const u8 as *const i8,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    if record_declaration(
        (*parser).shader,
        usage,
        num,
        0,
        (TRUE) as BOOL,
        (*reg).regnum as uint32_t,
        (*reg).__bindgen_anon_1.writemask,
        (FALSE) as BOOL,
    ) == 0
    {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_dcl_output_unsupported(
    parser: *mut asm_parser,
    usage: uint32_t,
    num: uint32_t,
    reg: *const shader_reg,
) {
    asmparser_message(
        parser,
        b"Line %u: Output declaration unsupported in this shader version\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*parser).line_no,
    );
    set_parse_status(&raw mut (*parser).status, PARSE_ERR);
}

unsafe extern "C" fn asmparser_dcl_input(
    parser: *mut asm_parser,
    usage: uint32_t,
    num: uint32_t,
    mod_0: uint32_t,
    reg: *const shader_reg,
) {
    let mut instr: instruction = instruction {
        opcode: 0,
        dstmod: 0,
        shift: 0,
        comptype: BWRITER_COMPARISON_NONE,
        has_dst: 0,
        dst: shader_reg {
            type_: 0,
            regnum: 0,
            rel_reg: ::core::ptr::null_mut::<shader_reg>(),
            srcmod: 0,
            __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
        },
        src: ::core::ptr::null_mut::<shader_reg>(),
        num_srcs: 0,
        has_predicate: 0,
        predicate: shader_reg {
            type_: 0,
            regnum: 0,
            rel_reg: ::core::ptr::null_mut::<shader_reg>(),
            srcmod: 0,
            __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
        },
        coissue: 0,
    };
    if (*parser).shader.is_null() {
        return;
    }
    if mod_0 != 0
        && ((*(*parser).shader).type_ as ::core::ffi::c_uint
            != ST_PIXEL as ::core::ffi::c_uint
            || (*(*parser).shader).major_version as ::core::ffi::c_int
                != 3 as ::core::ffi::c_int
            || mod_0 != BWRITERSPDM_MSAMPCENTROID as uint32_t
                && mod_0 != BWRITERSPDM_PARTIALPRECISION as uint32_t)
    {
        asmparser_message(
            parser,
            b"Line %u: Unsupported modifier in dcl instruction\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }
    instr.dstmod = mod_0;
    instr.shift = 0 as uint32_t;
    (*(*parser).funcs)
        .dstreg
        .unwrap_unchecked()(parser, &raw mut instr, reg);
    if record_declaration(
        (*parser).shader,
        usage,
        num,
        mod_0,
        (FALSE as uint32_t) as BOOL,
        (*reg).regnum as uint32_t,
        (*reg).__bindgen_anon_1.writemask,
        (FALSE as uint32_t) as BOOL,
    ) == 0
    {
        WINE_ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_dcl_input_ps_2(
    parser: *mut asm_parser,
    usage: uint32_t,
    num: uint32_t,
    mod_0: uint32_t,
    reg: *const shader_reg,
) {
    let mut instr: instruction = instruction {
        opcode: 0,
        dstmod: 0,
        shift: 0,
        comptype: BWRITER_COMPARISON_NONE,
        has_dst: 0,
        dst: shader_reg {
            type_: 0,
            regnum: 0,
            rel_reg: core::ptr::null_mut::<shader_reg>(),
            srcmod: 0,
            __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
        },
        src: core::ptr::null_mut::<shader_reg>(),
        num_srcs: 0,
        has_predicate: 0,
        predicate: shader_reg {
            type_: 0,
            regnum: 0,
            rel_reg: core::ptr::null_mut::<shader_reg>(),
            srcmod: 0,
            __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
        },
        coissue: 0,
    };
    if (*parser).shader.is_null() {
        return;
    }
    instr.dstmod = mod_0;
    instr.shift = 0;
    (*(*parser).funcs)
        .dstreg
        .unwrap_unchecked()(parser, &raw mut instr, reg);
    if record_declaration(
        (*parser).shader,
        usage,
        num,
        mod_0,
        (FALSE) as BOOL,
        instr.dst.regnum as uint32_t,
        instr.dst.__bindgen_anon_1.writemask,
        (FALSE) as BOOL,
    ) == 0
    {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_dcl_input_unsupported(
    parser: *mut asm_parser,
    usage: uint32_t,
    num: uint32_t,
    mod_0: uint32_t,
    reg: *const shader_reg,
) {
    asmparser_message(
        parser,
        b"Line %u: Input declaration unsupported in this shader version\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*parser).line_no,
    );
    set_parse_status(&raw mut (*parser).status, PARSE_ERR);
}

unsafe extern "C" fn asmparser_dcl_sampler(
    parser: *mut asm_parser,
    samptype: uint32_t,
    mod_: uint32_t,
    regnum: uint32_t,
    line_no: ::core::ffi::c_uint,
) {
    if (*parser).shader.is_null() {
        return;
    }
    if mod_ != 0
        && ((*(*parser).shader).type_ != ST_PIXEL
            || (*(*parser).shader).major_version != 3
            || (mod_ != BWRITERSPDM_MSAMPCENTROID && mod_ != BWRITERSPDM_PARTIALPRECISION))
    {
        asmparser_message(
            parser,
            b"Line %u: Unsupported modifier in dcl instruction\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }
    if record_sampler((*parser).shader, samptype, mod_, regnum) == 0 {
        ERR!(
            "Out of memory\n"
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_dcl_sampler_unsupported(
    parser: *mut asm_parser,
    samptype: uint32_t,
    mod_0: uint32_t,
    regnum: uint32_t,
    line_no: ::core::ffi::c_uint,
) {
    asmparser_message(
        parser,
        b"Line %u: Sampler declaration unsupported in this shader version\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*parser).line_no,
    );
    set_parse_status(&raw mut (*parser).status, PARSE_ERR);
}

unsafe extern "C" fn asmparser_sincos(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    srcs: *const src_regs,
) {
    let mut instr: *mut instruction = core::ptr::null_mut();

    if srcs.is_null() || (*srcs).count != 3 {
        asmparser_message(
            parser,
            b"Line %u: sincos (vs 2) has an incorrect number of source registers\n\0" as *const u8 as *const i8,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    instr = alloc_instr(3);
    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    (*instr).opcode = BWRITERSIO_SINCOS;
    (*instr).dstmod = mod_;
    (*instr).shift = shift;
    (*instr).comptype = 0;

    (*(*parser).funcs).dstreg.unwrap_unchecked()(parser, instr, dst);
    (*(*parser).funcs).srcreg.unwrap_unchecked()(
        parser,
        instr,
        0,
        (&raw const (*srcs).reg as *const shader_reg).offset(0 as isize),
    );
    (*(*parser).funcs).srcreg.unwrap_unchecked()(
        parser,
        instr,
        1,
        (&raw const (*srcs).reg as *const shader_reg).offset(1 as isize),
    );
    (*(*parser).funcs).srcreg.unwrap_unchecked()(
        parser,
        instr,
        2,
        (&raw const (*srcs).reg as *const shader_reg).offset(2 as isize),
    );

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn map_oldps_register(reg: *const shader_reg, tex_varying: BOOL) -> shader_reg {
    let mut ret: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    match (*reg).type_ {
        BWRITERSPR_TEXTURE => {
            if tex_varying != 0 {
                ret = *reg;
                ret.type_ = BWRITERSPR_INPUT as uint32_t;
                match (*reg).regnum {
                    0 => { ret.regnum = T0_VARYING as c_uint; }
                    1 => { ret.regnum = T1_VARYING as c_uint; }
                    2 => { ret.regnum = T2_VARYING as c_uint; }
                    3 => { ret.regnum = T3_VARYING as c_uint; }
                    4 => { ret.regnum = T4_VARYING as c_uint; }
                    5 => { ret.regnum = T5_VARYING as c_uint; }
                    6 => { ret.regnum = T6_VARYING as c_uint; }
                    7 => { ret.regnum = T7_VARYING as c_uint; }
                    _ => {
                        FIXME!("Unexpected TEXTURE register t%u.\n", (*reg).regnum);
                        return *reg;
                    }
                }
                return ret;
            } else {
                ret = *reg;
                ret.type_ = BWRITERSPR_TEMP as uint32_t;
                match (*reg).regnum {
                    0 => { ret.regnum = T0_REG as c_uint; }
                    1 => { ret.regnum = T1_REG as c_uint; }
                    2 => { ret.regnum = T2_REG as c_uint; }
                    3 => { ret.regnum = T3_REG as c_uint; }
                    _ => {
                        FIXME!("Unexpected TEXTURE register t%u.\n", (*reg).regnum);
                        return *reg;
                    }
                }
                return ret;
            }
        }
        _ => return *reg,
    }
}

unsafe extern "C" fn asmparser_texcoord(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    srcs: *const src_regs,
) {
    let mut instr: *mut instruction;

    if !srcs.is_null() {
        asmparser_message(parser, b"Line %u: Source registers in texcoord instruction\n\0".as_ptr() as *const i8, (*parser).line_no);
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    instr = alloc_instr(1);
    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    /* texcoord copies the texture coord data into a temporary register-like
     * readable form. In newer shader models this equals a MOV from v0 to r0,
     * record it as this.
     */
    (*instr).opcode = BWRITERSIO_MOV;
    (*instr).dstmod = mod_ | BWRITERSPDM_SATURATE; /* texcoord clamps to [0;1] */
    (*instr).shift = shift;
    (*instr).comptype = 0;

    ((*(*parser).funcs).dstreg.unwrap_unchecked())(parser, instr, dst);
    /* The src reg needs special care */
    *(*instr).src.offset(0 as isize) = map_oldps_register(dst, (TRUE) as BOOL);

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_texcrd(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    srcs: *const src_regs,
) {
    let mut instr: *mut instruction = core::ptr::null_mut();

    if srcs.is_null() || (*srcs).count != 1 {
        asmparser_message(
            parser,
            "Line %u: Wrong number of source registers in texcrd instruction\n\0".as_ptr() as *const i8,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    instr = alloc_instr(1);
    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    /* The job of texcrd is done by mov in later shader versions */
    (*instr).opcode = BWRITERSIO_MOV;
    (*instr).dstmod = mod_;
    (*instr).shift = shift;
    (*instr).comptype = 0;

    ((*(*parser).funcs).dstreg.unwrap_unchecked())(parser, instr, dst);
    ((*(*parser).funcs).srcreg.unwrap_unchecked())(
        parser,
        instr,
        0,
        (&raw const (*srcs).reg as *const shader_reg).offset(0 as isize),
    );

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_texkill(parser: *mut asm_parser, dst: *const shader_reg) {
    let instr: *mut instruction = alloc_instr(0);

    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    (*instr).opcode = BWRITERSIO_TEXKILL;
    (*instr).dstmod = 0;
    (*instr).shift = 0;
    (*instr).comptype = 0;

    /* Do not run the dst register through the normal
     * register conversion. If used with ps_1_0 to ps_1_3
     * the texture coordinate from that register is used,
     * not the temporary register value. In ps_1_4 and
     * ps_2_0 t0 is always a varying and temporaries can
     * be used with texkill.
     */
    (*instr).dst = map_oldps_register(dst, (TRUE) as BOOL);
    (*instr).has_dst = (TRUE as i32);

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_texhelper(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    src0: *const shader_reg,
) {
    let instr: *mut instruction = alloc_instr(2);

    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
        return;
    }

    (*instr).opcode = BWRITERSIO_TEX;
    (*instr).dstmod = mod_;
    (*instr).shift = shift;
    (*instr).comptype = 0;
    /* The dest register can be mapped normally to a temporary register */
    (((*(*parser).funcs).dstreg).unwrap_unchecked())(parser, instr, dst);
    /* Use the src passed as parameter by the specific instruction handler */
    (*((*instr).src).add((0) as usize)) = *src0;

    /* The 2nd source register is the sampler register with the
     * destination's regnum
     */
    ZeroMemory!(
        core::ptr::addr_of_mut!((*((*instr).src).add((1) as usize))) as *mut core::ffi::c_void,
        core::mem::size_of_val(&(*((*instr).src).add((1) as usize))),
    );
    (*((*instr).src).add((1) as usize)).type_ = BWRITERSPR_SAMPLER;
    (*((*instr).src).add((1) as usize)).regnum = (*dst).regnum;
    (*((*instr).src).add((1) as usize)).__bindgen_anon_1.swizzle = BWRITERVS_NOSWIZZLE;
    (*((*instr).src).add((1) as usize)).srcmod = BWRITERSPSM_NONE;
    (*((*instr).src).add((1) as usize)).rel_reg = core::ptr::null_mut();

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_tex(
    parser: *mut asm_parser,
    mod_0: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
) {
    let mut src: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    src = map_oldps_register(dst, (TRUE) as BOOL);
    asmparser_texhelper(parser, mod_0, shift, dst, core::ptr::addr_of_mut!(src));
}

unsafe extern "C" fn asmparser_texld14(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    srcs: *const src_regs,
) {
    let mut instr: *mut instruction = core::ptr::null_mut();

    if srcs.is_null() || (*srcs).count != 1 {
        asmparser_message(parser, b"Line %u: texld (PS 1.4) has a wrong number of source registers\n\0" as *const u8 as *const i8, (*parser).line_no);
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    instr = alloc_instr(2);
    if instr.is_null() {
        ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    /* This code is recording a texld instruction, not tex. However,
     * texld borrows the opcode of tex
     */
    (*instr).opcode = BWRITERSIO_TEX;
    (*instr).dstmod = mod_;
    (*instr).shift = shift;
    (*instr).comptype = 0;

    ((*(*parser).funcs).dstreg.unwrap_unchecked())(parser, instr, dst);
    ((*(*parser).funcs).srcreg.unwrap_unchecked())(parser, instr, 0, &(*srcs).reg[0 as usize]);

    /* The 2nd source register is the sampler register with the
     * destination's regnum
     */
    ZeroMemory!(&raw mut (*((*instr).src).add(1 as usize)) as *mut _ as *mut core::ffi::c_void, core::mem::size_of_val(&(*((*instr).src).add(1 as usize))));
    (*((*instr).src).add(1 as usize)).type_ = BWRITERSPR_SAMPLER;
    (*((*instr).src).add(1 as usize)).regnum = (*dst).regnum;
    (*((*instr).src).add(1 as usize)).__bindgen_anon_1.swizzle = BWRITERVS_NOSWIZZLE;
    (*((*instr).src).add(1 as usize)).srcmod = BWRITERSPSM_NONE;
    (*((*instr).src).add(1 as usize)).rel_reg = core::ptr::null_mut();

    if add_instruction((*parser).shader, instr) == 0 {
        ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn asmparser_texreg2ar(
    parser: *mut asm_parser,
    mod_0: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    src0: *const shader_reg,
) {
    let mut src: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    src = map_oldps_register(src0, (FALSE) as BOOL);
    /* Supply the correct swizzle */
    src.__bindgen_anon_1.swizzle = BWRITERVS_X_W | BWRITERVS_Y_X | BWRITERVS_Z_X | BWRITERVS_W_X;
    asmparser_texhelper(parser, mod_0, shift, dst, &raw mut src);
}

unsafe extern "C" fn asmparser_texreg2gb(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    src0: *const shader_reg,
) {
    let mut src: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    src = map_oldps_register(src0, (FALSE) as BOOL);
    /* Supply the correct swizzle */
    src.__bindgen_anon_1.swizzle =
        (BWRITERVS_X_Y | BWRITERVS_Y_Z | BWRITERVS_Z_Z | BWRITERVS_W_Z) as uint32_t;
    asmparser_texhelper(parser, mod_, shift, dst, &raw mut src);
}

unsafe extern "C" fn asmparser_texreg2rgb(
    parser: *mut asm_parser,
    mod_: uint32_t,
    shift: uint32_t,
    dst: *const shader_reg,
    src0: *const shader_reg,
) {
    let mut src: shader_reg = map_oldps_register(src0, (FALSE) as BOOL);
    /* Supply the correct swizzle */
    src.__bindgen_anon_1.swizzle = BWRITERVS_X_X | BWRITERVS_Y_Y | BWRITERVS_Z_Z | BWRITERVS_W_Z;
    asmparser_texhelper(parser, mod_, shift, dst, &mut src);
}

unsafe extern "C" fn asmparser_instr(
    parser: *mut asm_parser,
    opcode: uint32_t,
    mod_0: uint32_t,
    shift: uint32_t,
    comp: bwriter_comparison_type,
    dst: *const shader_reg,
    srcs: *const src_regs,
    expectednsrcs: ::core::ffi::c_int,
) {
    let mut src_count: ::core::ffi::c_uint = if !srcs.is_null() {
        (*srcs).count
    } else {
        0
    };
    let mut shader: *mut bwriter_shader = (*parser).shader;
    let mut instr: *mut instruction = ::core::ptr::null_mut::<instruction>();
    let mut firstreg: BOOL = (TRUE) as BOOL;
    let mut i: ::core::ffi::c_uint = 0;

    if (*parser).shader.is_null() {
        return;
    }

    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"asmparser_instr\0" as *const u8 as *const ::core::ffi::c_char,
            562 as ::core::ffi::c_int,
            b"%s%s%s%s \0" as *const u8 as *const ::core::ffi::c_char,
            debug_print_opcode(opcode),
            debug_print_dstmod(mod_0),
            debug_print_shift(shift),
            debug_print_comp(comp as uint32_t),
        );
    }
    if !dst.is_null() {
        if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"asmparser_instr\0" as *const u8 as *const ::core::ffi::c_char,
                565 as ::core::ffi::c_int,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                debug_print_dstreg(dst),
            );
        }
        firstreg = (FALSE) as BOOL;
    }
    i = 0;
    while i < src_count {
        if firstreg == 0 {
            if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"asmparser_instr\0" as *const u8 as *const ::core::ffi::c_char,
                    571 as ::core::ffi::c_int,
                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        } else {
            firstreg = (FALSE) as BOOL;
        }
        if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_2: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
            let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_2,
                __dbch_2,
                b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"asmparser_instr\0" as *const u8 as *const ::core::ffi::c_char,
                573 as ::core::ffi::c_int,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                debug_print_srcreg(
                    (&raw const (*srcs).reg as *const shader_reg).offset(i as isize)
                        as *const shader_reg,
                ),
            );
        }
        i = i.wrapping_add(1);
    }
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_3: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
        let __dbcl_3: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_3,
            __dbch_3,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"asmparser_instr\0" as *const u8 as *const ::core::ffi::c_char,
            575 as ::core::ffi::c_int,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    match opcode {
        BWRITERSIO_SINCOS => {
            if (*(*parser).shader).type_ as ::core::ffi::c_uint
                == ST_VERTEX as ::core::ffi::c_uint
                && (*(*parser).shader).major_version as ::core::ffi::c_int
                    == 2 as ::core::ffi::c_int
            {
                asmparser_sincos(parser, mod_0, shift, dst, srcs);
                return;
            }
        }
        BWRITERSIO_TEXCOORD => {
            if (*shader).type_ as ::core::ffi::c_uint
                == ST_PIXEL as ::core::ffi::c_uint
                && (*shader).major_version as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
                && (*shader).minor_version as ::core::ffi::c_int
                    == 4 as ::core::ffi::c_int
            {
                asmparser_texcrd(parser, mod_0, shift, dst, srcs);
            } else {
                asmparser_texcoord(parser, mod_0, shift, dst, srcs);
            }
            return;
        }
        BWRITERSIO_TEX => {
            if (*shader).type_ as ::core::ffi::c_uint
                == ST_PIXEL as ::core::ffi::c_uint
                && (*shader).major_version as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
            {
                if ((*shader).minor_version as ::core::ffi::c_int)
                    < 4 as ::core::ffi::c_int
                {
                    asmparser_tex(parser, mod_0, shift, dst);
                } else {
                    asmparser_texld14(parser, mod_0, shift, dst, srcs);
                }
                return;
            }
        }
        _ => {}
    }

    if src_count != expectednsrcs as ::core::ffi::c_uint {
        asmparser_message(
            parser,
            b"Line %u: Wrong number of source registers\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    match opcode {
        BWRITERSIO_TEXKILL => {
            asmparser_texkill(parser, dst);
            return;
        }
        BWRITERSIO_TEXREG2AR => {
            asmparser_texreg2ar(
                parser,
                mod_0,
                shift,
                dst,
                (&raw const (*srcs).reg as *const shader_reg)
                    .offset(0 as isize) as *const shader_reg,
            );
            return;
        }
        BWRITERSIO_TEXREG2GB => {
            asmparser_texreg2gb(
                parser,
                mod_0,
                shift,
                dst,
                (&raw const (*srcs).reg as *const shader_reg)
                    .offset(0 as isize) as *const shader_reg,
            );
            return;
        }
        BWRITERSIO_TEXREG2RGB => {
            asmparser_texreg2rgb(
                parser,
                mod_0,
                shift,
                dst,
                (&raw const (*srcs).reg as *const shader_reg)
                    .offset(0 as isize) as *const shader_reg,
            );
            return;
        }
        _ => {}
    }

    instr = alloc_instr(src_count);
    if instr.is_null() {
        WINE_ERR!("Error allocating memory for the instruction\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }

    (*instr).opcode = opcode;
    (*instr).dstmod = mod_0;
    (*instr).shift = shift;
    (*instr).comptype = comp;
    if !dst.is_null() {
        (*(*parser).funcs)
            .dstreg
            .unwrap_unchecked()(parser, instr, dst);
    }
    i = 0;
    while i < src_count {
        (*(*parser).funcs)
            .srcreg
            .unwrap_unchecked()(
            parser,
            instr,
            i as ::core::ffi::c_int,
            (&raw const (*srcs).reg as *const shader_reg).offset(i as isize) as *const shader_reg,
        );
        i = i.wrapping_add(1);
    }

    if add_instruction((*parser).shader, instr) == 0 {
        WINE_ERR!("Out of memory\n");
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn map_oldvs_register(reg: *const shader_reg) -> shader_reg {
    let mut ret: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    match (*reg).type_ {
        BWRITERSPR_RASTOUT => {
            ret = *reg;
            ret.type_ = BWRITERSPR_OUTPUT as uint32_t;
            match (*reg).regnum {
                BWRITERSRO_POSITION => {
                    ret.regnum = OPOS_REG as ::core::ffi::c_uint;
                }
                BWRITERSRO_FOG => {
                    ret.regnum = OFOG_REG as ::core::ffi::c_uint;
                    ret.__bindgen_anon_1.writemask = OFOG_WRITEMASK as uint32_t;
                }
                BWRITERSRO_POINT_SIZE => {
                    ret.regnum = OPTS_REG as ::core::ffi::c_uint;
                    ret.__bindgen_anon_1.writemask = OPTS_WRITEMASK as uint32_t;
                }
                _ => {
                    WINE_FIXME!("Unhandled RASTOUT register %u.\n", (*reg).regnum);
                    return *reg;
                }
            }
            return ret;
        }
        BWRITERSPR_TEXCRDOUT => {
            ret = *reg;
            ret.type_ = BWRITERSPR_OUTPUT as uint32_t;
            match (*reg).regnum {
                0 => { ret.regnum = OT0_REG as ::core::ffi::c_uint; }
                1 => { ret.regnum = OT1_REG as ::core::ffi::c_uint; }
                2 => { ret.regnum = OT2_REG as ::core::ffi::c_uint; }
                3 => { ret.regnum = OT3_REG as ::core::ffi::c_uint; }
                4 => { ret.regnum = OT4_REG as ::core::ffi::c_uint; }
                5 => { ret.regnum = OT5_REG as ::core::ffi::c_uint; }
                6 => { ret.regnum = OT6_REG as ::core::ffi::c_uint; }
                7 => { ret.regnum = OT7_REG as ::core::ffi::c_uint; }
                _ => {
                    WINE_FIXME!("Unhandled TEXCRDOUT regnum %u.\n", (*reg).regnum);
                    return *reg;
                }
            }
            return ret;
        }
        BWRITERSPR_ATTROUT => {
            ret = *reg;
            ret.type_ = BWRITERSPR_OUTPUT as uint32_t;
            match (*reg).regnum {
                0 => { ret.regnum = OD0_REG as ::core::ffi::c_uint; }
                1 => { ret.regnum = OD1_REG as ::core::ffi::c_uint; }
                _ => {
                    WINE_FIXME!("Unhandled ATTROUT regnum %u.\n", (*reg).regnum);
                    return *reg;
                }
            }
            return ret;
        }
        _ => return *reg,
    }
}

unsafe extern "C" fn check_legacy_srcmod(parser: *mut asm_parser, srcmod: uint32_t) {
    if srcmod == BWRITERSPSM_BIAS || srcmod == BWRITERSPSM_BIASNEG ||
            srcmod == BWRITERSPSM_SIGN || srcmod == BWRITERSPSM_SIGNNEG ||
            srcmod == BWRITERSPSM_COMP || srcmod == BWRITERSPSM_X2 ||
            srcmod == BWRITERSPSM_X2NEG || srcmod == BWRITERSPSM_DZ ||
            srcmod == BWRITERSPSM_DW
    {
        asmparser_message(
            parser,
            b"Line %u: Source modifier %s not supported in this shader version\n\0".as_ptr() as *const core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcmod(srcmod),
        );
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
}

unsafe extern "C" fn check_abs_srcmod(parser: *mut asm_parser, srcmod: uint32_t) {
    if srcmod == BWRITERSPSM_ABS || srcmod == BWRITERSPSM_ABSNEG {
        asmparser_message(
            parser,
            b"Line %u: Source modifier %s not supported in this shader version\n\0".as_ptr() as *const core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcmod(srcmod),
        );
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
}

unsafe extern "C" fn check_loop_swizzle(parser: *mut asm_parser, src: *const shader_reg) {
    if ((*src).type_ == BWRITERSPR_LOOP && (*src).__bindgen_anon_1.swizzle != BWRITERVS_NOSWIZZLE)
        || (!(*src).rel_reg.is_null()
            && (*(*src).rel_reg).type_ == BWRITERSPR_LOOP
            && (*(*src).rel_reg).__bindgen_anon_1.swizzle != BWRITERVS_NOSWIZZLE)
    {
        asmparser_message(
            parser,
            b"Line %u: Swizzle not allowed on aL register\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn check_shift_dstmod(parser: *mut asm_parser, shift: uint32_t) {
    if shift != 0 {
        asmparser_message(
            parser,
            b"Line %u: Shift modifiers not supported in this shader version\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
}

unsafe extern "C" fn check_ps_dstmod(parser: *mut asm_parser, dstmod: uint32_t) {
    if dstmod == BWRITERSPDM_PARTIALPRECISION || dstmod == BWRITERSPDM_MSAMPCENTROID {
        asmparser_message(
            parser,
            b"Line %u: Instruction modifier %s not supported in this shader version\n\0"
                .as_ptr() as *const core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstmod(dstmod),
        );
        set_parse_status(
            core::ptr::addr_of_mut!((*parser).status),
            PARSE_ERR,
        );
    }
}

unsafe extern "C" fn check_reg_type(
    reg: *const shader_reg,
    allowed: *const allowed_reg_type,
) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (*allowed.offset(i as isize)).type_ != !(0 as uint32_t) {
        if (*reg).type_ == (*allowed.offset(i as isize)).type_ {
            if !(*reg).rel_reg.is_null() {
                if (*allowed.offset(i as isize)).reladdr != 0 {
                    return TRUE as BOOL;
                }
                return FALSE as BOOL;
            }
            if (*reg).regnum < (*allowed.offset(i as isize)).count {
                return TRUE as BOOL;
            }
            return FALSE as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return FALSE as BOOL;
}

unsafe extern "C" fn asmparser_srcreg_vs_1(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: i32,
    src: *const shader_reg,
) {
    let mut reg: shader_reg;

    if check_reg_type(src, &raw const vs_1_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in VS 1\n\0".as_ptr() as *const i8,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_legacy_srcmod(parser, (*src).srcmod);
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldvs_register(src);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_vs_2(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: ::core::ffi::c_int,
    src: *const shader_reg,
) {
    let mut reg: shader_reg;

    if check_reg_type(src, &raw const vs_2_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in VS 2\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_loop_swizzle(parser, src);
    check_legacy_srcmod(parser, (*src).srcmod);
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldvs_register(src);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_vs_3(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: ::core::ffi::c_int,
    src: *const shader_reg,
) {
    if check_reg_type(src, &raw const vs_3_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in VS 3.0\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_loop_swizzle(parser, src);
    check_legacy_srcmod(parser, (*src).srcmod);
    *(*instr).src.offset(num as isize) = *src;
}

unsafe extern "C" fn asmparser_srcreg_ps_1_0123(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: i32,
    src: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };

    if check_reg_type(src, &raw const ps_1_0123_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in <== PS 1.3\n\0" as *const u8
                as *const i8,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldps_register(src, (FALSE) as BOOL);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_ps_1_4(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: ::core::ffi::c_int,
    src: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    if check_reg_type(src, &raw const ps_1_4_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in PS 1.4\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldps_register(src, (TRUE) as BOOL);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_ps_2(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: ::core::ffi::c_int,
    src: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    if check_reg_type(src, core::ptr::addr_of!(ps_2_0_reg_allowed) as *const allowed_reg_type) == 0
    {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in PS 2.0\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
    }
    check_legacy_srcmod(parser, (*src).srcmod);
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldps_register(src, (TRUE) as BOOL);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_ps_2_x(
    parser: *mut asm_parser,
    instr: *mut instruction,
    num: ::core::ffi::c_int,
    src: *const shader_reg,
) {
    let mut reg: shader_reg;

    if check_reg_type(src, &raw const ps_2_x_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in PS 2.x\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_legacy_srcmod(parser, (*src).srcmod);
    check_abs_srcmod(parser, (*src).srcmod);
    reg = map_oldps_register(src, (TRUE) as BOOL);
    *(*instr).src.offset(num as isize) = reg;
}

unsafe extern "C" fn asmparser_srcreg_ps_3(
    mut parser: *mut asm_parser,
    mut instr: *mut instruction,
    mut num: ::core::ffi::c_int,
    mut src: *const shader_reg,
) {
    if check_reg_type(src, &raw const ps_3_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Source register %s not supported in PS 3.0\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_srcreg(src),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_loop_swizzle(parser, src);
    check_legacy_srcmod(parser, (*src).srcmod);
    *(*instr).src.offset(num as isize) = *src;
}

unsafe extern "C" fn asmparser_dstreg_vs_1(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    if check_reg_type(dst, &raw const vs_1_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in VS 1\n\0" as *const u8
                as *const i8,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_ps_dstmod(parser, (*instr).dstmod);
    check_shift_dstmod(parser, (*instr).shift);
    reg = map_oldvs_register(dst);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_vs_2(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    let mut reg: shader_reg;
    if check_reg_type(dst, &raw const vs_2_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in VS 2.0\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_ps_dstmod(parser, (*instr).dstmod);
    check_shift_dstmod(parser, (*instr).shift);
    reg = map_oldvs_register(dst);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_vs_3(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    if check_reg_type(dst, &raw const vs_3_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in VS 3.0\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_ps_dstmod(parser, (*instr).dstmod);
    check_shift_dstmod(parser, (*instr).shift);
    (*instr).dst = *dst;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_ps_1_0123(
    mut parser: *mut asm_parser,
    mut instr: *mut instruction,
    mut dst: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    if check_reg_type(dst, &raw const ps_1_0123_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in PS 1\n\0" as *const u8
                as *const core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    reg = map_oldps_register(dst, (FALSE) as BOOL);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_ps_1_4(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    if check_reg_type(dst, &raw const ps_1_4_reg_allowed as *const allowed_reg_type) == 0
    {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in PS 1\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    reg = map_oldps_register(dst, (TRUE) as BOOL);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_ps_2(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    let mut reg: shader_reg;

    if check_reg_type(dst, &raw const ps_2_0_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in PS 2.0\n\0" as *const u8
                as *const i8,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_shift_dstmod(parser, (*instr).shift);
    reg = map_oldps_register(dst, (TRUE) as BOOL);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_ps_2_x(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    let mut reg: shader_reg;

    if check_reg_type(dst, &raw const ps_2_x_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in PS 2.x\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_shift_dstmod(parser, (*instr).shift);
    reg = map_oldps_register(dst, (TRUE) as BOOL);
    (*instr).dst = reg;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_dstreg_ps_3(
    parser: *mut asm_parser,
    instr: *mut instruction,
    dst: *const shader_reg,
) {
    if check_reg_type(dst, &raw const ps_3_reg_allowed as *const allowed_reg_type) == 0 {
        asmparser_message(
            parser,
            b"Line %u: Destination register %s not supported in PS 3.0\n\0" as *const u8
                as *const core::ffi::c_char,
            (*parser).line_no,
            debug_print_dstreg(dst),
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
    }
    check_shift_dstmod(parser, (*instr).shift);
    (*instr).dst = *dst;
    (*instr).has_dst = (TRUE as i32);
}

unsafe extern "C" fn asmparser_predicate_supported(parser: *mut asm_parser, predicate: *const shader_reg) {
    if (*parser).shader.is_null() {
        return;
    }
    if (*(*parser).shader).num_instrs == 0 {
        asmparser_message(
            parser,
            b"Line %u: Predicate on the first shader instruction\n\0".as_ptr() as *const i8,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }
    /* Set the predicate of the last instruction added to the shader. */
    (**(*(*parser).shader)
        .instr
        .offset((*(*parser).shader).num_instrs.wrapping_sub(1) as isize))
    .has_predicate = (TRUE as i32);
    (**(*(*parser).shader)
        .instr
        .offset((*(*parser).shader).num_instrs.wrapping_sub(1) as isize))
    .predicate = *predicate;
}

unsafe extern "C" fn asmparser_predicate_unsupported(
    parser: *mut asm_parser,
    predicate: *const shader_reg,
) {
    asmparser_message(
        parser,
        b"Line %u: Predicate not supported in < VS 2.0 or PS 2.x\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*parser).line_no,
    );
    set_parse_status(core::ptr::addr_of_mut!((*parser).status), PARSE_ERR);
}

unsafe extern "C" fn asmparser_coissue_supported(parser: *mut asm_parser) {
    if (*parser).shader.is_null() {
        return;
    }
    if (*(*parser).shader).num_instrs == 0 {
        asmparser_message(
            parser,
            b"Line %u: Coissue flag on the first shader instruction\n\0".as_ptr() as *const i8,
            (*parser).line_no,
        );
        set_parse_status(&raw mut (*parser).status, PARSE_ERR);
        return;
    }
    /* Set the coissue flag of the last instruction added to the shader. */
    (**(*(*parser).shader)
        .instr
        .offset(((*(*parser).shader).num_instrs - 1) as isize))
        .coissue = (TRUE as i32);
}

unsafe extern "C" fn asmparser_coissue_unsupported(parser: *mut asm_parser) {
    asmparser_message(
        parser,
        b"Line %u: Coissue is only supported in pixel shaders versions <= 1.4\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*parser).line_no,
    );
    set_parse_status(&raw mut (*parser).status, PARSE_ERR);
}

unsafe extern "C" fn gen_oldvs_output(shader: *mut bwriter_shader) {
    record_declaration(shader, BWRITERDECLUSAGE_POSITION, 0, 0, (TRUE) as BOOL, OPOS_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 0, 0, (TRUE) as BOOL, OT0_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 1, 0, (TRUE) as BOOL, OT1_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 2, 0, (TRUE) as BOOL, OT2_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 3, 0, (TRUE) as BOOL, OT3_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 4, 0, (TRUE) as BOOL, OT4_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 5, 0, (TRUE) as BOOL, OT5_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 6, 0, (TRUE) as BOOL, OT6_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 7, 0, (TRUE) as BOOL, OT7_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_FOG, 0, 0, (TRUE) as BOOL, OFOG_REG, OFOG_WRITEMASK, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_PSIZE, 0, 0, (TRUE) as BOOL, OPTS_REG, OPTS_WRITEMASK, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_COLOR, 0, 0, (TRUE) as BOOL, OD0_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_COLOR, 1, 0, (TRUE) as BOOL, OD1_REG, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
}

unsafe extern "C" fn gen_oldps_input(shader: *mut bwriter_shader, texcoords: uint32_t) {
    let mut at: u8 = match texcoords {
        8 => 0,
        7 => 1,
        6 => 2,
        5 => 3,
        4 => 4,
        3 => 5,
        2 => 6,
        1 => 7,
        _ => 8,
    };
    loop {
        match at {
            0 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 7, 0, (FALSE) as BOOL, T7_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 1;
                continue;
            }
            1 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 6, 0, (FALSE) as BOOL, T6_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 2;
                continue;
            }
            2 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 5, 0, (FALSE) as BOOL, T5_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 3;
                continue;
            }
            3 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 4, 0, (FALSE) as BOOL, T4_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 4;
                continue;
            }
            4 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 3, 0, (FALSE) as BOOL, T3_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 5;
                continue;
            }
            5 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 2, 0, (FALSE) as BOOL, T2_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 6;
                continue;
            }
            6 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 1, 0, (FALSE) as BOOL, T1_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                at = 7;
                continue;
            }
            7 => {
                record_declaration(shader, BWRITERDECLUSAGE_TEXCOORD, 0, 0, (FALSE) as BOOL, T0_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
                break;
            }
            _ => break,
        }
    }
    record_declaration(shader, BWRITERDECLUSAGE_COLOR, 0, 0, (FALSE) as BOOL, C0_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
    record_declaration(shader, BWRITERDECLUSAGE_COLOR, 1, 0, (FALSE) as BOOL, C1_VARYING, BWRITERSP_WRITEMASK_ALL, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn create_vs10_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_parsed_shader);
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"create_vs10_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1438 as ::core::ffi::c_int,
            b"vs_1_0\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>() as size_t) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }
    (*(*ret).shader).type_ = ST_VERTEX;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = core::ptr::addr_of!(parser_vs_1);
    gen_oldvs_output((*ret).shader);
}
#[no_mangle]
pub unsafe extern "C" fn create_vs11_parser(ret: *mut asm_parser) {
    WINE_TRACE_!(__wine_dbch_parsed_shader, "vs_1_1\n");

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_VERTEX;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 1;
    (*ret).funcs = core::ptr::addr_of!(parser_vs_1);
    gen_oldvs_output((*ret).shader);
}
#[no_mangle]
pub unsafe extern "C" fn create_vs20_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"create_vs20_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1472 as ::core::ffi::c_int,
            b"vs_2_0\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>() as size_t) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(&raw mut (*ret).status, PARSE_ERR);
        return;
    }
    (*(*ret).shader).type_ = ST_VERTEX;
    (*(*ret).shader).major_version = 2;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = &raw const parser_vs_2;
    gen_oldvs_output((*ret).shader);
}

#[no_mangle]
pub unsafe extern "C" fn create_vs2x_parser(ret: *mut asm_parser) {
    WINE_TRACE_!(__wine_dbch_parsed_shader, "vs_2_x\n");

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_VERTEX;
    (*(*ret).shader).major_version = 2;
    (*(*ret).shader).minor_version = 1;
    (*ret).funcs = core::ptr::addr_of!(parser_vs_2);
    gen_oldvs_output((*ret).shader);
}
#[no_mangle]
pub unsafe extern "C" fn create_vs30_parser(ret: *mut asm_parser) {
    WINE_TRACE_!(__wine_dbch_parsed_shader,"vs_3_0\n");
    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_VERTEX;
    (*(*ret).shader).major_version = 3;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = core::ptr::addr_of!(parser_vs_3);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps10_parser(ret: *mut asm_parser) {
    if true {
        WINE_TRACE_!(__wine_dbch_parsed_shader, "ps_1_0\n");
    }

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = core::ptr::addr_of!(parser_ps_1_0123);
    gen_oldps_input((*ret).shader, 4);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps11_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const i8,
            b"create_ps11_parser\0" as *const u8 as *const i8,
            1539 as i32,
            b"ps_1_1\n\0" as *const u8 as *const i8,
        );
    }

    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>() as usize) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(&raw mut (*ret).status, PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 1;
    (*ret).funcs = &raw const parser_ps_1_0123;
    gen_oldps_input((*ret).shader, 4);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps12_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_parsed_shader);
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"create_ps12_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1556 as ::core::ffi::c_int,
            b"ps_1_2\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>() as size_t) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }
    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 2;
    (*ret).funcs = core::ptr::addr_of!(parser_ps_1_0123);
    gen_oldps_input((*ret).shader, 4);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps13_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch_parsed_shader);
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"asmparser.c\0".as_ptr() as *const i8,
            b"create_ps13_parser\0".as_ptr() as *const i8,
            1573i32,
            b"ps_1_3\n\0".as_ptr() as *const i8,
        );
    }

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 3;
    (*ret).funcs = core::ptr::addr_of!(parser_ps_1_0123);
    gen_oldps_input((*ret).shader, 4);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps14_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = &mut __wine_dbch_parsed_shader;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"asmparser.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"create_ps14_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1590 as ::core::ffi::c_int,
            b"ps_1_4\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>()) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(&raw mut (*ret).status, PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 1;
    (*(*ret).shader).minor_version = 4;
    (*ret).funcs = &raw const parser_ps_1_4;
    gen_oldps_input((*ret).shader, 6);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps20_parser(ret: *mut asm_parser) {
    WINE_TRACE_!(__wine_dbch_parsed_shader, "ps_2_0\n");

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>() as usize) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 2;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = core::ptr::addr_of!(parser_ps_2);
    gen_oldps_input((*ret).shader, 8);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps2x_parser(ret: *mut asm_parser) {
    if __wine_dbch_parsed_shader.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = &raw mut __wine_dbch_parsed_shader;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dcompiler_43/asmparser.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"create_ps2x_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1624 as ::core::ffi::c_int,
            b"ps_2_x\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*ret).shader = calloc(
        1,
        (core::mem::size_of::<bwriter_shader>() as size_t) as _,
    ) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        WINE_ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(&raw mut (*ret).status, PARSE_ERR);
        return;
    }
    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 2;
    (*(*ret).shader).minor_version = 1;
    (*ret).funcs = &raw const parser_ps_2_x;
    gen_oldps_input((*ret).shader, 8);
}
#[no_mangle]
pub unsafe extern "C" fn create_ps30_parser(ret: *mut asm_parser) {
    WINE_TRACE_!(__wine_dbch_parsed_shader, "ps_3_0\n");

    (*ret).shader = calloc(1, (core::mem::size_of::<bwriter_shader>()) as _) as *mut bwriter_shader;
    if (*ret).shader.is_null() {
        ERR!("Failed to allocate memory for the shader\n");
        set_parse_status(core::ptr::addr_of_mut!((*ret).status), PARSE_ERR);
        return;
    }

    (*(*ret).shader).type_ = ST_PIXEL;
    (*(*ret).shader).major_version = 3;
    (*(*ret).shader).minor_version = 0;
    (*ret).funcs = core::ptr::addr_of!(parser_ps_3);
}
