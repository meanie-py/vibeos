use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub type_: shader_type,
    pub major: ::core::ffi::c_uchar,
    pub minor: ::core::ffi::c_uchar,
    pub backend: *const bytecode_backend,
}

static mut vs_1_x_handlers: [instr_handler_table; 27] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SLT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DST as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LIT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut vs_1_x_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            vs_1_x_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            vs_1_x_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            vs_12_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_1_x_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const vs_1_x_handlers as *const instr_handler_table,
    }
};

static mut ps_1_0123_handlers: [instr_handler_table; 26] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_ps_1_0123_mov
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CND as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CMP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXKILL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_ps_1_0123_texld
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXBEM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXBEML as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x2PAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x3PAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x3SPEC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x3VSPEC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x3TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x2DEPTH as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXM3x2TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXDP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXDP3TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut ps_1_0123_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            ps_1_x_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            ps_1_0123_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            ps_1_0123_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_1_x_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const ps_1_0123_handlers as *const instr_handler_table,
    }
};

static mut ps_1_4_handlers: [instr_handler_table; 17] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_ps_1_4_mov
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CND as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CMP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXKILL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_ps_1_4_texld
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXDEPTH as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BEM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_PHASE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut ps_1_4_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            ps_1_4_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            ps_1_4_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            ps_1_4_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_1_x_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const ps_1_4_handlers as *const instr_handler_table,
    }
};

static mut vs_2_0_handlers: [instr_handler_table; 46] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SLT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DST as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LIT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOVA as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALLNZ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_REP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDREP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LABEL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ELSE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDIF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RET as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDLOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut vs_2_0_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            vs_2_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            vs_2_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            vs_12_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const vs_2_0_handlers as *const instr_handler_table,
    }
};

static mut vs_2_x_handlers: [instr_handler_table; 51] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SLT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DST as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LIT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOVA as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALLNZ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_REP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDREP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LABEL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IFC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ELSE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDIF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAK as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RET as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDLOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SETP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut vs_2_x_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            vs_2_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            vs_2_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            vs_12_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const vs_2_x_handlers as *const instr_handler_table,
    }
};

static mut ps_2_0_handlers: [instr_handler_table; 35] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP2ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CMP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXKILL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut ps_2_0_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            ps_2_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            ps_2_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            ps_2_0_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const ps_2_0_handlers as *const instr_handler_table,
    }
};

static mut ps_2_x_handlers: [instr_handler_table; 52] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP2ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CMP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALLNZ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_REP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDREP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LABEL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IFC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ELSE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDIF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAK as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RET as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXKILL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DSX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DSY as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SETP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut ps_2_x_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            ps_2_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            ps_2_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            ps_2_0_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const ps_2_x_handlers as *const instr_handler_table,
    }
};

static mut vs_3_handlers: [instr_handler_table; 52] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SLT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DST as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SGN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LIT as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOVA as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALLNZ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_REP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDREP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LABEL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IFC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ELSE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDIF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAK as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RET as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDLOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SETP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut vs_3_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            sm_3_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            sm_3_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            sm_3_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const vs_3_handlers as *const instr_handler_table,
    }
};

static mut ps_3_handlers: [instr_handler_table; 55] = unsafe {
    [
        instr_handler_table {
            opcode: BWRITERSIO_ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MOV as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SUB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MUL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RCP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RSQ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MIN as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_MAX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ABS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOG as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_EXPP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOGP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LRP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_FRC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CRS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_NRM as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SINCOS as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M4x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x4 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x3 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_M3x2 as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_POW as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DP2ADD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CMP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_CALLNZ as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_REP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDREP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LABEL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_IFC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ELSE as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDIF as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAK as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKC as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_LOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_RET as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_ENDLOOP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_SETP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_BREAKP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDP as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDB as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXKILL as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DSX as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_DSY as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_TEXLDD as ::core::ffi::c_int as uint32_t,
            func: Some(
                instr_handler
                    as unsafe extern "C" fn(
                        *mut bc_writer,
                        *const instruction,
                        *mut bytecode_buffer,
                    ) -> (),
            ),
        },
        instr_handler_table {
            opcode: BWRITERSIO_END as ::core::ffi::c_int as uint32_t,
            func: None,
        },
    ]
};

static mut ps_3_backend: bytecode_backend = unsafe {
    bytecode_backend {
        header: Some(
            sm_3_header
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const bwriter_shader,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        end: Some(
            end as unsafe extern "C" fn(
                *mut bc_writer,
                *const bwriter_shader,
                *mut bytecode_buffer,
            ) -> (),
        ),
        srcreg: Some(
            sm_3_srcreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        dstreg: Some(
            sm_3_dstreg
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const shader_reg,
                    *mut bytecode_buffer,
                    uint32_t,
                    uint32_t,
                ) -> (),
        ),
        opcode: Some(
            sm_2_opcode
                as unsafe extern "C" fn(
                    *mut bc_writer,
                    *const instruction,
                    uint32_t,
                    *mut bytecode_buffer,
                ) -> (),
        ),
        instructions: &raw const ps_3_handlers as *const instr_handler_table,
    }
};

static mut shader_backends: [C2RustUnnamed_18; 13] = unsafe {
    [
        C2RustUnnamed_18 {
            type_: ST_VERTEX,
            major: 1 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const vs_1_x_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_VERTEX,
            major: 1 as ::core::ffi::c_uchar,
            minor: 1 as ::core::ffi::c_uchar,
            backend: &raw const vs_1_x_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_VERTEX,
            major: 2 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const vs_2_0_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_VERTEX,
            major: 2 as ::core::ffi::c_uchar,
            minor: 1 as ::core::ffi::c_uchar,
            backend: &raw const vs_2_x_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_VERTEX,
            major: 3 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const vs_3_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 1 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const ps_1_0123_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 1 as ::core::ffi::c_uchar,
            minor: 1 as ::core::ffi::c_uchar,
            backend: &raw const ps_1_0123_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 1 as ::core::ffi::c_uchar,
            minor: 2 as ::core::ffi::c_uchar,
            backend: &raw const ps_1_0123_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 1 as ::core::ffi::c_uchar,
            minor: 3 as ::core::ffi::c_uchar,
            backend: &raw const ps_1_0123_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 1 as ::core::ffi::c_uchar,
            minor: 4 as ::core::ffi::c_uchar,
            backend: &raw const ps_1_4_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 2 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const ps_2_0_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 2 as ::core::ffi::c_uchar,
            minor: 1 as ::core::ffi::c_uchar,
            backend: &raw const ps_2_x_backend,
        },
        C2RustUnnamed_18 {
            type_: ST_PIXEL,
            major: 3 as ::core::ffi::c_uchar,
            minor: 0 as ::core::ffi::c_uchar,
            backend: &raw const ps_3_backend,
        },
    ]
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct bytecode_buffer {
    pub data: *mut u32,
    pub size: u32,
    pub alloc_size: u32,
    pub state: HRESULT,
}
pub type PBYTECODE_BUFFER = *mut bytecode_buffer;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct bc_writer {
    pub funcs: *const bytecode_backend,
    pub shader: *const bwriter_shader,
    pub state: HRESULT,
    pub oPos_regnum: u32,
    pub oD_regnum: [u32; 2],
    pub oT_regnum: [u32; 8],
    pub oFog_regnum: u32,
    pub oFog_mask: u32,
    pub oPts_regnum: u32,
    pub oPts_mask: u32,
    pub t_regnum: [u32; 8],
    pub v_regnum: [u32; 2],
}
pub type PBC_WRITER = *mut bc_writer;

pub type instr_writer = Option<
    unsafe extern "C" fn(
        writer: *mut bc_writer,
        instr: *const instruction,
        buffer: *mut bytecode_buffer,
    ),
>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct instr_handler_table {
    pub opcode: u32,
    pub func: instr_writer,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct bytecode_backend {
    pub header: Option<
        unsafe extern "C" fn(
            writer: *mut bc_writer,
            shader: *const bwriter_shader,
            buffer: *mut bytecode_buffer,
        ),
    >,
    pub end: Option<
        unsafe extern "C" fn(
            writer: *mut bc_writer,
            shader: *const bwriter_shader,
            buffer: *mut bytecode_buffer,
        ),
    >,
    pub srcreg: Option<
        unsafe extern "C" fn(
            writer: *mut bc_writer,
            reg: *const shader_reg,
            buffer: *mut bytecode_buffer,
        ),
    >,
    pub dstreg: Option<
        unsafe extern "C" fn(
            writer: *mut bc_writer,
            reg: *const shader_reg,
            buffer: *mut bytecode_buffer,
            shift: u32,
            mod_: u32,
        ),
    >,
    pub opcode: Option<
        unsafe extern "C" fn(
            writer: *mut bc_writer,
            instr: *const instruction,
            token: u32,
            buffer: *mut bytecode_buffer,
        ),
    >,
    pub instructions: *const instr_handler_table,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct shader_backend_entry {
    pub type_: shader_type,
    pub major: u8,
    pub minor: u8,
    pub backend: *const bytecode_backend,
}

unsafe extern "C" fn array_reserve(elements: *mut *mut c_void, capacity: *mut c_uint, count: c_uint, size: c_uint) -> BOOL {
    let mut max_capacity: c_uint;
    let mut new_capacity: c_uint;
    let mut new_elements: *mut c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = !0 / size;
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = if 8 > *capacity { 8 } else { *capacity };
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity *= 2;
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, (new_capacity * size) as size_t);
    if new_elements.is_null() {
        ERR!("Failed to allocate memory.\n");
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn alloc_instr(srcs: ::core::ffi::c_uint) -> *mut instruction {
    let ret: *mut instruction =
        calloc((1 as size_t) as _, (::core::mem::size_of::<instruction>() as size_t) as _) as *mut instruction;
    if ret.is_null() {
        ERR!("Failed to allocate memory for an instruction structure\n");
        return ::core::ptr::null_mut::<instruction>();
    }

    if srcs != 0 {
        (*ret).src = calloc(
            (1 as size_t) as _,
            ((srcs as size_t).wrapping_mul(::core::mem::size_of::<shader_reg>() as size_t)) as _,
        ) as *mut shader_reg;
        if (*ret).src.is_null() {
            ERR!("Failed to allocate memory for instruction registers\n");
            free(ret as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<instruction>();
        }
        (*ret).num_srcs = srcs;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn add_instruction(shader: *mut bwriter_shader, instr: *mut instruction) -> BOOL {
    if shader.is_null() {
        return (FALSE) as BOOL;
    }

    if array_reserve(
        &raw mut (*shader).instr as *mut *mut core::ffi::c_void,
        &raw mut (*shader).instr_alloc_size,
        (*shader).num_instrs.wrapping_add(1 as u32),
        core::mem::size_of::<*mut instruction>() as u32,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    *(*shader).instr.offset((*shader).num_instrs as isize) = instr;
    (*shader).num_instrs = (*shader).num_instrs.wrapping_add(1);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn add_constF(shader: *mut bwriter_shader, reg: uint32_t, x: ::core::ffi::c_float, y: ::core::ffi::c_float, z: ::core::ffi::c_float, w: ::core::ffi::c_float) -> BOOL {
    let mut newconst: *mut constant;

    if (*shader).num_cf != 0 {
        let mut newarray: *mut *mut constant;
        newarray = realloc(
            (*shader).constF as *mut core::ffi::c_void,
            core::mem::size_of::<*mut constant>() * ((*shader).num_cf + 1) as usize,
        ) as *mut *mut constant;
        if newarray.is_null() {
            ERR!("Failed to grow the constants array\n");
            return (FALSE) as BOOL;
        }
        (*shader).constF = newarray;
    } else {
        (*shader).constF = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<*mut constant>()) as _,
        ) as *mut *mut constant;
        if (*shader).constF.is_null() {
            ERR!("Failed to allocate the constants array\n");
            return (FALSE) as BOOL;
        }
    }

    newconst = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<constant>()) as _,
    ) as *mut constant;
    if newconst.is_null() {
        ERR!("Failed to allocate a new constant\n");
        return (FALSE) as BOOL;
    }
    (*newconst).regnum = reg;
    (*newconst).value[0 as usize].f = x;
    (*newconst).value[1 as usize].f = y;
    (*newconst).value[2 as usize].f = z;
    (*newconst).value[3 as usize].f = w;
    *(*shader).constF.offset((*shader).num_cf as isize) = newconst;

    (*shader).num_cf += 1;
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn add_constI(shader: *mut bwriter_shader, reg: uint32_t, x: ::core::ffi::c_int, y: ::core::ffi::c_int, z: ::core::ffi::c_int, w: ::core::ffi::c_int) -> BOOL {
    let mut newconst: *mut constant = core::ptr::null_mut();

    if (*shader).num_ci != 0 {
        let mut newarray: *mut *mut constant = core::ptr::null_mut();
        newarray = realloc((*shader).constI as *mut core::ffi::c_void, core::mem::size_of::<*mut constant>().wrapping_mul(((*shader).num_ci + 1) as usize)) as *mut *mut constant;
        if newarray.is_null() {
            ERR!("Failed to grow the constants array\n");
            return (FALSE) as BOOL;
        }
        (*shader).constI = newarray;
    } else {
        (*shader).constI = calloc((1 as usize) as _, (core::mem::size_of::<*mut constant>()) as _) as *mut *mut constant;
        if (*shader).constI.is_null() {
            ERR!("Failed to allocate the constants array\n");
            return (FALSE) as BOOL;
        }
    }

    newconst = calloc((1 as usize) as _, (core::mem::size_of::<constant>()) as _) as *mut constant;
    if newconst.is_null() {
        ERR!("Failed to allocate a new constant\n");
        return (FALSE) as BOOL;
    }
    (*newconst).regnum = reg;
    (*newconst).value[0 as usize].i = x;
    (*newconst).value[1 as usize].i = y;
    (*newconst).value[2 as usize].i = z;
    (*newconst).value[3 as usize].i = w;
    *(*shader).constI.offset((*shader).num_ci as isize) = newconst;

    (*shader).num_ci = (*shader).num_ci.wrapping_add(1);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_constB(shader: *mut bwriter_shader, reg: uint32_t, x: BOOL) -> BOOL {
    let mut newconst: *mut constant = core::ptr::null_mut();

    if (*shader).num_cb != 0 {
        let mut newarray: *mut *mut constant = core::ptr::null_mut();
        newarray = realloc(
            (*shader).constB as *mut core::ffi::c_void,
            (core::mem::size_of::<*mut constant>() as usize)
                .wrapping_mul(((*shader).num_cb + 1 as u32) as usize),
        ) as *mut *mut constant;
        if newarray.is_null() {
            ERR!("Failed to grow the constants array\n");
            return (FALSE) as BOOL;
        }
        (*shader).constB = newarray;
    } else {
        (*shader).constB = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<*mut constant>() as usize) as _,
        ) as *mut *mut constant;
        if (*shader).constB.is_null() {
            ERR!("Failed to allocate the constants array\n");
            return (FALSE) as BOOL;
        }
    }

    newconst = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<constant>() as usize) as _,
    ) as *mut constant;
    if newconst.is_null() {
        ERR!("Failed to allocate a new constant\n");
        return (FALSE) as BOOL;
    }
    (*newconst).regnum = reg;
    (*newconst).value[0 as usize].b = x;
    *(*shader).constB.offset((*shader).num_cb as isize) = newconst;

    (*shader).num_cb += 1;
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn record_declaration(shader: *mut bwriter_shader, usage: uint32_t, usage_idx: uint32_t, mod_: uint32_t, output: BOOL, regnum: uint32_t, writemask: uint32_t, builtin: BOOL) -> BOOL {
    let mut decl: *mut *mut declaration = core::ptr::null_mut();
    let mut i: u32;
    let mut num: *mut u32 = core::ptr::null_mut();

    if shader.is_null() {
        return (FALSE) as BOOL;
    }

    if output != 0 {
        num = core::ptr::addr_of_mut!((*shader).num_outputs);
        decl = core::ptr::addr_of_mut!((*shader).outputs);
    } else {
        num = core::ptr::addr_of_mut!((*shader).num_inputs);
        decl = core::ptr::addr_of_mut!((*shader).inputs);
    }

    if *num == 0 {
        *decl = calloc(1, (core::mem::size_of::<declaration>()) as _) as *mut declaration;
        if (*decl).is_null() {
            ERR!("Error allocating declarations array\n");
            return (FALSE) as BOOL;
        }
    } else {
        let mut newdecl: *mut declaration;

        i = 0;
        while i < *num {
            if (*(*decl).add(i as usize)).regnum == regnum
                && ((*(*decl).add(i as usize)).writemask & writemask) != 0
            {
                WARN!(
                    "Declaration of register %u already exists, writemask match 0x%x\n",
                    regnum,
                    (*(*decl).add(i as usize)).writemask & writemask
                );
            }
            i += 1;
        }

        newdecl = realloc(
            *decl as *mut core::ffi::c_void,
            core::mem::size_of::<declaration>() * ((*num) as usize + 1),
        ) as *mut declaration;
        if newdecl.is_null() {
            ERR!("Error reallocating declarations array\n");
            return (FALSE) as BOOL;
        }
        *decl = newdecl;
    }

    (*(*decl).add(*num as usize)).usage = usage;
    (*(*decl).add(*num as usize)).usage_idx = usage_idx;
    (*(*decl).add(*num as usize)).regnum = regnum;
    (*(*decl).add(*num as usize)).mod_ = mod_;
    (*(*decl).add(*num as usize)).writemask = writemask;
    (*(*decl).add(*num as usize)).builtin = builtin;
    *num += 1;

    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "C" fn record_sampler(shader: *mut bwriter_shader, samptype: uint32_t, mod_: uint32_t, regnum: uint32_t) -> BOOL {
    let mut i: u32;

    if shader.is_null() {
        return (FALSE) as BOOL;
    }

    if (*shader).num_samplers == 0 {
        (*shader).samplers = calloc(
            1,
            (core::mem::size_of::<samplerdecl>()) as _,
        ) as *mut samplerdecl;
        if (*shader).samplers.is_null() {
            ERR!("Error allocating samplers array\n");
            return (FALSE) as BOOL;
        }
    } else {
        let newarray: *mut samplerdecl;

        i = 0;
        while i < (*shader).num_samplers {
            if (*(*shader).samplers.offset(i as isize)).regnum == regnum {
                WARN!("Sampler %u already declared\n", regnum);
                // This is not an error as far as the assembler is concerned.
                // Direct3D might refuse to load the compiled shader though
            }
            i += 1;
        }

        newarray = realloc(
            (*shader).samplers as *mut core::ffi::c_void,
            core::mem::size_of::<samplerdecl>() * ((*shader).num_samplers + 1) as usize,
        ) as *mut samplerdecl;
        if newarray.is_null() {
            ERR!("Error reallocating samplers array\n");
            return (FALSE) as BOOL;
        }
        (*shader).samplers = newarray;
    }

    (*(*shader).samplers.offset((*shader).num_samplers as isize)).type_ = samptype;
    (*(*shader).samplers.offset((*shader).num_samplers as isize)).mod_ = mod_;
    (*(*shader).samplers.offset((*shader).num_samplers as isize)).regnum = regnum;
    (*shader).num_samplers += 1;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn allocate_buffer() -> *mut bytecode_buffer {
    let mut ret: *mut bytecode_buffer = core::ptr::null_mut::<bytecode_buffer>();
    ret = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<bytecode_buffer>() as size_t) as _,
    ) as *mut bytecode_buffer;
    if ret.is_null() {
        return core::ptr::null_mut::<bytecode_buffer>();
    }
    (*ret).state = S_OK;
    return ret;
}

unsafe extern "C" fn put_u32(buffer: *mut bytecode_buffer, value: uint32_t) {
    if (*buffer).state < 0 {
        return;
    }

    if array_reserve(
        &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).alloc_size,
        (*buffer).size.wrapping_add(1 as ::core::ffi::c_uint),
        ::core::mem::size_of::<uint32_t>() as ::core::ffi::c_uint,
    ) == 0
    {
        (*buffer).state = E_OUTOFMEMORY;
        return;
    }

    let fresh = (*buffer).size;
    (*buffer).size = (*buffer).size.wrapping_add(1);
    *(*buffer).data.offset(fresh as isize) = value;
}

unsafe extern "C" fn sm1_version(shader: *const bwriter_shader) -> uint32_t {
    match (*shader).type_ {
        ST_VERTEX => {
            return D3DVS_VERSION!((*shader).major_version, (*shader).minor_version);
        }
        ST_PIXEL => {
            return D3DPS_VERSION!((*shader).major_version, (*shader).minor_version);
        }
        _ => {
            ERR!("Invalid shader type %#x.\n", (*shader).type_);
            return 0;
        }
    }
}

unsafe extern "C" fn d3d9_swizzle(bwriter_swizzle: uint32_t) -> uint32_t {
    let mut ret: uint32_t = 0;

    if (bwriter_swizzle & BWRITERVS_X_X) == BWRITERVS_X_X { ret |= D3DVS_X_X; }
    if (bwriter_swizzle & BWRITERVS_X_Y) == BWRITERVS_X_Y { ret |= D3DVS_X_Y; }
    if (bwriter_swizzle & BWRITERVS_X_Z) == BWRITERVS_X_Z { ret |= D3DVS_X_Z; }
    if (bwriter_swizzle & BWRITERVS_X_W) == BWRITERVS_X_W { ret |= D3DVS_X_W; }

    if (bwriter_swizzle & BWRITERVS_Y_X) == BWRITERVS_Y_X { ret |= D3DVS_Y_X; }
    if (bwriter_swizzle & BWRITERVS_Y_Y) == BWRITERVS_Y_Y { ret |= D3DVS_Y_Y; }
    if (bwriter_swizzle & BWRITERVS_Y_Z) == BWRITERVS_Y_Z { ret |= D3DVS_Y_Z; }
    if (bwriter_swizzle & BWRITERVS_Y_W) == BWRITERVS_Y_W { ret |= D3DVS_Y_W; }

    if (bwriter_swizzle & BWRITERVS_Z_X) == BWRITERVS_Z_X { ret |= D3DVS_Z_X; }
    if (bwriter_swizzle & BWRITERVS_Z_Y) == BWRITERVS_Z_Y { ret |= D3DVS_Z_Y; }
    if (bwriter_swizzle & BWRITERVS_Z_Z) == BWRITERVS_Z_Z { ret |= D3DVS_Z_Z; }
    if (bwriter_swizzle & BWRITERVS_Z_W) == BWRITERVS_Z_W { ret |= D3DVS_Z_W; }

    if (bwriter_swizzle & BWRITERVS_W_X) == BWRITERVS_W_X { ret |= D3DVS_W_X; }
    if (bwriter_swizzle & BWRITERVS_W_Y) == BWRITERVS_W_Y { ret |= D3DVS_W_Y; }
    if (bwriter_swizzle & BWRITERVS_W_Z) == BWRITERVS_W_Z { ret |= D3DVS_W_Z; }
    if (bwriter_swizzle & BWRITERVS_W_W) == BWRITERVS_W_W { ret |= D3DVS_W_W; }

    return ret;
}

unsafe extern "C" fn d3d9_writemask(bwriter_writemask: uint32_t) -> uint32_t {
    let mut ret: uint32_t = 0;

    if bwriter_writemask & BWRITERSP_WRITEMASK_0 != 0 { ret |= D3DSP_WRITEMASK_0; }
    if bwriter_writemask & BWRITERSP_WRITEMASK_1 != 0 { ret |= D3DSP_WRITEMASK_1; }
    if bwriter_writemask & BWRITERSP_WRITEMASK_2 != 0 { ret |= D3DSP_WRITEMASK_2; }
    if bwriter_writemask & BWRITERSP_WRITEMASK_3 != 0 { ret |= D3DSP_WRITEMASK_3; }

    return ret;
}

unsafe extern "C" fn d3d9_srcmod(bwriter_srcmod: uint32_t) -> uint32_t {
    match bwriter_srcmod {
        BWRITERSPSM_NONE => return D3DSPSM_NONE,
        BWRITERSPSM_NEG => return D3DSPSM_NEG,
        BWRITERSPSM_BIAS => return D3DSPSM_BIAS,
        BWRITERSPSM_BIASNEG => return D3DSPSM_BIASNEG,
        BWRITERSPSM_SIGN => return D3DSPSM_SIGN,
        BWRITERSPSM_SIGNNEG => return D3DSPSM_SIGNNEG,
        BWRITERSPSM_COMP => return D3DSPSM_COMP,
        BWRITERSPSM_X2 => return D3DSPSM_X2,
        BWRITERSPSM_X2NEG => return D3DSPSM_X2NEG,
        BWRITERSPSM_DZ => return D3DSPSM_DZ,
        BWRITERSPSM_DW => return D3DSPSM_DW,
        BWRITERSPSM_ABS => return D3DSPSM_ABS,
        BWRITERSPSM_ABSNEG => return D3DSPSM_ABSNEG,
        BWRITERSPSM_NOT => return D3DSPSM_NOT,
        _ => {
            WINE_FIXME!("Unhandled BWRITERSPSM token %#x.\n", bwriter_srcmod);
            return 0;
        }
    }
}

unsafe extern "C" fn d3d9_dstmod(mut bwriter_mod: uint32_t) -> uint32_t {
    let mut ret: uint32_t = 0;

    if bwriter_mod & BWRITERSPDM_SATURATE != 0 {
        ret |= D3DSPDM_SATURATE;
    }
    if bwriter_mod & BWRITERSPDM_PARTIALPRECISION != 0 {
        ret |= D3DSPDM_PARTIALPRECISION;
    }
    if bwriter_mod & BWRITERSPDM_MSAMPCENTROID != 0 {
        ret |= D3DSPDM_MSAMPCENTROID;
    }

    return ret;
}

unsafe extern "C" fn d3d9_comparetype(asmshader_comparetype: uint32_t) -> uint32_t {
    match asmshader_comparetype {
        BWRITER_COMPARISON_GT => return D3DSPC_GT,
        BWRITER_COMPARISON_EQ => return D3DSPC_EQ,
        BWRITER_COMPARISON_GE => return D3DSPC_GE,
        BWRITER_COMPARISON_LT => return D3DSPC_LT,
        BWRITER_COMPARISON_NE => return D3DSPC_NE,
        BWRITER_COMPARISON_LE => return D3DSPC_LE,
        _ => {
            FIXME!("Unexpected BWRITER_COMPARISON type %#x.\n", asmshader_comparetype);
            return 0;
        }
    }
}

unsafe extern "C" fn d3d9_sampler(bwriter_sampler: uint32_t) -> uint32_t {
    if bwriter_sampler == BWRITERSTT_UNKNOWN { return D3DSTT_UNKNOWN; }
    if bwriter_sampler == BWRITERSTT_1D { return D3DSTT_1D; }
    if bwriter_sampler == BWRITERSTT_2D { return D3DSTT_2D; }
    if bwriter_sampler == BWRITERSTT_CUBE { return D3DSTT_CUBE; }
    if bwriter_sampler == BWRITERSTT_VOLUME { return D3DSTT_VOLUME; }

    0
}

unsafe extern "C" fn d3d9_register(mut bwriter_register: uint32_t) -> uint32_t {
    if bwriter_register == BWRITERSPR_TEMP {
        return D3DSPR_TEMP;
    }
    if bwriter_register == BWRITERSPR_INPUT {
        return D3DSPR_INPUT;
    }
    if bwriter_register == BWRITERSPR_CONST {
        return D3DSPR_CONST;
    }
    if bwriter_register == BWRITERSPR_ADDR {
        return D3DSPR_ADDR;
    }
    if bwriter_register == BWRITERSPR_TEXTURE {
        return D3DSPR_TEXTURE;
    }
    if bwriter_register == BWRITERSPR_RASTOUT {
        return D3DSPR_RASTOUT;
    }
    if bwriter_register == BWRITERSPR_ATTROUT {
        return D3DSPR_ATTROUT;
    }
    if bwriter_register == BWRITERSPR_TEXCRDOUT {
        return D3DSPR_TEXCRDOUT;
    }
    if bwriter_register == BWRITERSPR_OUTPUT {
        return D3DSPR_OUTPUT;
    }
    if bwriter_register == BWRITERSPR_CONSTINT {
        return D3DSPR_CONSTINT;
    }
    if bwriter_register == BWRITERSPR_COLOROUT {
        return D3DSPR_COLOROUT;
    }
    if bwriter_register == BWRITERSPR_DEPTHOUT {
        return D3DSPR_DEPTHOUT;
    }
    if bwriter_register == BWRITERSPR_SAMPLER {
        return D3DSPR_SAMPLER;
    }
    if bwriter_register == BWRITERSPR_CONSTBOOL {
        return D3DSPR_CONSTBOOL;
    }
    if bwriter_register == BWRITERSPR_LOOP {
        return D3DSPR_LOOP;
    }
    if bwriter_register == BWRITERSPR_MISCTYPE {
        return D3DSPR_MISCTYPE;
    }
    if bwriter_register == BWRITERSPR_LABEL {
        return D3DSPR_LABEL;
    }
    if bwriter_register == BWRITERSPR_PREDICATE {
        return D3DSPR_PREDICATE;
    }
    return !0;
}

unsafe extern "C" fn d3d9_opcode(bwriter_opcode: uint32_t) -> uint32_t {
    match bwriter_opcode {
        BWRITERSIO_NOP => return D3DSIO_NOP,
        BWRITERSIO_MOV => return D3DSIO_MOV,
        BWRITERSIO_ADD => return D3DSIO_ADD,
        BWRITERSIO_SUB => return D3DSIO_SUB,
        BWRITERSIO_MAD => return D3DSIO_MAD,
        BWRITERSIO_MUL => return D3DSIO_MUL,
        BWRITERSIO_RCP => return D3DSIO_RCP,
        BWRITERSIO_RSQ => return D3DSIO_RSQ,
        BWRITERSIO_DP3 => return D3DSIO_DP3,
        BWRITERSIO_DP4 => return D3DSIO_DP4,
        BWRITERSIO_MIN => return D3DSIO_MIN,
        BWRITERSIO_MAX => return D3DSIO_MAX,
        BWRITERSIO_SLT => return D3DSIO_SLT,
        BWRITERSIO_SGE => return D3DSIO_SGE,
        BWRITERSIO_EXP => return D3DSIO_EXP,
        BWRITERSIO_LOG => return D3DSIO_LOG,
        BWRITERSIO_LIT => return D3DSIO_LIT,
        BWRITERSIO_DST => return D3DSIO_DST,
        BWRITERSIO_LRP => return D3DSIO_LRP,
        BWRITERSIO_FRC => return D3DSIO_FRC,
        BWRITERSIO_M4x4 => return D3DSIO_M4x4,
        BWRITERSIO_M4x3 => return D3DSIO_M4x3,
        BWRITERSIO_M3x4 => return D3DSIO_M3x4,
        BWRITERSIO_M3x3 => return D3DSIO_M3x3,
        BWRITERSIO_M3x2 => return D3DSIO_M3x2,
        BWRITERSIO_CALL => return D3DSIO_CALL,
        BWRITERSIO_CALLNZ => return D3DSIO_CALLNZ,
        BWRITERSIO_LOOP => return D3DSIO_LOOP,
        BWRITERSIO_RET => return D3DSIO_RET,
        BWRITERSIO_ENDLOOP => return D3DSIO_ENDLOOP,
        BWRITERSIO_LABEL => return D3DSIO_LABEL,
        BWRITERSIO_DCL => return D3DSIO_DCL,
        BWRITERSIO_POW => return D3DSIO_POW,
        BWRITERSIO_CRS => return D3DSIO_CRS,
        BWRITERSIO_SGN => return D3DSIO_SGN,
        BWRITERSIO_ABS => return D3DSIO_ABS,
        BWRITERSIO_NRM => return D3DSIO_NRM,
        BWRITERSIO_SINCOS => return D3DSIO_SINCOS,
        BWRITERSIO_REP => return D3DSIO_REP,
        BWRITERSIO_ENDREP => return D3DSIO_ENDREP,
        BWRITERSIO_IF => return D3DSIO_IF,
        BWRITERSIO_IFC => return D3DSIO_IFC,
        BWRITERSIO_ELSE => return D3DSIO_ELSE,
        BWRITERSIO_ENDIF => return D3DSIO_ENDIF,
        BWRITERSIO_BREAK => return D3DSIO_BREAK,
        BWRITERSIO_BREAKC => return D3DSIO_BREAKC,
        BWRITERSIO_MOVA => return D3DSIO_MOVA,
        BWRITERSIO_DEFB => return D3DSIO_DEFB,
        BWRITERSIO_DEFI => return D3DSIO_DEFI,

        BWRITERSIO_TEXCOORD => return D3DSIO_TEXCOORD,
        BWRITERSIO_TEXKILL => return D3DSIO_TEXKILL,
        BWRITERSIO_TEX => return D3DSIO_TEX,
        BWRITERSIO_TEXBEM => return D3DSIO_TEXBEM,
        BWRITERSIO_TEXBEML => return D3DSIO_TEXBEML,
        BWRITERSIO_TEXREG2AR => return D3DSIO_TEXREG2AR,
        BWRITERSIO_TEXREG2GB => return D3DSIO_TEXREG2GB,
        BWRITERSIO_TEXM3x2PAD => return D3DSIO_TEXM3x2PAD,
        BWRITERSIO_TEXM3x2TEX => return D3DSIO_TEXM3x2TEX,
        BWRITERSIO_TEXM3x3PAD => return D3DSIO_TEXM3x3PAD,
        BWRITERSIO_TEXM3x3TEX => return D3DSIO_TEXM3x3TEX,
        BWRITERSIO_TEXM3x3SPEC => return D3DSIO_TEXM3x3SPEC,
        BWRITERSIO_TEXM3x3VSPEC => return D3DSIO_TEXM3x3VSPEC,
        BWRITERSIO_EXPP => return D3DSIO_EXPP,
        BWRITERSIO_LOGP => return D3DSIO_LOGP,
        BWRITERSIO_CND => return D3DSIO_CND,
        BWRITERSIO_DEF => return D3DSIO_DEF,
        BWRITERSIO_TEXREG2RGB => return D3DSIO_TEXREG2RGB,
        BWRITERSIO_TEXDP3TEX => return D3DSIO_TEXDP3TEX,
        BWRITERSIO_TEXM3x2DEPTH => return D3DSIO_TEXM3x2DEPTH,
        BWRITERSIO_TEXDP3 => return D3DSIO_TEXDP3,
        BWRITERSIO_TEXM3x3 => return D3DSIO_TEXM3x3,
        BWRITERSIO_TEXDEPTH => return D3DSIO_TEXDEPTH,
        BWRITERSIO_CMP => return D3DSIO_CMP,
        BWRITERSIO_BEM => return D3DSIO_BEM,
        BWRITERSIO_DP2ADD => return D3DSIO_DP2ADD,
        BWRITERSIO_DSX => return D3DSIO_DSX,
        BWRITERSIO_DSY => return D3DSIO_DSY,
        BWRITERSIO_TEXLDD => return D3DSIO_TEXLDD,
        BWRITERSIO_SETP => return D3DSIO_SETP,
        BWRITERSIO_TEXLDL => return D3DSIO_TEXLDL,
        BWRITERSIO_BREAKP => return D3DSIO_BREAKP,

        BWRITERSIO_PHASE => return D3DSIO_PHASE,
        BWRITERSIO_COMMENT => return D3DSIO_COMMENT,
        BWRITERSIO_END => return D3DSIO_END,

        BWRITERSIO_TEXLDP => return D3DSIO_TEX | D3DSI_TEXLD_PROJECT,
        BWRITERSIO_TEXLDB => return D3DSIO_TEX | D3DSI_TEXLD_BIAS,

        _ => {
            FIXME!("Unhandled BWRITERSIO token %#x.\n", bwriter_opcode);
            return !0;
        }
    }
}

unsafe extern "C" fn d3dsp_register(
    mut type_0: D3DSHADER_PARAM_REGISTER_TYPE,
    mut num: uint32_t,
) -> uint32_t {
    return ((type_0 as uint32_t) << D3DSP_REGTYPE_SHIFT & D3DSP_REGTYPE_MASK)
        | ((type_0 as uint32_t) << D3DSP_REGTYPE_SHIFT2 & D3DSP_REGTYPE_MASK2)
        | (num & D3DSP_REGNUM_MASK);
}

unsafe extern "C" fn write_declarations(
    writer: *mut bc_writer,
    buffer: *mut bytecode_buffer,
    decls: *const declaration,
    num: ::core::ffi::c_uint,
    type_0: uint32_t,
) {
    let mut instr_dcl: uint32_t = D3DSIO_DCL;
    let mut token: uint32_t;
    let mut i: ::core::ffi::c_uint;
    let mut reg: shader_reg = core::mem::zeroed();

    ZeroMemory!(
        &raw mut reg as *mut ::core::ffi::c_void,
        core::mem::size_of::<shader_reg>() as size_t,
    );

    if (*(*writer).shader).major_version as ::core::ffi::c_int > 1 {
        instr_dcl |= (2 as uint32_t) << D3DSI_INSTLENGTH_SHIFT;
    }

    i = 0;
    while i < num {
        if (*decls.offset(i as isize)).builtin != 0 {
            i = i.wrapping_add(1);
            continue;
        }

        /* Write the DCL instruction */
        put_u32(buffer, instr_dcl);

        /* Write the usage and index */
        token = (1 as uint32_t) << 31; /* Bit 31 of non-instruction opcodes is 1 */
        token |= ((*decls.offset(i as isize)).usage << D3DSP_DCL_USAGE_SHIFT) & D3DSP_DCL_USAGE_MASK;
        token |= ((*decls.offset(i as isize)).usage_idx << D3DSP_DCL_USAGEINDEX_SHIFT) & D3DSP_DCL_USAGEINDEX_MASK;
        put_u32(buffer, token);

        /* Write the dest register */
        reg.type_ = type_0;
        reg.regnum = (*decls.offset(i as isize)).regnum as ::core::ffi::c_uint;
        reg.__bindgen_anon_1.writemask = (*decls.offset(i as isize)).writemask;
        (*(*writer).funcs)
            .dstreg
            .unwrap_unchecked()(
            writer,
            &raw mut reg,
            buffer,
            0 as uint32_t,
            (*decls.offset(i as isize)).mod_,
        );

        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn write_const(
    consts: *mut *mut constant,
    num: ::core::ffi::c_int,
    opcode: uint32_t,
    reg_type: uint32_t,
    buffer: *mut bytecode_buffer,
    len: BOOL,
) {
    let reg: uint32_t = (1 << 31)
        | d3dsp_register(reg_type as D3DSHADER_PARAM_REGISTER_TYPE, 0) as uint32_t
        | D3DSP_WRITEMASK_ALL;
    let mut instr_def: uint32_t = opcode;
    let mut i: ::core::ffi::c_uint = 0;

    if len != 0 {
        if opcode == D3DSIO_DEFB {
            instr_def |= (2 as uint32_t) << D3DSI_INSTLENGTH_SHIFT;
        } else {
            instr_def |= (5 as uint32_t) << D3DSI_INSTLENGTH_SHIFT;
        }
    }

    i = 0 as ::core::ffi::c_uint;
    while i < num as ::core::ffi::c_uint {
        put_u32(buffer, instr_def);

        put_u32(
            buffer,
            reg | ((**consts.offset(i as isize)).regnum & D3DSP_REGNUM_MASK),
        );
        put_u32(
            buffer,
            (**consts.offset(i as isize)).value[0 as usize].d,
        );
        if opcode != D3DSIO_DEFB {
            put_u32(
                buffer,
                (**consts.offset(i as isize)).value[1 as usize].d,
            );
            put_u32(
                buffer,
                (**consts.offset(i as isize)).value[2 as usize].d,
            );
            put_u32(
                buffer,
                (**consts.offset(i as isize)).value[3 as usize].d,
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn write_constF(
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
    len: BOOL,
) {
    write_const(
        (*shader).constF,
        (*shader).num_cf as ::core::ffi::c_int,
        D3DSIO_DEF,
        D3DSPR_CONST,
        buffer,
        len,
    );
}

unsafe extern "C" fn vs_find_builtin_varyings(writer: *mut bc_writer, shader: *const bwriter_shader) -> HRESULT {
    let mut usage: uint32_t;
    let mut usage_idx: uint32_t;
    let mut writemask: uint32_t;
    let mut regnum: uint32_t;
    let mut i: ::core::ffi::c_uint;

    i = 0 as ::core::ffi::c_uint;
    while i < (*shader).num_outputs {
        if (*(*shader).outputs.offset(i as isize)).builtin == 0 {
            i = i.wrapping_add(1);
            continue;
        }

        usage = (*(*shader).outputs.offset(i as isize)).usage;
        usage_idx = (*(*shader).outputs.offset(i as isize)).usage_idx;
        writemask = (*(*shader).outputs.offset(i as isize)).writemask;
        regnum = (*(*shader).outputs.offset(i as isize)).regnum;

        match usage {
            BWRITERDECLUSAGE_POSITION | BWRITERDECLUSAGE_POSITIONT => {
                if usage_idx > 0 as uint32_t {
                    WARN!("dcl_position%u not supported in sm 1/2 shaders.\n", usage_idx);
                    return E_INVALIDARG;
                }
                (*writer).oPos_regnum = regnum;
            }

            BWRITERDECLUSAGE_COLOR => {
                if usage_idx > 1 as uint32_t {
                    WARN!("dcl_color%u not supported in sm 1/2 shaders.\n", usage_idx);
                    return E_INVALIDARG;
                }
                if writemask != BWRITERSP_WRITEMASK_ALL as uint32_t {
                    WARN!("Only WRITEMASK_ALL is supported on color in sm 1/2\n");
                    return E_INVALIDARG;
                }
                (*writer).oD_regnum[usage_idx as usize] = regnum;
            }

            BWRITERDECLUSAGE_TEXCOORD => {
                if usage_idx >= 8 as uint32_t {
                    WARN!("dcl_color%u not supported in sm 1/2 shaders.\n", usage_idx);
                    return E_INVALIDARG;
                }
                if writemask != (BWRITERSP_WRITEMASK_0 as uint32_t)
                    && writemask != (BWRITERSP_WRITEMASK_0 | BWRITERSP_WRITEMASK_1) as uint32_t
                    && writemask != (BWRITERSP_WRITEMASK_0 | BWRITERSP_WRITEMASK_1 | BWRITERSP_WRITEMASK_2) as uint32_t
                    && writemask != (BWRITERSP_WRITEMASK_ALL) as uint32_t
                {
                    WARN!("Partial writemasks not supported on texture coordinates in sm 1 and 2\n");
                    return E_INVALIDARG;
                }
                (*writer).oT_regnum[usage_idx as usize] = regnum;
            }

            BWRITERDECLUSAGE_PSIZE => {
                if usage_idx > 0 as uint32_t {
                    WARN!("dcl_psize%u not supported in sm 1/2 shaders.\n", usage_idx);
                    return E_INVALIDARG;
                }
                (*writer).oPts_regnum = regnum;
                (*writer).oPts_mask = writemask;
            }

            BWRITERDECLUSAGE_FOG => {
                if usage_idx > 0 as uint32_t {
                    WARN!("dcl_fog%u not supported in sm 1 shaders.\n", usage_idx);
                    return E_INVALIDARG;
                }
                if writemask != BWRITERSP_WRITEMASK_0 as uint32_t
                    && writemask != BWRITERSP_WRITEMASK_1 as uint32_t
                    && writemask != BWRITERSP_WRITEMASK_2 as uint32_t
                    && writemask != BWRITERSP_WRITEMASK_3 as uint32_t
                {
                    WARN!("Unsupported fog writemask\n");
                    return E_INVALIDARG;
                }
                (*writer).oFog_regnum = regnum;
                (*writer).oFog_mask = writemask;
            }

            _ => {
                WARN!("Varying type %u is not supported in shader model 1.x.\n", usage);
                return E_INVALIDARG;
            }
        }

        i = i.wrapping_add(1);
    }

    S_OK
}

unsafe extern "C" fn vs_1_x_header(This: *mut bc_writer, shader: *const bwriter_shader, buffer: *mut bytecode_buffer) {
    let mut hr: HRESULT;

    if (*shader).num_ci != 0 || (*shader).num_cb != 0 {
        WARN!("Int and bool constants are not supported in shader model 1 shaders\n");
        WARN!("Got %u int and %u boolean constants\n", (*shader).num_ci, (*shader).num_cb);
        (*This).state = E_INVALIDARG;
        return;
    }

    hr = vs_find_builtin_varyings(This, shader);
    if hr < 0 {
        (*This).state = hr;
        return;
    }

    write_declarations(This, buffer, (*shader).inputs, (*shader).num_inputs, BWRITERSPR_INPUT);
    write_constF(shader, buffer, (FALSE) as BOOL);
}

unsafe extern "C" fn find_ps_builtin_semantics(
    writer: *mut bc_writer,
    shader: *const bwriter_shader,
    texcoords: uint32_t,
) -> HRESULT {
    let mut usage: uint32_t = 0;
    let mut usage_idx: uint32_t = 0;
    let mut writemask: uint32_t = 0;
    let mut regnum: uint32_t = 0;
    let mut i: ::core::ffi::c_uint;

    (*writer).v_regnum[0 as usize] = -(1 as i32) as uint32_t;
    (*writer).v_regnum[1 as usize] = -(1 as i32) as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while i < 8 as ::core::ffi::c_uint {
        (*writer).t_regnum[i as usize] = -(1 as i32) as uint32_t;
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*shader).num_inputs {
        if (*(*shader).inputs.offset(i as isize)).builtin == 0 {
            i = i.wrapping_add(1);
            continue;
        }

        usage = (*(*shader).inputs.offset(i as isize)).usage;
        usage_idx = (*(*shader).inputs.offset(i as isize)).usage_idx;
        writemask = (*(*shader).inputs.offset(i as isize)).writemask;
        regnum = (*(*shader).inputs.offset(i as isize)).regnum;

        match usage {
            BWRITERDECLUSAGE_COLOR => {
                if usage_idx > 1 as uint32_t {
                    WARN!(
                        "dcl_color%u not supported in sm 1 shaders\n",
                        usage_idx
                    );
                    return E_INVALIDARG as HRESULT;
                }
                if writemask != BWRITERSP_WRITEMASK_ALL as uint32_t {
                    WARN!("Only WRITEMASK_ALL is supported on color in sm 1\n");
                    return E_INVALIDARG as HRESULT;
                }

                (*writer).v_regnum[usage_idx as usize] = regnum;
            }

            BWRITERDECLUSAGE_TEXCOORD => {
                if usage_idx >= texcoords {
                    WARN!(
                        "dcl_texcoord%u not supported in this shader version\n",
                        usage_idx
                    );
                    return E_INVALIDARG as HRESULT;
                }
                if writemask != (BWRITERSP_WRITEMASK_0 as uint32_t)
                    && writemask
                        != (BWRITERSP_WRITEMASK_0 as uint32_t | BWRITERSP_WRITEMASK_1 as uint32_t)
                    && writemask
                        != (BWRITERSP_WRITEMASK_0 as uint32_t
                            | BWRITERSP_WRITEMASK_1 as uint32_t
                            | BWRITERSP_WRITEMASK_2 as uint32_t)
                    && writemask != (BWRITERSP_WRITEMASK_ALL as uint32_t)
                {
                    WARN!("Partial writemasks not supported on texture coordinates in sm 1 and 2\n");
                } else {
                    writemask = BWRITERSP_WRITEMASK_ALL as uint32_t;
                }

                (*writer).t_regnum[usage_idx as usize] = regnum;
            }

            _ => {
                WARN!(
                    "Varying type %u is not supported in shader model 1.x\n",
                    usage
                );
                return E_INVALIDARG as HRESULT;
            }
        }
        i = i.wrapping_add(1);
    }

    S_OK as HRESULT
}

unsafe extern "C" fn ps_1_x_header(
    This: *mut bc_writer,
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    let mut hr: HRESULT;

    /* First check the constants and varyings, and complain if unsupported things are used */
    if (*shader).num_ci != 0 || (*shader).num_cb != 0 {
        WARN!("Int and bool constants are not supported in shader model 1 shaders\n");
        WARN!("Got %u int and %u boolean constants\n", (*shader).num_ci, (*shader).num_cb);
        (*This).state = E_INVALIDARG;
        return;
    }

    hr = find_ps_builtin_semantics(This, shader, 4);
    if hr < 0 {
        (*This).state = hr;
        return;
    }

    write_constF(shader, buffer, (FALSE) as BOOL);
}

unsafe extern "C" fn ps_1_4_header(
    This: *mut bc_writer,
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    let mut hr: HRESULT = 0;
    if (*shader).num_ci != 0 || (*shader).num_cb != 0 {
        WARN!("Int and bool constants are not supported in shader model 1 shaders\n");
        WARN!("Got %u int and %u boolean constants\n", (*shader).num_ci, (*shader).num_cb);
        (*This).state = E_INVALIDARG;
        return;
    }
    hr = find_ps_builtin_semantics(This, shader, 6);
    if hr < 0 {
        (*This).state = hr;
        return;
    }

    write_constF(shader, buffer, (FALSE) as BOOL);
}

unsafe extern "C" fn end(
    writer: *mut bc_writer,
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    put_u32(buffer, D3DSIO_END);
}

unsafe extern "C" fn map_vs_output(
    writer: *mut bc_writer,
    regnum: uint32_t,
    mask: uint32_t,
    has_components: *mut BOOL,
) -> uint32_t {
    let mut i: u32;

    *has_components = (TRUE as i32);
    if regnum == (*writer).oPos_regnum {
        return d3dsp_register(D3DSPR_RASTOUT, D3DSRO_POSITION);
    }
    if regnum == (*writer).oFog_regnum && mask == (*writer).oFog_mask {
        *has_components = (FALSE as i32);
        return d3dsp_register(D3DSPR_RASTOUT, D3DSRO_FOG) | D3DSP_WRITEMASK_ALL;
    }
    if regnum == (*writer).oPts_regnum && mask == (*writer).oPts_mask {
        *has_components = (FALSE as i32);
        return d3dsp_register(D3DSPR_RASTOUT, D3DSRO_POINT_SIZE) | D3DSP_WRITEMASK_ALL;
    }
    i = 0;
    while i < 2 {
        if regnum == (*writer).oD_regnum[i as usize] {
            return d3dsp_register(D3DSPR_ATTROUT, i);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < 8 {
        if regnum == (*writer).oT_regnum[i as usize] {
            return d3dsp_register(D3DSPR_TEXCRDOUT, i);
        }
        i = i.wrapping_add(1);
    }

    /* The varying must be undeclared - if an unsupported varying was declared,
     * the vs_find_builtin_varyings function would have caught it and this code
     * would not run */
    WARN!("Undeclared varying %u.\n", regnum);
    (*writer).state = E_INVALIDARG;
    return (1 as i32).wrapping_neg() as uint32_t;
}

unsafe extern "C" fn vs_12_dstreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
    shift: uint32_t,
    mod_: uint32_t,
) {
    let mut token: uint32_t = (1 as uint32_t) << 31;
    let mut has_wmask: BOOL = core::mem::zeroed();

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported for destination registers\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    'dispatch: {
        match (*reg).type_ {
            BWRITERSPR_OUTPUT => {
                token |= map_vs_output(
                    writer,
                    (*reg).regnum as uint32_t,
                    (*reg).__bindgen_anon_1.writemask,
                    &mut has_wmask,
                );
                break 'dispatch;
            }
            BWRITERSPR_RASTOUT | BWRITERSPR_ATTROUT => {
                FIXME!("Unexpected register type %u.\n", (*reg).type_);
                // drop through
                token |= d3dsp_register((*reg).type_, (*reg).regnum as uint32_t);
                has_wmask = (TRUE) as BOOL;
                break 'dispatch;
            }
            BWRITERSPR_INPUT | BWRITERSPR_TEMP | BWRITERSPR_CONST => {
                token |= d3dsp_register((*reg).type_, (*reg).regnum as uint32_t);
                has_wmask = (TRUE) as BOOL;
                break 'dispatch;
            }
            BWRITERSPR_ADDR => {
                if (*reg).regnum != 0 {
                    WARN!("Only a0 exists\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                token |= d3dsp_register(D3DSPR_ADDR, 0);
                has_wmask = (TRUE) as BOOL;
                break 'dispatch;
            }
            BWRITERSPR_PREDICATE => {
                if (*(*writer).shader).major_version != 2
                    || (*(*writer).shader).minor_version != 1
                {
                    WARN!("Predicate register is allowed only in vs_2_x\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                if (*reg).regnum != 0 {
                    WARN!("Only predicate register p0 exists\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                token |= d3dsp_register(D3DSPR_PREDICATE, 0);
                has_wmask = (TRUE) as BOOL;
                break 'dispatch;
            }
            _ => {
                WARN!("Invalid register type for 1.x-2.x vertex shader\n");
                (*writer).state = E_INVALIDARG;
                return;
            }
        }
    }

    token |= (shift << D3DSP_DSTSHIFT_SHIFT) & D3DSP_DSTSHIFT_MASK;
    token |= d3d9_dstmod(mod_);

    if has_wmask != 0 {
        token |= d3d9_writemask((*reg).__bindgen_anon_1.writemask);
    }
    put_u32(buffer, token);
}

unsafe extern "C" fn vs_1_x_srcreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
) {
    let mut token: uint32_t = (1 as uint32_t) << 31;
    let mut component: uint32_t;
    let mut has_swizzle: BOOL = core::mem::zeroed();

    'dispatch: {
        match (*reg).type_ {
            BWRITERSPR_OUTPUT => {
                component = match (*reg).__bindgen_anon_1.swizzle {
                    BWRITERVS_SWIZZLE_X => BWRITERSP_WRITEMASK_0 as uint32_t,
                    BWRITERVS_SWIZZLE_Y => BWRITERSP_WRITEMASK_1 as uint32_t,
                    BWRITERVS_SWIZZLE_Z => BWRITERSP_WRITEMASK_2 as uint32_t,
                    BWRITERVS_SWIZZLE_W => BWRITERSP_WRITEMASK_3 as uint32_t,
                    _ => 0 as uint32_t,
                };
                token |= map_vs_output(
                    writer,
                    (*reg).regnum as uint32_t,
                    component,
                    &raw mut has_swizzle,
                );
                break 'dispatch;
            }
            BWRITERSPR_RASTOUT | BWRITERSPR_ATTROUT | BWRITERSPR_INPUT
            | BWRITERSPR_TEMP | BWRITERSPR_CONST | BWRITERSPR_ADDR => {
                if BWRITERSPR_RASTOUT == (*reg).type_ || BWRITERSPR_ATTROUT == (*reg).type_ {
                    ERR!("Unexpected register type %u.\n", (*reg).type_);
                }
                token |= d3dsp_register((*reg).type_, (*reg).regnum as uint32_t);
                if !(*reg).rel_reg.is_null() {
                    if (*(*reg).rel_reg).type_ != BWRITERSPR_ADDR
                        || (*(*reg).rel_reg).regnum != 0
                        || (*(*reg).rel_reg).__bindgen_anon_1.swizzle != BWRITERVS_SWIZZLE_X
                    {
                        WARN!("Relative addressing in vs_1_x is only allowed with a0.x\n");
                        (*writer).state = E_INVALIDARG;
                        return;
                    }
                    token |= D3DVS_ADDRMODE_RELATIVE & D3DVS_ADDRESSMODE_MASK;
                }
                break 'dispatch;
            }
            _ => {
                WARN!("Invalid register type for 1.x vshader\n");
                (*writer).state = E_INVALIDARG;
                return;
            }
        }
    }

    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK;
    token |= d3d9_srcmod((*reg).srcmod);
    put_u32(buffer, token);
}

unsafe extern "C" fn write_srcregs(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    let mut i: core::ffi::c_uint;

    if (*instr).has_predicate != 0 {
        ((*(*writer).funcs).srcreg).unwrap_unchecked()(
            writer,
            &raw const (*instr).predicate,
            buffer,
        );
    }

    i = 0;
    while i < (*instr).num_srcs {
        ((*(*writer).funcs).srcreg).unwrap_unchecked()(
            writer,
            (*instr).src.offset(i as isize) as *mut shader_reg,
            buffer,
        );
        i += 1;
    }
}

unsafe extern "C" fn map_ps13_temp(
    mut writer: *mut bc_writer,
    mut reg: *const shader_reg,
) -> uint32_t {
    if (*reg).regnum == T0_REG {
        return d3dsp_register(D3DSPR_TEXTURE, 0);
    }
    if (*reg).regnum == T1_REG {
        return d3dsp_register(D3DSPR_TEXTURE, 1);
    }
    if (*reg).regnum == T2_REG {
        return d3dsp_register(D3DSPR_TEXTURE, 2);
    }
    if (*reg).regnum == T3_REG {
        return d3dsp_register(D3DSPR_TEXTURE, 3);
    }
    return d3dsp_register(D3DSPR_TEMP, (*reg).regnum);
}

unsafe extern "C" fn map_ps_input(writer: *mut bc_writer, reg: *const shader_reg) -> uint32_t {
    let mut i: u32 = 0 as u32;
    while (i as usize) < ARRAY_SIZE!((*writer).v_regnum) as usize {
        if (*reg).regnum as uint32_t == (*writer).v_regnum[i as usize] {
            return d3dsp_register(D3DSPR_INPUT, i as uint32_t);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as u32;
    while (i as usize) < ARRAY_SIZE!((*writer).t_regnum) as usize {
        if (*reg).regnum as uint32_t == (*writer).t_regnum[i as usize] {
            return d3dsp_register(D3DSPR_TEXTURE, i as uint32_t);
        }
        i = i.wrapping_add(1);
    }

    WARN!("Invalid ps 1/2 varying\n");
    (*writer).state = E_INVALIDARG;
    return 0;
}

unsafe extern "C" fn ps_1_0123_srcreg(writer: *mut bc_writer, reg: *const shader_reg, buffer: *mut bytecode_buffer) {
    let mut token: uint32_t = 1 << 31;

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported in <= ps_3_0\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }
        BWRITERSPR_TEMP => {
            token |= map_ps13_temp(writer, reg);
        }
        BWRITERSPR_CONST => {
            token |= d3dsp_register((*reg).type_ as D3DSHADER_PARAM_REGISTER_TYPE, (*reg).regnum as uint32_t);
        }
        _ => {
            WARN!("Invalid register type for <= ps_1_3 shader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK;

    if (*reg).srcmod == BWRITERSPSM_DZ
        || (*reg).srcmod == BWRITERSPSM_DW
        || (*reg).srcmod == BWRITERSPSM_ABS
        || (*reg).srcmod == BWRITERSPSM_ABSNEG
        || (*reg).srcmod == BWRITERSPSM_NOT
    {
        WARN!("Invalid source modifier %u for <= ps_1_3\n", (*reg).srcmod);
        (*writer).state = E_INVALIDARG;
        return;
    }
    token |= d3d9_srcmod((*reg).srcmod);
    put_u32(buffer, token);
}

unsafe extern "C" fn ps_1_0123_dstreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
    shift: uint32_t,
    mod_0: uint32_t,
) {
    let mut token: uint32_t = (1 as uint32_t) << 31;

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported for destination registers\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_TEMP => {
            token |= map_ps13_temp(writer, reg);
        }
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }
        _ => {
            WARN!("Invalid dest register type for 1.x pshader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= (shift << D3DSP_DSTSHIFT_SHIFT) & D3DSP_DSTSHIFT_MASK;
    token |= d3d9_dstmod(mod_0);
    token |= d3d9_writemask((*reg).__bindgen_anon_1.writemask);
    put_u32(buffer, token);
}

unsafe extern "C" fn instrlen(
    instr: *const instruction,
    srcs: ::core::ffi::c_uint,
    dsts: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint = srcs
        .wrapping_add(dsts)
        .wrapping_add(
            (if (*instr).has_predicate != 0 {
                1
            } else {
                0
            }) as ::core::ffi::c_uint,
        );
    let mut i: ::core::ffi::c_uint = 0;
    if dsts != 0 && !(*instr).dst.rel_reg.is_null() {
        ret = ret.wrapping_add(1);
    }
    while i < srcs {
        if !(*(*instr).src.offset(i as isize)).rel_reg.is_null() {
            ret = ret.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn sm_1_x_opcode(
    writer: *mut bc_writer,
    instr: *const instruction,
    mut token: uint32_t,
    buffer: *mut bytecode_buffer,
) {
    if (*instr).coissue != 0 {
        token |= D3DSI_COISSUE;
    }
    put_u32(buffer, token);
}

unsafe extern "C" fn instr_handler(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    let token: uint32_t = d3d9_opcode((*instr).opcode);

    ((*(*writer).funcs).opcode.unwrap_unchecked())(writer, instr, token, buffer);
    if (*instr).has_dst != 0 {
        ((*(*writer).funcs).dstreg.unwrap_unchecked())(
            writer,
            core::ptr::addr_of!((*instr).dst),
            buffer,
            (*instr).shift,
            (*instr).dstmod,
        );
    }
    write_srcregs(writer, instr, buffer);
}

unsafe extern "C" fn instr_ps_1_0123_texld(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    let mut reg: shader_reg = shader_reg {
        type_: 0,
        regnum: 0,
        rel_reg: core::ptr::null_mut::<shader_reg>(),
        srcmod: 0,
        __bindgen_anon_1: shader_reg__bindgen_ty_1 { swizzle: 0 },
    };
    let mut swizzlemask: uint32_t;
    let mut idx: uint32_t;

    if (*(*instr).src.offset(1 as isize)).type_ != BWRITERSPR_SAMPLER
        || (*(*instr).src.offset(1 as isize)).regnum > 3
    {
        WARN!(
            "Unsupported sampler type %u regnum %u.\n",
            (*(*instr).src.offset(1 as isize)).type_,
            (*(*instr).src.offset(1 as isize)).regnum
        );
        (*writer).state = E_INVALIDARG;
        return;
    } else if (*instr).dst.type_ != BWRITERSPR_TEMP {
        WARN!("Can only sample into a temp register\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    idx = (*(*instr).src.offset(1 as isize)).regnum as uint32_t;
    if (idx == 0 && (*instr).dst.regnum != T0_REG)
        || (idx == 1 && (*instr).dst.regnum != T1_REG)
        || (idx == 2 && (*instr).dst.regnum != T2_REG)
        || (idx == 3 && (*instr).dst.regnum != T3_REG)
    {
        WARN!(
            "Sampling from sampler s%u to register r%u is not possible in ps_1_x\n",
            idx,
            (*instr).dst.regnum
        );
        (*writer).state = E_INVALIDARG;
        return;
    }

    if (*(*instr).src.offset(0 as isize)).type_ == BWRITERSPR_INPUT {
        /* A simple non-dependent read tex instruction */
        if (*(*instr).src.offset(0 as isize)).regnum as uint32_t
            != (*writer).t_regnum[idx as usize]
        {
            WARN!(
                "Cannot sample from s%u with texture address data from interpolator %u\n",
                idx,
                (*(*instr).src.offset(0 as isize)).regnum
            );
            (*writer).state = E_INVALIDARG;
            return;
        }
        (*(*writer).funcs).opcode.unwrap_unchecked()(
            writer,
            instr,
            (D3DSIO_TEX & D3DSI_OPCODE_MASK) as uint32_t,
            buffer,
        );

        /* map the temp dstreg to the ps_1_3 texture temporary register */
        (*(*writer).funcs).dstreg.unwrap_unchecked()(
            writer,
            &raw const (*instr).dst,
            buffer,
            (*instr).shift,
            (*instr).dstmod,
        );
    } else if (*(*instr).src.offset(0 as isize)).type_ == BWRITERSPR_TEMP {
        swizzlemask = (3
            | (3 << 2)
            | (3 << 4)) as uint32_t;
        if ((*(*instr).src.offset(0 as isize))

            .__bindgen_anon_1.swizzle
            & swizzlemask)
            == (BWRITERVS_X_X | BWRITERVS_Y_Y | BWRITERVS_Z_Z) as uint32_t
        {
            (*(*writer).funcs).opcode.unwrap_unchecked()(
                writer,
                instr,
                (D3DSIO_TEXREG2RGB & D3DSI_OPCODE_MASK) as uint32_t,
                buffer,
            );
        } else if (*(*instr).src.offset(0 as isize))

            .__bindgen_anon_1.swizzle
            == (BWRITERVS_X_W | BWRITERVS_Y_X | BWRITERVS_Z_X | BWRITERVS_W_X) as uint32_t
        {
            (*(*writer).funcs).opcode.unwrap_unchecked()(
                writer,
                instr,
                (D3DSIO_TEXREG2AR & D3DSI_OPCODE_MASK) as uint32_t,
                buffer,
            );
        } else if (*(*instr).src.offset(0 as isize))

            .__bindgen_anon_1.swizzle
            == (BWRITERVS_X_Y | BWRITERVS_Y_Z | BWRITERVS_Z_Z | BWRITERVS_W_Z) as uint32_t
        {
            (*(*writer).funcs).opcode.unwrap_unchecked()(
                writer,
                instr,
                (D3DSIO_TEXREG2GB & D3DSI_OPCODE_MASK) as uint32_t,
                buffer,
            );
        } else {
            WARN!(
                "Unsupported src addr swizzle in dependent texld: 0x%08x\n",
                (*(*instr).src.offset(0 as isize)).__bindgen_anon_1.swizzle
            );
            (*writer).state = E_INVALIDARG;
            return;
        }

        /* Dst and src reg can be mapped normally. Both registers are
         * temporary registers in the source shader and have to be mapped to
         * the temporary form of the texture registers. However, the src reg
         * doesn't have a swizzle. */
        (*(*writer).funcs).dstreg.unwrap_unchecked()(
            writer,
            &raw const (*instr).dst,
            buffer,
            (*instr).shift,
            (*instr).dstmod,
        );
        reg = *(*instr).src.offset(0 as isize);
        reg.__bindgen_anon_1.swizzle = BWRITERVS_NOSWIZZLE as uint32_t;
        (*(*writer).funcs).srcreg.unwrap_unchecked()(
            writer,
            &raw mut reg,
            buffer,
        );
    } else {
        WARN!("Invalid address data source register\n");
        (*writer).state = E_INVALIDARG;
        return;
    }
}

unsafe extern "C" fn instr_ps_1_0123_mov(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    let token: uint32_t = D3DSIO_MOV & D3DSI_OPCODE_MASK;

    if (*instr).dst.type_ == BWRITERSPR_TEMP && (*(*instr).src.offset(0 as isize)).type_ == BWRITERSPR_INPUT
    {
        if ((*instr).dst.regnum == T0_REG && (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[0 as usize])
                || ((*instr).dst.regnum == T1_REG && (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[1 as usize])
                || ((*instr).dst.regnum == T2_REG && (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[2 as usize])
                || ((*instr).dst.regnum == T3_REG && (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[3 as usize])
        {
            if (*instr).dstmod & BWRITERSPDM_SATURATE != 0
            {
                (*(*writer).funcs).opcode.unwrap_unchecked()(
                    writer,
                    instr,
                    D3DSIO_TEXCOORD & D3DSI_OPCODE_MASK,
                    buffer,
                );
                /* Remove the SATURATE flag, it's implicit to the instruction */
                (*(*writer).funcs).dstreg.unwrap_unchecked()(
                    writer,
                    &raw const (*instr).dst,
                    buffer,
                    (*instr).shift,
                    (*instr).dstmod & !(BWRITERSPDM_SATURATE as uint32_t),
                );
                return;
            }
            else
            {
                WARN!("A varying -> temp copy is only supported with the SATURATE modifier in <=ps_1_3\n");
                (*writer).state = E_INVALIDARG;
                return;
            }
        }
        else if (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).v_regnum[0 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).v_regnum[1 as usize]
        {
            /* Handled by the normal mov below. Just drop out of the if condition */
        }
        else
        {
            WARN!("Unsupported varying -> temp mov in <= ps_1_3\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    (*(*writer).funcs).opcode.unwrap_unchecked()(writer, instr, token, buffer);
    (*(*writer).funcs).dstreg.unwrap_unchecked()(
        writer,
        &raw const (*instr).dst,
        buffer,
        (*instr).shift,
        (*instr).dstmod,
    );
    (*(*writer).funcs).srcreg.unwrap_unchecked()(
        writer,
        (*instr).src.offset(0 as isize) as *mut shader_reg,
        buffer,
    );
}

unsafe extern "C" fn ps_1_4_srcreg(writer: *mut bc_writer, reg: *const shader_reg, buffer: *mut bytecode_buffer) {
    let mut token: uint32_t = 1 << 31; /* Bit 31 of registers is 1. */

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported in <= ps_3_0.\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }

        /* Can be mapped 1:1 */
        BWRITERSPR_TEMP | BWRITERSPR_CONST => {
            token |= d3dsp_register((*reg).type_ as D3DSHADER_PARAM_REGISTER_TYPE, (*reg).regnum as uint32_t);
        }

        _ => {
            WARN!("Invalid register type for ps_1_4 shader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK; /* already shifted */

    if (*reg).srcmod == BWRITERSPSM_ABS || (*reg).srcmod == BWRITERSPSM_ABSNEG || (*reg).srcmod == BWRITERSPSM_NOT {
        WARN!("Invalid source modifier %u for ps_1_4\n", (*reg).srcmod);
        (*writer).state = E_INVALIDARG;
        return;
    }
    token |= d3d9_srcmod((*reg).srcmod);
    put_u32(buffer, token);
}

unsafe extern "C" fn ps_1_4_dstreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
    shift: uint32_t,
    mod_0: uint32_t,
) {
    let mut token: uint32_t = 1 << 31; /* Bit 31 of registers is 1. */

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported for destination registers\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_TEMP => {
            token |= d3dsp_register((*reg).type_ as D3DSHADER_PARAM_REGISTER_TYPE, (*reg).regnum as uint32_t);
        }
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }
        _ => {
            WARN!("Invalid dest register type for 1.x pshader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= (shift << D3DSP_DSTSHIFT_SHIFT) & D3DSP_DSTSHIFT_MASK;
    token |= d3d9_dstmod(mod_0);

    token |= d3d9_writemask((*reg).__bindgen_anon_1.writemask);
    put_u32(buffer, token);
}

unsafe extern "C" fn instr_ps_1_4_mov(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    let mut token: uint32_t = D3DSIO_MOV & D3DSI_OPCODE_MASK;

    if (*instr).dst.type_ == BWRITERSPR_TEMP && (*(*instr).src.offset(0 as isize)).type_ == BWRITERSPR_INPUT
    {
        if (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[0 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[1 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[2 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[3 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[4 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).t_regnum[5 as usize]
        {
            /* Similar to a regular mov, but a different opcode */
            token = D3DSIO_TEXCOORD & D3DSI_OPCODE_MASK;
        } else if (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).v_regnum[0 as usize]
            || (*(*instr).src.offset(0 as isize)).regnum as uint32_t == (*writer).v_regnum[1 as usize]
        {
            /* Handled by the normal mov below. Just drop out of the if condition */
        } else {
            WARN!("Unsupported varying -> temp mov in ps_1_4\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    (*(*writer).funcs).opcode.unwrap_unchecked()(writer, instr, token, buffer);
    (*(*writer).funcs).dstreg.unwrap_unchecked()(
        writer,
        &raw const (*instr).dst,
        buffer,
        (*instr).shift,
        (*instr).dstmod,
    );
    (*(*writer).funcs).srcreg.unwrap_unchecked()(
        writer,
        (*instr).src.offset(0 as isize) as *mut shader_reg,
        buffer,
    );
}

unsafe extern "C" fn instr_ps_1_4_texld(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) {
    if (*(*instr).src.offset(1 as isize)).type_ != BWRITERSPR_SAMPLER
        || (*(*instr).src.offset(1 as isize)).regnum > 5
    {
        WARN!(
            "Unsupported sampler type %u regnum %u.\n",
            (*(*instr).src.offset(1 as isize)).type_,
            (*(*instr).src.offset(1 as isize)).regnum
        );
        (*writer).state = E_INVALIDARG;
        return;
    } else if (*instr).dst.type_ != BWRITERSPR_TEMP {
        WARN!("Can only sample into a temp register\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    if (*(*instr).src.offset(1 as isize)).regnum != (*instr).dst.regnum {
        WARN!(
            "Sampling from sampler s%u to register r%u is not possible in ps_1_4.\n",
            (*(*instr).src.offset(1 as isize)).regnum,
            (*instr).dst.regnum
        );
        (*writer).state = E_INVALIDARG;
        return;
    }

    ((*(*writer).funcs).opcode
        .unwrap_unchecked())(
        writer,
        instr,
        D3DSIO_TEX & D3DSI_OPCODE_MASK,
        buffer,
    );
    ((*(*writer).funcs).dstreg
        .unwrap_unchecked())(
        writer,
        &raw const (*instr).dst,
        buffer,
        (*instr).shift,
        (*instr).dstmod,
    );
    ((*(*writer).funcs).srcreg
        .unwrap_unchecked())(
        writer,
        (*instr).src.offset(0 as isize) as *mut shader_reg,
        buffer,
    );
}
unsafe extern "C" fn write_constB(shader: *const bwriter_shader, buffer: *mut bytecode_buffer, len: BOOL) {
    write_const((*shader).constB, (*shader).num_cb as i32, D3DSIO_DEFB, D3DSPR_CONSTBOOL, buffer, len);
}

unsafe extern "C" fn write_constI(
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
    len: BOOL,
) {
    write_const(
        (*shader).constI,
        ((*shader).num_ci) as i32,
        D3DSIO_DEFI,
        D3DSPR_CONSTINT,
        buffer,
        len,
    );
}

unsafe extern "C" fn vs_2_header(
    This: *mut bc_writer,
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    let mut hr: HRESULT;

    hr = vs_find_builtin_varyings(This, shader);
    if hr < 0 {
        (*This).state = hr;
        return;
    }

    write_declarations(This, buffer, (*shader).inputs, (*shader).num_inputs, BWRITERSPR_INPUT);
    write_constF(shader, buffer, (TRUE) as BOOL);
    write_constB(shader, buffer, (TRUE) as BOOL);
    write_constI(shader, buffer, (TRUE) as BOOL);
}

unsafe extern "C" fn vs_2_srcreg(writer: *mut bc_writer, reg: *const shader_reg, buffer: *mut bytecode_buffer) {
    let mut token: uint32_t = 1 << 31;
    let mut component: uint32_t;
    let mut d3d9reg: uint32_t;
    let mut has_swizzle: BOOL = 0;

    'reg_switch: {
        match (*reg).type_ {
            BWRITERSPR_OUTPUT => {
                match (*reg).__bindgen_anon_1.swizzle {
                    BWRITERVS_SWIZZLE_X => {
                        component = BWRITERSP_WRITEMASK_0;
                    }
                    BWRITERVS_SWIZZLE_Y => {
                        component = BWRITERSP_WRITEMASK_1;
                    }
                    BWRITERVS_SWIZZLE_Z => {
                        component = BWRITERSP_WRITEMASK_2;
                    }
                    BWRITERVS_SWIZZLE_W => {
                        component = BWRITERSP_WRITEMASK_3;
                    }
                    _ => {
                        component = 0;
                    }
                }
                token |= map_vs_output(writer, (*reg).regnum as uint32_t, component, &raw mut has_swizzle);
                break 'reg_switch;
            }
            BWRITERSPR_RASTOUT | BWRITERSPR_ATTROUT | BWRITERSPR_INPUT
            | BWRITERSPR_TEMP | BWRITERSPR_CONST | BWRITERSPR_ADDR
            | BWRITERSPR_CONSTINT | BWRITERSPR_CONSTBOOL | BWRITERSPR_LABEL => {
                WINE_FIXME!("Unexpected register type %u.\n", (*reg).type_);
                d3d9reg = d3d9_register((*reg).type_);
                token |= d3dsp_register(d3d9reg, (*reg).regnum as uint32_t);
                break 'reg_switch;
            }
            BWRITERSPR_LOOP => {
                if (*reg).regnum != 0 {
                    WINE_WARN!("Only regnum 0 is supported for the loop index register in vs_2_0\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                token |= d3dsp_register(D3DSPR_LOOP, 0);
                break 'reg_switch;
            }
            BWRITERSPR_PREDICATE => {
                if (*(*writer).shader).major_version as ::core::ffi::c_int != 2
                    || (*(*writer).shader).minor_version as ::core::ffi::c_int != 1
                {
                    WINE_WARN!("Predicate register is allowed only in vs_2_x\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                if (*reg).regnum > 0 {
                    WINE_WARN!("Only predicate register 0 is supported\n");
                    (*writer).state = E_INVALIDARG;
                    return;
                }
                token |= d3dsp_register(D3DSPR_PREDICATE, 0);
                break 'reg_switch;
            }
            _ => {
                WINE_WARN!("Invalid register type for 2.0 vshader\n");
                (*writer).state = E_INVALIDARG;
                return;
            }
        }
    }

    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK;
    token |= d3d9_srcmod((*reg).srcmod);

    if !(*reg).rel_reg.is_null() {
        token |= D3DVS_ADDRMODE_RELATIVE & D3DVS_ADDRESSMODE_MASK;
    }

    put_u32(buffer, token);

    if token & D3DVS_ADDRMODE_RELATIVE != 0 {
        vs_2_srcreg(writer, (*reg).rel_reg, buffer);
    }
}

unsafe extern "C" fn sm_2_opcode(
    writer: *mut bc_writer,
    instr: *const instruction,
    mut token: uint32_t,
    buffer: *mut bytecode_buffer,
) {
    let dst_count: ::core::ffi::c_uint = if (*instr).has_dst != 0 {
        1
    } else {
        0
    } as ::core::ffi::c_uint;

    /* From SM 2 onwards instruction length is encoded in the opcode field. */
    token = (token as ::core::ffi::c_uint
        | instrlen(instr, (*instr).num_srcs, dst_count) << D3DSI_INSTLENGTH_SHIFT)
        as uint32_t;
    if (*instr).comptype as u64 != 0 {
        token |= (d3d9_comparetype((*instr).comptype as uint32_t) << 16)
            & (0xf << 16) as uint32_t;
    }
    if (*instr).has_predicate != 0 {
        token |= D3DSHADER_INSTRUCTION_PREDICATED as uint32_t;
    }
    put_u32(buffer, token);
}

unsafe extern "C" fn write_samplers(
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    let reg: uint32_t = ((1 as uint32_t) << 31)
        | d3dsp_register(D3DSPR_SAMPLER, 0 as uint32_t) as uint32_t
        | D3DSP_WRITEMASK_ALL as uint32_t;
    let mut instr_dcl: uint32_t = (D3DSIO_DCL as uint32_t)
        | ((2 as uint32_t) << D3DSI_INSTLENGTH_SHIFT);
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut token: uint32_t = 0;

    while i < (*shader).num_samplers {
        put_u32(buffer, instr_dcl);
        token = (1 as uint32_t) << 31;
        token |= d3d9_sampler((*(*shader).samplers.offset(i as isize)).type_)
            & D3DSP_TEXTURETYPE_MASK as uint32_t;
        put_u32(buffer, token);
        token = reg
            | ((*(*shader).samplers.offset(i as isize)).regnum & D3DSP_REGNUM_MASK as uint32_t);
        token |= d3d9_dstmod((*(*shader).samplers.offset(i as isize)).mod_);
        put_u32(buffer, token);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn ps_2_header(
    This: *mut bc_writer,
    shader: *const bwriter_shader,
    buffer: *mut bytecode_buffer,
) {
    let hr: HRESULT = find_ps_builtin_semantics(This, shader, 8);
    if hr < 0 {
        (*This).state = hr;
        return;
    }

    write_declarations(
        This,
        buffer,
        (*shader).inputs,
        (*shader).num_inputs,
        BWRITERSPR_INPUT,
    );
    write_samplers(shader, buffer);
    write_constF(shader, buffer, (TRUE) as BOOL);
    write_constB(shader, buffer, (TRUE) as BOOL);
    write_constI(shader, buffer, (TRUE) as BOOL);
}

unsafe extern "C" fn ps_2_srcreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
) {
    let mut token: uint32_t = 1 << 31;
    let mut d3d9reg: uint32_t;

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported in <= ps_3_0\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }
        BWRITERSPR_TEMP
        | BWRITERSPR_CONST
        | BWRITERSPR_COLOROUT
        | BWRITERSPR_CONSTBOOL
        | BWRITERSPR_CONSTINT
        | BWRITERSPR_SAMPLER
        | BWRITERSPR_LABEL
        | BWRITERSPR_DEPTHOUT => {
            d3d9reg = d3d9_register((*reg).type_);
            token |= d3dsp_register(d3d9reg, (*reg).regnum);
        }
        BWRITERSPR_PREDICATE => {
            if (*(*writer).shader).minor_version == 0 {
                WARN!("Predicate register not supported in ps_2_0\n");
                (*writer).state = E_INVALIDARG;
            }
            if (*reg).regnum != 0 {
                WARN!(
                    "Predicate register with regnum %u not supported.\n",
                    (*reg).regnum
                );
                (*writer).state = E_INVALIDARG;
            }
            token |= d3dsp_register(D3DSPR_PREDICATE, 0);
        }
        _ => {
            WARN!("Invalid register type for ps_2_0 shader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK;

    token |= d3d9_srcmod((*reg).srcmod);
    put_u32(buffer, token);
}

unsafe extern "C" fn ps_2_0_dstreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
    shift: uint32_t,
    mod_0: uint32_t,
) {
    let mut token: uint32_t = 1 << 31;
    let mut d3d9reg: uint32_t;

    if !(*reg).rel_reg.is_null() {
        WARN!("Relative addressing not supported for destination registers\n");
        (*writer).state = E_INVALIDARG;
        return;
    }

    match (*reg).type_ {
        BWRITERSPR_TEMP | BWRITERSPR_COLOROUT | BWRITERSPR_DEPTHOUT => {
            d3d9reg = d3d9_register((*reg).type_);
            token |= d3dsp_register(d3d9reg, (*reg).regnum);
        }
        BWRITERSPR_PREDICATE => {
            if (*(*writer).shader).minor_version == 0 {
                WARN!("Predicate register not supported in ps_2_0\n");
                (*writer).state = E_INVALIDARG;
            }
            token |= d3dsp_register(D3DSPR_PREDICATE, (*reg).regnum);
        }
        BWRITERSPR_INPUT => {
            token |= map_ps_input(writer, reg);
        }
        _ => {
            WARN!("Invalid dest register type for 2.x pshader\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    token |= (shift << D3DSP_DSTSHIFT_SHIFT) & D3DSP_DSTSHIFT_MASK;
    token |= d3d9_dstmod(mod_0);

    token |= d3d9_writemask((*reg).__bindgen_anon_1.writemask);
    put_u32(buffer, token);
}

unsafe extern "C" fn sm_3_header(This: *mut bc_writer, shader: *const bwriter_shader, buffer: *mut bytecode_buffer) {
    write_declarations(This, buffer, (*shader).inputs, (*shader).num_inputs, BWRITERSPR_INPUT);
    write_declarations(This, buffer, (*shader).outputs, (*shader).num_outputs, BWRITERSPR_OUTPUT);
    write_constF(shader, buffer, (TRUE) as BOOL);
    write_constB(shader, buffer, (TRUE) as BOOL);
    write_constI(shader, buffer, (TRUE) as BOOL);
    write_samplers(shader, buffer);
}

unsafe extern "C" fn sm_3_srcreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
) {
    let shader: *const bwriter_shader = (*writer).shader;
    let mut token: uint32_t = (1 as uint32_t) << 31;
    let mut d3d9reg: uint32_t;

    d3d9reg = d3d9_register((*reg).type_);
    token |= d3dsp_register(d3d9reg, (*reg).regnum);
    token |= d3d9_swizzle((*reg).__bindgen_anon_1.swizzle) & D3DVS_SWIZZLE_MASK;
    token |= d3d9_srcmod((*reg).srcmod);

    if !(*reg).rel_reg.is_null() {
        if (*reg).type_ == BWRITERSPR_CONST && (*shader).type_ == ST_PIXEL {
            WARN!("c%u[...] is unsupported in ps_3_0.\n", (*reg).regnum);
            (*writer).state = E_INVALIDARG;
            return;
        }

        if (((*(*reg).rel_reg).type_ == BWRITERSPR_ADDR && (*shader).type_ == ST_VERTEX)
            || (*(*reg).rel_reg).type_ == BWRITERSPR_LOOP)
            && (*(*reg).rel_reg).regnum == 0
        {
            token |= D3DVS_ADDRMODE_RELATIVE & D3DVS_ADDRESSMODE_MASK;
        } else {
            WARN!("Unsupported relative addressing register\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    put_u32(buffer, token);

    /* vs_2_0 and newer write the register containing the index explicitly in
     * the binary code. */
    if token & D3DVS_ADDRMODE_RELATIVE != 0 {
        sm_3_srcreg(writer, (*reg).rel_reg, buffer);
    }
}

unsafe extern "C" fn sm_3_dstreg(
    writer: *mut bc_writer,
    reg: *const shader_reg,
    buffer: *mut bytecode_buffer,
    shift: uint32_t,
    mod_0: uint32_t,
) {
    let shader: *const bwriter_shader = (*writer).shader;
    let mut token: uint32_t = (1 as uint32_t) << 31;
    let mut d3d9reg: uint32_t = 0;

    if !(*reg).rel_reg.is_null() {
        if (*shader).type_ as ::core::ffi::c_uint
            == ST_VERTEX as ::core::ffi::c_uint
            && (*reg).type_ == BWRITERSPR_OUTPUT as uint32_t
        {
            token |= (D3DVS_ADDRMODE_RELATIVE & D3DVS_ADDRESSMODE_MASK) as uint32_t;
        } else {
            WARN!("Relative addressing not supported for this shader type or register type\n");
            (*writer).state = E_INVALIDARG;
            return;
        }
    }

    d3d9reg = d3d9_register((*reg).type_);
    token |= d3dsp_register(d3d9reg as D3DSHADER_PARAM_REGISTER_TYPE, (*reg).regnum as uint32_t);
    token |= d3d9_dstmod(mod_0);
    token |= d3d9_writemask((*reg).__bindgen_anon_1.writemask);
    put_u32(buffer, token);

    /* vs_2_0 and newer write the register containing the index explicitly in
     * the binary code. */
    if token & D3DVS_ADDRMODE_RELATIVE as uint32_t != 0 {
        sm_3_srcreg(writer, (*reg).rel_reg, buffer);
    }
}

unsafe extern "C" fn call_instr_handler(
    writer: *mut bc_writer,
    instr: *const instruction,
    buffer: *mut bytecode_buffer,
) -> HRESULT {
    let mut i: u32 = 0;
    while (*(*(*writer).funcs).instructions.offset(i as isize)).opcode != BWRITERSIO_END {
        if (*instr).opcode == (*(*(*writer).funcs).instructions.offset(i as isize)).opcode {
            if (*(*(*writer).funcs).instructions.offset(i as isize)).func.is_none() {
                WARN!(
                    "Opcode %u not supported by this profile.\n",
                    (*instr).opcode
                );
                return E_INVALIDARG;
            }
            (*(*(*writer).funcs).instructions.offset(i as isize))
                .func
                .unwrap_unchecked()(writer, instr, buffer);
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    E_INVALIDARG
}

#[no_mangle]
pub unsafe extern "C" fn shader_write_bytecode(shader: *const bwriter_shader, result: *mut *mut uint32_t, size: *mut uint32_t) -> HRESULT {
    let mut writer: *mut bc_writer = core::ptr::null_mut();
    let mut buffer: *mut bytecode_buffer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: u32 = 0;

    if shader.is_null() {
        ERR!("NULL shader structure, aborting\n");
        return E_FAIL;
    }

    writer = (calloc(1, (core::mem::size_of::<bc_writer>()) as _)).cast();
    if writer.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(shader_backends) as usize {
        if (*shader).type_ == shader_backends[i as usize].type_
            && (*shader).major_version == shader_backends[i as usize].major
            && (*shader).minor_version == shader_backends[i as usize].minor
        {
            (*writer).funcs = shader_backends[i as usize].backend;
            break;
        }
        i += 1;
    }

    if (*writer).funcs.is_null() {
        free((writer).cast());
        return E_NOTIMPL;
    }

    (*writer).shader = shader;
    *result = core::ptr::null_mut();

    buffer = allocate_buffer();
    if buffer.is_null() {
        WARN!("Failed to allocate a buffer for the shader bytecode\n");
        hr = E_FAIL;
        'error: {
            if !buffer.is_null() {
                free(((*buffer).data).cast());
                free((buffer).cast());
            }
            free((writer).cast());
            return hr;
        }
    }

    put_u32(buffer, sm1_version(shader));

    (((*(*writer).funcs).header).unwrap_unchecked())(writer, shader, buffer);
    if (*writer).state < 0 {
        hr = (*writer).state;
        if !buffer.is_null() {
            free(((*buffer).data).cast());
            free((buffer).cast());
        }
        free((writer).cast());
        return hr;
    }

    i = 0;
    while i < (*shader).num_instrs {
        hr = call_instr_handler(writer, *(*shader).instr.add(i as usize), buffer);
        if hr < 0 {
            if !buffer.is_null() {
                free(((*buffer).data).cast());
                free((buffer).cast());
            }
            free((writer).cast());
            return hr;
        }
        i += 1;
    }

    if (*writer).state < 0 {
        hr = (*writer).state;
        if !buffer.is_null() {
            free(((*buffer).data).cast());
            free((buffer).cast());
        }
        free((writer).cast());
        return hr;
    }

    (((*(*writer).funcs).end).unwrap_unchecked())(writer, shader, buffer);

    if (*buffer).state < 0 {
        hr = (*buffer).state;
        if !buffer.is_null() {
            free(((*buffer).data).cast());
            free((buffer).cast());
        }
        free((writer).cast());
        return hr;
    }

    *size = ((*buffer).size as usize * core::mem::size_of::<uint32_t>()) as uint32_t;
    *result = (*buffer).data;
    (*buffer).data = core::ptr::null_mut();
    hr = S_OK;

    if !buffer.is_null() {
        free(((*buffer).data).cast());
        free((buffer).cast());
    }
    free((writer).cast());
    hr
}
#[no_mangle]
pub unsafe extern "C" fn SlDeleteShader(shader: *mut bwriter_shader) {
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;

    i = 0;
    while i < (*shader).num_cf {
        free(*(*shader).constF.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*shader).constF as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*shader).num_ci {
        free(*(*shader).constI.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*shader).constI as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*shader).num_cb {
        free(*(*shader).constB.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*shader).constB as *mut ::core::ffi::c_void);

    free((*shader).inputs as *mut ::core::ffi::c_void);
    free((*shader).outputs as *mut ::core::ffi::c_void);
    free((*shader).samplers as *mut ::core::ffi::c_void);

    i = 0;
    while i < (*shader).num_instrs {
        j = 0;
        while j < (**(*shader).instr.offset(i as isize)).num_srcs {
            free(
                (*(**(*shader).instr.offset(i as isize)).src.offset(j as isize)).rel_reg
                    as *mut ::core::ffi::c_void,
            );
            j = j.wrapping_add(1);
        }
        free((**(*shader).instr.offset(i as isize)).src as *mut ::core::ffi::c_void);
        free((**(*shader).instr.offset(i as isize)).dst.rel_reg as *mut ::core::ffi::c_void);
        free(*(*shader).instr.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*shader).instr as *mut ::core::ffi::c_void);

    free(shader as *mut ::core::ffi::c_void);
}
