use crate::d3dwine::utils::add_ffp_frag_shader;
use crate::d3dwine::ffp_gl::clipplane;
use crate::d3dwine::context_gl::context_gl_apply_texture_draw_state;
use crate::d3dwine::utils::find_ffp_frag_shader;
use crate::d3dwine::ffp_gl::state_clipping;
use crate::d3dwine::ffp_gl::state_nop;
use crate::d3dwine::ffp_gl::state_shademode;
use crate::d3dwine::ffp_gl::state_srgbwrite;
use crate::d3dwine::buffer::wined3d_buffer_load_sysmem;
use crate::d3dwine::context_gl::wined3d_context_gl_active_texture;
use crate::d3dwine::context_gl::wined3d_context_gl_apply_blit_state;
use crate::d3dwine::context_gl::wined3d_context_gl_draw_shaded_quad;
use crate::d3dwine::context_gl::wined3d_context_gl_enable_clip_distances;
use crate::d3dwine::context_gl::wined3d_context_gl_get_tex_unit_mapping;
use crate::d3dwine::utils::wined3d_ffp_get_fs_settings;
use crate::d3dwine::utils::wined3d_ffp_get_vs_settings;
use crate::d3dwine::utils::wined3d_format_get_float_color_key;
use crate::d3dwine::utils::wined3d_ftoa;
use crate::d3dwine::ffp_gl::wined3d_gl_compare_func;
use crate::d3dwine::texture::wined3d_texture_upload_from_texture;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_56 {
    pub data_type: wined3d_data_type,
    pub glsl_scalar_type: *const ::core::ffi::c_char,
    pub glsl_vector_type: *const ::core::ffi::c_char,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_57 {
    pub coord_size: ::core::ffi::c_uint,
    pub resinfo_size: ::core::ffi::c_uint,
    pub type_part: *const ::core::ffi::c_char,
}


static mut resource_type_info: [C2RustUnnamed_57; 11] = [
    C2RustUnnamed_57 {
        coord_size: 0 as ::core::ffi::c_uint,
        resinfo_size: 0 as ::core::ffi::c_uint,
        type_part: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 1 as ::core::ffi::c_uint,
        resinfo_size: 1 as ::core::ffi::c_uint,
        type_part: b"Buffer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 1 as ::core::ffi::c_uint,
        resinfo_size: 1 as ::core::ffi::c_uint,
        type_part: b"1D\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 2 as ::core::ffi::c_uint,
        resinfo_size: 2 as ::core::ffi::c_uint,
        type_part: b"2D\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 2 as ::core::ffi::c_uint,
        resinfo_size: 2 as ::core::ffi::c_uint,
        type_part: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 3 as ::core::ffi::c_uint,
        resinfo_size: 3 as ::core::ffi::c_uint,
        type_part: b"3D\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 3 as ::core::ffi::c_uint,
        resinfo_size: 2 as ::core::ffi::c_uint,
        type_part: b"Cube\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 2 as ::core::ffi::c_uint,
        resinfo_size: 2 as ::core::ffi::c_uint,
        type_part: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 3 as ::core::ffi::c_uint,
        resinfo_size: 3 as ::core::ffi::c_uint,
        type_part: b"2DArray\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 3 as ::core::ffi::c_uint,
        resinfo_size: 3 as ::core::ffi::c_uint,
        type_part: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_57 {
        coord_size: 4 as ::core::ffi::c_uint,
        resinfo_size: 3 as ::core::ffi::c_uint,
        type_part: b"\0" as *const u8 as *const ::core::ffi::c_char,
    },
];

static mut component_type_info: [C2RustUnnamed_56; 4] = [
    C2RustUnnamed_56 {
        data_type: WINED3D_DATA_FLOAT,
        glsl_scalar_type: b"float\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_vector_type: b"vec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_56 {
        data_type: WINED3D_DATA_UINT,
        glsl_scalar_type: b"uint\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_vector_type: b"uvec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_56 {
        data_type: WINED3D_DATA_INT,
        glsl_scalar_type: b"int\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_vector_type: b"ivec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_56 {
        data_type: WINED3D_DATA_FLOAT,
        glsl_scalar_type: b"float\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_vector_type: b"vec\0" as *const u8 as *const ::core::ffi::c_char,
    },
];

static mut shift_glsl_tab: [*const ::core::ffi::c_char; 16] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"2.0 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"4.0 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"8.0 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"16.0 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"32.0 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"0.0625 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"0.125 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"0.25 * \0" as *const u8 as *const ::core::ffi::c_char,
    b"0.5 * \0" as *const u8 as *const ::core::ffi::c_char,
];

static mut shader_glsl_instruction_handler_table: [SHADER_HANDLER; 239] = unsafe {
    [
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_bem as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_bitwise_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_break as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_breakc as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_conditional_op
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_bufinfo as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_call as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_callnz as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_case as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_conditional_move
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_cnd as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_continue as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_conditional_op
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_cross as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_cut as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_cut as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        None,
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_default as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_dot as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_dp2add as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_dot as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_dot as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_dst as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_else as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_emit as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_emit as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_end as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_end as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_end as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_end as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(
            shader_glsl_interpolate
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_scalar_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_expp as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_float16 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_float16 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_to_int as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_to_uint as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_gather4 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_gather4 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_gather4 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_gather4 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_bitwise_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_if as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_ifc as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mad as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_uav_counter
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_uav_counter
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_atomic as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_mul_extended
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_unary_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_to_float as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_label as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_ld as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_ld as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_ld_raw_structured
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_ld_raw_structured
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_ld_uav as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_lit as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(
            shader_glsl_scalar_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_scalar_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_loop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_lrp as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mnxn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mnxn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mnxn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mnxn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mnxn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mad as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mov as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_mov as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_conditional_move
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_unary_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nrm as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_nop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_pow as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_scalar_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_rep as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_resinfo as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_ret as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_conditional_op
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_scalar_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_sample as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sample as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sample_c as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sample_c as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sample as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_sample_info
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_sample as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        None,
        Some(shader_glsl_compare as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sgn as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sincos as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_compare as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_store_raw_structured
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_store_raw_structured
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_store_uav as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_swapc as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_switch as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_sync as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_tex as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texbem as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texbem as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texcoord as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texdepth as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texdp3 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_texdp3tex as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_texkill as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texldd as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_texldl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_texm3x2depth
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texm3x2pad as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texm3x2tex as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_texm3x3 as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        None,
        Some(
            shader_glsl_texm3x3pad as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texm3x3spec
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texm3x3tex as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texm3x3vspec
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texreg2ar as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texreg2gb as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_texreg2rgb as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(
            shader_glsl_bitwise_op as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_udiv as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_relop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_map2gl as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(
            shader_glsl_mul_extended
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_to_float as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
        Some(shader_glsl_binop as unsafe extern "C" fn(*const wined3d_shader_instruction) -> ()),
    ]
};

#[no_mangle]
pub static mut glsl_shader_backend: wined3d_shader_backend_ops = unsafe {
    wined3d_shader_backend_ops {
        shader_handle_instruction: Some(
            shader_glsl_handle_instruction
                as unsafe extern "C" fn(*const wined3d_shader_instruction) -> (),
        ),
        shader_precompile: Some(
            shader_glsl_precompile
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut wined3d_shader) -> (),
        ),
        shader_apply_draw_state: Some(
            shader_glsl_apply_draw_state
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut wined3d_context,
                    *const wined3d_state,
                ) -> (),
        ),
        shader_apply_compute_state: Some(
            shader_glsl_apply_compute_state
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut wined3d_context,
                    *const wined3d_state,
                ) -> (),
        ),
        shader_disable: Some(
            shader_glsl_disable
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut wined3d_context) -> (),
        ),
        shader_update_float_vertex_constants: Some(
            shader_glsl_update_float_vertex_constants
                as unsafe extern "C" fn(*mut wined3d_device, UINT, UINT) -> (),
        ),
        shader_update_float_pixel_constants: Some(
            shader_glsl_update_float_pixel_constants
                as unsafe extern "C" fn(*mut wined3d_device, UINT, UINT) -> (),
        ),
        shader_destroy: Some(
            shader_glsl_destroy as unsafe extern "C" fn(*mut wined3d_shader) -> (),
        ),
        shader_alloc_private: Some(
            shader_glsl_alloc
                as unsafe extern "C" fn(
                    *mut wined3d_device,
                    *const wined3d_vertex_pipe_ops,
                    *const wined3d_fragment_pipe_ops,
                ) -> HRESULT,
        ),
        shader_free_private: Some(
            shader_glsl_free
                as unsafe extern "C" fn(*mut wined3d_device, *mut wined3d_context) -> (),
        ),
        shader_allocate_context_data: Some(
            shader_glsl_allocate_context_data as unsafe extern "C" fn(*mut wined3d_context) -> BOOL,
        ),
        shader_free_context_data: Some(
            shader_glsl_free_context_data as unsafe extern "C" fn(*mut wined3d_context) -> (),
        ),
        shader_init_context_state: Some(
            shader_glsl_init_context_state as unsafe extern "C" fn(*mut wined3d_context) -> (),
        ),
        shader_get_caps: Some(
            shader_glsl_get_caps
                as unsafe extern "C" fn(*const wined3d_adapter, *mut shader_caps) -> (),
        ),
        shader_color_fixup_supported: Some(
            shader_glsl_color_fixup_supported as unsafe extern "C" fn(color_fixup_desc) -> BOOL,
        ),
        shader_compile: Some(
            shader_glsl_shader_compile
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *const wined3d_shader_desc,
                    wined3d_shader_type,
                ) -> uint64_t,
        ),
    }
};
static mut glsl_vertex_pipe_vp_states: [wined3d_state_entry_template; 28] = [
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_vdecl
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_vs
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_HULL as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_HULL as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_HULL as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_HULL as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_hs
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_GEOMETRY as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GEOMETRY as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_GEOMETRY as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GEOMETRY as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_geometry_shader
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_pixel_shader
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_vertex_pipe_viewport
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_AMBIENTMATERIALSOURCE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_COLORVERTEX as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_DIFFUSEMATERIALSOURCE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_EMISSIVEMATERIALSOURCE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: Some(
                    state_nop
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_FOGVERTEXMODE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_LIGHTING as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_LOCALVIEWER as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_NORMALIZENORMALS as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_RANGEFOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_SPECULARENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_SPECULARMATERIALSOURCE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_VERTEXBLEND as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXCOORD_INDEX as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_FOGENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: 0 as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: 0 as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
    ];

#[no_mangle]
pub static mut glsl_vertex_pipe: wined3d_vertex_pipe_ops = unsafe {
    wined3d_vertex_pipe_ops {
        vp_apply_draw_state: Some(
            glsl_vertex_pipe_vp_apply_draw_state
                as unsafe extern "C" fn(*mut wined3d_context, *const wined3d_state) -> (),
        ),
        vp_disable: Some(
            glsl_vertex_pipe_vp_disable as unsafe extern "C" fn(*const wined3d_context) -> (),
        ),
        vp_get_caps: Some(
            glsl_vertex_pipe_vp_get_caps
                as unsafe extern "C" fn(*const wined3d_adapter, *mut wined3d_vertex_caps) -> (),
        ),
        vp_get_emul_mask: Some(
            glsl_vertex_pipe_vp_get_emul_mask
                as unsafe extern "C" fn(*const wined3d_adapter) -> ::core::ffi::c_uint,
        ),
        vp_alloc: Some(
            glsl_vertex_pipe_vp_alloc
                as unsafe extern "C" fn(
                    *const wined3d_shader_backend_ops,
                    *mut ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_void,
        ),
        vp_free: Some(
            glsl_vertex_pipe_vp_free
                as unsafe extern "C" fn(*mut wined3d_device, *mut wined3d_context) -> (),
        ),
        vp_states: &raw const glsl_vertex_pipe_vp_states as *const wined3d_state_entry_template,
    }
};
static mut glsl_fragment_pipe_state_template: [wined3d_state_entry_template; 85] = [
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_vdecl
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_vs
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (if WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
            {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
            } else {
                WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (if WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                    != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_int
                {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
                } else {
                    WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        + WINED3D_TSS_CONSTANT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + WINED3D_SHADER_TYPE_GRAPHICS_COUNT as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_shader
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: Some(
                    state_nop
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_ALPHA_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG0 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_ARG2 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_COLOR_OP as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_RESULT_ARG as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: WINED3D_RS_COLORKEYENABLE as ::core::ffi::c_int
                    as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 0 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 0 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 2 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 3 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 4 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 5 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 6 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 6 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 7 as ::core::ffi::c_int
                    * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: (WINED3D_RS_BLENDOPALPHA as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 7 as ::core::ffi::c_int
                        * (WINED3D_TSS_CONSTANT as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    + WINED3D_TSS_TEXTURE_TRANSFORM_FLAGS as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
                apply: Some(
                    glsl_fragment_pipe_tex_transform
                        as unsafe extern "C" fn(
                            *mut wined3d_context,
                            *const wined3d_state,
                            DWORD,
                        ) -> (),
                ),
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
        wined3d_state_entry_template {
            state: 0 as ::core::ffi::c_uint,
            content: wined3d_state_entry {
                representative: 0 as ::core::ffi::c_uint,
                apply: None,
            },
            extension: WINED3D_GL_EXT_NONE as ::core::ffi::c_int as ::core::ffi::c_uint,
        },
    ];

#[no_mangle]
pub static mut glsl_fragment_pipe: wined3d_fragment_pipe_ops = unsafe {
    wined3d_fragment_pipe_ops {
        fp_apply_draw_state: Some(
            glsl_fragment_pipe_apply_draw_state
                as unsafe extern "C" fn(*mut wined3d_context, *const wined3d_state) -> (),
        ),
        fp_disable: Some(
            glsl_fragment_pipe_disable as unsafe extern "C" fn(*const wined3d_context) -> (),
        ),
        get_caps: Some(
            glsl_fragment_pipe_get_caps
                as unsafe extern "C" fn(*const wined3d_adapter, *mut fragment_caps) -> (),
        ),
        get_emul_mask: Some(
            glsl_fragment_pipe_get_emul_mask
                as unsafe extern "C" fn(*const wined3d_adapter) -> ::core::ffi::c_uint,
        ),
        alloc_private: Some(
            glsl_fragment_pipe_alloc
                as unsafe extern "C" fn(
                    *const wined3d_shader_backend_ops,
                    *mut ::core::ffi::c_void,
                ) -> *mut ::core::ffi::c_void,
        ),
        free_private: Some(
            glsl_fragment_pipe_free
                as unsafe extern "C" fn(*mut wined3d_device, *mut wined3d_context) -> (),
        ),
        allocate_context_data: Some(
            glsl_fragment_pipe_alloc_context_data
                as unsafe extern "C" fn(*mut wined3d_context) -> BOOL,
        ),
        free_context_data: Some(
            glsl_fragment_pipe_free_context_data
                as unsafe extern "C" fn(*mut wined3d_context) -> (),
        ),
        color_fixup_supported: Some(
            shader_glsl_color_fixup_supported as unsafe extern "C" fn(color_fixup_desc) -> BOOL,
        ),
        states: &raw const glsl_fragment_pipe_state_template as *const wined3d_state_entry_template,
    }
};

static mut glsl_blitter_ops: wined3d_blitter_ops = unsafe {
    wined3d_blitter_ops {
        blitter_destroy: Some(
            glsl_blitter_destroy
                as unsafe extern "C" fn(*mut wined3d_blitter, *mut wined3d_context) -> (),
        ),
        blitter_clear: Some(
            glsl_blitter_clear
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    *mut wined3d_device,
                    ::core::ffi::c_uint,
                    *const wined3d_fb_state,
                    ::core::ffi::c_uint,
                    *const RECT,
                    *const RECT,
                    uint32_t,
                    *const wined3d_color,
                    ::core::ffi::c_float,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        blitter_blit: Some(
            glsl_blitter_blit
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    wined3d_blit_op,
                    *mut wined3d_context,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *const wined3d_color_key,
                    wined3d_texture_filter_type,
                    *const wined3d_format,
                ) -> DWORD,
        ),
    }
};

pub const WINED3D_GLSL_SAMPLE_PROJECTED: u32 = 0x01;
pub const WINED3D_GLSL_SAMPLE_LOD: u32 = 0x02;
pub const WINED3D_GLSL_SAMPLE_GRAD: u32 = 0x04;
pub const WINED3D_GLSL_SAMPLE_LOAD: u32 = 0x08;
pub const WINED3D_GLSL_SAMPLE_OFFSET: u32 = 0x10;

// Limits referenced by array sizes below; values assumed from Wine headers.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_dst_param {
    pub reg_name: [i8; 150],
    pub mask_str: [i8; 6],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_src_param {
    pub param_str: [i8; 200],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_sample_function {
    pub name: *mut wined3d_string_buffer,
    pub coord_mask: u32,
    pub deriv_mask: u32,
    pub data_type: wined3d_data_type,
    pub output_single_component: BOOL,
    pub offset_size: u32,
}

pub const HEAP_NODE_TRAVERSE_LEFT: i32 = 0;
pub const HEAP_NODE_TRAVERSE_RIGHT: i32 = 1;
pub const HEAP_NODE_POP: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct constant_entry {
    pub idx: u32,
    pub version: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct constant_heap {
    pub entries: *mut constant_entry,
    pub contained: *mut BOOL,
    pub positions: *mut u32,
    pub size: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct shader_glsl_priv {
    pub use_vkd3d: bool,

    pub shader_buffer: wined3d_string_buffer,
    pub string_buffers: wined3d_string_buffer_list,
    pub program_lookup: wine_rb_tree,
    pub vconst_heap: constant_heap,
    pub pconst_heap: constant_heap,
    pub stack: *mut u8,
    pub next_constant_version: UINT,

    pub vertex_pipe: *const wined3d_vertex_pipe_ops,
    pub fragment_pipe: *const wined3d_fragment_pipe_ops,
    pub ffp_vertex_shaders: wine_rb_tree,
    pub ffp_fragment_shaders: wine_rb_tree,
    pub legacy_lighting: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_vs_program_light_location {
    pub diffuse: GLint,
    pub specular: GLint,
    pub ambient: GLint,
    pub position: GLint,
    pub direction: GLint,
    pub range: GLint,
    pub falloff: GLint,
    pub c_att: GLint,
    pub l_att: GLint,
    pub q_att: GLint,
    pub cos_htheta: GLint,
    pub cos_hphi: GLint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_vs_program {
    pub shader_entry: list,
    pub id: GLuint,
    pub vertex_color_clamp: GLenum,
    pub uniform_f_locations: [GLint; (WINED3D_MAX_VS_CONSTS_F) as _],
    pub uniform_i_locations: [GLint; (WINED3D_MAX_CONSTS_I as _)],
    pub uniform_b_locations: [GLint; (WINED3D_MAX_CONSTS_B as _)],
    pub pos_fixup_location: GLint,
    pub base_vertex_id_location: GLint,

    pub modelview_matrix_location: [GLint; (MAX_VERTEX_BLENDS as _)],
    pub projection_matrix_location: GLint,
    pub normal_matrix_location: GLint,
    pub texture_matrix_location: [GLint; (WINED3D_MAX_FFP_TEXTURES as _)],
    pub material_ambient_location: GLint,
    pub material_diffuse_location: GLint,
    pub material_specular_location: GLint,
    pub material_emissive_location: GLint,
    pub material_shininess_location: GLint,
    pub light_ambient_location: GLint,
    pub light_location: [glsl_vs_program_light_location; (WINED3D_MAX_ACTIVE_LIGHTS as _)],
    pub pointsize_location: GLint,
    pub pointsize_min_location: GLint,
    pub pointsize_max_location: GLint,
    pub pointsize_c_att_location: GLint,
    pub pointsize_l_att_location: GLint,
    pub pointsize_q_att_location: GLint,
    pub clip_planes_location: GLint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_hs_program {
    pub shader_entry: list,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ds_program {
    pub shader_entry: list,
    pub id: GLuint,

    pub pos_fixup_location: GLint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_gs_program {
    pub shader_entry: list,
    pub id: GLuint,

    pub pos_fixup_location: GLint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ps_program {
    pub shader_entry: list,
    pub id: GLuint,
    pub uniform_f_locations: [GLint; (WINED3D_MAX_PS_CONSTS_F as _)],
    pub uniform_i_locations: [GLint; (WINED3D_MAX_CONSTS_I as _)],
    pub uniform_b_locations: [GLint; (WINED3D_MAX_CONSTS_B as _)],
    pub bumpenv_mat_location: [GLint; (WINED3D_MAX_FFP_TEXTURES as _)],
    pub bumpenv_lum_scale_location: [GLint; (WINED3D_MAX_FFP_TEXTURES as _)],
    pub bumpenv_lum_offset_location: [GLint; (WINED3D_MAX_FFP_TEXTURES as _)],
    pub tss_constant_location: [GLint; (WINED3D_MAX_FFP_TEXTURES as _)],
    pub tex_factor_location: GLint,
    pub specular_enable_location: GLint,
    pub fog_color_location: GLint,
    pub fog_density_location: GLint,
    pub fog_end_location: GLint,
    pub fog_scale_location: GLint,
    pub alpha_test_ref_location: GLint,
    pub color_key_location: GLint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_cs_program {
    pub shader_entry: list,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_shader_prog_link {
    pub program_lookup_entry: wine_rb_entry,
    pub vs: glsl_vs_program,
    pub hs: glsl_hs_program,
    pub ds: glsl_ds_program,
    pub gs: glsl_gs_program,
    pub ps: glsl_ps_program,
    pub cs: glsl_cs_program,
    pub id: GLuint,
    pub constant_update_mask: DWORD,
    pub constant_version: u32,
    // C bitfields: shader_controlled_clip_distances:1, clip_distance_mask:8 (WINED3D_MAX_CLIP_DISTANCES), padding:23
    // Packed into a single DWORD to preserve layout; bit access must be done by masks/shifts.
    pub bitfields: DWORD,
}
// C bitfield accessors (bindgen's names: `x()` / `set_x(v)`), unsigned, LSB-first.
impl glsl_shader_prog_link {
    #[inline] pub fn shader_controlled_clip_distances(&self) -> u32 { (self.bitfields as u32 >> 0) & 0x1 }
    #[inline] pub fn set_shader_controlled_clip_distances(&mut self, v: u32) { self.bitfields = ((self.bitfields as u32 & !(0x1 << 0)) | ((v & 0x1) << 0)) as _; }
    #[inline] pub fn clip_distance_mask(&self) -> u32 { (self.bitfields as u32 >> 1) & 0xff }
    #[inline] pub fn set_clip_distance_mask(&mut self, v: u32) { self.bitfields = ((self.bitfields as u32 & !(0xff << 1)) | ((v & 0xff) << 1)) as _; }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_program_key {
    pub vs_id: GLuint,
    pub hs_id: GLuint,
    pub ds_id: GLuint,
    pub gs_id: GLuint,
    pub ps_id: GLuint,
    pub cs_id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct shader_glsl_ctx_priv {
    pub gl_info: *const wined3d_gl_info,
    pub cur_vs_args: *const vs_compile_args,
    pub cur_ds_args: *const ds_compile_args,
    pub cur_ps_args: *const ps_compile_args,
    pub string_buffers: *mut wined3d_string_buffer_list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_context_data {
    pub glsl_program: *mut glsl_shader_prog_link,
    pub vertex_color_clamp: GLenum,
    pub rasterization_disabled: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ps_compiled_shader {
    pub args: ps_compile_args,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_vs_compiled_shader {
    pub args: vs_compile_args,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_hs_compiled_shader {
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ds_compiled_shader {
    pub args: ds_compile_args,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_gs_compiled_shader {
    pub args: gs_compile_args,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_cs_compiled_shader {
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union glsl_shader_private_gl_shaders {
    pub vs: *mut glsl_vs_compiled_shader,
    pub hs: *mut glsl_hs_compiled_shader,
    pub ds: *mut glsl_ds_compiled_shader,
    pub gs: *mut glsl_gs_compiled_shader,
    pub ps: *mut glsl_ps_compiled_shader,
    pub cs: *mut glsl_cs_compiled_shader,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_shader_private {
    pub gl_shaders: glsl_shader_private_gl_shaders,
    pub num_gl_shaders: u32,
    pub shader_array_size: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ffp_vertex_shader {
    pub desc: wined3d_ffp_vs_desc,
    pub id: GLuint,
    pub linked_programs: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ffp_fragment_shader {
    pub entry: ffp_frag_desc,
    pub id: GLuint,
    pub linked_programs: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_ffp_destroy_ctx {
    pub priv_: *mut shader_glsl_priv,
    pub context_gl: *const wined3d_context_gl,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_blitter_args {
    pub texture_type: GLenum,
    pub fixup: color_fixup_desc,
    pub use_colour_key: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glsl_blitter_program {
    pub entry: wine_rb_entry,
    pub args: glsl_blitter_args,
    pub id: GLuint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct wined3d_glsl_blitter {
    pub blitter: wined3d_blitter,
    pub string_buffers: wined3d_string_buffer_list,
    pub programs: wine_rb_tree,
    pub palette_texture: GLuint,
}
unsafe extern "C" fn debug_gl_shader_type(type_0: GLenum) -> *const i8 {
    match type_0 {
        GL_VERTEX_SHADER => return b"GL_VERTEX_SHADER\0".as_ptr() as *const i8,
        GL_TESS_CONTROL_SHADER => return b"GL_TESS_CONTROL_SHADER\0".as_ptr() as *const i8,
        GL_TESS_EVALUATION_SHADER => return b"GL_TESS_EVALUATION_SHADER\0".as_ptr() as *const i8,
        GL_GEOMETRY_SHADER => return b"GL_GEOMETRY_SHADER\0".as_ptr() as *const i8,
        GL_FRAGMENT_SHADER => return b"GL_FRAGMENT_SHADER\0".as_ptr() as *const i8,
        GL_COMPUTE_SHADER => return b"GL_COMPUTE_SHADER\0".as_ptr() as *const i8,
        _ => {
            return wine_dbg_sprintf(
                b"UNKNOWN(%#x)\0".as_ptr() as *const i8,
                type_0,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_get_prefix(mut type_0: wined3d_shader_type) -> *const i8 {
    match type_0 as u32 {
        WINED3D_SHADER_TYPE_VERTEX => {
            return b"vs\0".as_ptr() as *const i8;
        }
        WINED3D_SHADER_TYPE_HULL => {
            return b"hs\0".as_ptr() as *const i8;
        }
        WINED3D_SHADER_TYPE_DOMAIN => {
            return b"ds\0".as_ptr() as *const i8;
        }
        WINED3D_SHADER_TYPE_GEOMETRY => {
            return b"gs\0".as_ptr() as *const i8;
        }
        WINED3D_SHADER_TYPE_PIXEL => {
            return b"ps\0".as_ptr() as *const i8;
        }
        WINED3D_SHADER_TYPE_COMPUTE => {
            return b"cs\0".as_ptr() as *const i8;
        }
        _ => {
            FIXME!("Unhandled shader type %#x.\n", type_0);
            return b"unknown\0".as_ptr() as *const i8;
        }
    }
}

unsafe extern "C" fn shader_glsl_get_version(gl_info: *const wined3d_gl_info) -> core::ffi::c_uint {
    if (*gl_info).glsl_version >= MAKEDWORD_VERSION!(4, 40) {
        return 440;
    } else if (*gl_info).glsl_version >= MAKEDWORD_VERSION!(1, 50) {
        return 150;
    } else if (*gl_info).glsl_version >= MAKEDWORD_VERSION!(1, 30) {
        return 130;
    } else {
        return 120;
    }
}

unsafe extern "C" fn shader_glsl_add_version_declaration(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
) {
    shader_addline(buffer, b"#version %u\n\0".as_ptr() as *const i8, shader_glsl_get_version(gl_info));
}

unsafe extern "C" fn shader_glsl_full_ffp_varyings(
    gl_info: *const wined3d_gl_info,
) -> ::core::ffi::c_uint {
    return ((*gl_info).limits.glsl_varyings
        >= (if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
            WINED3D_MAX_FFP_TEXTURES * 4
        } else {
            (WINED3D_MAX_FFP_TEXTURES + 2) * 4
                + 1
        }) as ::core::ffi::c_uint) as ::core::ffi::c_int as ::core::ffi::c_uint;
}

unsafe extern "C" fn shader_glsl_append_imm_vec(
    mut buffer: *mut wined3d_string_buffer,
    mut values: *const ::core::ffi::c_float,
    mut size: ::core::ffi::c_uint,
    mut gl_info: *const wined3d_gl_info,
) {
    let mut int_values: *const ::core::ffi::c_int = values as *const ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    let mut str: [::core::ffi::c_char; 17] = [0; 17];
    if (*gl_info).supported[ARB_SHADER_BIT_ENCODING as usize] == 0 {
        if size > 1 {
            shader_addline(
                buffer,
                b"vec%u(\0" as *const u8 as *const ::core::ffi::c_char,
                size,
            );
        }
        i = 0;
        while i < size {
            wined3d_ftoa(
                *values.add(i as usize),
                &raw mut str as *mut ::core::ffi::c_char,
            );
            shader_addline(
                buffer,
                if i != 0 {
                    b", %s\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut str as *mut ::core::ffi::c_char,
            );
            i = i.wrapping_add(1);
        }
        if size > 1 {
            shader_addline(buffer, b")\0" as *const u8 as *const ::core::ffi::c_char);
        }
        return;
    }
    shader_addline(
        buffer,
        b"intBitsToFloat(\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if size > 1 {
        shader_addline(
            buffer,
            b"ivec%u(\0" as *const u8 as *const ::core::ffi::c_char,
            size,
        );
    }
    i = 0;
    while i < size {
        wined3d_ftoa(
            *values.add(i as usize),
            &raw mut str as *mut ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            if i != 0 {
                b", %#x /* %s */\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"%#x /* %s */\0" as *const u8 as *const ::core::ffi::c_char
            },
            *int_values.add(i as usize),
            &raw mut str as *mut ::core::ffi::c_char,
        );
        i = i.wrapping_add(1);
    }
    if size > 1 {
        shader_addline(buffer, b")\0" as *const u8 as *const ::core::ffi::c_char);
    }
    shader_addline(buffer, b")\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn shader_glsl_append_imm_ivec(
    mut buffer: *mut wined3d_string_buffer,
    mut values: *const ::core::ffi::c_int,
    mut size: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_int = 0;
    if size == 0 || size > 4 {
        ERR!("Invalid vector size %u.\n", size);
        return;
    }
    if size > 1 {
        shader_addline(
            buffer,
            b"ivec%u(\0" as *const u8 as *const ::core::ffi::c_char,
            size,
        );
    }
    i = 0;
    while (i as ::core::ffi::c_uint) < size {
        shader_addline(
            buffer,
            if i != 0 {
                b", %#x\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"%#x\0" as *const u8 as *const ::core::ffi::c_char
            },
            *values.offset(i as isize),
        );
        i += 1;
    }
    if size > 1 {
        shader_addline(buffer, b")\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
#[no_mangle]
pub unsafe extern "C" fn print_glsl_info_log(gl_info: *const wined3d_gl_info, id: GLuint, program: BOOL) {
    let mut length: core::ffi::c_int = 0;
    let mut log: *mut core::ffi::c_char;

    if !(WARN_ON!(__wine_dbch_d3d_shader) != 0) && !(FIXME_ON!(__wine_dbch_d3d_shader) != 0) {
        return;
    }

    if program != 0 {
        ((*gl_info).gl_ops.ext.p_glGetProgramiv.unwrap_unchecked())(id, GL_INFO_LOG_LENGTH, core::ptr::addr_of_mut!(length));
    } else {
        ((*gl_info).gl_ops.ext.p_glGetShaderiv.unwrap_unchecked())(id, GL_INFO_LOG_LENGTH, core::ptr::addr_of_mut!(length));
    }

    /* A size of 1 is just a null-terminated string, so the log should be bigger than
     * that if there are errors. */
    if length > 1 {
        let mut ptr: *const core::ffi::c_char = core::ptr::null();
        let mut end: *const core::ffi::c_char = core::ptr::null();
        let mut line: *const core::ffi::c_char = core::ptr::null();

        log = malloc(length as usize) as *mut core::ffi::c_char;
        if program != 0 {
            ((*gl_info).gl_ops.ext.p_glGetProgramInfoLog.unwrap_unchecked())(id, length as GLsizei, core::ptr::null_mut::<GLsizei>(), log as *mut GLchar);
        } else {
            ((*gl_info).gl_ops.ext.p_glGetShaderInfoLog.unwrap_unchecked())(id, length as GLsizei, core::ptr::null_mut::<GLsizei>(), log as *mut GLchar);
        }

        ptr = log;
        /* The info log is supposed to be zero-terminated. Note that at least
         * some versions of fglrx don't terminate the string properly. The
         * reported length does include the supposed terminator though, so we
         * don't care here. */
        end = ptr.offset((length - 1) as isize) as *const core::ffi::c_char;
        if ((*gl_info).quirks & WINED3D_QUIRK_INFO_LOG_SPAM) != 0 {
            WARN!("Info log received from GLSL shader #%u:\n", id);
            loop {
                line = wined3d_get_line(core::ptr::addr_of_mut!(ptr), end);
                if line.is_null() {
                    break;
                }
                WARN!("    %.*s", (ptr.offset_from(line)) as core::ffi::c_int, line);
            }
        } else {
            loop {
                line = wined3d_get_line(core::ptr::addr_of_mut!(ptr), end);
                if line.is_null() {
                    break;
                }
            }
        }
        free(log as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn shader_glsl_compile(gl_info: *const wined3d_gl_info, shader: GLuint, mut src: *const core::ffi::c_char) {
    let mut ptr: *const core::ffi::c_char = core::ptr::null();
    let mut end: *const core::ffi::c_char = core::ptr::null();
    let mut line: *const core::ffi::c_char = core::ptr::null();

    if ((TRACE_ON!(__wine_dbch_d3d_shader)) != 0) {
        ptr = src;
        end = ptr.offset(strlen(ptr) as isize);
        loop {
            line = wined3d_get_line(&raw mut ptr, end);
            if line.is_null() {
                break;
            }
            WINE_TRACE_!(__wine_dbch_d3d_shader,
                b"    %.*s\0".as_ptr() as *const core::ffi::c_char,
                ptr.offset_from(line) as core::ffi::c_int,
                line,
            );
        }
    }

    ((*gl_info).gl_ops.ext.p_glShaderSource.unwrap_unchecked())(
        shader,
        1,
        &raw mut src as *const *const GLchar,
        core::ptr::null::<GLint>(),
    );
    checkGLcall!(gl_info, b"glShaderSource\0".as_ptr() as *const core::ffi::c_char);
    ((*gl_info).gl_ops.ext.p_glCompileShader.unwrap_unchecked())(shader);
    checkGLcall!(gl_info, b"glCompileShader\0".as_ptr() as *const core::ffi::c_char);
    print_glsl_info_log(gl_info, shader, (FALSE) as BOOL);
}

unsafe extern "C" fn shader_glsl_dump_program_source(gl_info: *const wined3d_gl_info, program: GLuint) {
    let mut i: GLint = 0;
    let mut shader_count: GLint = 0;
    let mut source_size: GLint = -1;
    let mut shaders: *mut GLuint = core::ptr::null_mut::<GLuint>();
    let mut source: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    (*gl_info)
        .gl_ops
        .ext
        .p_glGetProgramiv
        .unwrap_unchecked()(
        program,
        GL_ATTACHED_SHADERS as GLenum,
        core::ptr::addr_of_mut!(shader_count),
    );
    shaders = calloc(
        (shader_count as size_t) as _,
        (core::mem::size_of::<GLuint>() as size_t) as _,
    ) as *mut GLuint;
    if shaders.is_null() {
        ERR!("Failed to allocate shader array memory.\n");
        return;
    }
    (*gl_info)
        .gl_ops
        .ext
        .p_glGetAttachedShaders
        .unwrap_unchecked()(
        program,
        shader_count as GLsizei,
        core::ptr::null_mut::<GLsizei>(),
        shaders,
    );
    i = 0;
    while i < shader_count {
        let mut ptr: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
        let mut end: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
        let mut line: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
        let mut tmp: GLint = 0;
        (*gl_info)
            .gl_ops
            .ext
            .p_glGetShaderiv
            .unwrap_unchecked()(
            *shaders.offset(i as isize),
            GL_SHADER_SOURCE_LENGTH as GLenum,
            core::ptr::addr_of_mut!(tmp),
        );
        if source_size < tmp {
            free(source as *mut core::ffi::c_void);
            source = malloc(tmp as size_t) as *mut core::ffi::c_char;
            if source.is_null() {
                ERR!("Failed to allocate %d bytes for shader source.\n", tmp);
                free(shaders as *mut core::ffi::c_void);
                return;
            }
            source_size = tmp;
        }
        (*gl_info)
            .gl_ops
            .ext
            .p_glGetShaderSource
            .unwrap_unchecked()(
            *shaders.offset(i as isize),
            source_size as GLsizei,
            core::ptr::null_mut::<GLsizei>(),
            source as *mut GLchar,
        );
        ptr = source;
        end = ptr.offset((tmp - 1) as isize) as *const core::ffi::c_char;
        FIXME!("Shader %u:\n", *shaders.offset(i as isize));
        (*gl_info)
            .gl_ops
            .ext
            .p_glGetShaderiv
            .unwrap_unchecked()(
            *shaders.offset(i as isize),
            GL_SHADER_TYPE as GLenum,
            core::ptr::addr_of_mut!(tmp),
        );
        FIXME!("    GL_SHADER_TYPE: %s.\n", debug_gl_shader_type(tmp as GLenum));
        (*gl_info)
            .gl_ops
            .ext
            .p_glGetShaderiv
            .unwrap_unchecked()(
            *shaders.offset(i as isize),
            GL_COMPILE_STATUS as GLenum,
            core::ptr::addr_of_mut!(tmp),
        );
        FIXME!("    GL_COMPILE_STATUS: %d.\n", tmp);
        FIXME!("\n");
        loop {
            line = wined3d_get_line(core::ptr::addr_of_mut!(ptr), end);
            if line.is_null() {
                break;
            }
            FIXME!("    %.*s\n", ptr.offset_from(line) as core::ffi::c_longlong as core::ffi::c_int, line);
        }
        FIXME!("\n");
        i += 1;
    }
    free(source as *mut core::ffi::c_void);
    free(shaders as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn shader_glsl_validate_link(gl_info: *const wined3d_gl_info, program: GLuint) {
    let mut tmp: GLint = 0;

    if ((TRACE_ON!(__wine_dbch_d3d_shader)) == 0) && ((FIXME_ON!(__wine_dbch_d3d_shader)) == 0) {
        return;
    }

    (*gl_info)
        .gl_ops
        .ext
        .p_glGetProgramiv
        .unwrap_unchecked()(
        program,
        GL_LINK_STATUS as GLenum,
        core::ptr::addr_of_mut!(tmp),
    );
    if tmp == 0 {
        if ((FIXME_ON!(__wine_dbch_d3d_shader)) != 0) {
            FIXME!("Program %u link status invalid.\n", program);
        }
        shader_glsl_dump_program_source(gl_info, program);
    }

    print_glsl_info_log(gl_info, program, (TRUE) as BOOL);
}

unsafe extern "C" fn create_resource_bindings(
    gl_info: *const wined3d_gl_info,
    shader_type: wined3d_shader_type,
    count: *mut ::core::ffi::c_uint,
) -> *mut vkd3d_shader_resource_binding {
    let mut bindings: *mut vkd3d_shader_resource_binding = core::ptr::null_mut();
    let mut visibility: vkd3d_shader_visibility;
    let mut base: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;

    wined3d_gl_limits_get_uniform_block_range(
        core::ptr::addr_of!((*gl_info).limits),
        shader_type,
        core::ptr::addr_of_mut!(base),
        count,
    );
    bindings = calloc(
        (*count as usize) as _,
        (core::mem::size_of::<vkd3d_shader_resource_binding>()) as _,
    ) as *mut vkd3d_shader_resource_binding;
    if bindings.is_null() {
        return core::ptr::null_mut();
    }

    visibility = vkd3d_shader_visibility_from_wined3d(shader_type);
    i = 0 as ::core::ffi::c_uint;
    while i < *count {
        (*bindings.offset(i as isize)).type_ = VKD3D_SHADER_DESCRIPTOR_TYPE_CBV;
        (*bindings.offset(i as isize)).register_space = 0 as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).register_index = i;
        (*bindings.offset(i as isize)).shader_visibility = visibility;
        (*bindings.offset(i as isize)).flags = VKD3D_SHADER_BINDING_FLAG_BUFFER as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).binding.set = 0 as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).binding.binding = base.wrapping_add(i);
        (*bindings.offset(i as isize)).binding.count = 1 as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }

    return bindings;
}

unsafe extern "C" fn create_combined_resource_sampler_bindings(
    mut context_gl: *const wined3d_context_gl,
    mut shader: *const wined3d_shader,
    mut count: *mut ::core::ffi::c_uint,
) -> *mut vkd3d_shader_combined_resource_sampler {
    let mut bindings: *mut vkd3d_shader_combined_resource_sampler =
        ::core::ptr::null_mut::<vkd3d_shader_combined_resource_sampler>();
    let mut bind_idx: ::core::ffi::c_uint = 0;
    let mut shader_sampler_count: ::core::ffi::c_uint = 0;
    let mut base: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut entry: *mut wined3d_shader_sampler_map_entry =
        ::core::ptr::null_mut::<wined3d_shader_sampler_map_entry>();
    let mut visibility: vkd3d_shader_visibility = VKD3D_SHADER_VISIBILITY_ALL;
    let mut tex_unit_map: *const ::core::ffi::c_uint = ::core::ptr::null::<::core::ffi::c_uint>();
    tex_unit_map = wined3d_context_gl_get_tex_unit_mapping(
        context_gl,
        &raw const (*shader).reg_maps.shader_version,
        &raw mut base,
        count,
    );
    shader_sampler_count = (*shader).reg_maps.sampler_map.count as ::core::ffi::c_uint;
    if shader_sampler_count > *count {
        WINE_FIXME!("Shader %p needs %u samplers, but only %u are supported.\n", shader, shader_sampler_count, *count);
        return ::core::ptr::null_mut::<vkd3d_shader_combined_resource_sampler>();
    }
    *count = min!(shader_sampler_count, *count);

    bindings = calloc(
        (*count as usize) as _,
        (::core::mem::size_of::<vkd3d_shader_combined_resource_sampler>() as usize) as _,
    ) as *mut vkd3d_shader_combined_resource_sampler;
    if bindings.is_null() {
        return ::core::ptr::null_mut::<vkd3d_shader_combined_resource_sampler>();
    }
    visibility = vkd3d_shader_visibility_from_wined3d((*shader).reg_maps.shader_version.type_);
    i = 0 as ::core::ffi::c_uint;
    while i < *count {
        entry = (*shader).reg_maps.sampler_map.entries.offset(i as isize)
            as *mut wined3d_shader_sampler_map_entry;
        bind_idx = base.wrapping_add((*entry).bind_idx);
        if !tex_unit_map.is_null() {
            bind_idx = *tex_unit_map.offset(bind_idx as isize);
        }
        (*bindings.offset(i as isize)).resource_space = 0 as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).resource_index = (*entry).resource_idx;
        (*bindings.offset(i as isize)).sampler_space = 0 as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).sampler_index = (*entry).sampler_idx;
        (*bindings.offset(i as isize)).shader_visibility = visibility;
        (*bindings.offset(i as isize)).flags = VKD3D_SHADER_BINDING_FLAG_IMAGE as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).binding.set = 0 as ::core::ffi::c_uint;
        (*bindings.offset(i as isize)).binding.binding = bind_idx;
        (*bindings.offset(i as isize)).binding.count = 1 as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    return bindings;
}

unsafe extern "C" fn shader_glsl_generate_vkd3d_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    gl_shader_type: GLenum,
) -> GLuint {
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*shader).reg_maps.shader_version);
    let mut combined_samplers: *mut vkd3d_shader_combined_resource_sampler = core::ptr::null_mut();
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut xfb_info: vkd3d_shader_transform_feedback_info = core::mem::zeroed();
    let mut binding_count: u32 = 0;
    let mut combined_sampler_count: u32 = 0;
    let mut interface_info: vkd3d_shader_interface_info = core::mem::zeroed();
    let mut so_desc: *const wined3d_stream_output_desc = core::ptr::null();
    let mut bindings: *mut vkd3d_shader_resource_binding = core::ptr::null_mut();
    let mut info: vkd3d_shader_compile_info = core::mem::zeroed();
    let mut glsl: vkd3d_shader_code = core::mem::zeroed();
    let mut shader_id: GLuint = 0;
    let mut messages: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: i32 = 0;
    let compile_options: [vkd3d_shader_compile_option; 1] = [vkd3d_shader_compile_option {
        name: VKD3D_SHADER_COMPILE_OPTION_API_VERSION,
        value: VKD3D_SHADER_API_VERSION_1_6 as u32,
    }];

    if (*version).type_ as u32 == WINED3D_SHADER_TYPE_GEOMETRY as u32 && {
        so_desc = (*shader).u.gs.so_desc;
        !so_desc.is_null()
    } {
        xfb_info.type_ = VKD3D_SHADER_STRUCTURE_TYPE_TRANSFORM_FEEDBACK_INFO;
        xfb_info.next = core::ptr::null();
        xfb_info.elements = (*so_desc).elements as *const vkd3d_shader_transform_feedback_element;
        xfb_info.element_count = (*so_desc).element_count;
        xfb_info.buffer_strides = core::ptr::addr_of!((*so_desc).buffer_strides) as *const u32;
        xfb_info.buffer_stride_count = (*so_desc).buffer_stride_count;

        interface_info.next = core::ptr::addr_of_mut!(xfb_info) as *const core::ffi::c_void;
    } else {
        interface_info.next = core::ptr::null();
    }

    bindings = create_resource_bindings(gl_info, (*version).type_, core::ptr::addr_of_mut!(binding_count));
    if bindings.is_null() {
        ERR!("Failed to create resource bindings.\n");
        return 0;
    }

    combined_samplers = create_combined_resource_sampler_bindings(context_gl, shader, core::ptr::addr_of_mut!(combined_sampler_count));
    if combined_samplers.is_null() {
        ERR!("Failed to create combined sampler bindings.\n");
        free(bindings as *mut core::ffi::c_void);
        return 0;
    }

    interface_info.type_ = VKD3D_SHADER_STRUCTURE_TYPE_INTERFACE_INFO;
    interface_info.bindings = bindings;
    interface_info.binding_count = binding_count;
    interface_info.push_constant_buffers = core::ptr::null();
    interface_info.push_constant_buffer_count = 0;
    interface_info.combined_samplers = combined_samplers;
    interface_info.combined_sampler_count = combined_sampler_count;
    interface_info.uav_counters = core::ptr::null();
    interface_info.uav_counter_count = 0;

    info.type_ = VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO;
    info.next = core::ptr::addr_of_mut!(interface_info) as *const core::ffi::c_void;
    if (*shader).source_type as u32 == VKD3D_SHADER_SOURCE_D3D_BYTECODE as u32 {
        info.source.code = (*shader).function as *const core::ffi::c_void;
        info.source.size = (*shader).functionLength as usize;
    } else {
        info.source.code = (*shader).byte_code;
        info.source.size = (*shader).byte_code_size as usize;
    }
    info.source_type = (*shader).source_type;
    info.target_type = VKD3D_SHADER_TARGET_GLSL;
    info.options = core::ptr::addr_of!(compile_options) as *const vkd3d_shader_compile_option;
    info.option_count = ARRAY_SIZE!(compile_options) as u32;
    info.log_level = VKD3D_SHADER_LOG_WARNING;
    info.source_name = core::ptr::null();

    ret = vkd3d_shader_compile(
        core::ptr::addr_of_mut!(info),
        core::ptr::addr_of_mut!(glsl),
        core::ptr::addr_of_mut!(messages),
    );
    if !messages.is_null() && *messages as i32 != 0 && ((FIXME_ON!(__wine_dbch_d3d_shader)) != 0) {
        let mut ptr: *const core::ffi::c_char = core::ptr::null();
        let mut end: *const core::ffi::c_char = core::ptr::null();
        let mut line: *const core::ffi::c_char = core::ptr::null();

        FIXME!("Shader log:\n");
        ptr = messages;
        end = ptr.offset(strlen(ptr) as isize);
        loop {
            line = wined3d_get_line(core::ptr::addr_of_mut!(ptr), end);
            if line.is_null() {
                break;
            }
            FIXME!(
                "    %.*s\n",
                ptr.offset_from(line) as i32,
                line,
            );
        }
        FIXME!("\n");
    }
    vkd3d_shader_free_messages(messages);
    free(combined_samplers as *mut core::ffi::c_void);
    free(bindings as *mut core::ffi::c_void);

    if ret < 0 {
        ERR!("Failed to compile shader, ret %d.\n", ret);
        return 0;
    }

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(gl_shader_type);
    if shader_id == 0 {
        ERR!("Failed to create shader.\n");
        vkd3d_shader_free_shader_code(core::ptr::addr_of_mut!(glsl));
        return 0;
    }

    TRACE!("Compiling shader object %u.\n", shader_id);

    ((*gl_info).gl_ops.ext.p_glShaderSource.unwrap_unchecked())(
        shader_id,
        1,
        core::ptr::addr_of_mut!(glsl.code) as *const *const GLchar,
        core::ptr::addr_of!(glsl.size) as *const GLint,
    );
    checkGLcall!(gl_info, "glShaderSource");
    ((*gl_info).gl_ops.ext.p_glCompileShader.unwrap_unchecked())(shader_id);
    checkGLcall!(gl_info, "glCompileShader");
    print_glsl_info_log(gl_info, shader_id, (FALSE) as BOOL);

    vkd3d_shader_free_shader_code(core::ptr::addr_of_mut!(glsl));

    return shader_id;
}

unsafe extern "C" fn shader_glsl_use_layout_qualifier(gl_info: *const wined3d_gl_info) -> BOOL {
    return (shader_glsl_get_version(gl_info) >= 140) as BOOL;
}

unsafe extern "C" fn shader_glsl_use_layout_binding_qualifier(gl_info: *const wined3d_gl_info) -> BOOL {
    return ((*gl_info).supported[ARB_SHADING_LANGUAGE_420PACK as usize] != 0
        && shader_glsl_use_layout_qualifier(gl_info) != 0) as BOOL;
}

unsafe extern "C" fn shader_glsl_init_uniform_block_bindings(
    gl_info: *const wined3d_gl_info,
    priv_: *mut shader_glsl_priv,
    program_id: GLuint,
    reg_maps: *const wined3d_shader_reg_maps,
) {
    let prefix: *const ::core::ffi::c_char = shader_glsl_get_prefix((*reg_maps).shader_version.type_);
    let mut name: *mut wined3d_string_buffer = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut base: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut block_idx: GLuint = 0;

    if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
        return;
    }

    name = string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
    wined3d_gl_limits_get_uniform_block_range(
        core::ptr::addr_of!((*gl_info).limits),
        (*reg_maps).shader_version.type_,
        core::ptr::addr_of_mut!(base),
        core::ptr::addr_of_mut!(count),
    );
    i = 0;
    while i < count {
        if !((*reg_maps).cb_sizes[i as usize] == 0) {
            string_buffer_sprintf(
                name,
                b"block_%s_cb%u\0".as_ptr() as *const ::core::ffi::c_char,
                prefix,
                i,
            );
            block_idx = ((*gl_info).gl_ops.ext.p_glGetUniformBlockIndex.unwrap_unchecked())(program_id, (*name).buffer);
            ((*gl_info).gl_ops.ext.p_glUniformBlockBinding.unwrap_unchecked())(
                program_id,
                block_idx,
                (base as GLuint).wrapping_add(i as GLuint),
            );
        }
        i = i.wrapping_add(1);
    }
    checkGLcall!(gl_info, b"glUniformBlockBinding\0".as_ptr() as *const ::core::ffi::c_char);
    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), name);
}

unsafe extern "C" fn shader_glsl_load_samplers_range(gl_info: *const wined3d_gl_info, priv_: *mut shader_glsl_priv, program_id: GLuint, prefix: *const ::core::ffi::c_char, base: ::core::ffi::c_uint, count: ::core::ffi::c_uint, tex_unit_map: *const ::core::ffi::c_uint) {
    let sampler_name: *mut wined3d_string_buffer = string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
    let mut i: ::core::ffi::c_uint;
    let mut mapped_unit: ::core::ffi::c_uint;
    let mut name_loc: GLint;

    i = 0;
    while i < count {
        'body: {
            string_buffer_sprintf(sampler_name, b"%s_sampler%u\0".as_ptr() as *const ::core::ffi::c_char, prefix, i);
            name_loc = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*sampler_name).buffer);
            if name_loc == -1 {
                break 'body;
            }

            mapped_unit = if !tex_unit_map.is_null() {
                *tex_unit_map.add(base.wrapping_add(i) as usize)
            } else {
                base.wrapping_add(i)
            };
            if mapped_unit == (WINED3D_UNMAPPED_STAGE) as u32 || mapped_unit >= (*gl_info).limits.combined_samplers {
                ERR!("Trying to load sampler %s on unsupported unit %u.\n", (*sampler_name).buffer, mapped_unit);
            } else {
                TRACE!("Loading sampler %s on unit %u.\n", (*sampler_name).buffer, mapped_unit);
                ((*gl_info).gl_ops.ext.p_glUniform1i.unwrap_unchecked())(name_loc, mapped_unit as GLint);
            }
        }
        i = i.wrapping_add(1);
    }
    checkGLcall!(gl_info, "Load sampler bindings");
    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), sampler_name);
}

unsafe extern "C" fn shader_glsl_map_tex_unit(
    context: *const wined3d_context,
    shader_version: *const wined3d_shader_version,
    sampler_idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let context_gl: *const wined3d_context_gl = wined3d_context_gl_const(context);
    let mut tex_unit_map: *const ::core::ffi::c_uint = ::core::ptr::null::<::core::ffi::c_uint>();
    let mut base: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    tex_unit_map = wined3d_context_gl_get_tex_unit_mapping(
        context_gl,
        shader_version,
        core::ptr::addr_of_mut!(base),
        core::ptr::addr_of_mut!(count),
    );
    if sampler_idx >= count {
        return (WINED3D_UNMAPPED_STAGE) as u32;
    }
    if tex_unit_map.is_null() {
        return base.wrapping_add(sampler_idx);
    }
    return *tex_unit_map.offset(base.wrapping_add(sampler_idx) as isize);
}

unsafe extern "C" fn shader_glsl_append_sampler_binding_qualifier(
    buffer: *mut wined3d_string_buffer,
    context: *const wined3d_context,
    shader_version: *const wined3d_shader_version,
    sampler_idx: core::ffi::c_uint,
) {
    let mapped_unit: core::ffi::c_uint = shader_glsl_map_tex_unit(context, shader_version, sampler_idx);
    if mapped_unit != (WINED3D_UNMAPPED_STAGE) as u32 {
        shader_addline(
            buffer,
            b"layout(binding = %u)\n\0".as_ptr() as *const core::ffi::c_char,
            mapped_unit,
        );
    } else {
        ERR!("Unmapped sampler %u.\n", sampler_idx);
    }
}

unsafe extern "C" fn shader_glsl_load_samplers(
    context: *const wined3d_context,
    priv_: *mut shader_glsl_priv,
    program_id: GLuint,
    reg_maps: *const wined3d_shader_reg_maps,
) {
    let context_gl: *const wined3d_context_gl = wined3d_context_gl_const(context);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut shader_version: *const wined3d_shader_version = core::ptr::null();
    let mut tex_unit_map: *const u32 = core::ptr::null();
    let mut base: u32 = 0;
    let mut count: u32 = 0;
    let mut prefix: *const i8 = core::ptr::null();

    if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
        return;
    }

    shader_version = if !reg_maps.is_null() {
        core::ptr::addr_of!((*reg_maps).shader_version)
    } else {
        core::ptr::null()
    };
    prefix = shader_glsl_get_prefix(
        (if !shader_version.is_null() {
            (*shader_version).type_ as u32
        } else {
            WINED3D_SHADER_TYPE_PIXEL as u32
        }) as wined3d_shader_type,
    );
    tex_unit_map = wined3d_context_gl_get_tex_unit_mapping(context_gl, shader_version, core::ptr::addr_of_mut!(base), core::ptr::addr_of_mut!(count));
    shader_glsl_load_samplers_range(gl_info, priv_, program_id, prefix, base, count, tex_unit_map);
}

unsafe extern "C" fn shader_glsl_load_icb(
    gl_info: *const wined3d_gl_info,
    priv_: *mut shader_glsl_priv,
    program_id: GLuint,
    reg_maps: *const wined3d_shader_reg_maps,
) {
    let icb: *const wined3d_shader_immediate_constant_buffer = (*reg_maps).icb;

    if !icb.is_null() {
        let icb_name: *mut wined3d_string_buffer =
            string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
        let prefix: *const core::ffi::c_char =
            shader_glsl_get_prefix((*reg_maps).shader_version.type_);
        let icb_location: GLint;

        string_buffer_sprintf(
            icb_name,
            b"%s_icb\0".as_ptr() as *const core::ffi::c_char,
            prefix,
        );
        icb_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*icb_name).buffer);
        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            icb_location,
            (*icb).vec4_count as GLsizei,
            core::ptr::addr_of!((*icb).data) as *const GLfloat,
        );
        checkGLcall!(gl_info, b"Load immediate constant buffer\0".as_ptr() as *const core::ffi::c_char);

        string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), icb_name);
    }
}

unsafe extern "C" fn shader_glsl_load_images(gl_info: *const wined3d_gl_info, priv_: *mut shader_glsl_priv, program_id: GLuint, reg_maps: *const wined3d_shader_reg_maps) {
    let prefix: *const i8 = shader_glsl_get_prefix((*reg_maps).shader_version.type_);
    let mut name: *mut wined3d_string_buffer = core::ptr::null_mut();
    let mut location: GLint = 0;
    let mut i: u32 = 0;

    if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
        return;
    }

    name = string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
    i = 0;
    while i < MAX_UNORDERED_ACCESS_VIEWS {
        if !((*reg_maps).uav_resource_info[i as usize].type_ as u64 == 0) {
            string_buffer_sprintf(
                name,
                b"%s_image%u\0".as_ptr() as *const i8,
                prefix,
                i,
            );
            location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
            if !(location == -1) {
                ((*gl_info).gl_ops.ext.p_glUniform1i.unwrap_unchecked())(location, i as GLint);
            }
        }
        i = i.wrapping_add(1);
    }
    checkGLcall!(gl_info, b"Load image bindings\0".as_ptr() as *const i8);
    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), name);
}

unsafe extern "C" fn shader_glsl_load_program_resources(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    program_id: GLuint,
    shader: *const wined3d_shader,
) {
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);

    shader_glsl_init_uniform_block_bindings((*context_gl).gl_info, priv_, program_id, reg_maps);
    shader_glsl_load_icb((*context_gl).gl_info, priv_, program_id, reg_maps);
    /* Texture unit mapping is set up to be the same each time the shader
     * program is used so we can hardcode the sampler uniform values. */
    shader_glsl_load_samplers(core::ptr::addr_of!((*context_gl).c), priv_, program_id, reg_maps);
}

unsafe extern "C" fn append_transform_feedback_varying(varyings: *mut *const i8, varying_count: *mut u32, strings: *mut *mut i8, strings_length: *mut u32, buffer: *mut wined3d_string_buffer) {
    if !varyings.is_null() && !(*strings).is_null() {
        let mut ptr: *mut i8 = *strings;

        *varyings.add(*varying_count as usize) = ptr;

        memcpy(ptr as *mut core::ffi::c_void, (*buffer).buffer as *const core::ffi::c_void, ((*buffer).content_size + 1) as usize);
        ptr = ptr.add(((*buffer).content_size + 1) as usize);

        *strings = ptr;
    }

    *strings_length += (*buffer).content_size + 1;
    *varying_count += 1;
}

unsafe extern "C" fn append_transform_feedback_skip_components(
    varyings: *mut *const core::ffi::c_char,
    varying_count: *mut core::ffi::c_uint,
    strings: *mut *mut core::ffi::c_char,
    strings_length: *mut core::ffi::c_uint,
    buffer: *mut wined3d_string_buffer,
    component_count: core::ffi::c_uint,
) {
    let mut j: core::ffi::c_uint;
    j = 0 as core::ffi::c_uint;
    while j < component_count / 4 as core::ffi::c_uint {
        string_buffer_sprintf(
            buffer,
            b"gl_SkipComponents4\0".as_ptr() as *const core::ffi::c_char,
        );
        append_transform_feedback_varying(varyings, varying_count, strings, strings_length, buffer);
        j = j.wrapping_add(1);
    }
    if component_count % 4 as core::ffi::c_uint != 0 {
        string_buffer_sprintf(
            buffer,
            b"gl_SkipComponents%u\0".as_ptr() as *const core::ffi::c_char,
            component_count % 4 as core::ffi::c_uint,
        );
        append_transform_feedback_varying(varyings, varying_count, strings, strings_length, buffer);
    }
}

unsafe extern "C" fn shader_glsl_generate_transform_feedback_varyings(
    mut buffer: *mut wined3d_string_buffer,
    mut varyings: *mut *const ::core::ffi::c_char,
    mut varying_count: *mut ::core::ffi::c_uint,
    mut strings: *mut ::core::ffi::c_char,
    mut strings_length: *mut ::core::ffi::c_uint,
    mut buffer_mode: GLenum,
    mut shader: *mut wined3d_shader,
) -> BOOL {
    let mut so_desc: *const wined3d_stream_output_desc = (*shader).u.gs.so_desc;
    let mut buffer_idx: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut length: ::core::ffi::c_uint = 0;
    let mut highest_output_slot: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut register_idx: ::core::ffi::c_uint = 0;
    let mut component_idx: ::core::ffi::c_uint = 0;
    let mut have_varyings_to_record: BOOL = (FALSE as i32);
    length = 0;
    count = length;
    highest_output_slot = 0;
    buffer_idx = 0;
    while buffer_idx < WINED3D_MAX_STREAM_OUTPUT_BUFFERS {
        stride = 0;
        let mut current_block_24: u64;
        i = 0;
        while i < (*so_desc).element_count {
            let mut e: *const wined3d_stream_output_element =
                (*so_desc).elements.offset(i as isize) as *const wined3d_stream_output_element;
            highest_output_slot = max!(highest_output_slot, (*e).output_slot as ::core::ffi::c_uint);
            if !((*e).output_slot as ::core::ffi::c_uint != buffer_idx) {
                if (*e).stream_idx != 0 {
                    WINE_FIXME!("Unhandled stream %u.\n", (*e).stream_idx);
                } else {
                    stride = stride.wrapping_add((*e).component_count as ::core::ffi::c_uint);
                    if (*e).semantic_name.is_null() {
                        append_transform_feedback_skip_components(
                            varyings,
                            &raw mut count,
                            &raw mut strings,
                            &raw mut length,
                            buffer,
                            (*e).component_count as ::core::ffi::c_uint,
                        );
                    } else if !(shader_get_stream_output_register_info(
                        shader,
                        e,
                        &raw mut register_idx,
                        &raw mut component_idx,
                    ) == 0)
                    {
                        if component_idx != 0
                            || (*e).component_count as ::core::ffi::c_int
                                != 4
                        {
                            if (*so_desc).rasterizer_stream_idx != WINED3D_NO_RASTERIZER_STREAM {
                                WINE_FIXME!("Unsupported component range %u-%u.\n", component_idx, (*e).component_count as ::core::ffi::c_int);
                                append_transform_feedback_skip_components(
                                    varyings,
                                    &raw mut count,
                                    &raw mut strings,
                                    &raw mut length,
                                    buffer,
                                    (*e).component_count as ::core::ffi::c_uint,
                                );
                                current_block_24 = 6873731126896040597;
                            } else {
                                string_buffer_sprintf(
                                    buffer,
                                    b"shader_in_out.reg%u_%u_%u\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    register_idx,
                                    component_idx,
                                    component_idx
                                        .wrapping_add((*e).component_count as ::core::ffi::c_uint)
                                        .wrapping_sub(1 as ::core::ffi::c_uint),
                                );
                                append_transform_feedback_varying(
                                    varyings,
                                    &raw mut count,
                                    &raw mut strings,
                                    &raw mut length,
                                    buffer,
                                );
                                current_block_24 = 11636175345244025579;
                            }
                        } else {
                            string_buffer_sprintf(
                                buffer,
                                b"shader_in_out.reg%u\0" as *const u8 as *const ::core::ffi::c_char,
                                register_idx,
                            );
                            append_transform_feedback_varying(
                                varyings,
                                &raw mut count,
                                &raw mut strings,
                                &raw mut length,
                                buffer,
                            );
                            current_block_24 = 11636175345244025579;
                        }
                        match current_block_24 {
                            6873731126896040597 => {}
                            _ => {
                                have_varyings_to_record = TRUE as BOOL;
                            }
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if buffer_idx < (*so_desc).buffer_stride_count
            && stride
                < (*so_desc).buffer_strides[buffer_idx as usize]
                    .wrapping_div(4 as ::core::ffi::c_uint)
        {
            let mut component_count: ::core::ffi::c_uint = (*so_desc).buffer_strides
                [buffer_idx as usize]
                .wrapping_div(4 as ::core::ffi::c_uint)
                .wrapping_sub(stride);
            append_transform_feedback_skip_components(
                varyings,
                &raw mut count,
                &raw mut strings,
                &raw mut length,
                buffer,
                component_count,
            );
        }
        if highest_output_slot <= buffer_idx {
            break;
        }
        if buffer_mode == GL_INTERLEAVED_ATTRIBS as GLenum {
            string_buffer_sprintf(
                buffer,
                b"gl_NextBuffer\0" as *const u8 as *const ::core::ffi::c_char,
            );
            append_transform_feedback_varying(
                varyings,
                &raw mut count,
                &raw mut strings,
                &raw mut length,
                buffer,
            );
        }
        buffer_idx = buffer_idx.wrapping_add(1);
    }
    if !varying_count.is_null() {
        *varying_count = count;
    }
    if !strings_length.is_null() {
        *strings_length = length;
    }
    return have_varyings_to_record;
}

unsafe extern "C" fn shader_glsl_init_transform_feedback(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    program_id: GLuint,
    shader: *mut wined3d_shader,
) {
    let so_desc: *const wined3d_stream_output_desc = (*shader).u.gs.so_desc;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut buffer: *mut wined3d_string_buffer = core::ptr::null_mut();
    let mut i: u32 = 0;
    let mut count: u32 = 0;
    let mut length: u32 = 0;
    let mut varyings: *mut *const i8 = core::ptr::null_mut();
    let mut strings: *mut i8 = core::ptr::null_mut();
    let mut mode: GLenum = 0;

    if so_desc.is_null() {
        return;
    }

    if (*gl_info).supported[ARB_TRANSFORM_FEEDBACK3 as usize] != 0 {
        mode = GL_INTERLEAVED_ATTRIBS as GLenum;
    } else {
        let mut element_count: [u32; (WINED3D_MAX_STREAM_OUTPUT_BUFFERS as _)] = [0; (WINED3D_MAX_STREAM_OUTPUT_BUFFERS as _)];

        i = 0 as u32;
        while i < (*so_desc).element_count {
            if (*(*so_desc).elements.offset(i as isize)).semantic_name.is_null() {
                FIXME!("ARB_transform_feedback3 is needed for stream output gaps.\n");
                return;
            }
            element_count[(*(*so_desc).elements.offset(i as isize)).output_slot as usize] =
                element_count[(*(*so_desc).elements.offset(i as isize)).output_slot as usize]
                    .wrapping_add(1);
            i = i.wrapping_add(1);
        }

        if element_count[0 as usize] == (*so_desc).element_count {
            mode = GL_INTERLEAVED_ATTRIBS as GLenum;
        } else {
            mode = GL_SEPARATE_ATTRIBS as GLenum;
            i = 0 as u32;
            while (i as usize) < ARRAY_SIZE!(element_count) as usize {
                if element_count[i as usize] != 1 {
                    break;
                }
                i = i.wrapping_add(1);
            }
            while (i as usize) < ARRAY_SIZE!(element_count) as usize {
                if element_count[i as usize] != 0 {
                    FIXME!("Only single element per buffer is allowed in separate mode.\n");
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    buffer = string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));

    if shader_glsl_generate_transform_feedback_varyings(
        buffer,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(count),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(length),
        mode,
        shader,
    ) == 0
    {
        FIXME!("No varyings to record, disabling transform feedback.\n");
        (*shader).u.gs.so_desc = core::ptr::null::<wined3d_stream_output_desc>();
        string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), buffer);
        return;
    }

    varyings = calloc(
        (count as usize) as _,
        (core::mem::size_of::<*const i8>() as usize) as _,
    ) as *mut *const i8;
    if varyings.is_null() {
        ERR!("Out of memory.\n");
        string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), buffer);
        return;
    }
    strings = calloc(
        (length as usize) as _,
        (core::mem::size_of::<i8>() as usize) as _,
    ) as *mut i8;
    if strings.is_null() {
        ERR!("Out of memory.\n");
        free(varyings as *mut core::ffi::c_void);
        string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), buffer);
        return;
    }

    shader_glsl_generate_transform_feedback_varyings(
        buffer,
        varyings,
        core::ptr::null_mut(),
        strings,
        core::ptr::null_mut(),
        mode,
        shader,
    );
    ((*gl_info).gl_ops.ext.p_glTransformFeedbackVaryings.unwrap_unchecked())(
        program_id,
        count as GLsizei,
        varyings as *const *const GLchar,
        mode,
    );
    checkGLcall!(gl_info, b"glTransformFeedbackVaryings\0".as_ptr() as *const i8);

    free(varyings as *mut core::ffi::c_void);
    free(strings as *mut core::ffi::c_void);
    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), buffer);
}

unsafe extern "C" fn walk_constant_heap(
    gl_info: *const wined3d_gl_info,
    constants: *const wined3d_vec4,
    constant_locations: *const GLint,
    heap: *const constant_heap,
    stack: *mut ::core::ffi::c_uchar,
    version: DWORD,
) {
    let mut start: ::core::ffi::c_uint = !0;
    let mut end: ::core::ffi::c_uint = 0;
    let mut stack_idx: ::core::ffi::c_int = 0;
    let mut heap_idx: ::core::ffi::c_uint = 1;
    let mut idx: ::core::ffi::c_uint = 0;

    if (*(*heap).entries.offset(heap_idx as isize)).version <= version {
        return;
    }

    idx = (*(*heap).entries.offset(heap_idx as isize)).idx;
    if *constant_locations.offset(idx as isize) != -1 {
        start = idx;
        end = idx;
    }
    *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as ::core::ffi::c_uchar;

    while stack_idx >= 0 {
        /* Note that we fall through to the next case statement. */
        let sw: ::core::ffi::c_int = *stack.offset(stack_idx as isize) as ::core::ffi::c_int;
        'sw: {
            if sw == HEAP_NODE_TRAVERSE_LEFT {
                let left_idx: ::core::ffi::c_uint = heap_idx << 1;
                if left_idx < (*heap).size
                    && (*(*heap).entries.offset(left_idx as isize)).version > version
                {
                    heap_idx = left_idx;
                    idx = (*(*heap).entries.offset(heap_idx as isize)).idx;
                    if *constant_locations.offset(idx as isize) != -1 {
                        if start > idx {
                            start = idx;
                        }
                        if end < idx {
                            end = idx;
                        }
                    }

                    let fresh_a = stack_idx;
                    stack_idx += 1;
                    *stack.offset(fresh_a as isize) = HEAP_NODE_TRAVERSE_RIGHT as ::core::ffi::c_uchar;
                    *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as ::core::ffi::c_uchar;
                    break 'sw;
                }
            }

            if sw == HEAP_NODE_TRAVERSE_LEFT || sw == HEAP_NODE_TRAVERSE_RIGHT {
                let right_idx: ::core::ffi::c_uint =
                    (heap_idx << 1).wrapping_add(1 as ::core::ffi::c_uint);
                if right_idx < (*heap).size
                    && (*(*heap).entries.offset(right_idx as isize)).version > version
                {
                    heap_idx = right_idx;
                    idx = (*(*heap).entries.offset(heap_idx as isize)).idx;
                    if *constant_locations.offset(idx as isize) != -1 {
                        if start > idx {
                            start = idx;
                        }
                        if end < idx {
                            end = idx;
                        }
                    }

                    let fresh_b = stack_idx;
                    stack_idx += 1;
                    *stack.offset(fresh_b as isize) = HEAP_NODE_POP as ::core::ffi::c_uchar;
                    *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as ::core::ffi::c_uchar;
                    break 'sw;
                }
            }

            if sw == HEAP_NODE_TRAVERSE_LEFT
                || sw == HEAP_NODE_TRAVERSE_RIGHT
                || sw == HEAP_NODE_POP
            {
                heap_idx >>= 1;
                stack_idx -= 1;
            }
        }
    }

    if start <= end {
        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            *constant_locations.offset(start as isize),
            end.wrapping_sub(start).wrapping_add(1 as ::core::ffi::c_uint) as GLsizei,
            core::ptr::addr_of!((*constants.offset(start as isize)).x),
        );
    }
    checkGLcall!(gl_info, b"walk_constant_heap()\0".as_ptr() as *const ::core::ffi::c_char);
}

unsafe extern "C" fn apply_clamped_constant(
    gl_info: *const wined3d_gl_info,
    location: GLint,
    data: *const wined3d_vec4,
) {
    let mut clamped_constant: [GLfloat; 4] = [0.0; 4];

    if location == -1 {
        return;
    }

    clamped_constant[0 as usize] = if (*data).x < -1.0f32 {
        -1.0f32
    } else if (*data).x > 1.0f32 {
        1.0f32
    } else {
        (*data).x
    } as GLfloat;
    clamped_constant[1 as usize] = if (*data).y < -1.0f32 {
        -1.0f32
    } else if (*data).y > 1.0f32 {
        1.0f32
    } else {
        (*data).y
    } as GLfloat;
    clamped_constant[2 as usize] = if (*data).z < -1.0f32 {
        -1.0f32
    } else if (*data).z > 1.0f32 {
        1.0f32
    } else {
        (*data).z
    } as GLfloat;
    clamped_constant[3 as usize] = if (*data).w < -1.0f32 {
        -1.0f32
    } else if (*data).w > 1.0f32 {
        1.0f32
    } else {
        (*data).w
    } as GLfloat;

    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        location,
        1,
        clamped_constant.as_mut_ptr(),
    );
}

unsafe extern "C" fn walk_constant_heap_clamped(gl_info: *const wined3d_gl_info, constants: *const wined3d_vec4, constant_locations: *const GLint, heap: *const constant_heap, stack: *mut u8, version: DWORD) {
    let mut stack_idx: i32 = 0;
    let mut heap_idx: u32 = 1;
    let mut idx: u32 = 0;

    if (*(*heap).entries.add(heap_idx as usize)).version <= version {
        return;
    }

    idx = (*(*heap).entries.add(heap_idx as usize)).idx;
    apply_clamped_constant(gl_info, *constant_locations.add(idx as usize), constants.add(idx as usize));
    *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as u8;

    while stack_idx >= 0 {
        /* Note that we fall through to the next case statement. */
        let sw: i32 = *stack.offset(stack_idx as isize) as i32;
        let mut at: u8 = if sw == HEAP_NODE_TRAVERSE_LEFT {
            0
        } else if sw == HEAP_NODE_TRAVERSE_RIGHT {
            1
        } else if sw == HEAP_NODE_POP {
            2
        } else {
            3
        };
        loop {
            match at {
                0 => {
                    let left_idx: u32 = heap_idx << 1;
                    if left_idx < (*heap).size && (*(*heap).entries.add(left_idx as usize)).version > version {
                        heap_idx = left_idx;
                        idx = (*(*heap).entries.add(heap_idx as usize)).idx;
                        apply_clamped_constant(gl_info, *constant_locations.add(idx as usize), constants.add(idx as usize));

                        let fresh0: i32 = stack_idx;
                        stack_idx += 1;
                        *stack.offset(fresh0 as isize) = HEAP_NODE_TRAVERSE_RIGHT as u8;
                        *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as u8;
                        break;
                    }
                    at = 1;
                    continue;
                }
                1 => {
                    let right_idx: u32 = (heap_idx << 1).wrapping_add(1);
                    if right_idx < (*heap).size && (*(*heap).entries.add(right_idx as usize)).version > version {
                        heap_idx = right_idx;
                        idx = (*(*heap).entries.add(heap_idx as usize)).idx;
                        apply_clamped_constant(gl_info, *constant_locations.add(idx as usize), constants.add(idx as usize));

                        let fresh1: i32 = stack_idx;
                        stack_idx += 1;
                        *stack.offset(fresh1 as isize) = HEAP_NODE_POP as u8;
                        *stack.offset(stack_idx as isize) = HEAP_NODE_TRAVERSE_LEFT as u8;
                        break;
                    }
                    at = 2;
                    continue;
                }
                2 => {
                    heap_idx >>= 1;
                    stack_idx -= 1;
                    break;
                }
                _ => break,
            }
        }
    }
    checkGLcall!(gl_info, b"walk_constant_heap_clamped()\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_load_constants_f(
    shader: *const wined3d_shader,
    context_gl: *mut wined3d_context_gl,
    constant_buffer: *mut wined3d_buffer,
    constant_locations: *const GLint,
    heap: *const constant_heap,
    stack: *mut ::core::ffi::c_uchar,
    version: ::core::ffi::c_uint,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut lconst: *const wined3d_shader_lconst = core::ptr::null();

    if !constant_buffer.is_null() {
        let constants: *const wined3d_vec4 = wined3d_buffer_load_sysmem(
            constant_buffer,
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const wined3d_vec4;

        /* 1.X pshaders have the constants clamped to [-1;1] implicitly. */
        if (*shader).reg_maps.shader_version.major as ::core::ffi::c_int == 1
            && (*shader).reg_maps.shader_version.type_ as ::core::ffi::c_uint
                == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint
        {
            walk_constant_heap_clamped(
                gl_info,
                constants,
                constant_locations,
                heap,
                stack,
                version as DWORD,
            );
        } else {
            walk_constant_heap(
                gl_info,
                constants,
                constant_locations,
                heap,
                stack,
                version as DWORD,
            );
        }
    }

    if !(*shader).load_local_constsF {
        TRACE!("No need to load local float constants for this shader.\n");
        return;
    }

    /* Immediate constants are clamped to [-1;1] at shader creation time if needed */
    lconst = ((*shader).constantsF.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(wined3d_shader_lconst, entry) as isize),
    ) as *mut wined3d_shader_lconst;
    while core::ptr::addr_of!((*lconst).entry) != core::ptr::addr_of!((*shader).constantsF) {
        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            *constant_locations.offset((*lconst).idx as isize),
            1,
            core::ptr::addr_of!((*lconst).value) as *const GLfloat,
        );
        lconst = ((*lconst).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(wined3d_shader_lconst, entry) as isize),
        ) as *mut wined3d_shader_lconst;
    }
    checkGLcall!(gl_info, b"glUniform4fv()\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn shader_glsl_load_constants_i(shader: *const wined3d_shader, context_gl: *mut wined3d_context_gl, constant_buffer: *mut wined3d_buffer, locations: *const GLint, mut constants_set: uint32_t) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut i: ::core::ffi::c_uint = 0;
    let mut ptr: *mut list;

    if !constant_buffer.is_null() {
        let constants: *const wined3d_ivec4 = wined3d_buffer_load_sysmem(constant_buffer, &raw mut (*context_gl).c) as *const wined3d_ivec4;

        while constants_set != 0 {
            /* We found this uniform name in the program - go ahead and send the data */
            i = wined3d_bit_scan(&raw mut constants_set) as ::core::ffi::c_uint;
            ((*gl_info).gl_ops.ext.p_glUniform4iv.unwrap_unchecked())(*locations.add(i as usize), 1, &raw const (*constants.add(i as usize)).x);
        }
    }

    /* Load immediate constants */
    ptr = list_head(&raw const (*shader).constantsI);
    while !ptr.is_null() {
        let lconst: *const wined3d_shader_lconst = LIST_ENTRY!(ptr, wined3d_shader_lconst, entry);
        let idx: ::core::ffi::c_uint = (*lconst).idx;
        let values: *const GLint = &raw const (*lconst).value as *const GLint;

        /* We found this uniform name in the program - go ahead and send the data */
        ((*gl_info).gl_ops.ext.p_glUniform4iv.unwrap_unchecked())(*locations.add(idx as usize), 1, values);
        ptr = list_next(&raw const (*shader).constantsI, ptr);
    }
    checkGLcall!(gl_info, "glUniform4iv()");
}

unsafe extern "C" fn shader_glsl_load_constants_b(
    shader: *const wined3d_shader,
    context_gl: *mut wined3d_context_gl,
    constant_buffer: *mut wined3d_buffer,
    locations: *const GLint,
    mut constants_set: uint32_t,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut i: ::core::ffi::c_uint = 0;
    let mut ptr: *mut list = ::core::ptr::null_mut::<list>();

    if !constant_buffer.is_null() {
        let constants: *const BOOL = wined3d_buffer_load_sysmem(
            constant_buffer,
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const BOOL;

        while constants_set != 0 {
            i = wined3d_bit_scan(core::ptr::addr_of_mut!(constants_set)) as ::core::ffi::c_uint;
            ((*gl_info).gl_ops.ext.p_glUniform1iv.unwrap_unchecked())(
                *locations.offset(i as isize),
                1,
                constants.offset(i as isize) as *const GLint,
            );
        }
    }

    /* Load immediate constants */
    ptr = list_head(core::ptr::addr_of!((*shader).constantsB));
    while !ptr.is_null() {
        let lconst: *const wined3d_shader_lconst = (ptr as *mut ::core::ffi::c_char)
            .sub(core::mem::offset_of!(wined3d_shader_lconst, entry))
            as *const wined3d_shader_lconst;
        let idx: ::core::ffi::c_uint = (*lconst).idx;
        let values: *const GLint = core::ptr::addr_of!((*lconst).value) as *const GLint;

        ((*gl_info).gl_ops.ext.p_glUniform1iv.unwrap_unchecked())(
            *locations.offset(idx as isize),
            1,
            values,
        );
        ptr = list_next(core::ptr::addr_of!((*shader).constantsB), ptr);
    }
    checkGLcall!(gl_info, b"glUniform1iv()\0".as_ptr() as *const ::core::ffi::c_char);
}

unsafe extern "C" fn reset_program_constant_version(
    entry: *mut wine_rb_entry,
    context: *mut core::ffi::c_void,
) {
    let _ = context;
    (*((entry as *mut u8).sub(core::mem::offset_of!(glsl_shader_prog_link, program_lookup_entry))
        as *mut glsl_shader_prog_link))
        .constant_version = 0;
}

unsafe extern "C" fn get_projection_matrix(
    context: *const wined3d_context,
    constants: *const wined3d_ffp_vs_constants,
    state: *const wined3d_state,
    mat: *mut wined3d_matrix,
) {
    let d3d_info: *const wined3d_d3d_info = (*context).d3d_info;
    let clip_control: bool;
    let flip: bool;
    let center_offset: f32;

    if ((*d3d_info).wined3d_creation_flags & WINED3D_LEGACY) == 0 {
        ERR!(b"Did not expect to enter this codepath without WINED3D_LEGACY.\n\0".as_ptr() as PCHAR);
    }

    clip_control = (*d3d_info).clip_control() != 0;
    flip = !clip_control;
    if !clip_control {
        center_offset = 1.0f32 + (*d3d_info).filling_convention_offset;
    } else {
        center_offset = 0.0f32;
    }

    if (*context).stream_info.position_transformed() != 0 {
        let x: f32 = (*state).viewports[0 as usize].x;
        let y: f32 = (*state).viewports[0 as usize].y;
        let w: f32 = (*state).viewports[0 as usize].width;
        let h: f32 = (*state).viewports[0 as usize].height;
        let x_scale: f32 = 2.0f32 / w;
        let x_offset: f32 = (center_offset - (2.0f32 * x) - w) / w;
        let y_scale: f32 = if flip { 2.0f32 / h } else { 2.0f32 / -h };
        let y_offset: f32 = if flip {
            (center_offset - (2.0f32 * y) - h) / h
        } else {
            (center_offset - (2.0f32 * y) - h) / -h
        };
        let zenable: bool = if !(*state).fb.depth_stencil.is_null() {
            if !(*state).depth_stencil_state.is_null() {
                (*(*state).depth_stencil_state).desc.depth != 0
            } else {
                true
            }
        } else {
            false
        };
        let z_scale: f32 = if zenable {
            if clip_control { 1.0f32 } else { 2.0f32 }
        } else {
            0.0f32
        };
        let z_offset: f32 = if zenable {
            if clip_control { 0.0f32 } else { -1.0f32 }
        } else {
            0.0f32
        };
        let projection: wined3d_matrix = wined3d_matrix {
            _11: x_scale,
            _12: 0.0f32,
            _13: 0.0f32,
            _14: 0.0f32,
            _21: 0.0f32,
            _22: y_scale,
            _23: 0.0f32,
            _24: 0.0f32,
            _31: 0.0f32,
            _32: 0.0f32,
            _33: z_scale,
            _34: 0.0f32,
            _41: x_offset,
            _42: y_offset,
            _43: z_offset,
            _44: 1.0f32,
        };

        *mat = projection;
    } else {
        let y_scale: f32 = if flip { -1.0f32 } else { 1.0f32 };
        let x_offset: f32 = center_offset / (*state).viewports[0 as usize].width;
        let y_offset: f32 = if flip {
            center_offset / (*state).viewports[0 as usize].height
        } else {
            -center_offset / (*state).viewports[0 as usize].height
        };
        let z_scale: f32 = if clip_control { 1.0f32 } else { 2.0f32 };
        let z_offset: f32 = if clip_control { 0.0f32 } else { -1.0f32 };
        let projection: wined3d_matrix = wined3d_matrix {
            _11: 1.0f32,
            _12: 0.0f32,
            _13: 0.0f32,
            _14: 0.0f32,
            _21: 0.0f32,
            _22: y_scale,
            _23: 0.0f32,
            _24: 0.0f32,
            _31: 0.0f32,
            _32: 0.0f32,
            _33: z_scale,
            _34: 0.0f32,
            _41: x_offset,
            _42: y_offset,
            _43: z_offset,
            _44: 1.0f32,
        };

        multiply_matrix(mat, &projection, &(*constants).projection_matrix);
    }
}

unsafe extern "C" fn shader_glsl_ffp_vertex_normalmatrix_uniform(
    context_gl: *const wined3d_context_gl,
    constants: *const wined3d_ffp_vs_constants,
    prog: *mut glsl_shader_prog_link,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;

    if (*prog).vs.normal_matrix_location == -1 {
        return;
    }

    ((*gl_info).gl_ops.ext.p_glUniformMatrix4fv.unwrap_unchecked())(
        (*prog).vs.normal_matrix_location,
        1,
        (FALSE as u8),
        core::ptr::addr_of!((*constants).modelview.not_blended.normal_matrix._11),
    );
    checkGLcall!(gl_info, "glUniformMatrix4fv");
}

unsafe extern "C" fn shader_glsl_ffp_vertex_texmatrix_uniform(
    context_gl: *const wined3d_context_gl,
    constants: *const wined3d_ffp_vs_constants,
    tex: ::core::ffi::c_uint,
    prog: *mut glsl_shader_prog_link,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;

    if tex >= WINED3D_MAX_FFP_TEXTURES {
        return;
    }
    if (*prog).vs.texture_matrix_location[tex as usize] == -1 {
        return;
    }

    ((*gl_info).gl_ops.ext.p_glUniformMatrix4fv.unwrap_unchecked())(
        (*prog).vs.texture_matrix_location[tex as usize],
        1,
        (FALSE as u8),
        &raw const (*(&raw const (*constants).texture_matrices as *const wined3d_matrix)
            .offset(tex as isize))
        ._11,
    );
    checkGLcall!(gl_info, "glUniformMatrix4fv");
}

unsafe extern "C" fn shader_glsl_ffp_vertex_material_uniform(
    mut context_gl: *mut wined3d_context_gl,
    mut state: *const wined3d_state,
    mut prog: *mut glsl_shader_prog_link,
) {
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut constants: *const wined3d_ffp_vs_constants = core::ptr::null::<wined3d_ffp_vs_constants>();

    constants = wined3d_buffer_load_sysmem(
        (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
        core::ptr::addr_of_mut!((*context_gl).c),
    ) as *const wined3d_ffp_vs_constants;

    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        (*prog).vs.material_specular_location,
        1 as GLsizei,
        core::ptr::addr_of!((*constants).material.specular.r),
    );
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())(
        (*prog).vs.material_shininess_location,
        (*constants).material.power as GLfloat,
    );
    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        (*prog).vs.material_ambient_location,
        1 as GLsizei,
        core::ptr::addr_of!((*constants).material.ambient.r),
    );
    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        (*prog).vs.material_diffuse_location,
        1 as GLsizei,
        core::ptr::addr_of!((*constants).material.diffuse.r),
    );
    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        (*prog).vs.material_emissive_location,
        1 as GLsizei,
        core::ptr::addr_of!((*constants).material.emissive.r),
    );
    checkGLcall!(gl_info, b"setting FFP material uniforms\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn shader_glsl_ffp_vertex_light_uniform(
    context_gl: *const wined3d_context_gl,
    state: *const wined3d_state,
    light: ::core::ffi::c_uint,
    type_: wined3d_light_type,
    constants: *const wined3d_light_constants,
    prog: *mut glsl_shader_prog_link,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;

    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].diffuse, 1, core::ptr::addr_of!((*constants).diffuse.r));
    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].specular, 1, core::ptr::addr_of!((*constants).specular.r));
    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].ambient, 1, core::ptr::addr_of!((*constants).ambient.r));

    match type_ as ::core::ffi::c_uint {
        WINED3D_LIGHT_POINT => {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].position, 1, core::ptr::addr_of!((*constants).position.x));
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].range, (*constants).range);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].c_att, (*constants).const_att);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].l_att, (*constants).linear_att);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].q_att, (*constants).quad_att);
        }

        WINED3D_LIGHT_SPOT => {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].position, 1, core::ptr::addr_of!((*constants).position.x));

            ((*gl_info).gl_ops.ext.p_glUniform3fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].direction, 1, core::ptr::addr_of!((*constants).direction.x));

            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].range, (*constants).range);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].falloff, (*constants).falloff);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].c_att, (*constants).const_att);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].l_att, (*constants).linear_att);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].q_att, (*constants).quad_att);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].cos_htheta, (*constants).cos_half_theta);
            ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.light_location[light as usize].cos_hphi, (*constants).cos_half_phi);
        }

        WINED3D_LIGHT_DIRECTIONAL => {
            ((*gl_info).gl_ops.ext.p_glUniform3fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].direction, 1, core::ptr::addr_of!((*constants).direction.x));
        }

        WINED3D_LIGHT_PARALLELPOINT => {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())((*prog).vs.light_location[light as usize].position, 1, core::ptr::addr_of!((*constants).position.x));
        }

        _ => {
            FIXME!("Unrecognized light type %#x.\n", type_);
        }
    }
    checkGLcall!(gl_info, b"setting FFP lights uniforms\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_pointsize_uniform(
    context_gl: *mut wined3d_context_gl,
    state: *const wined3d_state,
    prog: *mut glsl_shader_prog_link,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let constants: *const wined3d_ffp_vs_constants = wined3d_buffer_load_sysmem(
        (*(*context_gl).c.device).push_constants[(WINED3D_PUSH_CONSTANTS_VS_FFP) as usize],
        core::ptr::addr_of_mut!((*context_gl).c),
    ) as *const wined3d_ffp_vs_constants;

    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_min_location, (*constants).point_clamp.min as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_max_location, (*constants).point_clamp.max as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);

    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_location, (*constants).point.size as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_c_att_location, (*constants).point.scale_const as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_l_att_location, (*constants).point.scale_linear as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())((*prog).vs.pointsize_q_att_location, (*constants).point.scale_quad as GLfloat);
    checkGLcall!(gl_info, b"glUniform1f\0".as_ptr() as PCHAR);
}

unsafe extern "C" fn shader_glsl_load_fog_uniform(
    context_gl: *mut wined3d_context_gl,
    state: *const wined3d_state,
    prog: *mut glsl_shader_prog_link,
) {
    let constants = wined3d_buffer_load_sysmem(
        (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
        &raw mut (*context_gl).c,
    ) as *const wined3d_ffp_ps_constants;
    let gl_info = (*context_gl).gl_info;

    ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
        (*prog).ps.fog_color_location,
        1,
        &raw const (*constants).fog.colour.r,
    );
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())(
        (*prog).ps.fog_density_location,
        (*constants).fog.density as GLfloat,
    );
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())(
        (*prog).ps.fog_end_location,
        (*constants).fog.end as GLfloat,
    );
    ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())(
        (*prog).ps.fog_scale_location,
        (*constants).fog.scale as GLfloat,
    );
    checkGLcall!(gl_info, b"fog emulation uniforms\0".as_ptr() as PCHAR);
}


unsafe extern "C" fn shader_glsl_load_constants(
    priv_: *mut shader_glsl_priv,
    context: *mut wined3d_context,
    state: *const wined3d_state,
) {
    let vshader: *const wined3d_shader = (*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize];
    let pshader: *const wined3d_shader = (*state).shader[WINED3D_SHADER_TYPE_PIXEL as usize];
    let ctx_data: *const glsl_context_data = (*context).shader_backend_data as *const glsl_context_data;
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let prog: *mut glsl_shader_prog_link = (*ctx_data).glsl_program;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut position_fixup: [f32; 4 as usize * WINED3D_MAX_VIEWPORTS as usize] =
        [0.0f32; 4 as usize * WINED3D_MAX_VIEWPORTS as usize];
    let device: *mut wined3d_device = (*context).device;
    let constant_version: u32;
    let update_mask: u32;
    let mut i: i32;

    if prog.is_null() {
        return;
    }

    constant_version = (*prog).constant_version;
    update_mask = (*context).constant_update_mask & (*prog).constant_update_mask;

    if !vshader.is_null() && (*vshader).is_ffp_vs != false {
        let vs_update_mask: u32 = WINED3D_SHADER_CONST_VS_F
            | WINED3D_SHADER_CONST_FFP_LIGHTS
            | WINED3D_SHADER_CONST_FFP_MATERIAL
            | WINED3D_SHADER_CONST_FFP_MODELVIEW
            | WINED3D_SHADER_CONST_FFP_PROJ
            | WINED3D_SHADER_CONST_FFP_TEXMATRIX
            | WINED3D_SHADER_CONST_FFP_VERTEXBLEND
            | WINED3D_SHADER_CONST_VS_POINTSIZE;

        if ((*context).constant_update_mask & vs_update_mask) != 0 {
            shader_glsl_load_constants_f(
                vshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
                core::ptr::addr_of_mut!((*prog).vs.uniform_f_locations) as *mut GLint,
                core::ptr::addr_of_mut!((*priv_).vconst_heap),
                (*priv_).stack,
                constant_version,
            );
        }
    } else {
        if (update_mask & WINED3D_SHADER_CONST_VS_F) != 0 {
            shader_glsl_load_constants_f(
                vshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_VS_F as usize],
                core::ptr::addr_of_mut!((*prog).vs.uniform_f_locations) as *mut GLint,
                core::ptr::addr_of_mut!((*priv_).vconst_heap),
                (*priv_).stack,
                constant_version,
            );
        }

        if (update_mask & WINED3D_SHADER_CONST_VS_I) != 0 {
            shader_glsl_load_constants_i(
                vshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_VS_I as usize],
                core::ptr::addr_of_mut!((*prog).vs.uniform_i_locations) as *mut GLint,
                ((*vshader).reg_maps.integer_constants) as uint32_t,
            );
        }

        if (update_mask & WINED3D_SHADER_CONST_VS_B) != 0 {
            shader_glsl_load_constants_b(
                vshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_VS_B as usize],
                core::ptr::addr_of_mut!((*prog).vs.uniform_b_locations) as *mut GLint,
                ((*vshader).reg_maps.boolean_constants) as uint32_t,
            );
        }
    }

    if (update_mask & WINED3D_SHADER_CONST_VS_CLIP_PLANES) != 0 {
        let constants: *const wined3d_ffp_vs_constants;

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        if (*gl_info).supported[WINED3D_GLSL_130 as usize] != 0 {
            i = 0 as i32;
            while (i as u32) < (*gl_info).limits.user_clip_distances {
                ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                    (*prog).vs.clip_planes_location + i,
                    1,
                    core::ptr::addr_of!((*constants).clip_planes[i as usize].x),
                );
                i += 1;
            }
        } else {
            ffp_vertex_update_clip_plane_constants(gl_info, constants);
        }
    }

    if (update_mask & WINED3D_SHADER_CONST_VS_POINTSIZE) != 0 {
        shader_glsl_pointsize_uniform(context_gl, state, prog);
    }

    if (update_mask & WINED3D_SHADER_CONST_POS_FIXUP) != 0 {
        let fixup_count: u32 = if !(*state).shader[WINED3D_SHADER_TYPE_GEOMETRY as usize].is_null() {
            max!((*state).viewport_count, 1)
        } else {
            1
        };
        shader_get_position_fixup(context, state, fixup_count, position_fixup.as_mut_ptr());
        if !(*state).shader[WINED3D_SHADER_TYPE_GEOMETRY as usize].is_null() {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                (*prog).gs.pos_fixup_location,
                fixup_count as GLsizei,
                position_fixup.as_mut_ptr(),
            );
        } else if !(*state).shader[WINED3D_SHADER_TYPE_DOMAIN as usize].is_null() {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                (*prog).ds.pos_fixup_location,
                1,
                position_fixup.as_mut_ptr(),
            );
        } else {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                (*prog).vs.pos_fixup_location,
                1,
                position_fixup.as_mut_ptr(),
            );
        }
        checkGLcall!(gl_info, b"glUniform4fv\0".as_ptr() as PCHAR);
    }

    if (update_mask & WINED3D_SHADER_CONST_BASE_VERTEX_ID) != 0 {
        ((*gl_info).gl_ops.ext.p_glUniform1i.unwrap_unchecked())(
            (*prog).vs.base_vertex_id_location,
            (*state).base_vertex_index as GLint,
        );
        checkGLcall!(gl_info, b"base vertex id\0".as_ptr() as PCHAR);
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_MODELVIEW) != 0 {
        let constants: *const wined3d_ffp_vs_constants;

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        ((*gl_info).gl_ops.ext.p_glUniformMatrix4fv.unwrap_unchecked())(
            (*prog).vs.modelview_matrix_location[0 as usize],
            1,
            (FALSE as u8),
            core::ptr::addr_of!((*constants).modelview.modelview_matrices[0 as usize]._11),
        );
        checkGLcall!(gl_info, b"glUniformMatrix4fv\0".as_ptr() as PCHAR);

        shader_glsl_ffp_vertex_normalmatrix_uniform(context_gl, constants, prog);
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_VERTEXBLEND) != 0 {
        let constants: *const wined3d_ffp_vs_constants;

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        i = 1 as i32;
        while i < MAX_VERTEX_BLENDS as i32 {
            if (*prog).vs.modelview_matrix_location[i as usize] == -(1 as GLint) {
                break;
            }

            ((*gl_info).gl_ops.ext.p_glUniformMatrix4fv.unwrap_unchecked())(
                (*prog).vs.modelview_matrix_location[i as usize],
                1,
                (FALSE as u8),
                core::ptr::addr_of!((*constants).modelview.modelview_matrices[i as usize]._11),
            );
            checkGLcall!(gl_info, b"glUniformMatrix4fv\0".as_ptr() as PCHAR);
            i += 1;
        }
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_PROJ) != 0 {
        let constants: *const wined3d_ffp_vs_constants;
        let mut projection: wined3d_matrix = core::mem::zeroed();

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        get_projection_matrix(context, constants, state, core::ptr::addr_of_mut!(projection));
        ((*gl_info).gl_ops.ext.p_glUniformMatrix4fv.unwrap_unchecked())(
            (*prog).vs.projection_matrix_location,
            1,
            (FALSE as u8),
            core::ptr::addr_of!(projection._11),
        );
        checkGLcall!(gl_info, b"glUniformMatrix4fv\0".as_ptr() as PCHAR);
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_TEXMATRIX) != 0 {
        let constants: *const wined3d_ffp_vs_constants;

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        i = 0 as i32;
        while i < WINED3D_MAX_FFP_TEXTURES as i32 {
            shader_glsl_ffp_vertex_texmatrix_uniform(context_gl, constants, i as u32, prog);
            i += 1;
        }
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_MATERIAL) != 0 {
        shader_glsl_ffp_vertex_material_uniform(context_gl, state, prog);
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_LIGHTS) != 0 {
        let constants: *const wined3d_ffp_vs_constants;
        let mut point_count: u32 = 0;
        let mut spot_count: u32 = 0;
        let mut directional_count: u32 = 0;
        let mut parallel_point_count: u32 = 0;

        constants = wined3d_buffer_load_sysmem(
            (*(*context).device).push_constants[WINED3D_PUSH_CONSTANTS_VS_FFP as usize],
            context,
        ) as *const wined3d_ffp_vs_constants;

        i = 0 as i32;
        while i < WINED3D_MAX_ACTIVE_LIGHTS as i32 {
            if (*state).light_state.lights[i as usize].is_null() {
                i += 1;
                continue;
            }

            match (*(*state).light_state.lights[i as usize]).OriginalParms.type_ {
                WINED3D_LIGHT_POINT => {
                    point_count = point_count.wrapping_add(1);
                }
                WINED3D_LIGHT_SPOT => {
                    spot_count = spot_count.wrapping_add(1);
                }
                WINED3D_LIGHT_DIRECTIONAL => {
                    directional_count = directional_count.wrapping_add(1);
                }
                WINED3D_LIGHT_PARALLELPOINT => {
                    parallel_point_count = parallel_point_count.wrapping_add(1);
                }
                _ => {
                    FIXME!(
                        b"Unhandled light type %#x.\n\0".as_ptr() as *const i8,
                        (*(*state).light_state.lights[i as usize]).OriginalParms.type_,
                    );
                }
            }
            i += 1;
        }

        ((*gl_info).gl_ops.ext.p_glUniform3fv.unwrap_unchecked())(
            (*prog).vs.light_ambient_location,
            1,
            core::ptr::addr_of!((*constants).light.ambient.r),
        );
        checkGLcall!(gl_info, b"glUniform3fv\0".as_ptr() as PCHAR);

        i = 0 as i32;
        while (i as u32) < point_count {
            shader_glsl_ffp_vertex_light_uniform(
                context_gl,
                state,
                i as u32,
                WINED3D_LIGHT_POINT,
                core::ptr::addr_of!((*constants).light.lights[i as usize]),
                prog,
            );
            i += 1;
        }
        while (i as u32) < point_count.wrapping_add(spot_count) {
            shader_glsl_ffp_vertex_light_uniform(
                context_gl,
                state,
                i as u32,
                WINED3D_LIGHT_SPOT,
                core::ptr::addr_of!((*constants).light.lights[i as usize]),
                prog,
            );
            i += 1;
        }
        while (i as u32) < point_count.wrapping_add(spot_count).wrapping_add(directional_count) {
            shader_glsl_ffp_vertex_light_uniform(
                context_gl,
                state,
                i as u32,
                WINED3D_LIGHT_DIRECTIONAL,
                core::ptr::addr_of!((*constants).light.lights[i as usize]),
                prog,
            );
            i += 1;
        }
        while (i as u32)
            < point_count
                .wrapping_add(spot_count)
                .wrapping_add(directional_count)
                .wrapping_add(parallel_point_count)
        {
            shader_glsl_ffp_vertex_light_uniform(
                context_gl,
                state,
                i as u32,
                WINED3D_LIGHT_PARALLELPOINT,
                core::ptr::addr_of!((*constants).light.lights[i as usize]),
                prog,
            );
            i += 1;
        }
    }

    if !pshader.is_null() && (*pshader).is_ffp_ps != false {
        let ps_update_mask: u32 = WINED3D_SHADER_CONST_PS_F
            | WINED3D_SHADER_CONST_FFP_COLOR_KEY
            | WINED3D_SHADER_CONST_FFP_PS
            | WINED3D_SHADER_CONST_PS_BUMP_ENV;

        if ((*context).constant_update_mask & ps_update_mask) != 0 {
            shader_glsl_load_constants_f(
                pshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
                core::ptr::addr_of_mut!((*prog).ps.uniform_f_locations) as *mut GLint,
                core::ptr::addr_of_mut!((*priv_).pconst_heap),
                (*priv_).stack,
                constant_version,
            );
        }
    } else {
        if (update_mask & WINED3D_SHADER_CONST_PS_F) != 0 {
            shader_glsl_load_constants_f(
                pshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_PS_F as usize],
                core::ptr::addr_of_mut!((*prog).ps.uniform_f_locations) as *mut GLint,
                core::ptr::addr_of_mut!((*priv_).pconst_heap),
                (*priv_).stack,
                constant_version,
            );
        }

        if (update_mask & WINED3D_SHADER_CONST_PS_I) != 0 {
            shader_glsl_load_constants_i(
                pshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_PS_I as usize],
                core::ptr::addr_of_mut!((*prog).ps.uniform_i_locations) as *mut GLint,
                ((*pshader).reg_maps.integer_constants) as uint32_t,
            );
        }

        if (update_mask & WINED3D_SHADER_CONST_PS_B) != 0 {
            shader_glsl_load_constants_b(
                pshader,
                context_gl,
                (*device).push_constants[WINED3D_PUSH_CONSTANTS_PS_B as usize],
                core::ptr::addr_of_mut!((*prog).ps.uniform_b_locations) as *mut GLint,
                ((*pshader).reg_maps.boolean_constants) as uint32_t,
            );
        }
    }

    if (update_mask & WINED3D_SHADER_CONST_PS_BUMP_ENV) != 0 {
        let constants: *const wined3d_ffp_ps_constants = wined3d_buffer_load_sysmem(
            (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const wined3d_ffp_ps_constants;

        i = 0 as i32;
        while i < WINED3D_MAX_FFP_TEXTURES as i32 {
            if (*prog).ps.bumpenv_mat_location[i as usize] == -(1 as GLint) {
                i += 1;
                continue;
            }

            ((*gl_info).gl_ops.ext.p_glUniformMatrix2fv.unwrap_unchecked())(
                (*prog).ps.bumpenv_mat_location[i as usize],
                1,
                (GL_FALSE as u8),
                core::ptr::addr_of!((*constants).bumpenv.matrices[i as usize]._00),
            );

            if (*prog).ps.bumpenv_lum_scale_location[i as usize] != -(1 as GLint) {
                ((*gl_info).gl_ops.ext.p_glUniform1fv.unwrap_unchecked())(
                    (*prog).ps.bumpenv_lum_scale_location[i as usize],
                    1,
                    core::ptr::addr_of!((*constants).bumpenv.lscale[i as usize]),
                );
                ((*gl_info).gl_ops.ext.p_glUniform1fv.unwrap_unchecked())(
                    (*prog).ps.bumpenv_lum_offset_location[i as usize],
                    1,
                    core::ptr::addr_of!((*constants).bumpenv.loffset[i as usize]),
                );
            }
            i += 1;
        }

        checkGLcall!(gl_info, b"bump env uniforms\0".as_ptr() as PCHAR);
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_COLOR_KEY) != 0 {
        let constants: *const wined3d_ffp_ps_constants = wined3d_buffer_load_sysmem(
            (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const wined3d_ffp_ps_constants;

        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            (*prog).ps.color_key_location,
            2,
            core::ptr::addr_of!((*constants).color_key[0 as usize].r),
        );
    }

    if (update_mask & WINED3D_SHADER_CONST_FFP_PS) != 0 {
        let constants: *const wined3d_ffp_ps_constants;

        constants = wined3d_buffer_load_sysmem(
            (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const wined3d_ffp_ps_constants;

        if (*prog).ps.tex_factor_location != -(1 as GLint) {
            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                (*prog).ps.tex_factor_location,
                1,
                core::ptr::addr_of!((*constants).texture_factor.r),
            );
        }

        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            (*prog).ps.specular_enable_location,
            1,
            core::ptr::addr_of!((*constants).specular_enable.r),
        );

        i = 0 as i32;
        while i < WINED3D_MAX_FFP_TEXTURES as i32 {
            if (*prog).ps.tss_constant_location[i as usize] == -(1 as GLint) {
                i += 1;
                continue;
            }

            ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
                (*prog).ps.tss_constant_location[i as usize],
                1,
                core::ptr::addr_of!((*constants).texture_constants[i as usize].r),
            );
            i += 1;
        }

        checkGLcall!(gl_info, b"fixed function uniforms\0".as_ptr() as PCHAR);
    }

    if (update_mask & WINED3D_SHADER_CONST_PS_FOG) != 0 {
        shader_glsl_load_fog_uniform(context_gl, state, prog);
    }

    if (update_mask & WINED3D_SHADER_CONST_PS_ALPHA_TEST) != 0 {
        let constants: *const wined3d_ffp_ps_constants = wined3d_buffer_load_sysmem(
            (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize],
            core::ptr::addr_of_mut!((*context_gl).c),
        ) as *const wined3d_ffp_ps_constants;

        ((*gl_info).gl_ops.ext.p_glUniform1f.unwrap_unchecked())(
            (*prog).ps.alpha_test_ref_location,
            (*constants).alpha_test_ref as GLfloat,
        );
        checkGLcall!(gl_info, b"alpha test emulation uniform\0".as_ptr() as PCHAR);
    }

    if (*priv_).next_constant_version == UINT_MAX {
        wine_rb_for_each_entry(
            core::ptr::addr_of_mut!((*priv_).program_lookup),
            Some(reset_program_constant_version),
            core::ptr::null_mut(),
        );
        (*priv_).next_constant_version = 1;
    } else {
        (*prog).constant_version = (*priv_).next_constant_version;
        (*priv_).next_constant_version = (*priv_).next_constant_version.wrapping_add(1);
    }
}

unsafe extern "C" fn update_heap_entry(heap: *mut constant_heap, idx: ::core::ffi::c_uint, new_version: DWORD) {
    let mut entries: *mut constant_entry = (*heap).entries;
    let mut positions: *mut ::core::ffi::c_uint = (*heap).positions;
    let mut heap_idx: ::core::ffi::c_uint = 0;
    let mut parent_idx: ::core::ffi::c_uint = 0;

    if *(*heap).contained.offset(idx as isize) == 0 {
        let fresh15 = (*heap).size;
        (*heap).size = (*heap).size.wrapping_add(1);
        heap_idx = fresh15;
        *(*heap).contained.offset(idx as isize) = TRUE as BOOL;
    } else {
        heap_idx = *positions.offset(idx as isize);
    }

    while heap_idx > 1 as ::core::ffi::c_uint {
        parent_idx = heap_idx >> 1 as ::core::ffi::c_int;

        if new_version <= (*entries.offset(parent_idx as isize)).version {
            break;
        }

        *entries.offset(heap_idx as isize) = core::ptr::read(entries.offset(parent_idx as isize));
        *positions.offset((*entries.offset(parent_idx as isize)).idx as isize) = heap_idx;
        heap_idx = parent_idx;
    }

    (*entries.offset(heap_idx as isize)).version = new_version as ::core::ffi::c_uint;
    (*entries.offset(heap_idx as isize)).idx = idx;
    *positions.offset(idx as isize) = heap_idx;
}

unsafe extern "C" fn shader_glsl_update_float_vertex_constants(device: *mut wined3d_device, start: UINT, count: UINT) {
    let mut priv_: *mut shader_glsl_priv = (*device).shader_priv as *mut shader_glsl_priv;
    let mut heap: *mut constant_heap = &raw mut (*priv_).vconst_heap;
    let mut i: UINT = 0;
    i = start;
    while i < count.wrapping_add(start) {
        update_heap_entry(heap, i as ::core::ffi::c_uint, (*priv_).next_constant_version as DWORD);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_update_float_pixel_constants(device: *mut wined3d_device, start: UINT, count: UINT) {
    let priv_: *mut shader_glsl_priv = (*device).shader_priv as *mut shader_glsl_priv;
    let heap: *mut constant_heap = core::ptr::addr_of_mut!((*priv_).pconst_heap);
    let mut i: UINT;
    i = start;
    while i < count + start {
        update_heap_entry(heap, i, (*priv_).next_constant_version as DWORD);
        i = i + 1;
    }
}

unsafe extern "C" fn vec4_varyings(shader_major: DWORD, gl_info: *const wined3d_gl_info) -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint = (*gl_info).limits.glsl_varyings / 4;
    /* 4.0 shaders do not write clip coords because d3d10 does not support user clipplanes */
    if shader_major > 3 {
        return ret;
    }

    /* 3.0 shaders may need an extra varying for the clip coord on some cards(mostly dx10 ones) */
    if (*gl_info).quirks & WINED3D_QUIRK_GLSL_CLIP_VARYING != 0 {
        ret -= 1;
    }
    return ret;
}

unsafe extern "C" fn needs_legacy_glsl_syntax(gl_info: *const wined3d_gl_info) -> BOOL {
    return ((*gl_info).glsl_version < MAKEDWORD_VERSION!(1, 30)) as BOOL;
}

unsafe extern "C" fn shader_glsl_use_explicit_attrib_location(gl_info: *const wined3d_gl_info) -> BOOL {
    return ((*gl_info).supported[ARB_EXPLICIT_ATTRIB_LOCATION as usize] != 0
        && shader_glsl_use_layout_qualifier(gl_info) != 0
        && needs_legacy_glsl_syntax(gl_info) == 0) as BOOL;
}

unsafe extern "C" fn shader_glsl_use_interface_blocks(gl_info: *const wined3d_gl_info) -> BOOL {
    return (shader_glsl_get_version(gl_info) >= 150) as BOOL;
}

unsafe extern "C" fn get_attribute_keyword(gl_info: *const wined3d_gl_info) -> *const i8 {
    return if needs_legacy_glsl_syntax(gl_info) != 0 {
        b"attribute\0".as_ptr() as *const i8
    } else {
        b"in\0".as_ptr() as *const i8
    };
}

#[no_mangle]
unsafe extern "C" fn declare_in_varying_v(
    gl_info: *const wined3d_gl_info,
    buffer: *mut wined3d_string_buffer,
    flat: BOOL,
    format: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut args: va_list = *(ap_list as *mut va_list);
    let mut ret: ::core::ffi::c_int = 0;
    shader_addline(
        buffer,
        b"%s%s \0" as *const u8 as *const ::core::ffi::c_char,
        if flat != 0 {
            b"flat \0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if needs_legacy_glsl_syntax(gl_info) != 0 {
            b"varying\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"in\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    loop {

        ret = shader_vaddline(buffer, format, args);

        if ret == 0 {
            return;
        }
        if string_buffer_resize(buffer, ret) == 0 {
            return;
        }
    }
}



#[no_mangle]
unsafe extern "C" fn declare_out_varying_v(gl_info: *const wined3d_gl_info, buffer: *mut wined3d_string_buffer, flat: BOOL, format: *const i8, ap_list: *mut ::core::ffi::c_void) {
    let mut args: va_list = *(ap_list as *mut va_list);
    let mut ret: i32;
    shader_addline(
        buffer,
        b"%s%s \0".as_ptr() as *const i8,
        if flat != 0 { b"flat \0".as_ptr() as *const i8 } else { b"\0".as_ptr() as *const i8 },
        if needs_legacy_glsl_syntax(gl_info) != 0 { b"varying\0".as_ptr() as *const i8 } else { b"out\0".as_ptr() as *const i8 },
    );
    loop {

        ret = shader_vaddline(buffer, format, args);

        if ret == 0 {
            return;
        }
        if string_buffer_resize(buffer, ret) == 0 {
            return;
        }
    }
}



unsafe extern "C" fn shader_glsl_shader_input_name(
    gl_info: *const wined3d_gl_info,
) -> *const i8 {
    return if shader_glsl_use_interface_blocks(gl_info) != 0 {
        b"shader_in.reg\0".as_ptr() as *const i8
    } else {
        b"ps_link\0".as_ptr() as *const i8
    };
}

unsafe extern "C" fn shader_glsl_shader_output_name(
    gl_info: *const wined3d_gl_info,
) -> *const ::core::ffi::c_char {
    return if shader_glsl_use_interface_blocks(gl_info) != 0 {
        b"shader_out.reg\0".as_ptr() as *const ::core::ffi::c_char
    } else {
        b"ps_link\0".as_ptr() as *const ::core::ffi::c_char
    };
}

unsafe extern "C" fn shader_glsl_interpolation_qualifiers(mode: wined3d_shader_interpolation_mode) -> *const i8 {
    match mode as u32 {
        WINED3DSIM_CONSTANT => {
            return b"flat \0".as_ptr() as *const i8;
        }
        WINED3DSIM_LINEAR_NOPERSPECTIVE => {
            return b"noperspective \0".as_ptr() as *const i8;
        }
        WINED3DSIM_NONE | WINED3DSIM_LINEAR => {}
        _ => {
            FIXME!("Unhandled interpolation mode %#x.\n", mode);
        }
    }
    return b"\0".as_ptr() as *const i8;
}

unsafe extern "C" fn wined3d_extract_interpolation_mode(
    mut packed_interpolation_mode: *const uint32_t,
    mut register_idx: ::core::ffi::c_uint,
) -> wined3d_shader_interpolation_mode {
    return wined3d_extract_bits(
        packed_interpolation_mode,
        register_idx.wrapping_mul(WINED3D_PACKED_INTERPOLATION_BIT_COUNT as ::core::ffi::c_uint),
        WINED3D_PACKED_INTERPOLATION_BIT_COUNT as ::core::ffi::c_uint,
    ) as wined3d_shader_interpolation_mode;
}

unsafe extern "C" fn shader_glsl_declare_shader_inputs(gl_info: *const wined3d_gl_info, buffer: *mut wined3d_string_buffer, element_count: u32, interpolation_mode: *const uint32_t, unroll: BOOL) {
    let mut mode: wined3d_shader_interpolation_mode = core::mem::zeroed();
    let mut i: u32;

    if shader_glsl_use_interface_blocks(gl_info) != 0 {
        if unroll != 0 {
            shader_addline(buffer, b"in shader_in_out {\n\0".as_ptr() as *const i8);
            i = 0;
            while i < element_count {
                mode = wined3d_extract_interpolation_mode(interpolation_mode, i);
                shader_addline(buffer, b"    %svec4 reg%u;\n\0".as_ptr() as *const i8, shader_glsl_interpolation_qualifiers(mode), i);
                i = i.wrapping_add(1);
            }
            shader_addline(buffer, b"} shader_in;\n\0".as_ptr() as *const i8);
        } else {
            shader_addline(buffer, b"in shader_in_out { vec4 reg[%u]; } shader_in;\n\0".as_ptr() as *const i8, element_count);
        }
    } else {
        declare_in_varying(gl_info, buffer, (FALSE) as BOOL, b"vec4 ps_link[%u];\n\0".as_ptr() as *const i8, element_count);
    }
}

unsafe extern "C" fn needs_interpolation_qualifiers_for_shader_outputs(gl_info: *const wined3d_gl_info) -> BOOL {
    return ((*gl_info).glsl_version < MAKEDWORD_VERSION!(4, 40)) as BOOL;
}

unsafe extern "C" fn shader_glsl_declare_shader_outputs(
    gl_info: *const wined3d_gl_info,
    buffer: *mut wined3d_string_buffer,
    element_count: ::core::ffi::c_uint,
    rasterizer_setup: BOOL,
    interpolation_mode: *const uint32_t,
) {
    let mut mode: wined3d_shader_interpolation_mode = WINED3DSIM_NONE;
    let mut i: ::core::ffi::c_uint = 0;
    if shader_glsl_use_interface_blocks(gl_info) != 0 {
        if rasterizer_setup != 0 {
            shader_addline(
                buffer,
                b"out shader_in_out {\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
            i = 0;
            while i < element_count {
                let mut interpolation_qualifiers: *const ::core::ffi::c_char =
                    b"\0".as_ptr() as *const ::core::ffi::c_char;
                if needs_interpolation_qualifiers_for_shader_outputs(gl_info) != 0 {
                    mode = wined3d_extract_interpolation_mode(interpolation_mode, i);
                    interpolation_qualifiers = shader_glsl_interpolation_qualifiers(mode);
                }
                shader_addline(
                    buffer,
                    b"    %svec4 reg%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
                    interpolation_qualifiers,
                    i,
                );
                i = i.wrapping_add(1);
            }
            shader_addline(
                buffer,
                b"} shader_out;\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"out shader_in_out { vec4 reg[%u]; } shader_out;\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                element_count,
            );
        }
    } else {
        declare_out_varying(
            gl_info,
            buffer,
            (FALSE) as BOOL,
            b"vec4 ps_link[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
            element_count,
        );
    }
}

unsafe extern "C" fn use_legacy_fragment_output(gl_info: *const wined3d_gl_info) -> BOOL {
    return ((*gl_info).glsl_version <= MAKEDWORD_VERSION!(1, 30)) as BOOL;
}

unsafe extern "C" fn get_fragment_output(
    gl_info: *const wined3d_gl_info,
) -> *const ::core::ffi::c_char {
    return if use_legacy_fragment_output(gl_info) != 0 {
        b"gl_FragData\0".as_ptr() as *const ::core::ffi::c_char
    } else {
        b"ps_out\0".as_ptr() as *const ::core::ffi::c_char
    };
}

unsafe extern "C" fn glsl_primitive_type_from_d3d(
    mut primitive_type: wined3d_primitive_type,
) -> *const ::core::ffi::c_char {
    match primitive_type as ::core::ffi::c_uint {
        WINED3D_PT_POINTLIST => {
            return b"points\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_LINELIST => {
            return b"lines\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_LINESTRIP => {
            return b"line_strip\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_TRIANGLELIST => {
            return b"triangles\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_TRIANGLESTRIP => {
            return b"triangle_strip\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_LINELIST_ADJ => {
            return b"lines_adjacency\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_PT_TRIANGLELIST_ADJ => {
            return b"triangles_adjacency\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            FIXME!(
                "Unhandled primitive type %s.\n",
                debug_d3dprimitivetype(primitive_type)
            );
            return b"\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}

unsafe extern "C" fn glsl_is_color_reg_read(shader: *const wined3d_shader, idx: u32) -> BOOL {
    let input_signature: *const wined3d_shader_signature = core::ptr::addr_of!((*shader).input_signature);
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let input_reg_used: DWORD = (*shader).u.ps.input_reg_used;
    let mut i: u32;

    if ((*reg_maps).shader_version.major as i32) < 3 {
        return (input_reg_used & (1 << idx)) as BOOL;
    }

    i = 0;
    while i < (*input_signature).element_count {
        let input: *const wined3d_shader_signature_element =
            (*input_signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;

        if !(((*reg_maps).input_registers & (1 << (*input).register_idx)) == 0) {
            if shader_match_semantic((*input).semantic_name, WINED3D_DECL_USAGE_COLOR) != 0
                && (*input).semantic_idx == idx
            {
                return (input_reg_used & (1 << (*input).register_idx)) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn shader_glsl_declare_typed_vertex_attribute(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
    vector_type: *const ::core::ffi::c_char,
    scalar_type: *const ::core::ffi::c_char,
    index: ::core::ffi::c_uint,
) {
    shader_addline(
        buffer,
        b"%s %s4 vs_in_%s%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
        get_attribute_keyword(gl_info),
        vector_type,
        scalar_type,
        index,
    );
    shader_addline(
        buffer,
        b"vec4 vs_in%u = %sBitsToFloat(vs_in_%s%u);\n\0".as_ptr() as *const ::core::ffi::c_char,
        index,
        scalar_type,
        scalar_type,
        index,
    );
}

unsafe extern "C" fn shader_glsl_declare_generic_vertex_attribute(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
    mut e: *const wined3d_shader_signature_element,
) {
    let mut index: ::core::ffi::c_uint = (*e).register_idx;
    let mut type_: wined3d_component_type;

    if (*e).sysval_semantic == WINED3D_SV_VERTEX_ID {
        shader_addline(
            buffer,
            b"uniform int base_vertex_id;\n\0".as_ptr() as *const i8,
        );
        shader_addline(
            buffer,
            b"vec4 vs_in%u = vec4(intBitsToFloat(gl_VertexID - base_vertex_id), 0.0, 0.0, 0.0);\n\0"
                .as_ptr() as *const i8,
            index,
        );
        return;
    }
    if (*e).sysval_semantic == WINED3D_SV_INSTANCE_ID {
        shader_addline(
            buffer,
            b"vec4 vs_in%u = vec4(intBitsToFloat(gl_InstanceID), 0.0, 0.0, 0.0);\n\0"
                .as_ptr() as *const i8,
            index,
        );
        return;
    }
    if (*e).sysval_semantic != 0 && (*e).sysval_semantic != WINED3D_SV_POSITION {
        FIXME!("Unhandled sysval semantic %#x.\n", (*e).sysval_semantic);
    }

    if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
        shader_addline(
            buffer,
            b"layout(location = %u) \0".as_ptr() as *const i8,
            index,
        );
    }

    type_ = (*e).component_type;
    if (type_ as ::core::ffi::c_uint) >= ARRAY_SIZE!(component_type_info) {
        type_ = WINED3D_TYPE_FLOAT;
    }
    if type_ == WINED3D_TYPE_FLOAT || type_ == WINED3D_TYPE_UNKNOWN {
        shader_addline(
            buffer,
            b"%s vec4 vs_in%u;\n\0".as_ptr() as *const i8,
            get_attribute_keyword(gl_info),
            index,
        );
    } else {
        shader_glsl_declare_typed_vertex_attribute(
            buffer,
            gl_info,
            component_type_info[type_ as usize].glsl_vector_type,
            component_type_info[type_ as usize].glsl_scalar_type,
            index,
        );
    }
}

unsafe extern "C" fn shader_generate_glsl_declarations(
    context_gl: *const wined3d_context_gl,
    buffer: *mut wined3d_string_buffer,
    shader: *const wined3d_shader,
    reg_maps: *const wined3d_shader_reg_maps,
    ctx_priv: *const shader_glsl_ctx_priv,
) {
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*reg_maps).shader_version);
    let vs_args: *const vs_compile_args = (*ctx_priv).cur_vs_args;
    let ps_args: *const ps_compile_args = (*ctx_priv).cur_ps_args;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut idx_temp_reg: *const wined3d_shader_indexable_temp =
        core::ptr::null::<wined3d_shader_indexable_temp>();
    let mut uniform_block_base: ::core::ffi::c_uint = 0;
    let mut uniform_block_count: ::core::ffi::c_uint = 0;
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut lconst: *const wined3d_shader_lconst = core::ptr::null::<wined3d_shader_lconst>();
    let mut prefix: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut map: uint32_t = 0;

    if wined3d_settings.strict_shader_math != 0 {
        shader_addline(
            buffer,
            b"#pragma optionNV(fastmath off)\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    prefix = shader_glsl_get_prefix((*version).type_);

    /* Prototype the subroutines */
    map = (*reg_maps).labels as uint32_t;
    while map != 0 {
        i = wined3d_bit_scan(core::ptr::addr_of_mut!(map)) as ::core::ffi::c_uint;
        shader_addline(
            buffer,
            b"void subroutine%u();\n\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
    }

    if (*version).type_ as ::core::ffi::c_uint != WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint
        && (*version).type_ as ::core::ffi::c_uint != WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_uint
    {
        if (*version).type_ as ::core::ffi::c_uint == WINED3D_SHADER_TYPE_HULL as ::core::ffi::c_uint {
            shader_addline(
                buffer,
                b"out gl_PerVertex { invariant vec4 gl_Position; } gl_out[];\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"invariant gl_Position;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }

    /* Declare the constants (aka uniforms) */
    if (*(*shader).limits).constant_float > 0 as ::core::ffi::c_uint {
        let mut max_constantsF: ::core::ffi::c_uint = 0;

        if (*version).type_ as ::core::ffi::c_uint == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint {
            /* No indirect addressing here. */
            max_constantsF = (*gl_info).limits.glsl_ps_float_constants;
        } else {
            if (*reg_maps).usesrelconstF() != 0 {
                max_constantsF = (*gl_info)
                    .limits
                    .glsl_vs_float_constants
                    .wrapping_sub(3 as ::core::ffi::c_uint);
                if (*vs_args).clip_enabled() != 0 {
                    max_constantsF =
                        max_constantsF.wrapping_sub((*gl_info).limits.user_clip_distances);
                }
                max_constantsF = max_constantsF.wrapping_sub(wined3d_popcount(
                    (*reg_maps).integer_constants as ::core::ffi::c_uint,
                ));
                max_constantsF = max_constantsF.wrapping_sub(wined3d_popcount(
                    (*reg_maps).boolean_constants as ::core::ffi::c_uint,
                ));
                /* Set by driver quirks in directx.c */
                max_constantsF = max_constantsF.wrapping_sub((*gl_info).reserved_glsl_constants);

                if max_constantsF < (*(*shader).limits).constant_float {
                    static mut once: ::core::ffi::c_uint = 0;
                    let fresh = once;
                    once = once.wrapping_add(1);
                    if fresh == 0 {
                        WINE_ERR_!(__wine_dbch_winediag,
                            "The hardware does not support enough uniform components to run this shader, it may not render correctly.\n"
                        );
                    } else {
                        WARN!(
                            "The hardware does not support enough uniform components to run this shader.\n"
                        );
                    }
                }
            } else {
                max_constantsF = (*gl_info).limits.glsl_vs_float_constants;
            }
        }
        max_constantsF = min!((*(*shader).limits).constant_float, max_constantsF);
        shader_addline(
            buffer,
            b"uniform vec4 %s_c[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            max_constantsF,
        );
    }

    /* Always declare the full set of constants, the compiler can remove the
     * unused ones because d3d doesn't (yet) support indirect int and bool
     * constant addressing. This avoids problems if the app uses e.g. i0 and i9. */
    if (*(*shader).limits).constant_int > 0 as ::core::ffi::c_uint
        && (*reg_maps).integer_constants as ::core::ffi::c_int != 0
    {
        shader_addline(
            buffer,
            b"uniform ivec4 %s_i[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            (*(*shader).limits).constant_int,
        );
    }

    if (*(*shader).limits).constant_bool > 0 as ::core::ffi::c_uint
        && (*reg_maps).boolean_constants as ::core::ffi::c_int != 0
    {
        shader_addline(
            buffer,
            b"uniform bool %s_b[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            (*(*shader).limits).constant_bool,
        );
    }

    /* Declare immediate constant buffer */
    if !(*reg_maps).icb.is_null() {
        shader_addline(
            buffer,
            b"uniform vec4 %s_icb[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            (*(*reg_maps).icb).vec4_count,
        );
    }

    /* Declare constant buffers */
    wined3d_gl_limits_get_uniform_block_range(
        core::ptr::addr_of!((*gl_info).limits),
        (*version).type_,
        core::ptr::addr_of_mut!(uniform_block_base),
        core::ptr::addr_of_mut!(uniform_block_count),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < min!(uniform_block_count, WINED3D_MAX_CBS as ::core::ffi::c_uint) {
        if (*reg_maps).cb_sizes[i as usize] != 0 {
            shader_addline(
                buffer,
                b"layout(std140\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
                shader_addline(
                    buffer,
                    b", binding = %u\0" as *const u8 as *const ::core::ffi::c_char,
                    uniform_block_base.wrapping_add(i),
                );
            }
            shader_addline(
                buffer,
                b") uniform block_%s_cb%u { vec4 %s_cb%u[%u]; };\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                prefix,
                i,
                prefix,
                i,
                (*reg_maps).cb_sizes[i as usize],
            );
        }
        i = i.wrapping_add(1);
    }

    /* Declare texture samplers */
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < (*reg_maps).sampler_map.count as usize {
        let mut entry: *mut wined3d_shader_sampler_map_entry =
            core::ptr::null_mut::<wined3d_shader_sampler_map_entry>();
        let mut sampler_type_prefix: *const ::core::ffi::c_char =
            core::ptr::null::<::core::ffi::c_char>();
        let mut sampler_type: *const ::core::ffi::c_char =
            core::ptr::null::<::core::ffi::c_char>();
        let mut shadow_sampler: BOOL = 0;

        entry = (*reg_maps).sampler_map.entries.offset(i as isize)
            as *mut wined3d_shader_sampler_map_entry;

        if (*entry).resource_idx as u32
            >= ARRAY_SIZE!((*core::ptr::addr_of!((*reg_maps).resource_info)))
        {
            ERR!("Invalid resource index %u.\n", (*entry).resource_idx);
            i = i.wrapping_add(1);
            continue;
        }

        match (*reg_maps).resource_info[(*entry).resource_idx as usize].data_type
            as ::core::ffi::c_uint
        {
            WINED3D_DATA_FLOAT
            | WINED3D_DATA_UNORM
            | WINED3D_DATA_SNORM => {
                sampler_type_prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
            }
            WINED3D_DATA_INT => {
                sampler_type_prefix = b"i\0" as *const u8 as *const ::core::ffi::c_char;
            }
            WINED3D_DATA_UINT => {
                sampler_type_prefix = b"u\0" as *const u8 as *const ::core::ffi::c_char;
            }
            _ => {
                sampler_type_prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
                ERR!(
                    "Unhandled resource data type %#x.\n",
                    (*reg_maps).resource_info[i as usize].data_type as ::core::ffi::c_uint
                );
            }
        }

        shadow_sampler = shader_sampler_is_shadow(
            shader,
            ps_args,
            (*entry).resource_idx,
            (*entry).sampler_idx,
        );
        resource_type = (if (*version).type_ as ::core::ffi::c_uint
            == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint
        {
            pixelshader_get_resource_type(reg_maps, (*entry).resource_idx, (*ps_args).tex_types)
                as ::core::ffi::c_uint
        } else {
            (*reg_maps).resource_info[(*entry).resource_idx as usize].type_ as ::core::ffi::c_uint
        }) as wined3d_shader_resource_type;

        match resource_type as ::core::ffi::c_uint {
            WINED3D_SHADER_RESOURCE_BUFFER => {
                sampler_type = b"samplerBuffer\0" as *const u8 as *const ::core::ffi::c_char;
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_1D => {
                if shadow_sampler != 0 {
                    sampler_type = b"sampler1DShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type = b"sampler1D\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_2D => {
                if shadow_sampler != 0 {
                    sampler_type = b"sampler2DShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type = b"sampler2D\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_3D => {
                if shadow_sampler != 0 {
                    FIXME!("Unsupported 3D shadow sampler.\n");
                }
                sampler_type = b"sampler3D\0" as *const u8 as *const ::core::ffi::c_char;
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_CUBE => {
                if shadow_sampler != 0 {
                    sampler_type =
                        b"samplerCubeShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type = b"samplerCube\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_1DARRAY => {
                if shadow_sampler != 0 {
                    sampler_type =
                        b"sampler1DArrayShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type = b"sampler1DArray\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_2DARRAY => {
                if shadow_sampler != 0 {
                    sampler_type =
                        b"sampler2DArrayShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type = b"sampler2DArray\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY => {
                if shadow_sampler != 0 {
                    sampler_type =
                        b"samplerCubeArrayShadow\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    sampler_type =
                        b"samplerCubeArray\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_2DMS => {
                sampler_type = b"sampler2DMS\0" as *const u8 as *const ::core::ffi::c_char;
            }
            WINED3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY => {
                sampler_type = b"sampler2DMSArray\0" as *const u8 as *const ::core::ffi::c_char;
            }
            _ => {
                sampler_type = b"unsupported_sampler\0" as *const u8 as *const ::core::ffi::c_char;
            }
        }

        if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
            shader_glsl_append_sampler_binding_qualifier(
                buffer,
                core::ptr::addr_of!((*context_gl).c),
                version,
                (*entry).bind_idx,
            );
        }
        shader_addline(
            buffer,
            b"uniform %s%s %s_sampler%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
            sampler_type_prefix,
            sampler_type,
            prefix,
            (*entry).bind_idx,
        );
        i = i.wrapping_add(1);
    }

    /* Declare images */
    i = 0 as ::core::ffi::c_uint;
    while (i as u32) < ARRAY_SIZE!((*core::ptr::addr_of!((*reg_maps).uav_resource_info))) {
        let mut image_type_prefix: *const ::core::ffi::c_char =
            core::ptr::null::<::core::ffi::c_char>();
        let mut image_type: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
        let mut read_format: *const ::core::ffi::c_char =
            core::ptr::null::<::core::ffi::c_char>();

        if !((*reg_maps).uav_resource_info[i as usize].type_ as u64 == 0) {
            match (*reg_maps).uav_resource_info[i as usize].data_type as ::core::ffi::c_uint {
                WINED3D_DATA_FLOAT
                | WINED3D_DATA_UNORM
                | WINED3D_DATA_SNORM => {
                    image_type_prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
                    read_format = b"r32f\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_DATA_INT => {
                    image_type_prefix = b"i\0" as *const u8 as *const ::core::ffi::c_char;
                    read_format = b"r32i\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_DATA_UINT => {
                    image_type_prefix = b"u\0" as *const u8 as *const ::core::ffi::c_char;
                    read_format = b"r32ui\0" as *const u8 as *const ::core::ffi::c_char;
                }
                _ => {
                    image_type_prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
                    read_format = b"\0" as *const u8 as *const ::core::ffi::c_char;
                    ERR!(
                        "Unhandled resource data type %#x.\n",
                        (*reg_maps).uav_resource_info[i as usize].data_type as ::core::ffi::c_uint
                    );
                }
            }

            match (*reg_maps).uav_resource_info[i as usize].type_ as ::core::ffi::c_uint {
                WINED3D_SHADER_RESOURCE_BUFFER => {
                    image_type = b"imageBuffer\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_SHADER_RESOURCE_TEXTURE_1D => {
                    image_type = b"image1D\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_SHADER_RESOURCE_TEXTURE_2D => {
                    image_type = b"image2D\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_SHADER_RESOURCE_TEXTURE_3D => {
                    image_type = b"image3D\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_SHADER_RESOURCE_TEXTURE_1DARRAY => {
                    image_type = b"image1DArray\0" as *const u8 as *const ::core::ffi::c_char;
                }
                WINED3D_SHADER_RESOURCE_TEXTURE_2DARRAY => {
                    image_type = b"image2DArray\0" as *const u8 as *const ::core::ffi::c_char;
                }
                _ => {
                    image_type = b"unsupported_image\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }

            if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
                shader_addline(
                    buffer,
                    b"layout(binding = %u)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                );
            }
            if (*reg_maps).uav_read_mask() & (1 as ::core::ffi::c_uint) << i != 0 {
                shader_addline(
                    buffer,
                    b"layout(%s) uniform %s%s %s_image%u;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    read_format,
                    image_type_prefix,
                    image_type,
                    prefix,
                    i,
                );
            } else {
                shader_addline(
                    buffer,
                    b"writeonly uniform %s%s %s_image%u;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    image_type_prefix,
                    image_type,
                    prefix,
                    i,
                );
            }

            if (*reg_maps).uav_counter_mask() & (1 as ::core::ffi::c_uint) << i != 0 {
                shader_addline(
                    buffer,
                    b"layout(binding = %u) uniform atomic_uint %s_counter%u;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    prefix,
                    i,
                );
            }
        }
        i = i.wrapping_add(1);
    }

    /* Declare address variables */
    map = (*reg_maps).address as uint32_t;
    while map != 0 {
        i = wined3d_bit_scan(core::ptr::addr_of_mut!(map)) as ::core::ffi::c_uint;
        shader_addline(
            buffer,
            b"ivec4 A%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
    }

    /* Declare output register temporaries */
    if (*(*shader).limits).packed_output != 0 {
        shader_addline(
            buffer,
            b"vec4 %s_out[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            (*(*shader).limits).packed_output,
        );
    }

    /* Declare temporary variables */
    if (*reg_maps).temporary_count != 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < (*reg_maps).temporary_count {
            shader_addline(
                buffer,
                b"vec4 R%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
            i = i.wrapping_add(1);
        }
    } else if ((*version).major as ::core::ffi::c_int) < (4 as ::core::ffi::c_int) {
        map = (*reg_maps).temporary as uint32_t;
        while map != 0 {
            i = wined3d_bit_scan(core::ptr::addr_of_mut!(map)) as ::core::ffi::c_uint;
            shader_addline(
                buffer,
                b"vec4 R%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
        }
    }

    /* Declare indexable temporary variables */
    idx_temp_reg = ((*reg_maps).indexable_temps.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(wined3d_shader_indexable_temp, entry) as isize),
    ) as *mut wined3d_shader_indexable_temp;
    while core::ptr::addr_of!((*idx_temp_reg).entry)
        != core::ptr::addr_of!((*reg_maps).indexable_temps)
    {
        if (*idx_temp_reg).component_count != 4 as ::core::ffi::c_uint {
            FIXME!(
                "Ignoring component count %u.\n",
                (*idx_temp_reg).component_count
            );
        }
        shader_addline(
            buffer,
            b"vec4 X%u[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*idx_temp_reg).register_idx,
            (*idx_temp_reg).register_size,
        );
        idx_temp_reg = ((*idx_temp_reg).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(wined3d_shader_indexable_temp, entry) as isize),
        ) as *mut wined3d_shader_indexable_temp;
    }

    /* Declare loop registers aLx */
    if ((*version).major as ::core::ffi::c_int) < (4 as ::core::ffi::c_int) {
        i = 0 as ::core::ffi::c_uint;
        while i < (*reg_maps).loop_depth {
            shader_addline(
                buffer,
                b"int aL%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
            shader_addline(
                buffer,
                b"int tmpInt%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
            i = i.wrapping_add(1);
        }
    }

    /* Temporary variables for matrix operations */
    shader_addline(
        buffer,
        b"vec4 tmp0;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"vec4 tmp1;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*gl_info).supported[ARB_GPU_SHADER5 as usize] != 0 {
        shader_addline(
            buffer,
            b"precise vec4 tmp_precise[2];\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"/* precise */ vec4 tmp_precise[2];\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    if !(*shader).load_local_constsF {
        lconst = ((*shader).constantsF.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(wined3d_shader_lconst, entry) as isize),
        ) as *mut wined3d_shader_lconst;
        while core::ptr::addr_of!((*lconst).entry) != core::ptr::addr_of!((*shader).constantsF) {
            shader_addline(
                buffer,
                b"const vec4 %s_lc%u = \0" as *const u8 as *const ::core::ffi::c_char,
                prefix,
                (*lconst).idx,
            );
            shader_glsl_append_imm_vec(
                buffer,
                core::ptr::addr_of!((*lconst).value) as *const ::core::ffi::c_uint
                    as *const ::core::ffi::c_float,
                ARRAY_SIZE!((*core::ptr::addr_of!((*lconst).value))) as ::core::ffi::c_uint,
                gl_info,
            );
            shader_addline(buffer, b";\n\0" as *const u8 as *const ::core::ffi::c_char);
            lconst = ((*lconst).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(wined3d_shader_lconst, entry) as isize),
            ) as *mut wined3d_shader_lconst;
        }
    }
}

unsafe extern "C" fn shader_glsl_gen_modifier(
    mut src_modifier: wined3d_shader_src_modifier,
    mut in_reg: *const ::core::ffi::c_char,
    mut in_regswizzle: *const ::core::ffi::c_char,
    mut out_str: *mut ::core::ffi::c_char,
) {
    match src_modifier as ::core::ffi::c_uint {
        WINED3DSPSM_DZ | WINED3DSPSM_DW | WINED3DSPSM_NONE => {
            sprintf(
                out_str,
                b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_NEG => {
            sprintf(
                out_str,
                b"-%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_NOT => {
            sprintf(
                out_str,
                b"!%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_BIAS => {
            sprintf(
                out_str,
                b"(%s%s - vec4(0.5)%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
                in_regswizzle,
            );
        }
        WINED3DSPSM_BIASNEG => {
            sprintf(
                out_str,
                b"-(%s%s - vec4(0.5)%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
                in_regswizzle,
            );
        }
        WINED3DSPSM_SIGN => {
            sprintf(
                out_str,
                b"(2.0 * (%s%s - 0.5))\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_SIGNNEG => {
            sprintf(
                out_str,
                b"-(2.0 * (%s%s - 0.5))\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_COMP => {
            sprintf(
                out_str,
                b"(1.0 - %s%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_X2 => {
            sprintf(
                out_str,
                b"(2.0 * %s%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_X2NEG => {
            sprintf(
                out_str,
                b"-(2.0 * %s%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_ABS => {
            sprintf(
                out_str,
                b"abs(%s%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        WINED3DSPSM_ABSNEG => {
            sprintf(
                out_str,
                b"-abs(%s%s)\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
        _ => {
            FIXME!(
                "Unhandled modifier %u\n",
                src_modifier as ::core::ffi::c_uint
            );
            sprintf(
                out_str,
                b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                in_reg,
                in_regswizzle,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_fixup_scalar_register_variable(
    mut register_name: *mut wined3d_string_buffer,
    mut glsl_variable: *const ::core::ffi::c_char,
    mut gl_info: *const wined3d_gl_info,
) {
    if (*gl_info).supported[ARB_SHADING_LANGUAGE_420PACK as usize] != 0 {
        string_buffer_sprintf(
            register_name,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            glsl_variable,
        );
    } else {
        string_buffer_sprintf(
            register_name,
            b"ivec2(%s, 0)\0" as *const u8 as *const ::core::ffi::c_char,
            glsl_variable,
        );
    };
}

unsafe extern "C" fn shader_glsl_get_register_name(
    reg: *const wined3d_shader_register,
    data_type: wined3d_data_type,
    register_name: *mut wined3d_string_buffer,
    is_swizzled: *mut BOOL,
    ctx: *const wined3d_shader_context,
) {
    /* oPos, oFog and oPts in D3D */
    static mut hwrastout_reg_names: [*const core::ffi::c_char; 3] = [
        b"vs_out[10]\0".as_ptr() as *const core::ffi::c_char,
        b"vs_out[11].x\0".as_ptr() as *const core::ffi::c_char,
        b"vs_out[11].y\0".as_ptr() as *const core::ffi::c_char,
    ];

    let shader: *const wined3d_shader = (*ctx).shader;
    let reg_maps: *const wined3d_shader_reg_maps = (*ctx).reg_maps;
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*reg_maps).shader_version);
    let priv_0: *const shader_glsl_ctx_priv = (*ctx).backend_data as *const shader_glsl_ctx_priv;
    let prefix: *const core::ffi::c_char = shader_glsl_get_prefix((*version).type_);
    let gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut rel_param0: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut rel_param1: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    if (*reg).idx[0 as usize].offset != !0
        && !(*reg).idx[0 as usize].rel_addr.is_null()
    {
        shader_glsl_add_src_param_ext(
            ctx,
            (*reg).idx[0 as usize].rel_addr as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(rel_param0),
            (*(*reg).idx[0 as usize].rel_addr).reg.data_type,
        );
    }
    if (*reg).idx[1 as usize].offset != !0
        && !(*reg).idx[1 as usize].rel_addr.is_null()
    {
        shader_glsl_add_src_param_ext(
            ctx,
            (*reg).idx[1 as usize].rel_addr as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(rel_param1),
            (*(*reg).idx[1 as usize].rel_addr).reg.data_type,
        );
    }
    if !is_swizzled.is_null() {
        *is_swizzled = (FALSE as i32);
    }

    match (*reg).type_ as u32 {
        WINED3DSPR_TEMP => {
            string_buffer_sprintf(
                register_name,
                b"R%u\0".as_ptr() as *const core::ffi::c_char,
                (*reg).idx[0 as usize].offset,
            );
        }

        WINED3DSPR_INPUT | WINED3DSPR_INCONTROLPOINT => {
            if (*version).type_ as u32 == WINED3D_SHADER_TYPE_VERTEX {
                if !(*reg).idx[0 as usize].rel_addr.is_null() {
                    FIXME!("VS3 input registers relative addressing.\n");
                }
                if !is_swizzled.is_null()
                    && ((*(*priv_0).cur_vs_args).swizzle_map as u32
                        & (1
                            << (*reg).idx[0 as usize].offset))
                        != 0
                {
                    *is_swizzled = (TRUE as i32);
                }
                if !(*reg).idx[0 as usize].rel_addr.is_null() {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_in[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_in%u\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        (*reg).idx[0 as usize].offset,
                    );
                }
            } else if (*version).type_ as u32 == WINED3D_SHADER_TYPE_HULL
                || (*version).type_ as u32 == WINED3D_SHADER_TYPE_DOMAIN
                || (*version).type_ as u32 == WINED3D_SHADER_TYPE_GEOMETRY
            {
                if !(*reg).idx[0 as usize].rel_addr.is_null() {
                    if !(*reg).idx[1 as usize].rel_addr.is_null() {
                        string_buffer_sprintf(
                            register_name,
                            b"shader_in[%s + %u].reg[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                            core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                            (*reg).idx[0 as usize].offset,
                            core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                            (*reg).idx[1 as usize].offset,
                        );
                    } else {
                        string_buffer_sprintf(
                            register_name,
                            b"shader_in[%s + %u].reg[%u]\0".as_ptr() as *const core::ffi::c_char,
                            core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                            (*reg).idx[0 as usize].offset,
                            (*reg).idx[1 as usize].offset,
                        );
                    }
                } else if !(*reg).idx[1 as usize].rel_addr.is_null() {
                    string_buffer_sprintf(
                        register_name,
                        b"shader_in[%u].reg[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[1 as usize].offset,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"shader_in[%u].reg[%u]\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        (*reg).idx[1 as usize].offset,
                    );
                }
            } else if (*version).major >= 3 {
                /* pixel shaders >= 3.0 */
                let idx: u32 = (*shader).u.ps.input_reg_map
                    [(*reg).idx[0 as usize].offset as usize];
                let in_count: u32 = vec4_varyings((*version).major as DWORD, gl_info);

                if !(*reg).idx[0 as usize].rel_addr.is_null() {
                    /* Removing a + 0 would be an obvious optimization, but
                     * OS X doesn't see the NOP operation there. */
                    if idx != 0 {
                        if needs_legacy_glsl_syntax(gl_info) != 0
                            && (*shader).u.ps.declared_in_count > in_count
                        {
                            string_buffer_sprintf(
                                register_name,
                                b"((%s + %u) > %u ? (%s + %u) > %u ? gl_SecondaryColor : gl_Color : %s_in[%s + %u])\0"
                                    .as_ptr() as *const core::ffi::c_char,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                idx,
                                in_count.wrapping_sub(1),
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                idx,
                                in_count,
                                prefix,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                idx,
                            );
                        } else {
                            string_buffer_sprintf(
                                register_name,
                                b"%s_in[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                                prefix,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                idx,
                            );
                        }
                    } else {
                        if needs_legacy_glsl_syntax(gl_info) != 0
                            && (*shader).u.ps.declared_in_count > in_count
                        {
                            string_buffer_sprintf(
                                register_name,
                                b"((%s) > %u ? (%s) > %u ? gl_SecondaryColor : gl_Color : %s_in[%s])\0"
                                    .as_ptr() as *const core::ffi::c_char,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                in_count.wrapping_sub(1),
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                                in_count,
                                prefix,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                            );
                        } else {
                            string_buffer_sprintf(
                                register_name,
                                b"%s_in[%s]\0".as_ptr() as *const core::ffi::c_char,
                                prefix,
                                core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                            );
                        }
                    }
                } else {
                    if idx == in_count {
                        string_buffer_sprintf(
                            register_name,
                            b"gl_Color\0".as_ptr() as *const core::ffi::c_char,
                        );
                    } else if idx == in_count.wrapping_add(1) {
                        string_buffer_sprintf(
                            register_name,
                            b"gl_SecondaryColor\0".as_ptr() as *const core::ffi::c_char,
                        );
                    } else {
                        string_buffer_sprintf(
                            register_name,
                            b"%s_in[%u]\0".as_ptr() as *const core::ffi::c_char,
                            prefix,
                            idx,
                        );
                    }
                }
            } else {
                if (*reg).idx[0 as usize].offset == 0 {
                    string_buffer_sprintf(
                        register_name,
                        b"ffp_varying_diffuse\0".as_ptr() as *const core::ffi::c_char,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"ffp_varying_specular\0".as_ptr() as *const core::ffi::c_char,
                    );
                }
            }
        }

        WINED3DSPR_CONST => {
            /* Relative addressing */
            if !(*reg).idx[0 as usize].rel_addr.is_null() {
                if wined3d_settings.check_float_constants {
                    string_buffer_sprintf(
                        register_name,
                        b"(%s + %u >= 0 && %s + %u < %u ? %s_c[%s + %u] : vec4(0.0))\0".as_ptr()
                            as *const core::ffi::c_char,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        (*(*shader).limits).constant_float,
                        prefix,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                    );
                } else if (*reg).idx[0 as usize].offset != 0 {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_c[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_c[%s]\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                    );
                }
            } else {
                if shader_constant_is_local(shader, (*reg).idx[0 as usize].offset as DWORD) != 0 {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_lc%u\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        (*reg).idx[0 as usize].offset,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"%s_c[%u]\0".as_ptr() as *const core::ffi::c_char,
                        prefix,
                        (*reg).idx[0 as usize].offset,
                    );
                }
            }
        }

        WINED3DSPR_CONSTINT => {
            string_buffer_sprintf(
                register_name,
                b"%s_i[%u]\0".as_ptr() as *const core::ffi::c_char,
                prefix,
                (*reg).idx[0 as usize].offset,
            );
        }

        WINED3DSPR_CONSTBOOL => {
            string_buffer_sprintf(
                register_name,
                b"%s_b[%u]\0".as_ptr() as *const core::ffi::c_char,
                prefix,
                (*reg).idx[0 as usize].offset,
            );
        }

        WINED3DSPR_TEXTURE => {
            /* case WINED3DSPR_ADDR: */
            if (*version).type_ as u32 == WINED3D_SHADER_TYPE_PIXEL {
                string_buffer_sprintf(
                    register_name,
                    b"T%u\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"A%u\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            }
        }

        WINED3DSPR_LOOP => {
            string_buffer_sprintf(
                register_name,
                b"aL%u\0".as_ptr() as *const core::ffi::c_char,
                (*(*ctx).state).current_loop_reg.wrapping_sub(1),
            );
        }

        WINED3DSPR_SAMPLER => {
            string_buffer_sprintf(
                register_name,
                b"%s_sampler%u\0".as_ptr() as *const core::ffi::c_char,
                prefix,
                (*reg).idx[0 as usize].offset,
            );
        }

        WINED3DSPR_COLOROUT => {
            if (*reg).idx[0 as usize].offset >= (*gl_info).limits.buffers {
                WARN!(
                    "Write to render target %u, only %d supported.\n",
                    (*reg).idx[0 as usize].offset,
                    (*gl_info).limits.buffers
                );
            }

            string_buffer_sprintf(
                register_name,
                b"%s[%u]\0".as_ptr() as *const core::ffi::c_char,
                get_fragment_output(gl_info),
                (*reg).idx[0 as usize].offset,
            );
        }

        WINED3DSPR_RASTOUT => {
            string_buffer_sprintf(
                register_name,
                b"%s\0".as_ptr() as *const core::ffi::c_char,
                hwrastout_reg_names[(*reg).idx[0 as usize].offset as usize],
            );
        }

        WINED3DSPR_DEPTHOUT | WINED3DSPR_DEPTHOUTGE | WINED3DSPR_DEPTHOUTLE => {
            string_buffer_sprintf(
                register_name,
                b"gl_FragDepth\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_ATTROUT => {
            if (*reg).idx[0 as usize].offset == 0 {
                string_buffer_sprintf(
                    register_name,
                    b"%s_out[8]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"%s_out[9]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                );
            }
        }

        WINED3DSPR_TEXCRDOUT => {
            /* Vertex shaders >= 3.0: WINED3DSPR_OUTPUT */
            if !(*reg).idx[0 as usize].rel_addr.is_null() {
                string_buffer_sprintf(
                    register_name,
                    b"%s_out[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"%s_out[%u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    (*reg).idx[0 as usize].offset,
                );
            }
        }

        WINED3DSPR_MISCTYPE => {
            if (*reg).idx[0 as usize].offset == 0 {
                /* vPos */
                string_buffer_sprintf(
                    register_name,
                    b"vpos\0".as_ptr() as *const core::ffi::c_char,
                );
            } else if (*reg).idx[0 as usize].offset == 1 {
                /* Note that gl_FrontFacing is a bool, while vFace is
                 * a float for which the sign determines front/back */
                string_buffer_sprintf(
                    register_name,
                    b"(gl_FrontFacing ? 1.0 : -1.0)\0".as_ptr() as *const core::ffi::c_char,
                );
            } else {
                FIXME!(
                    "Unhandled misctype register %u.\n",
                    (*reg).idx[0 as usize].offset
                );
                string_buffer_sprintf(
                    register_name,
                    b"unrecognized_register\0".as_ptr() as *const core::ffi::c_char,
                );
            }
        }

        WINED3DSPR_IMMCONST => match (*reg).immconst_type as u32 {
            WINED3D_IMMCONST_SCALAR => match data_type as u32 {
                WINED3D_DATA_UNORM | WINED3D_DATA_SNORM | WINED3D_DATA_FLOAT => {
                    string_buffer_clear(register_name);
                    shader_glsl_append_imm_vec(
                        register_name,
                        core::ptr::addr_of!((*reg).u.immconst_data) as *const f32,
                        1,
                        gl_info,
                    );
                }
                WINED3D_DATA_INT => {
                    string_buffer_sprintf(
                        register_name,
                        b"%#x\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).u.immconst_data[0 as usize],
                    );
                }
                WINED3D_DATA_RESOURCE | WINED3D_DATA_SAMPLER | WINED3D_DATA_UINT => {
                    string_buffer_sprintf(
                        register_name,
                        b"%#xu\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).u.immconst_data[0 as usize],
                    );
                }
                _ => {
                    string_buffer_sprintf(
                        register_name,
                        b"<unhandled data type %#x>\0".as_ptr() as *const core::ffi::c_char,
                        data_type as u32,
                    );
                }
            },

            WINED3D_IMMCONST_VEC4 => match data_type as u32 {
                WINED3D_DATA_UNORM | WINED3D_DATA_SNORM | WINED3D_DATA_FLOAT => {
                    string_buffer_clear(register_name);
                    shader_glsl_append_imm_vec(
                        register_name,
                        core::ptr::addr_of!((*reg).u.immconst_data) as *const f32,
                        4,
                        gl_info,
                    );
                }
                WINED3D_DATA_INT => {
                    string_buffer_sprintf(
                        register_name,
                        b"ivec4(%#x, %#x, %#x, %#x)\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).u.immconst_data[0 as usize],
                        (*reg).u.immconst_data[1 as usize],
                        (*reg).u.immconst_data[2 as usize],
                        (*reg).u.immconst_data[3 as usize],
                    );
                }
                WINED3D_DATA_RESOURCE | WINED3D_DATA_SAMPLER | WINED3D_DATA_UINT => {
                    string_buffer_sprintf(
                        register_name,
                        b"uvec4(%#xu, %#xu, %#xu, %#xu)\0".as_ptr() as *const core::ffi::c_char,
                        (*reg).u.immconst_data[0 as usize],
                        (*reg).u.immconst_data[1 as usize],
                        (*reg).u.immconst_data[2 as usize],
                        (*reg).u.immconst_data[3 as usize],
                    );
                }
                _ => {
                    string_buffer_sprintf(
                        register_name,
                        b"<unhandled data type %#x>\0".as_ptr() as *const core::ffi::c_char,
                        data_type as u32,
                    );
                }
            },

            _ => {
                FIXME!(
                    "Unhandled immconst type %#x\n",
                    (*reg).immconst_type as u32
                );
                string_buffer_sprintf(
                    register_name,
                    b"<unhandled_immconst_type %#x>\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).immconst_type as u32,
                );
            }
        },

        WINED3DSPR_CONSTBUFFER => {
            if !(*reg).idx[1 as usize].rel_addr.is_null() {
                string_buffer_sprintf(
                    register_name,
                    b"%s_cb%u[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    (*reg).idx[0 as usize].offset,
                    core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                    (*reg).idx[1 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"%s_cb%u[%u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    (*reg).idx[0 as usize].offset,
                    (*reg).idx[1 as usize].offset,
                );
            }
        }

        WINED3DSPR_IMMCONSTBUFFER => {
            if !(*reg).idx[0 as usize].rel_addr.is_null() {
                string_buffer_sprintf(
                    register_name,
                    b"%s_icb[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"%s_icb[%u]\0".as_ptr() as *const core::ffi::c_char,
                    prefix,
                    (*reg).idx[0 as usize].offset,
                );
            }
        }

        WINED3DSPR_PRIMID => {
            if (*version).type_ as u32 == WINED3D_SHADER_TYPE_GEOMETRY {
                string_buffer_sprintf(
                    register_name,
                    b"gl_PrimitiveIDIn\0".as_ptr() as *const core::ffi::c_char,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"gl_PrimitiveID\0".as_ptr() as *const core::ffi::c_char,
                );
            }
        }

        WINED3DSPR_IDXTEMP => {
            if !(*reg).idx[1 as usize].rel_addr.is_null() {
                string_buffer_sprintf(
                    register_name,
                    b"X%u[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                    core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                    (*reg).idx[1 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"X%u[%u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                    (*reg).idx[1 as usize].offset,
                );
            }
        }

        WINED3DSPR_LOCALTHREADINDEX => {
            shader_glsl_fixup_scalar_register_variable(
                register_name,
                b"int(gl_LocalInvocationIndex)\0".as_ptr() as *const core::ffi::c_char,
                gl_info,
            );
        }

        WINED3DSPR_GSINSTID | WINED3DSPR_OUTPOINTID => {
            shader_glsl_fixup_scalar_register_variable(
                register_name,
                b"gl_InvocationID\0".as_ptr() as *const core::ffi::c_char,
                gl_info,
            );
        }

        WINED3DSPR_THREADID => {
            string_buffer_sprintf(
                register_name,
                b"ivec3(gl_GlobalInvocationID)\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_THREADGROUPID => {
            string_buffer_sprintf(
                register_name,
                b"ivec3(gl_WorkGroupID)\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_LOCALTHREADID => {
            string_buffer_sprintf(
                register_name,
                b"ivec3(gl_LocalInvocationID)\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_FORKINSTID | WINED3DSPR_JOININSTID => {
            shader_glsl_fixup_scalar_register_variable(
                register_name,
                b"phase_instance_id\0".as_ptr() as *const core::ffi::c_char,
                gl_info,
            );
        }

        WINED3DSPR_TESSCOORD => {
            string_buffer_sprintf(
                register_name,
                b"gl_TessCoord\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_OUTCONTROLPOINT => {
            if !(*reg).idx[0 as usize].rel_addr.is_null() {
                if !(*reg).idx[1 as usize].rel_addr.is_null() {
                    string_buffer_sprintf(
                        register_name,
                        b"shader_out[%s + %u].reg[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[1 as usize].offset,
                    );
                } else {
                    string_buffer_sprintf(
                        register_name,
                        b"shader_out[%s + %u].reg[%u]\0".as_ptr() as *const core::ffi::c_char,
                        core::ptr::addr_of_mut!(rel_param0.param_str) as *mut core::ffi::c_char,
                        (*reg).idx[0 as usize].offset,
                        (*reg).idx[1 as usize].offset,
                    );
                }
            } else if !(*reg).idx[1 as usize].rel_addr.is_null() {
                string_buffer_sprintf(
                    register_name,
                    b"shader_out[%u].reg[%s + %u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                    core::ptr::addr_of_mut!(rel_param1.param_str) as *mut core::ffi::c_char,
                    (*reg).idx[1 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"shader_out[%u].reg[%u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                    (*reg).idx[1 as usize].offset,
                );
            }
        }

        WINED3DSPR_PATCHCONST => {
            if (*version).type_ as u32 == WINED3D_SHADER_TYPE_HULL {
                string_buffer_sprintf(
                    register_name,
                    b"hs_out[%u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            } else {
                string_buffer_sprintf(
                    register_name,
                    b"vpc[%u]\0".as_ptr() as *const core::ffi::c_char,
                    (*reg).idx[0 as usize].offset,
                );
            }
        }

        WINED3DSPR_COVERAGE => {
            string_buffer_sprintf(
                register_name,
                b"gl_SampleMaskIn[0]\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_SAMPLEMASK => {
            string_buffer_sprintf(
                register_name,
                b"sample_mask\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        WINED3DSPR_STENCILREF => {
            string_buffer_sprintf(
                register_name,
                b"stencil_ref\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        _ => {
            FIXME!("Unhandled register type %#x.\n", (*reg).type_ as u32);
            string_buffer_sprintf(
                register_name,
                b"unrecognised_register\0".as_ptr() as *const core::ffi::c_char,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_write_mask_to_str(write_mask: DWORD, mut str: *mut core::ffi::c_char) {
    let fresh24 = str;
    str = str.offset(1);
    *fresh24 = b'.' as core::ffi::c_char;
    if (write_mask & WINED3DSP_WRITEMASK_0) != 0 {
        let fresh25 = str;
        str = str.offset(1);
        *fresh25 = b'x' as core::ffi::c_char;
    }
    if (write_mask & WINED3DSP_WRITEMASK_1) != 0 {
        let fresh26 = str;
        str = str.offset(1);
        *fresh26 = b'y' as core::ffi::c_char;
    }
    if (write_mask & WINED3DSP_WRITEMASK_2) != 0 {
        let fresh27 = str;
        str = str.offset(1);
        *fresh27 = b'z' as core::ffi::c_char;
    }
    if (write_mask & WINED3DSP_WRITEMASK_3) != 0 {
        let fresh28 = str;
        str = str.offset(1);
        *fresh28 = b'w' as core::ffi::c_char;
    }
    *str = 0 as core::ffi::c_char;
}

unsafe extern "C" fn shader_glsl_get_write_mask(param: *const wined3d_shader_dst_param, write_mask: *mut ::core::ffi::c_char) -> DWORD {
    let mut mask: DWORD = (*param).write_mask as DWORD;

    if shader_is_scalar(core::ptr::addr_of!((*param).reg)) != 0 {
        mask = WINED3DSP_WRITEMASK_0 as DWORD;
        *write_mask = b'\0' as ::core::ffi::c_char;
    } else {
        shader_glsl_write_mask_to_str(mask, write_mask);
    }

    return mask;
}

unsafe extern "C" fn shader_glsl_get_write_mask_size(write_mask: DWORD) -> u32 {
    let mut size: u32 = 0;

    if write_mask & WINED3DSP_WRITEMASK_0 != 0 { size += 1; }
    if write_mask & WINED3DSP_WRITEMASK_1 != 0 { size += 1; }
    if write_mask & WINED3DSP_WRITEMASK_2 != 0 { size += 1; }
    if write_mask & WINED3DSP_WRITEMASK_3 != 0 { size += 1; }

    return size;
}

unsafe extern "C" fn shader_glsl_swizzle_get_component(swizzle: DWORD, component_idx: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (swizzle >> (2 * component_idx)) & 0x3;
}

unsafe extern "C" fn shader_glsl_swizzle_to_str(swizzle: DWORD, fixup: BOOL, mask: DWORD, mut str: *mut core::ffi::c_char) {
    let swizzle_chars: *const core::ffi::c_char = if fixup != 0 {
        b"zyxw\0".as_ptr() as *const core::ffi::c_char
    } else {
        b"xyzw\0".as_ptr() as *const core::ffi::c_char
    };
    let mut i: core::ffi::c_uint = 0;
    let fresh39 = str;
    str = str.offset(1);
    *fresh39 = b'.' as core::ffi::c_char;
    while i < 4 {
        if (mask as core::ffi::c_uint) & (WINED3DSP_WRITEMASK_0 << i) != 0 {
            let fresh40 = str;
            str = str.offset(1);
            *fresh40 = *swizzle_chars.offset(shader_glsl_swizzle_get_component(swizzle, i) as isize);
        }
        i = i.wrapping_add(1);
    }
    *str = b'\0' as core::ffi::c_char;
}

unsafe extern "C" fn shader_glsl_get_swizzle(
    param: *const wined3d_shader_src_param,
    fixup: BOOL,
    mask: DWORD,
    swizzle_str: *mut ::core::ffi::c_char,
) {
    if shader_is_scalar(core::ptr::addr_of!((*param).reg)) != 0 {
        *swizzle_str = b'\0' as ::core::ffi::c_char;
    } else {
        shader_glsl_swizzle_to_str((*param).swizzle, fixup, mask, swizzle_str);
    }
}

unsafe extern "C" fn shader_glsl_sprintf_cast(
    mut dst_param: *mut wined3d_string_buffer,
    mut src_param: *const ::core::ffi::c_char,
    mut dst_data_type: wined3d_data_type,
    mut src_data_type: wined3d_data_type,
    mut size: ::core::ffi::c_uint,
) {
    if dst_data_type as ::core::ffi::c_uint == WINED3D_DATA_UNORM as ::core::ffi::c_uint
        || dst_data_type as ::core::ffi::c_uint == WINED3D_DATA_SNORM as ::core::ffi::c_uint
    {
        dst_data_type = WINED3D_DATA_FLOAT;
    }
    if src_data_type as ::core::ffi::c_uint == WINED3D_DATA_UNORM as ::core::ffi::c_uint
        || src_data_type as ::core::ffi::c_uint == WINED3D_DATA_SNORM as ::core::ffi::c_uint
    {
        src_data_type = WINED3D_DATA_FLOAT;
    }
    if dst_data_type as ::core::ffi::c_uint == src_data_type as ::core::ffi::c_uint {
        string_buffer_sprintf(
            dst_param,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            src_param,
        );
        return;
    }
    if src_data_type as ::core::ffi::c_uint == WINED3D_DATA_FLOAT as ::core::ffi::c_uint {
        match dst_data_type as ::core::ffi::c_uint {
            WINED3D_DATA_INT => {
                string_buffer_sprintf(
                    dst_param,
                    b"floatBitsToInt(%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    src_param,
                );
                return;
            }
            WINED3D_DATA_RESOURCE | WINED3D_DATA_SAMPLER | WINED3D_DATA_UINT => {
                string_buffer_sprintf(
                    dst_param,
                    b"floatBitsToUint(%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    src_param,
                );
                return;
            }
            _ => {}
        }
    }
    if src_data_type as ::core::ffi::c_uint == WINED3D_DATA_UINT as ::core::ffi::c_uint
        && dst_data_type as ::core::ffi::c_uint == WINED3D_DATA_FLOAT as ::core::ffi::c_uint
    {
        string_buffer_sprintf(
            dst_param,
            b"uintBitsToFloat(%s)\0" as *const u8 as *const ::core::ffi::c_char,
            src_param,
        );
        return;
    }
    if src_data_type as ::core::ffi::c_uint == WINED3D_DATA_INT as ::core::ffi::c_uint {
        match dst_data_type as ::core::ffi::c_uint {
            WINED3D_DATA_FLOAT => {
                string_buffer_sprintf(
                    dst_param,
                    b"intBitsToFloat(%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    src_param,
                );
                return;
            }
            WINED3D_DATA_UINT => {
                if size == 1 as ::core::ffi::c_uint {
                    string_buffer_sprintf(
                        dst_param,
                        b"uint(%s)\0" as *const u8 as *const ::core::ffi::c_char,
                        src_param,
                    );
                } else {
                    string_buffer_sprintf(
                        dst_param,
                        b"uvec%u(%s)\0" as *const u8 as *const ::core::ffi::c_char,
                        size,
                        src_param,
                    );
                }
                return;
            }
            _ => {}
        }
    }
    WINE_FIXME!("Unhandled cast from %#x to %#x.\n", src_data_type as ::core::ffi::c_uint, dst_data_type as ::core::ffi::c_uint);
    string_buffer_sprintf(
        dst_param,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        src_param,
    );
}

unsafe extern "C" fn shader_glsl_add_src_param_ext(
    ctx: *const wined3d_shader_context,
    wined3d_src: *const wined3d_shader_src_param,
    mask: DWORD,
    glsl_src: *mut glsl_src_param,
    data_type: wined3d_data_type,
) {
    let priv_: *mut shader_glsl_ctx_priv = (*ctx).backend_data as *mut shader_glsl_ctx_priv;
    let param_str: *mut wined3d_string_buffer = string_buffer_get((*priv_).string_buffers);
    let reg_name: *mut wined3d_string_buffer = string_buffer_get((*priv_).string_buffers);
    let mut param_data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut is_color: BOOL = (FALSE as i32);
    let mut swizzle_str: [core::ffi::c_char; 6] = [0; 6];
    let mut size: core::ffi::c_uint = 0;

    (*glsl_src).param_str[0 as usize] = '\0' as i32 as core::ffi::c_char;
    swizzle_str[0 as usize] = '\0' as i32 as core::ffi::c_char;

    shader_glsl_get_register_name(
        &raw const (*wined3d_src).reg,
        data_type,
        reg_name,
        &raw mut is_color,
        ctx,
    );
    shader_glsl_get_swizzle(
        wined3d_src,
        is_color,
        mask,
        &raw mut swizzle_str as *mut core::ffi::c_char,
    );

    match (*wined3d_src).reg.type_ as core::ffi::c_uint {
        WINED3DSPR_IMMCONST => {
            param_data_type = data_type;
            size = (if (*wined3d_src).reg.immconst_type as core::ffi::c_uint
                == WINED3D_IMMCONST_SCALAR as core::ffi::c_uint
            {
                1
            } else {
                4
            }) as core::ffi::c_uint;
        }
        WINED3DSPR_FORKINSTID | WINED3DSPR_GSINSTID | WINED3DSPR_JOININSTID
        | WINED3DSPR_LOCALTHREADINDEX | WINED3DSPR_OUTPOINTID | WINED3DSPR_PRIMID => {
            param_data_type = WINED3D_DATA_INT;
            size = 1;
        }
        WINED3DSPR_LOCALTHREADID | WINED3DSPR_THREADGROUPID | WINED3DSPR_THREADID => {
            param_data_type = WINED3D_DATA_INT;
            size = 3;
        }
        _ => {
            param_data_type = WINED3D_DATA_FLOAT;
            size = 4;
        }
    }

    shader_glsl_sprintf_cast(
        param_str,
        (*reg_name).buffer,
        data_type,
        param_data_type,
        size,
    );
    shader_glsl_gen_modifier(
        (*wined3d_src).modifiers,
        (*param_str).buffer,
        &raw mut swizzle_str as *mut core::ffi::c_char,
        &raw mut (*glsl_src).param_str as *mut core::ffi::c_char,
    );

    string_buffer_release((*priv_).string_buffers, reg_name);
    string_buffer_release((*priv_).string_buffers, param_str);
}

unsafe extern "C" fn shader_glsl_add_src_param(
    ins: *const wined3d_shader_instruction,
    wined3d_src: *const wined3d_shader_src_param,
    mask: DWORD,
    glsl_src: *mut glsl_src_param,
) {
    shader_glsl_add_src_param_ext(
        (*ins).ctx,
        wined3d_src,
        mask,
        glsl_src,
        (*wined3d_src).reg.data_type,
    );
}

unsafe extern "C" fn shader_glsl_add_dst_param(
    ins: *const wined3d_shader_instruction,
    wined3d_dst: *const wined3d_shader_dst_param,
    glsl_dst: *mut glsl_dst_param,
) -> DWORD {
    let priv_: *mut shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let mut reg_name: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut len: size_t = 0;

    (*glsl_dst).mask_str[0 as usize] = b'\0' as c_char;

    reg_name = string_buffer_get((*priv_).string_buffers);
    shader_glsl_get_register_name(
        &raw const (*wined3d_dst).reg,
        (*wined3d_dst).reg.data_type,
        reg_name,
        core::ptr::null_mut::<BOOL>(),
        (*ins).ctx,
    );
    len = min!(
        (*reg_name).content_size as usize,
        (ARRAY_SIZE!((*glsl_dst).reg_name) - (1 as usize) as u32) as _,
    ) as size_t;
    memcpy(
        &raw mut (*glsl_dst).reg_name as *mut c_char as *mut c_void,
        (*reg_name).buffer as *const c_void,
        len,
    );
    (*glsl_dst).reg_name[len as usize] = b'\0' as c_char;
    string_buffer_release((*priv_).string_buffers, reg_name);

    return shader_glsl_get_write_mask(
        wined3d_dst,
        &raw mut (*glsl_dst).mask_str as *mut c_char,
    );
}

unsafe extern "C" fn shader_glsl_append_dst_ext(
    buffer: *mut wined3d_string_buffer,
    ins: *const wined3d_shader_instruction,
    dst: *const wined3d_shader_dst_param,
    dst_idx: ::core::ffi::c_uint,
    data_type: wined3d_data_type,
) -> DWORD {
    let mut glsl_dst: glsl_dst_param = glsl_dst_param {
        reg_name: [0; 150],
        mask_str: [0; 6],
    };
    let mut mask: DWORD = 0;
    mask = shader_glsl_add_dst_param(ins, dst, core::ptr::addr_of_mut!(glsl_dst));
    if mask != 0 {
        if ((*ins).flags & WINED3DSI_PRECISE_XYZW) != 0 {
            sprintf(
                core::ptr::addr_of_mut!(glsl_dst.reg_name) as *mut ::core::ffi::c_char,
                b"tmp_precise[%u]\0" as *const u8 as *const ::core::ffi::c_char,
                dst_idx,
            );
        }
        match data_type as ::core::ffi::c_uint {
            WINED3D_DATA_FLOAT | WINED3D_DATA_UNORM | WINED3D_DATA_SNORM => {
                shader_addline(
                    buffer,
                    b"%s%s = %s(\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.mask_str) as *mut ::core::ffi::c_char,
                    shift_glsl_tab[(*dst).shift as usize],
                );
            }
            WINED3D_DATA_INT => {
                shader_addline(
                    buffer,
                    b"%s%s = %sintBitsToFloat(\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.mask_str) as *mut ::core::ffi::c_char,
                    shift_glsl_tab[(*dst).shift as usize],
                );
            }
            WINED3D_DATA_RESOURCE | WINED3D_DATA_SAMPLER | WINED3D_DATA_UINT => {
                shader_addline(
                    buffer,
                    b"%s%s = %suintBitsToFloat(\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.mask_str) as *mut ::core::ffi::c_char,
                    shift_glsl_tab[(*dst).shift as usize],
                );
            }
            _ => {
                FIXME!("Unhandled data type %#x.\n", data_type);
                shader_addline(
                    buffer,
                    b"%s%s = %s(\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(glsl_dst.mask_str) as *mut ::core::ffi::c_char,
                    shift_glsl_tab[(*dst).shift as usize],
                );
            }
        }
    }
    return mask;
}

unsafe extern "C" fn shader_glsl_append_dst(buffer: *mut wined3d_string_buffer, ins: *const wined3d_shader_instruction) -> DWORD {
    return shader_glsl_append_dst_ext(buffer, ins, (*ins).dst.add(0 as usize) as *const wined3d_shader_dst_param, 0 as core::ffi::c_uint, (*(*ins).dst.add(0 as usize)).reg.data_type);
}

unsafe extern "C" fn shader_glsl_add_instruction_modifiers(ins: *const wined3d_shader_instruction) {
    let mut dst: *const wined3d_shader_dst_param = core::ptr::null::<wined3d_shader_dst_param>();
    let mut dst_param: glsl_dst_param = glsl_dst_param {
        reg_name: [0; 150],
        mask_str: [0; 6],
    };
    let mut modifiers: DWORD = 0;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*ins).dst_count {
        'body: {
            dst = (*ins).dst.offset(i as isize) as *const wined3d_shader_dst_param;
            if (*dst).reg.type_ as ::core::ffi::c_uint
                == WINED3DSPR_NULL as ::core::ffi::c_uint
            {
                break 'body;
            }

            if ((*ins).flags & (WINED3DSI_PRECISE_XYZW as DWORD)) != 0 {
                shader_glsl_add_dst_param(ins, dst, core::ptr::addr_of_mut!(dst_param));
                shader_addline(
                    (*(*ins).ctx).buffer,
                    b"%s%s = tmp_precise[%u]%s;\n\0".as_ptr() as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.mask_str) as *mut ::core::ffi::c_char,
                    i,
                    core::ptr::addr_of_mut!(dst_param.mask_str) as *mut ::core::ffi::c_char,
                );
            }

            modifiers = (*dst).modifiers as DWORD;
            if modifiers == 0 {
                break 'body;
            }

            shader_glsl_add_dst_param(ins, dst, core::ptr::addr_of_mut!(dst_param));

            if (modifiers & (WINED3DSPDM_SATURATE as DWORD)) != 0 {
                /* _SAT means to clamp the value of the register to between 0 and 1 */
                shader_addline(
                    (*(*ins).ctx).buffer,
                    b"%s%s = clamp(%s%s, 0.0, 1.0);\n\0".as_ptr() as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.mask_str) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.reg_name) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(dst_param.mask_str) as *mut ::core::ffi::c_char,
                );
            }

            if (modifiers & (WINED3DSPDM_MSAMPCENTROID as DWORD)) != 0 {
            }

            if (modifiers & (WINED3DSPDM_PARTIALPRECISION as DWORD)) != 0 {
                /* MSDN says this modifier can be safely ignored, so that's what we'll do. */
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_get_rel_op(op: wined3d_shader_rel_op) -> *const ::core::ffi::c_char {
    match op as ::core::ffi::c_uint {
        WINED3D_SHADER_REL_OP_GT => return b">\0" as *const u8 as *const ::core::ffi::c_char,
        WINED3D_SHADER_REL_OP_EQ => return b"==\0" as *const u8 as *const ::core::ffi::c_char,
        WINED3D_SHADER_REL_OP_GE => return b">=\0" as *const u8 as *const ::core::ffi::c_char,
        WINED3D_SHADER_REL_OP_LT => return b"<\0" as *const u8 as *const ::core::ffi::c_char,
        WINED3D_SHADER_REL_OP_NE => return b"!=\0" as *const u8 as *const ::core::ffi::c_char,
        WINED3D_SHADER_REL_OP_LE => return b"<=\0" as *const u8 as *const ::core::ffi::c_char,
        _ => {
            FIXME!("Unrecognized operator %#x.\n", op as ::core::ffi::c_uint);
            return b"(??)\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}

unsafe extern "C" fn shader_glsl_has_core_grad(gl_info: *const wined3d_gl_info) -> BOOL {
    return (shader_glsl_get_version(gl_info) >= 130 as ::core::ffi::c_uint
        || (*gl_info).supported[EXT_GPU_SHADER4 as usize] != 0) as BOOL;
}

unsafe extern "C" fn shader_glsl_get_coord_size(
    mut resource_type: wined3d_shader_resource_type,
    mut coord_size: *mut ::core::ffi::c_uint,
    mut deriv_size: *mut ::core::ffi::c_uint,
) {
    let is_array: BOOL = (resource_type as ::core::ffi::c_uint == WINED3D_SHADER_RESOURCE_TEXTURE_1DARRAY
        || resource_type as ::core::ffi::c_uint == WINED3D_SHADER_RESOURCE_TEXTURE_2DARRAY)
        as ::core::ffi::c_int;
    *coord_size = resource_type_info[resource_type as usize].coord_size;
    *deriv_size = *coord_size;
    if is_array != 0 {
        *deriv_size = (*deriv_size).wrapping_sub(1);
    }
}

unsafe extern "C" fn shader_glsl_get_sample_function(
    mut ctx: *const wined3d_shader_context,
    mut resource_idx: DWORD,
    mut sampler_idx: DWORD,
    mut flags: uint32_t,
    mut sample_function: *mut glsl_sample_function,
) {
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut priv_0: *mut shader_glsl_ctx_priv = (*ctx).backend_data as *mut shader_glsl_ctx_priv;
    let mut gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut shadow: BOOL = shader_sampler_is_shadow(
        (*ctx).shader,
        (*priv_0).cur_ps_args,
        resource_idx as ::core::ffi::c_uint,
        sampler_idx as ::core::ffi::c_uint,
    );
    let mut projected: BOOL = ((flags & (WINED3D_GLSL_SAMPLE_PROJECTED as uint32_t)) != 0) as BOOL;
    let mut lod: BOOL = ((flags & (WINED3D_GLSL_SAMPLE_LOD as uint32_t)) != 0) as BOOL;
    let mut grad: BOOL = ((flags & (WINED3D_GLSL_SAMPLE_GRAD as uint32_t)) != 0) as BOOL;
    let mut offset: BOOL = ((flags & (WINED3D_GLSL_SAMPLE_OFFSET as uint32_t)) != 0) as BOOL;
    let mut base: *const ::core::ffi::c_char =
        b"texture\0".as_ptr() as *const ::core::ffi::c_char;
    let mut type_part: *const ::core::ffi::c_char =
        b"\0".as_ptr() as *const ::core::ffi::c_char;
    let mut suffix: *const ::core::ffi::c_char = b"\0".as_ptr() as *const ::core::ffi::c_char;
    let mut coord_size: ::core::ffi::c_uint = 0;
    let mut deriv_size: ::core::ffi::c_uint = 0;

    resource_type = (if (*(*ctx).reg_maps).shader_version.type_ as ::core::ffi::c_uint
        == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint
    {
        pixelshader_get_resource_type(
            (*ctx).reg_maps,
            resource_idx as ::core::ffi::c_uint,
            (*(*priv_0).cur_ps_args).tex_types,
        ) as ::core::ffi::c_uint
    } else {
        (*(*ctx).reg_maps).resource_info[resource_idx as usize].type_ as ::core::ffi::c_uint
    }) as wined3d_shader_resource_type;

    (*sample_function).data_type =
        (*(*ctx).reg_maps).resource_info[resource_idx as usize].data_type;

    if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
        ERR!("Unexpected resource type %#x.\n", resource_type as ::core::ffi::c_uint);
        resource_type = WINED3D_SHADER_RESOURCE_TEXTURE_2D;
    }

    /* Note that there's no such thing as a projected cube texture. */
    if resource_type as ::core::ffi::c_uint == WINED3D_SHADER_RESOURCE_TEXTURE_CUBE as ::core::ffi::c_uint {
        projected = (FALSE as i32);
    }

    if needs_legacy_glsl_syntax(gl_info) != 0 {
        if shadow != 0 {
            base = b"shadow\0".as_ptr() as *const ::core::ffi::c_char;
        }

        type_part = resource_type_info[resource_type as usize].type_part;
        if *type_part.offset(0 as isize) == 0
            && resource_type as ::core::ffi::c_uint
                != WINED3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY as ::core::ffi::c_uint
        {
            FIXME!("Unhandled resource type %#x.\n", resource_type as ::core::ffi::c_uint);
        }

        if lod == 0 && grad != 0 && shader_glsl_has_core_grad(gl_info) == 0 {
            if (*gl_info).supported[ARB_SHADER_TEXTURE_LOD as usize] != 0 {
                suffix = b"ARB\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                FIXME!("Unsupported grad function.\n");
            }
        }
    }

    if (flags & (WINED3D_GLSL_SAMPLE_LOAD as uint32_t)) != 0 {
        static texel_fetch_flags: uint32_t =
            (WINED3D_GLSL_SAMPLE_LOAD | WINED3D_GLSL_SAMPLE_OFFSET) as uint32_t;
        if (flags & !texel_fetch_flags) != 0 {
            ERR!(
                "Unexpected flags %#x for texelFetch.\n",
                (flags & !texel_fetch_flags) as ::core::ffi::c_uint
            );
        }

        base = b"texelFetch\0".as_ptr() as *const ::core::ffi::c_char;
        type_part = b"\0".as_ptr() as *const ::core::ffi::c_char;
    }

    (*sample_function).name = string_buffer_get((*priv_0).string_buffers);
    string_buffer_sprintf(
        (*sample_function).name,
        b"%s%s%s%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        base,
        type_part,
        if projected != 0 {
            b"Proj\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        if lod != 0 {
            b"Lod\0".as_ptr() as *const ::core::ffi::c_char
        } else if grad != 0 {
            b"Grad\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        if offset != 0 {
            b"Offset\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        suffix,
    );

    shader_glsl_get_coord_size(resource_type, &raw mut coord_size, &raw mut deriv_size);
    if shadow != 0 {
        coord_size = coord_size.wrapping_add(1);
    }
    (*sample_function).offset_size = if offset != 0 {
        deriv_size
    } else {
        0 as ::core::ffi::c_uint
    };
    (*sample_function).coord_mask = wined3d_mask_from_size(coord_size) as ::core::ffi::c_uint;
    (*sample_function).deriv_mask = wined3d_mask_from_size(deriv_size) as ::core::ffi::c_uint;
    (*sample_function).output_single_component =
        (shadow != 0 && needs_legacy_glsl_syntax(gl_info) == 0) as ::core::ffi::c_int as BOOL;
}

unsafe extern "C" fn shader_glsl_release_sample_function(
    ctx: *const wined3d_shader_context,
    sample_function: *mut glsl_sample_function,
) {
    let priv_0: *const shader_glsl_ctx_priv = (*ctx).backend_data as *const shader_glsl_ctx_priv;
    string_buffer_release((*priv_0).string_buffers, (*sample_function).name);
}

unsafe extern "C" fn shader_glsl_append_fixup_arg(
    mut arguments: *mut ::core::ffi::c_char,
    mut reg_name: *const ::core::ffi::c_char,
    mut sign_fixup: BOOL,
    mut channel_source: fixup_channel_source,
) {
    match channel_source as ::core::ffi::c_uint {
        CHANNEL_SOURCE_ZERO => {
            strcat(
                arguments,
                b"0.0\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        CHANNEL_SOURCE_ONE => {
            strcat(
                arguments,
                b"1.0\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        CHANNEL_SOURCE_X => {
            strcat(arguments, reg_name);
            strcat(
                arguments,
                b".x\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        CHANNEL_SOURCE_Y => {
            strcat(arguments, reg_name);
            strcat(
                arguments,
                b".y\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        CHANNEL_SOURCE_Z => {
            strcat(arguments, reg_name);
            strcat(
                arguments,
                b".z\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        CHANNEL_SOURCE_W => {
            strcat(arguments, reg_name);
            strcat(
                arguments,
                b".w\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _ => {
            FIXME!("Unhandled channel source %#x\n", channel_source);
            strcat(
                arguments,
                b"undefined\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }

    if sign_fixup != 0 {
        strcat(
            arguments,
            b" * 2.0 - 1.0\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_color_correction_ext(
    buffer: *mut wined3d_string_buffer,
    reg_name: *const ::core::ffi::c_char,
    mut mask: DWORD,
    fixup: color_fixup_desc,
) {
    let mut mask_size: ::core::ffi::c_uint = 0;
    let mut remaining: ::core::ffi::c_uint = 0;
    let mut fixup_mask: DWORD = 0;
    let mut arguments: [::core::ffi::c_char; 256] = [0; 256];
    let mut mask_str: [::core::ffi::c_char; 6] = [0; 6];

    if fixup.x_sign_fixup() as ::core::ffi::c_int != 0
        || fixup.x_source() as ::core::ffi::c_int != CHANNEL_SOURCE_X as ::core::ffi::c_int
    {
        fixup_mask |= WINED3DSP_WRITEMASK_0;
    }
    if fixup.y_sign_fixup() as ::core::ffi::c_int != 0
        || fixup.y_source() as ::core::ffi::c_int != CHANNEL_SOURCE_Y as ::core::ffi::c_int
    {
        fixup_mask |= WINED3DSP_WRITEMASK_1;
    }
    if fixup.z_sign_fixup() as ::core::ffi::c_int != 0
        || fixup.z_source() as ::core::ffi::c_int != CHANNEL_SOURCE_Z as ::core::ffi::c_int
    {
        fixup_mask |= WINED3DSP_WRITEMASK_2;
    }
    if fixup.w_sign_fixup() as ::core::ffi::c_int != 0
        || fixup.w_source() as ::core::ffi::c_int != CHANNEL_SOURCE_W as ::core::ffi::c_int
    {
        fixup_mask |= WINED3DSP_WRITEMASK_3;
    }
    mask &= fixup_mask;
    if mask == 0 {
        return;
    }

    if is_complex_fixup(fixup) != 0 {
        let complex_fixup: complex_fixup = get_complex_fixup(fixup);
        FIXME!("Complex fixup (%#x) not supported\n", complex_fixup as ::core::ffi::c_uint);
        return;
    }

    shader_glsl_write_mask_to_str(
        mask,
        core::ptr::addr_of_mut!(mask_str) as *mut ::core::ffi::c_char,
    );
    mask_size = shader_glsl_get_write_mask_size(mask);

    arguments[0] = 0;
    remaining = mask_size;
    if mask as ::core::ffi::c_uint & WINED3DSP_WRITEMASK_0 != 0 {
        shader_glsl_append_fixup_arg(
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
            reg_name,
            fixup.x_sign_fixup() as BOOL,
            fixup.x_source() as fixup_channel_source,
        );
        remaining = remaining.wrapping_sub(1);
        if remaining != 0 {
            strcat(
                core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
    if mask as ::core::ffi::c_uint & WINED3DSP_WRITEMASK_1 != 0 {
        shader_glsl_append_fixup_arg(
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
            reg_name,
            fixup.y_sign_fixup() as BOOL,
            fixup.y_source() as fixup_channel_source,
        );
        remaining = remaining.wrapping_sub(1);
        if remaining != 0 {
            strcat(
                core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
    if mask as ::core::ffi::c_uint & WINED3DSP_WRITEMASK_2 != 0 {
        shader_glsl_append_fixup_arg(
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
            reg_name,
            fixup.z_sign_fixup() as BOOL,
            fixup.z_source() as fixup_channel_source,
        );
        remaining = remaining.wrapping_sub(1);
        if remaining != 0 {
            strcat(
                core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
    if mask as ::core::ffi::c_uint & WINED3DSP_WRITEMASK_3 != 0 {
        shader_glsl_append_fixup_arg(
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
            reg_name,
            fixup.w_sign_fixup() as BOOL,
            fixup.w_source() as fixup_channel_source,
        );
        remaining = remaining.wrapping_sub(1);
        if remaining != 0 {
            strcat(
                core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }

    if mask_size > 1 as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"%s%s = vec%u(%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            reg_name,
            core::ptr::addr_of_mut!(mask_str) as *mut ::core::ffi::c_char,
            mask_size,
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"%s%s = %s;\n\0".as_ptr() as *const ::core::ffi::c_char,
            reg_name,
            core::ptr::addr_of_mut!(mask_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(arguments) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_color_correction(ins: *const wined3d_shader_instruction, fixup: color_fixup_desc) {
    let priv_0: *mut shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let mut reg_name: *mut wined3d_string_buffer = core::ptr::null_mut();
    reg_name = string_buffer_get((*priv_0).string_buffers);
    shader_glsl_get_register_name(
        core::ptr::addr_of!((*(*ins).dst.offset(0 as isize)).reg),
        (*(*ins).dst.offset(0 as isize)).reg.data_type,
        reg_name,
        core::ptr::null_mut::<BOOL>(),
        (*ins).ctx,
    );
    shader_glsl_color_correction_ext(
        (*(*ins).ctx).buffer,
        (*reg_name).buffer,
        (*(*ins).dst.offset(0 as isize)).write_mask as DWORD,
        fixup,
    );
    string_buffer_release((*priv_0).string_buffers, reg_name);
}

// C `...` entry: rust_varargs_shim.c's `shader_glsl_gen_sample_code` wraps a va_list and
// calls this (stable Rust cannot define a C-variadic function).
#[no_mangle]
pub unsafe extern "C" fn shader_glsl_gen_sample_code_v(
    ins: *const wined3d_shader_instruction,
    sampler_bind_idx: core::ffi::c_uint,
    sample_function: *const glsl_sample_function,
    swizzle: DWORD,
    dx: *const core::ffi::c_char,
    dy: *const core::ffi::c_char,
    bias: *const core::ffi::c_char,
    offset: *const wined3d_shader_texel_offset,
    coord_reg_fmt: *const core::ffi::c_char,
    ap_list: *mut core::ffi::c_void,
) {
    let version: *const wined3d_shader_version = &raw const (*(*(*ins).ctx).reg_maps).shader_version;
    let mut dst_swizzle: [core::ffi::c_char; 6] = [0; 6];
    let mut fixup: color_fixup_desc;
    let mut ret: core::ffi::c_int = 0;

    shader_glsl_swizzle_to_str(
        swizzle,
        (FALSE) as BOOL,
        (*(*ins).dst.offset(0 as isize)).write_mask as DWORD,
        dst_swizzle.as_mut_ptr(),
    );

    if (*version).type_ as core::ffi::c_uint == WINED3D_SHADER_TYPE_PIXEL as core::ffi::c_uint
        && ((*version).major as core::ffi::c_int) < 4
    {
        let priv_: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
        fixup = (*(*priv_).cur_ps_args).color_fixup[sampler_bind_idx as usize];
    } else {
        fixup = COLOR_FIXUP_IDENTITY;
    }

    shader_glsl_append_dst_ext(
        (*(*ins).ctx).buffer,
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        0,
        (*sample_function).data_type,
    );

    if (*sample_function).output_single_component != 0 {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"vec4(\0" as *const u8 as *const core::ffi::c_char,
        );
    }

    shader_addline(
        (*(*ins).ctx).buffer,
        b"%s(%s_sampler%u, \0" as *const u8 as *const core::ffi::c_char,
        (*(*sample_function).name).buffer,
        shader_glsl_get_prefix((*version).type_),
        sampler_bind_idx,
    );

    loop {
        // va_start each attempt: a fresh copy of the caller's list, as the C re-starts it.
        let args: va_list = *(ap_list as *mut va_list);
        ret = shader_vaddline((*(*ins).ctx).buffer, coord_reg_fmt, args);
        if ret == 0 {
            break;
        }
        if string_buffer_resize((*(*ins).ctx).buffer, ret) == 0 {
            break;
        }
    }

    if !dx.is_null() && !dy.is_null() {
        shader_addline(
            (*(*ins).ctx).buffer,
            b", %s, %s\0" as *const u8 as *const core::ffi::c_char,
            dx,
            dy,
        );
    } else if !bias.is_null() {
        shader_addline(
            (*(*ins).ctx).buffer,
            b", %s\0" as *const u8 as *const core::ffi::c_char,
            bias,
        );
    }

    assert!((*sample_function).offset_size == 0 || !offset.is_null());
    if (*sample_function).offset_size != 0 {
        let mut offset_immdata: [core::ffi::c_int; 4] = [0; 4];
        let offset_vals: [core::ffi::c_int; 3] = [
            (*offset).u as core::ffi::c_int,
            (*offset).v as core::ffi::c_int,
            (*offset).w as core::ffi::c_int,
        ];
        offset_immdata[..3].copy_from_slice(&offset_vals);
        shader_addline(
            (*(*ins).ctx).buffer,
            b", \0" as *const u8 as *const core::ffi::c_char,
        );
        shader_glsl_append_imm_ivec(
            (*(*ins).ctx).buffer,
            offset_immdata.as_mut_ptr(),
            (*sample_function).offset_size,
        );
    }

    shader_addline(
        (*(*ins).ctx).buffer,
        b")\0" as *const u8 as *const core::ffi::c_char,
    );

    if (*sample_function).output_single_component != 0 {
        shader_addline(
            (*(*ins).ctx).buffer,
            b")\0" as *const u8 as *const core::ffi::c_char,
        );
    }

    shader_addline(
        (*(*ins).ctx).buffer,
        b"%s);\n\0" as *const u8 as *const core::ffi::c_char,
        dst_swizzle.as_ptr(),
    );

    if is_identity_fixup(fixup) == 0 {
        shader_glsl_color_correction(ins, fixup);
    }
}



unsafe extern "C" fn shader_glsl_fixup_position(buffer: *mut wined3d_string_buffer, use_viewport_index: BOOL) {
    if use_viewport_index != 0 {
        shader_addline(
            buffer,
            b"gl_Position.y = gl_Position.y * pos_fixup[gl_ViewportIndex].y;\n\0".as_ptr() as *const i8,
        );
        shader_addline(
            buffer,
            b"gl_Position.xy += pos_fixup[gl_ViewportIndex].zw * gl_Position.ww;\n\0".as_ptr() as *const i8,
        );
    } else {
        shader_addline(
            buffer,
            b"gl_Position.y = gl_Position.y * pos_fixup.y;\n\0".as_ptr() as *const i8,
        );
        shader_addline(
            buffer,
            b"gl_Position.xy += pos_fixup.zw * gl_Position.ww;\n\0".as_ptr() as *const i8,
        );
    }
    shader_addline(
        buffer,
        b"gl_Position.z = gl_Position.z * 2.0 - gl_Position.w;\n\0".as_ptr() as *const i8,
    );
}

unsafe extern "C" fn shader_glsl_binop(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut write_mask: DWORD = 0;
    let mut op: *const i8 = core::ptr::null();

    /* Determine the GLSL operator to use based on the opcode */
    match (*ins).handler_idx as u32 {
        WINED3DSIH_ADD => {
            op = b"+\0".as_ptr() as *const i8;
        }
        WINED3DSIH_AND => {
            op = b"&\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DIV => {
            op = b"/\0".as_ptr() as *const i8;
        }
        WINED3DSIH_IADD => {
            op = b"+\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ISHL => {
            op = b"<<\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ISHR => {
            op = b">>\0".as_ptr() as *const i8;
        }
        WINED3DSIH_MUL => {
            op = b"*\0".as_ptr() as *const i8;
        }
        WINED3DSIH_OR => {
            op = b"|\0".as_ptr() as *const i8;
        }
        WINED3DSIH_SUB => {
            op = b"-\0".as_ptr() as *const i8;
        }
        WINED3DSIH_USHR => {
            op = b">>\0".as_ptr() as *const i8;
        }
        WINED3DSIH_XOR => {
            op = b"^\0".as_ptr() as *const i8;
        }
        _ => {
            op = b"<unhandled operator>\0".as_ptr() as *const i8;
            FIXME!(
                "Opcode %s not yet handled in GLSL.\n",
                debug_d3dshaderinstructionhandler((*ins).handler_idx)
            );
        }
    }

    write_mask = shader_glsl_append_dst(buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_addline(
        buffer,
        b"%s %s %s);\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
        op,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_relop(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mask_size: ::core::ffi::c_uint;
    let write_mask: DWORD;
    let mut op: *const ::core::ffi::c_char = core::ptr::null();

    write_mask = shader_glsl_append_dst(buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );

    if mask_size > 1 as ::core::ffi::c_uint {
        let h = (*ins).handler_idx as ::core::ffi::c_uint;
        if h == WINED3DSIH_EQ || h == WINED3DSIH_IEQ {
            op = b"equal\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_GE
            || h == WINED3DSIH_IGE
            || h == WINED3DSIH_UGE
        {
            op = b"greaterThanEqual\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_LT
            || h == WINED3DSIH_ILT
            || h == WINED3DSIH_ULT
        {
            op = b"lessThan\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_NE || h == WINED3DSIH_INE {
            op = b"notEqual\0".as_ptr() as *const ::core::ffi::c_char;
        } else {
            op = b"<unhandled operator>\0".as_ptr() as *const ::core::ffi::c_char;
            ERR!("Unhandled opcode %#x.\n", (*ins).handler_idx);
        }

        shader_addline(
            buffer,
            b"uvec%u(%s(%s, %s)) * 0xffffffffu);\n\0".as_ptr() as *const ::core::ffi::c_char,
            mask_size,
            op,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        let h = (*ins).handler_idx as ::core::ffi::c_uint;
        if h == WINED3DSIH_EQ || h == WINED3DSIH_IEQ {
            op = b"==\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_GE
            || h == WINED3DSIH_IGE
            || h == WINED3DSIH_UGE
        {
            op = b">=\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_LT
            || h == WINED3DSIH_ILT
            || h == WINED3DSIH_ULT
        {
            op = b"<\0".as_ptr() as *const ::core::ffi::c_char;
        } else if h == WINED3DSIH_NE || h == WINED3DSIH_INE {
            op = b"!=\0".as_ptr() as *const ::core::ffi::c_char;
        } else {
            op = b"<unhandled operator>\0".as_ptr() as *const ::core::ffi::c_char;
            ERR!("Unhandled opcode %#x.\n", (*ins).handler_idx);
        }

        shader_addline(
            buffer,
            b"%s %s %s ? 0xffffffffu : 0u);\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            op,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_unary_op(ins: *const wined3d_shader_instruction) {
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;
    let mut op: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    match (*ins).handler_idx as u32 {
        WINED3DSIH_INEG => {
            op = b"-\0".as_ptr() as *const ::core::ffi::c_char;
        }
        WINED3DSIH_NOT => {
            op = b"~\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            op = b"<unhandled operator>\0".as_ptr() as *const ::core::ffi::c_char;
            ERR!(
                "Unhandled opcode %s.\n",
                debug_d3dshaderinstructionhandler((*ins).handler_idx)
            );
        }
    }
    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"%s%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        op,
        core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_mul_extended(ins: *const wined3d_shader_instruction) {
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut write_mask: DWORD = 0;

    /* If we have ARB_gpu_shader5, we can use imulExtended() / umulExtended().
     * If not, we can emulate it. */
    if (*(*ins).dst.offset(0 as isize)).reg.type_
        as ::core::ffi::c_uint
        != WINED3DSPR_NULL as ::core::ffi::c_uint
    {
        FIXME!("64-bit integer multiplies not implemented.\n");
    }

    if (*(*ins).dst.offset(1 as isize)).reg.type_
        as ::core::ffi::c_uint
        != WINED3DSPR_NULL as ::core::ffi::c_uint
    {
        write_mask = shader_glsl_append_dst_ext(
            buffer,
            ins,
            (*ins).dst.offset(1 as isize) as *const wined3d_shader_dst_param,
            1 as ::core::ffi::c_uint,
            (*(*ins).dst.offset(1 as isize)).reg.data_type,
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src0_param),
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src1_param),
        );

        shader_addline(
            (*(*ins).ctx).buffer,
            b"%s * %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_udiv(ins: *const wined3d_shader_instruction) {
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut write_mask: DWORD = 0;

    if (*(*ins).dst.offset(0 as isize)).reg.type_ as u32
        != WINED3DSPR_NULL as u32
    {
        if (*(*ins).dst.offset(1 as isize)).reg.type_ as u32
            != WINED3DSPR_NULL as u32
        {
            let mut dst_mask: [core::ffi::c_char; 6] =
                [0; 6];

            write_mask = shader_glsl_get_write_mask(
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                core::ptr::addr_of_mut!(dst_mask) as *mut core::ffi::c_char,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src1_param),
            );
            shader_addline(
                buffer,
                b"tmp0%s = uintBitsToFloat(%s / %s);\n\0" as *const u8 as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_mask) as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
            );

            write_mask = shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(1 as isize) as *const wined3d_shader_dst_param,
                1 as u32,
                (*(*ins).dst.offset(1 as isize)).reg.data_type,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src1_param),
            );
            shader_addline(
                buffer,
                b"%s %% %s);\n\0" as *const u8 as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
            );

            shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                0 as u32,
                WINED3D_DATA_FLOAT,
            );
            shader_addline(
                buffer,
                b"tmp0%s);\n\0" as *const u8 as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_mask) as *mut core::ffi::c_char,
            );
        } else {
            write_mask = shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                0 as u32,
                (*(*ins).dst.offset(0 as isize)).reg.data_type,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src1_param),
            );
            shader_addline(
                buffer,
                b"%s / %s);\n\0" as *const u8 as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
            );
        }
    } else if (*(*ins).dst.offset(1 as isize)).reg.type_ as u32
        != WINED3DSPR_NULL as u32
    {
        write_mask = shader_glsl_append_dst_ext(
            buffer,
            ins,
            (*ins).dst.offset(1 as isize) as *const wined3d_shader_dst_param,
            1 as u32,
            (*(*ins).dst.offset(1 as isize)).reg.data_type,
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src0_param),
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src1_param),
        );
        shader_addline(
            buffer,
            b"%s %% %s);\n\0" as *const u8 as *const core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_mov(ins: *const wined3d_shader_instruction) {
    let priv_: *const shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let gl_info: *const wined3d_gl_info = (*priv_).gl_info;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;

    write_mask = shader_glsl_append_dst(buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    /* In vs_1_1 WINED3DSIO_MOV can write to the address register. In later
     * shader versions WINED3DSIO_MOVA is used for this. */
    if (*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int
        && (*(*(*ins).ctx).reg_maps).shader_version.type_ as ::core::ffi::c_uint
            == WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_uint
        && (*(*ins).dst.offset(0 as isize))
            .reg
            .type_ as ::core::ffi::c_uint
            == WINED3DSPR_ADDR as ::core::ffi::c_uint
    {
        /* This is a simple floor() */
        let mask_size: ::core::ffi::c_uint = shader_glsl_get_write_mask_size(write_mask);
        if mask_size > 1 as ::core::ffi::c_uint {
            shader_addline(
                buffer,
                b"ivec%d(floor(%s)));\n\0" as *const u8 as *const ::core::ffi::c_char,
                mask_size,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"int(floor(%s)));\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            );
        }
    } else if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_MOVA as ::core::ffi::c_uint
    {
        let mask_size: ::core::ffi::c_uint = shader_glsl_get_write_mask_size(write_mask);

        if shader_glsl_get_version(gl_info) >= 130 as ::core::ffi::c_uint
            || (*gl_info).supported[EXT_GPU_SHADER4 as usize] != 0
        {
            if mask_size > 1 as ::core::ffi::c_uint {
                shader_addline(
                    buffer,
                    b"ivec%d(round(%s)));\n\0" as *const u8 as *const ::core::ffi::c_char,
                    mask_size,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            } else {
                shader_addline(
                    buffer,
                    b"int(round(%s)));\n\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
        } else {
            if mask_size > 1 as ::core::ffi::c_uint {
                shader_addline(
                    buffer,
                    b"ivec%d(floor(abs(%s) + vec%d(0.5)) * sign(%s)));\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    mask_size,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                    mask_size,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            } else {
                shader_addline(
                    buffer,
                    b"int(floor(abs(%s) + 0.5) * sign(%s)));\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
        }
    } else {
        shader_addline(
            buffer,
            b"%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn shader_glsl_dot(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut dst_write_mask: DWORD;
    let mut src_write_mask: DWORD;
    let mut dst_size: ::core::ffi::c_uint;

    dst_write_mask = shader_glsl_append_dst(buffer, ins);
    dst_size = shader_glsl_get_write_mask_size(dst_write_mask);

    /* dp4 works on vec4, dp3 on vec3, etc. */
    if (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_DP4 as ::core::ffi::c_uint {
        src_write_mask = WINED3DSP_WRITEMASK_ALL as DWORD;
    } else if (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_DP3 as ::core::ffi::c_uint {
        src_write_mask = (WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2) as DWORD;
    } else {
        src_write_mask = (WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1) as DWORD;
    }

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        src_write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );

    if dst_size > 1 as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"vec%d(dot(%s, %s)));\n\0".as_ptr() as *const ::core::ffi::c_char,
            dst_size,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"dot(%s, %s));\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_cross(ins: *const wined3d_shader_instruction) {
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut dst_mask: [core::ffi::c_char; 6] = [0; 6];

    shader_glsl_get_write_mask(
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        core::ptr::addr_of_mut!(dst_mask) as *mut core::ffi::c_char,
    );
    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"cross(%s, %s)%s);\n\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_mask) as *mut core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_cut(ins: *const wined3d_shader_instruction) {
    let mut stream: u32 = if (*ins).handler_idx == WINED3DSIH_CUT {
        0
    } else {
        (*(*ins).src.add(0 as usize))
            .reg
            .idx[0 as usize]
            .offset
    };

    if stream == 0 {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"EndPrimitive();\n\0".as_ptr() as *const i8,
        );
    } else {
        FIXME!("Unhandled primitive stream %u.\n", stream);
    }
}

unsafe extern "C" fn shader_glsl_pow(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dst_write_mask: DWORD = 0;
    let mut dst_size: ::core::ffi::c_uint = 0;

    dst_write_mask = shader_glsl_append_dst(buffer, ins);
    dst_size = shader_glsl_get_write_mask_size(dst_write_mask);

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src1_param),
    );

    if dst_size > 1 as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"vec%u(%s == 0.0 ? 1.0 : pow(abs(%s), %s)));\n\0".as_ptr() as *const ::core::ffi::c_char,
            dst_size,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"%s == 0.0 ? 1.0 : pow(abs(%s), %s));\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_map2gl(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src_param: glsl_src_param = glsl_src_param { param_str: [0; 200] };
    let mut instruction: *const i8 = core::ptr::null();
    let mut write_mask: u32;
    let mut i: u32;

    match (*ins).handler_idx as u32 {
        WINED3DSIH_ABS => {
            instruction = b"abs\0".as_ptr() as *const i8;
        }
        WINED3DSIH_BFREV => {
            instruction = b"bitfieldReverse\0".as_ptr() as *const i8;
        }
        WINED3DSIH_COUNTBITS => {
            instruction = b"bitCount\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSX => {
            instruction = b"dFdx\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSX_COARSE => {
            instruction = b"dFdxCoarse\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSX_FINE => {
            instruction = b"dFdxFine\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSY => {
            instruction = b"dFdy\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSY_COARSE => {
            instruction = b"dFdyCoarse\0".as_ptr() as *const i8;
        }
        WINED3DSIH_DSY_FINE => {
            instruction = b"dFdyFine\0".as_ptr() as *const i8;
        }
        WINED3DSIH_FIRSTBIT_HI => {
            instruction = b"findMSB\0".as_ptr() as *const i8;
        }
        WINED3DSIH_FIRSTBIT_LO => {
            instruction = b"findLSB\0".as_ptr() as *const i8;
        }
        WINED3DSIH_FIRSTBIT_SHI => {
            instruction = b"findMSB\0".as_ptr() as *const i8;
        }
        WINED3DSIH_FRC => {
            instruction = b"fract\0".as_ptr() as *const i8;
        }
        WINED3DSIH_IMAX => {
            instruction = b"max\0".as_ptr() as *const i8;
        }
        WINED3DSIH_IMIN => {
            instruction = b"min\0".as_ptr() as *const i8;
        }
        WINED3DSIH_MAX => {
            instruction = b"max\0".as_ptr() as *const i8;
        }
        WINED3DSIH_MIN => {
            instruction = b"min\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ROUND_NE => {
            instruction = b"roundEven\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ROUND_NI => {
            instruction = b"floor\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ROUND_PI => {
            instruction = b"ceil\0".as_ptr() as *const i8;
        }
        WINED3DSIH_ROUND_Z => {
            instruction = b"trunc\0".as_ptr() as *const i8;
        }
        WINED3DSIH_SQRT => {
            instruction = b"sqrt\0".as_ptr() as *const i8;
        }
        WINED3DSIH_UMAX => {
            instruction = b"max\0".as_ptr() as *const i8;
        }
        WINED3DSIH_UMIN => {
            instruction = b"min\0".as_ptr() as *const i8;
        }
        _ => {
            instruction = b"\0".as_ptr() as *const i8;
            ERR!(
                b"Opcode %s not yet handled in GLSL.\n\0".as_ptr() as *const i8,
                debug_d3dshaderinstructionhandler((*ins).handler_idx)
            );
        }
    }

    write_mask = shader_glsl_append_dst(buffer, ins);

    /* In D3D bits are numbered from the most significant bit. */
    if (*ins).handler_idx as u32 == WINED3DSIH_FIRSTBIT_HI
        || (*ins).handler_idx as u32 == WINED3DSIH_FIRSTBIT_SHI
    {
        shader_addline(buffer, b"31 - \0".as_ptr() as *const i8);
    }
    shader_addline(buffer, b"%s(\0".as_ptr() as *const i8, instruction);

    if (*ins).src_count != 0 {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.add(0 as usize),
            write_mask,
            core::ptr::addr_of_mut!(src_param),
        );
        shader_addline(
            buffer,
            b"%s\0".as_ptr() as *const i8,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut i8,
        );
        i = 1;
        while i < (*ins).src_count {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.add(i as usize),
                write_mask,
                core::ptr::addr_of_mut!(src_param),
            );
            shader_addline(
                buffer,
                b", %s\0".as_ptr() as *const i8,
                core::ptr::addr_of_mut!(src_param.param_str) as *mut i8,
            );
            i = i.wrapping_add(1);
        }
    }

    shader_addline(buffer, b"));\n\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_float16(ins: *const wined3d_shader_instruction) {
    let mut dst: wined3d_shader_dst_param = core::mem::zeroed();
    let mut src: glsl_src_param = core::mem::zeroed();
    let mut write_mask: DWORD = 0;
    let mut fmt: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    fmt = if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_F16TOF32 as ::core::ffi::c_uint
    {
        b"unpackHalf2x16(%s).x);\n\0".as_ptr() as *const ::core::ffi::c_char
    } else {
        b"packHalf2x16(vec2(%s, 0.0)));\n\0".as_ptr() as *const ::core::ffi::c_char
    };
    dst = *(*ins).dst.offset(0 as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        dst.write_mask = (*(*ins).dst.offset(0 as isize)).write_mask
            & ((WINED3DSP_WRITEMASK_0 as uint32_t) << i);
        write_mask = shader_glsl_append_dst_ext(
            (*(*ins).ctx).buffer,
            ins,
            &raw mut dst,
            0 as ::core::ffi::c_uint,
            dst.reg.data_type,
        );
        if !(write_mask == 0) {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                &raw mut src,
            );
            shader_addline(
                (*(*ins).ctx).buffer,
                fmt,
                &raw mut src.param_str as *mut ::core::ffi::c_char,
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_bitwise_op(ins: *const wined3d_shader_instruction) {
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut dst: wined3d_shader_dst_param = *(*ins).dst.offset(0 as isize);
    let mut src: [glsl_src_param; 4] = core::mem::zeroed();
    let mut instruction: *const ::core::ffi::c_char = core::ptr::null();
    let mut tmp_dst: BOOL = (FALSE as i32);
    let mut mask_char: [::core::ffi::c_char; 6] = [0; 6];
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut write_mask: DWORD = 0;

    match (*ins).handler_idx as ::core::ffi::c_uint {
        WINED3DSIH_BFI => {
            instruction = b"bitfieldInsert\0".as_ptr() as *const ::core::ffi::c_char;
        }
        WINED3DSIH_IBFE => {
            instruction = b"bitfieldExtract\0".as_ptr() as *const ::core::ffi::c_char;
        }
        WINED3DSIH_UBFE => {
            instruction = b"bitfieldExtract\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            ERR!("Unhandled opcode %#x.\n", (*ins).handler_idx);
            return;
        }
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*ins).src_count {
        if (*(*ins).dst.offset(0 as isize))
            .reg
            .idx[0 as usize]
            .offset
            == (*(*ins).src.offset(i as isize))
                .reg
                .idx[0 as usize]
                .offset
            && (*(*ins).dst.offset(0 as isize))
                .reg
                .type_ as ::core::ffi::c_uint
                == (*(*ins).src.offset(i as isize)).reg.type_ as ::core::ffi::c_uint
        {
            tmp_dst = (TRUE as i32);
        }
        i = i.wrapping_add(1);
    }

    dst = *(*ins).dst.offset(0 as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        'body: {
            dst.write_mask = (*(*ins).dst.offset(0 as isize)).write_mask
                & ((WINED3DSP_WRITEMASK_0 as DWORD) << i);

            let mut is_tmp: bool = false;
            if tmp_dst != 0 {
                write_mask = shader_glsl_get_write_mask(
                    &raw mut dst,
                    mask_char.as_mut_ptr(),
                );
                is_tmp = write_mask != 0;
            }
            if is_tmp {
                shader_addline(
                    buffer,
                    b"tmp0%s = %sBitsToFloat(\0".as_ptr() as *const ::core::ffi::c_char,
                    mask_char.as_mut_ptr(),
                    if dst.reg.data_type as ::core::ffi::c_uint
                        == WINED3D_DATA_INT as ::core::ffi::c_uint
                    {
                        b"int\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"uint\0".as_ptr() as *const ::core::ffi::c_char
                    },
                );
            } else {
                write_mask = shader_glsl_append_dst_ext(
                    buffer,
                    ins,
                    &raw mut dst,
                    0 as ::core::ffi::c_uint,
                    dst.reg.data_type,
                );
                if write_mask == 0 {
                    break 'body;
                }
            }

            j = 0 as ::core::ffi::c_uint;
            while j < (*ins).src_count {
                shader_glsl_add_src_param(
                    ins,
                    (*ins).src.offset(j as isize) as *const wined3d_shader_src_param,
                    write_mask,
                    (&raw mut src as *mut glsl_src_param).offset(j as isize) as *mut glsl_src_param,
                );
                j = j.wrapping_add(1);
            }
            shader_addline(
                buffer,
                b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
                instruction,
            );
            j = 0 as ::core::ffi::c_uint;
            while j < (*ins).src_count.wrapping_sub(2 as ::core::ffi::c_uint) {
                shader_addline(
                    buffer,
                    b"%s, \0".as_ptr() as *const ::core::ffi::c_char,
                    &raw mut (*(&raw mut src as *mut glsl_src_param).offset(
                        (*ins)
                            .src_count
                            .wrapping_sub(j)
                            .wrapping_sub(1 as ::core::ffi::c_uint)
                            as isize,
                    ))
                    .param_str as *mut ::core::ffi::c_char,
                );
                j = j.wrapping_add(1);
            }
            shader_addline(
                buffer,
                b"%s & 0x1f, %s & 0x1f));\n\0".as_ptr() as *const ::core::ffi::c_char,
                &raw mut (*(&raw mut src as *mut glsl_src_param)
                    .offset(1 as isize))
                .param_str as *mut ::core::ffi::c_char,
                &raw mut (*(&raw mut src as *mut glsl_src_param)
                    .offset(0 as isize))
                .param_str as *mut ::core::ffi::c_char,
            );
        }
        i = i.wrapping_add(1);
    }

    if tmp_dst != 0 {
        shader_glsl_append_dst_ext(
            buffer,
            ins,
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            0 as ::core::ffi::c_uint,
            WINED3D_DATA_FLOAT,
        );
        shader_glsl_get_write_mask(
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            mask_char.as_mut_ptr(),
        );
        shader_addline(
            buffer,
            b"tmp0%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            mask_char.as_mut_ptr(),
        );
    }
}

unsafe extern "C" fn shader_glsl_nop(ins: *const wined3d_shader_instruction) {}

unsafe extern "C" fn shader_glsl_nrm(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut mask_size: ::core::ffi::c_uint = 0;
    let mut write_mask: DWORD = 0;
    let mut dst_mask: [::core::ffi::c_char; 6] = [0; 6];
    write_mask = shader_glsl_get_write_mask((*ins).dst, dst_mask.as_mut_ptr());
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src_param),
    );
    if mask_size > 3 as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"tmp0.x = dot(vec3(%s), vec3(%s));\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"tmp0.x = dot(%s, %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
    shader_glsl_append_dst(buffer, ins);
    shader_addline(
        buffer,
        b"tmp0.x == 0.0 ? %s : (%s * inversesqrt(tmp0.x)));\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_scalar_op(ins: *const wined3d_shader_instruction) {
    let shader_version: DWORD = WINED3D_SHADER_VERSION!(
        (*(*(*ins).ctx).reg_maps).shader_version.major as u32,
        (*(*(*ins).ctx).reg_maps).shader_version.minor as u32,
    );
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut prefix: *const core::ffi::c_char = core::ptr::null();
    let mut suffix: *const core::ffi::c_char = core::ptr::null();
    let dst_size: core::ffi::c_uint;
    let mut dst_write_mask: DWORD;

    dst_write_mask = shader_glsl_append_dst(buffer, ins);
    dst_size = shader_glsl_get_write_mask_size(dst_write_mask);

    if shader_version < WINED3D_SHADER_VERSION!(4, 0) {
        dst_write_mask = WINED3DSP_WRITEMASK_3;
    }

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        dst_write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    match (*ins).handler_idx as core::ffi::c_uint {
        WINED3DSIH_EXP | WINED3DSIH_EXPP => {
            prefix = b"exp2(\0".as_ptr() as *const core::ffi::c_char;
            suffix = b")\0".as_ptr() as *const core::ffi::c_char;
        }
        WINED3DSIH_LOG | WINED3DSIH_LOGP => {
            prefix = b"log2(abs(\0".as_ptr() as *const core::ffi::c_char;
            suffix = b"))\0".as_ptr() as *const core::ffi::c_char;
        }
        WINED3DSIH_RCP => {
            prefix = b"1.0 / \0".as_ptr() as *const core::ffi::c_char;
            suffix = b"\0".as_ptr() as *const core::ffi::c_char;
        }
        WINED3DSIH_RSQ => {
            prefix = b"inversesqrt(abs(\0".as_ptr() as *const core::ffi::c_char;
            suffix = b"))\0".as_ptr() as *const core::ffi::c_char;
        }
        _ => {
            prefix = b"\0".as_ptr() as *const core::ffi::c_char;
            suffix = b"\0".as_ptr() as *const core::ffi::c_char;
            FIXME!("Unhandled instruction %#x.\n", (*ins).handler_idx as core::ffi::c_uint);
        }
    }

    if dst_size > 1
        && shader_version < WINED3D_SHADER_VERSION!(4, 0)
    {
        shader_addline(
            buffer,
            b"vec%u(%s%s%s));\n\0".as_ptr() as *const core::ffi::c_char,
            dst_size,
            prefix,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            suffix,
        );
    } else {
        shader_addline(
            buffer,
            b"%s%s%s);\n\0".as_ptr() as *const core::ffi::c_char,
            prefix,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            suffix,
        );
    }
}

unsafe extern "C" fn shader_glsl_expp(ins: *const wined3d_shader_instruction) {
    if ((*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int)
        < 2 as ::core::ffi::c_int
    {
        let mut src_param: glsl_src_param = glsl_src_param {
            param_str: [0; 200],
        };
        let mut dst_mask: [::core::ffi::c_char; 6] = [0; 6];
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_3 as DWORD,
            &raw mut src_param,
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0.x = exp2(floor(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut src_param.param_str as *mut ::core::ffi::c_char,
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0.y = %s - floor(%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut src_param.param_str as *mut ::core::ffi::c_char,
            &raw mut src_param.param_str as *mut ::core::ffi::c_char,
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0.z = exp2(%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut src_param.param_str as *mut ::core::ffi::c_char,
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0.w = 1.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
        shader_glsl_get_write_mask(
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            &raw mut dst_mask as *mut ::core::ffi::c_char,
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut dst_mask as *mut ::core::ffi::c_char,
        );
        return;
    }
    shader_glsl_scalar_op(ins);
}

unsafe extern "C" fn shader_glsl_cast(
    ins: *const wined3d_shader_instruction,
    vector_constructor: *const ::core::ffi::c_char,
    scalar_constructor: *const ::core::ffi::c_char,
) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut mask_size: ::core::ffi::c_uint = 0;
    let mut write_mask: DWORD = 0;
    write_mask = shader_glsl_append_dst(buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src_param),
    );
    if mask_size > 1 {
        shader_addline(
            buffer,
            b"%s%u(%s));\n\0".as_ptr() as *const ::core::ffi::c_char,
            vector_constructor,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"%s(%s));\n\0".as_ptr() as *const ::core::ffi::c_char,
            scalar_constructor,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_to_int(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut mask_size: ::core::ffi::c_uint = 0;
    let mut write_mask: DWORD = 0;
    write_mask = shader_glsl_append_dst(buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src_param),
    );
    if mask_size > 1 {
        shader_addline(
            buffer,
            b"mix(mix(ivec%u(max(%s, vec%u(-2147483648.0))), ivec%u(0x7fffffff), greaterThanEqual(%s, vec%u(2147483648.0))), ivec%u(0), isnan(%s)));\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            mask_size,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            mask_size,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"mix(mix(int(max(%s, -2147483648.0)), 0x7fffffff, %s >= 2147483648.0), 0, isnan(%s)));\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_to_uint(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mask_size: ::core::ffi::c_uint;
    let write_mask: DWORD;

    write_mask = shader_glsl_append_dst(buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as ::core::ffi::c_int as isize)
            as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src_param),
    );

    if mask_size > 1 as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"mix(uvec%u(max(%s, vec%u(0.0))), uvec%u(0xffffffffu), greaterThanEqual(%s, vec%u(4294967296.0))));\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            mask_size,
            mask_size,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            mask_size,
        );
    } else {
        shader_addline(
            buffer,
            b"mix(uint(max(%s, 0.0)), 0xffffffffu, %s >= 4294967296.0));\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src_param.param_str) as *mut ::core::ffi::c_char,
        );
    };
}

unsafe extern "C" fn shader_glsl_to_float(ins: *const wined3d_shader_instruction) {
    shader_glsl_cast(ins, b"vec\0".as_ptr() as *const i8, b"float\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_compare(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD;
    let mut mask_size: u32;

    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(1) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );

    if mask_size > 1 {
        let mut compare: *const i8 = core::ptr::null();

        match (*ins).handler_idx as u32 {
            WINED3DSIH_SLT => {
                compare = b"lessThan\0".as_ptr() as *const i8;
            }
            WINED3DSIH_SGE => {
                compare = b"greaterThanEqual\0".as_ptr() as *const i8;
            }
            _ => {
                compare = b"\0".as_ptr() as *const i8;
                FIXME!("Can't handle opcode %s.\n", debug_d3dshaderinstructionhandler((*ins).handler_idx));
            }
        }

        shader_addline(
            (*(*ins).ctx).buffer,
            b"vec%d(%s(%s, %s)));\n\0".as_ptr() as *const i8,
            mask_size,
            compare,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
        );
    } else {
        match (*ins).handler_idx as u32 {
            WINED3DSIH_SLT => {
                /* Step(src0, src1) is not suitable here because if src0 == src1 SLT is supposed,
                 * to return 0.0 but step returns 1.0 because step is not < x
                 * An alternative is a bvec compare padded with an unused second component.
                 * step(src1 * -1.0, src0 * -1.0) is not an option because it suffers from the same
                 * issue. Playing with not() is not possible either because not() does not accept
                 * a scalar.
                 */
                shader_addline(
                    (*(*ins).ctx).buffer,
                    b"(%s < %s) ? 1.0 : 0.0);\n\0".as_ptr() as *const i8,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
                    core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
                );
            }
            WINED3DSIH_SGE => {
                /* Here we can use the step() function and safe a conditional */
                shader_addline(
                    (*(*ins).ctx).buffer,
                    b"step(%s, %s));\n\0".as_ptr() as *const i8,
                    core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
                );
            }
            _ => {
                FIXME!("Can't handle opcode %s.\n", debug_d3dshaderinstructionhandler((*ins).handler_idx));
            }
        }
    }
}

unsafe extern "C" fn shader_glsl_swapc(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut dst: [wined3d_shader_dst_param; 2 as usize] = core::mem::zeroed();
    let mut src: [glsl_src_param; 3 as usize] = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut k: ::core::ffi::c_uint = 0;
    let mut mask_char: [::core::ffi::c_char; 6 as usize] = [0; 6 as usize];
    let mut write_mask: DWORD = 0;
    let mut tmp_dst: [BOOL; 2 as usize] = [0; 2 as usize];

    i = 0;
    while i < (*ins).dst_count {
        tmp_dst[i as usize] = (FALSE as i32);
        j = 0;
        while j < (*ins).src_count {
            if (*(*ins).dst.offset(i as isize)).reg.idx[0 as usize].offset
                == (*(*ins).src.offset(j as isize)).reg.idx[0 as usize].offset
                && (*(*ins).dst.offset(i as isize)).reg.type_ as ::core::ffi::c_uint
                    == (*(*ins).src.offset(j as isize)).reg.type_ as ::core::ffi::c_uint
            {
                tmp_dst[i as usize] = (TRUE as i32);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    dst[0 as usize] = *(*ins).dst.offset(0 as isize);
    dst[1 as usize] = *(*ins).dst.offset(1 as isize);
    i = 0;
    while i < 4 {
        j = 0;
        while (j as usize) < ARRAY_SIZE!(dst) as usize {
            dst[j as usize].write_mask = (*(*ins).dst.offset(j as isize)).write_mask
                & (WINED3DSP_WRITEMASK_0 as uint32_t) << i;

            let body: bool;
            if tmp_dst[j as usize] != 0 && {
                write_mask = shader_glsl_get_write_mask(
                    (&raw mut dst as *mut wined3d_shader_dst_param).offset(j as isize)
                        as *mut wined3d_shader_dst_param,
                    &raw mut mask_char as *mut ::core::ffi::c_char,
                );
                write_mask != 0
            } {
                shader_addline(
                    buffer,
                    b"tmp%u%s = (\0" as *const u8 as *const ::core::ffi::c_char,
                    j,
                    &raw mut mask_char as *mut ::core::ffi::c_char,
                );
                body = true;
            } else {
                write_mask = shader_glsl_append_dst_ext(
                    buffer,
                    ins,
                    (&raw mut dst as *mut wined3d_shader_dst_param).offset(j as isize)
                        as *mut wined3d_shader_dst_param,
                    j,
                    dst[j as usize].reg.data_type,
                );
                body = write_mask != 0;
            }

            if body {
                k = 0;
                while (k as usize) < ARRAY_SIZE!(src) as usize {
                    shader_glsl_add_src_param(
                        ins,
                        (*ins).src.offset(k as isize) as *const wined3d_shader_src_param,
                        write_mask,
                        (&raw mut src as *mut glsl_src_param).offset(k as isize)
                            as *mut glsl_src_param,
                    );
                    k = k.wrapping_add(1);
                }
                shader_addline(
                    buffer,
                    b"%sbool(%s) ? %s : %s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                    if j == 0 {
                        b"!\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(&raw mut src as *mut glsl_src_param)
                        .offset(0 as isize))
                    .param_str as *mut ::core::ffi::c_char,
                    &raw mut (*(&raw mut src as *mut glsl_src_param)
                        .offset(1 as isize))
                    .param_str as *mut ::core::ffi::c_char,
                    &raw mut (*(&raw mut src as *mut glsl_src_param)
                        .offset(2 as isize))
                    .param_str as *mut ::core::ffi::c_char,
                );
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(tmp_dst) as usize {
        if tmp_dst[i as usize] != 0 {
            shader_glsl_get_write_mask(
                (*ins).dst.offset(i as isize) as *const wined3d_shader_dst_param,
                &raw mut mask_char as *mut ::core::ffi::c_char,
            );
            shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(i as isize) as *const wined3d_shader_dst_param,
                i,
                (*(*ins).dst.offset(i as isize)).reg.data_type,
            );
            shader_addline(
                buffer,
                b"tmp%u%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                &raw mut mask_char as *mut ::core::ffi::c_char,
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_conditional_move(ins: *const wined3d_shader_instruction) {
    let mut condition_prefix: *const ::core::ffi::c_char = core::ptr::null();
    let mut condition_suffix: *const ::core::ffi::c_char = core::ptr::null();
    let mut dst: wined3d_shader_dst_param = core::mem::zeroed();
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut src2_param: glsl_src_param = core::mem::zeroed();
    let mut temp_destination: BOOL = (FALSE as i32);
    let mut cmp_channel: DWORD = 0;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut mask_char: [::core::ffi::c_char; 6] = [0; 6];
    let mut write_mask: DWORD;

    match (*ins).handler_idx as ::core::ffi::c_uint {
        WINED3DSIH_CMP => {
            condition_prefix = b"\0".as_ptr() as *const ::core::ffi::c_char;
            condition_suffix = b" >= 0.0\0".as_ptr() as *const ::core::ffi::c_char;
        }
        WINED3DSIH_CND => {
            condition_prefix = b"\0".as_ptr() as *const ::core::ffi::c_char;
            condition_suffix = b" > 0.5\0".as_ptr() as *const ::core::ffi::c_char;
        }
        WINED3DSIH_MOVC => {
            condition_prefix = b"bool(\0".as_ptr() as *const ::core::ffi::c_char;
            condition_suffix = b")\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            FIXME!("Unhandled instruction %#x.\n", (*ins).handler_idx as ::core::ffi::c_uint);
            condition_prefix = b"<unhandled prefix>\0".as_ptr() as *const ::core::ffi::c_char;
            condition_suffix = b"<unhandled suffix>\0".as_ptr() as *const ::core::ffi::c_char;
        }
    }

    if shader_is_scalar(&raw const (*(*ins).dst.add(0 as usize)).reg) != 0
        || shader_is_scalar(&raw const (*(*ins).src.add(0 as usize)).reg) != 0
    {
        write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
        shader_glsl_add_src_param(
            ins,
            (*ins).src.add(0 as usize) as *const wined3d_shader_src_param,
            write_mask,
            &raw mut src0_param,
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.add(1 as usize) as *const wined3d_shader_src_param,
            write_mask,
            &raw mut src1_param,
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.add(2 as usize) as *const wined3d_shader_src_param,
            write_mask,
            &raw mut src2_param,
        );

        shader_addline(
            (*(*ins).ctx).buffer,
            b"%s%s%s ? %s : %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            condition_prefix,
            &raw mut src0_param.param_str as *mut ::core::ffi::c_char,
            condition_suffix,
            &raw mut src1_param.param_str as *mut ::core::ffi::c_char,
            &raw mut src2_param.param_str as *mut ::core::ffi::c_char,
        );
        return;
    }

    dst = *(*ins).dst.add(0 as usize);

    /* Splitting the instruction up in multiple lines imposes a problem:
     * The first lines may overwrite source parameters of the following lines.
     * Deal with that by using a temporary destination register if needed. */
    if ((*(*ins).src.add(0 as usize)).reg.idx[0 as usize].offset
            == dst.reg.idx[0 as usize].offset
            && (*(*ins).src.add(0 as usize)).reg.type_ as ::core::ffi::c_uint
                == dst.reg.type_ as ::core::ffi::c_uint)
        || ((*(*ins).src.add(1 as usize)).reg.idx[0 as usize].offset
            == dst.reg.idx[0 as usize].offset
            && (*(*ins).src.add(1 as usize)).reg.type_ as ::core::ffi::c_uint
                == dst.reg.type_ as ::core::ffi::c_uint)
        || ((*(*ins).src.add(2 as usize)).reg.idx[0 as usize].offset
            == dst.reg.idx[0 as usize].offset
            && (*(*ins).src.add(2 as usize)).reg.type_ as ::core::ffi::c_uint
                == dst.reg.type_ as ::core::ffi::c_uint)
    {
        temp_destination = (TRUE as i32);
    }

    /* Cycle through all source0 channels. */
    i = 0;
    while i < 4 {
        'body: {
            write_mask = 0;
            /* Find the destination channels which use the current source0 channel. */
            j = 0;
            while j < 4 {
                if shader_glsl_swizzle_get_component((*(*ins).src.add(0 as usize)).swizzle, j) == i {
                    write_mask |= (WINED3DSP_WRITEMASK_0 as DWORD) << j;
                    cmp_channel = (WINED3DSP_WRITEMASK_0 as DWORD) << j;
                }
                j = j.wrapping_add(1);
            }
            dst.write_mask = (*(*ins).dst.add(0 as usize)).write_mask & write_mask;

            if temp_destination != 0 {
                write_mask = shader_glsl_get_write_mask(&raw mut dst, &raw mut mask_char as *mut ::core::ffi::c_char);
                if write_mask == 0 {
                    break 'body;
                }
                shader_addline(
                    (*(*ins).ctx).buffer,
                    b"tmp0%s = (\0".as_ptr() as *const ::core::ffi::c_char,
                    &raw mut mask_char as *mut ::core::ffi::c_char,
                );
            } else {
                write_mask = shader_glsl_append_dst_ext(
                    (*(*ins).ctx).buffer,
                    ins,
                    &raw mut dst,
                    0,
                    dst.reg.data_type,
                );
                if write_mask == 0 {
                    break 'body;
                }
            }

            shader_glsl_add_src_param(
                ins,
                (*ins).src.add(0 as usize) as *const wined3d_shader_src_param,
                cmp_channel,
                &raw mut src0_param,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.add(1 as usize) as *const wined3d_shader_src_param,
                write_mask,
                &raw mut src1_param,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.add(2 as usize) as *const wined3d_shader_src_param,
                write_mask,
                &raw mut src2_param,
            );

            shader_addline(
                (*(*ins).ctx).buffer,
                b"%s%s%s ? %s : %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
                condition_prefix,
                &raw mut src0_param.param_str as *mut ::core::ffi::c_char,
                condition_suffix,
                &raw mut src1_param.param_str as *mut ::core::ffi::c_char,
                &raw mut src2_param.param_str as *mut ::core::ffi::c_char,
            );
        }
        i = i.wrapping_add(1);
    }

    if temp_destination != 0 {
        shader_glsl_get_write_mask(
            (*ins).dst.add(0 as usize) as *const wined3d_shader_dst_param,
            &raw mut mask_char as *mut ::core::ffi::c_char,
        );
        shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
        shader_addline(
            (*(*ins).ctx).buffer,
            b"tmp0%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut mask_char as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_cnd(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src2_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;
    let shader_version: DWORD = WINED3D_SHADER_VERSION!(
        (*(*(*ins).ctx).reg_maps).shader_version.major as DWORD,
        (*(*(*ins).ctx).reg_maps).shader_version.minor as DWORD,
    );

    if shader_version < WINED3D_SHADER_VERSION!(1, 4) {
        write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(src0_param),
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src1_param),
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src2_param),
        );

        if (*ins).coissue != 0 && (*(*ins).dst).write_mask != WINED3DSP_WRITEMASK_3 {
            shader_addline(
                (*(*ins).ctx).buffer,
                b"%s /* COISSUE! */);\n\0".as_ptr() as *const i8,
                core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
            );
        } else {
            shader_addline(
                (*(*ins).ctx).buffer,
                b"%s > 0.5 ? %s : %s);\n\0".as_ptr() as *const i8,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
                core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
                core::ptr::addr_of_mut!(src2_param.param_str) as *mut i8,
            );
        }
        return;
    }

    shader_glsl_conditional_move(ins);
}

unsafe extern "C" fn shader_glsl_mad(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src2_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;

    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src2_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"(%s * %s) + %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src2_param.param_str) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_mnxn(ins: *const wined3d_shader_instruction) {
    let mut i: ::core::ffi::c_int = 0;
    let mut nComponents: ::core::ffi::c_int = 0;
    let mut tmp_dst: wined3d_shader_dst_param = core::mem::zeroed();
    tmp_dst.reg.type_ = 0;
    let mut tmp_src: [wined3d_shader_src_param; 2] = core::mem::zeroed();
    tmp_src[0].reg.type_ = 0;
    let mut tmp_ins: wined3d_shader_instruction = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(tmp_ins) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<wined3d_shader_instruction>(),
    );

    /* Set constants for the temporary argument */
    tmp_ins.ctx = (*ins).ctx;
    tmp_ins.dst_count = 1;
    tmp_ins.dst = core::ptr::addr_of_mut!(tmp_dst);
    tmp_ins.src_count = 2;
    tmp_ins.src = core::ptr::addr_of_mut!(tmp_src) as *mut wined3d_shader_src_param;

    match (*ins).handler_idx as ::core::ffi::c_uint {
        161 /* WINED3DSIH_M4x4 */ => {
            nComponents = 4;
            tmp_ins.handler_idx = WINED3DSIH_DP4;
        }
        160 /* WINED3DSIH_M4x3 */ => {
            nComponents = 3;
            tmp_ins.handler_idx = WINED3DSIH_DP4;
        }
        159 /* WINED3DSIH_M3x4 */ => {
            nComponents = 4;
            tmp_ins.handler_idx = WINED3DSIH_DP3;
        }
        158 /* WINED3DSIH_M3x3 */ => {
            nComponents = 3;
            tmp_ins.handler_idx = WINED3DSIH_DP3;
        }
        157 /* WINED3DSIH_M3x2 */ => {
            nComponents = 2;
            tmp_ins.handler_idx = WINED3DSIH_DP3;
        }
        _ => {}
    }

    tmp_dst = *(*ins).dst.offset(0 as isize);
    tmp_src[0 as usize] =
        *(*ins).src.offset(0 as isize);
    tmp_src[1 as usize] =
        *(*ins).src.offset(1 as isize);
    i = 0;
    while i < nComponents {
        tmp_dst.write_mask = (WINED3DSP_WRITEMASK_0 << i) as uint32_t;
        shader_glsl_dot(core::ptr::addr_of_mut!(tmp_ins));
        tmp_src[1 as usize].reg.idx[0 as usize].offset =
            tmp_src[1 as usize].reg.idx[0 as usize]
                .offset
                .wrapping_add(1);
        i += 1;
    }
}

unsafe extern "C" fn shader_glsl_lrp(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src2_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;

    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src2_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"mix(%s, %s, %s));\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src2_param.param_str) as *mut i8,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_lit(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src3_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dst_mask: [::core::ffi::c_char; 6] = [0; 6];

    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_get_write_mask(
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_3,
        core::ptr::addr_of_mut!(src3_param),
    );

    /* The sdk specifies the instruction like this
     * dst.x = 1.0;
     * if(src.x > 0.0) dst.y = src.x
     * else dst.y = 0.0.
     * if(src.x > 0.0 && src.y > 0.0) dst.z = pow(src.y, power);
     * else dst.z = 0.0;
     * dst.w = 1.0;
     * (where power = src.w clamped between -128 and 128)
     *
     * Obviously that has quite a few conditionals in it which we don't like. So the first step is this:
     * dst.x = 1.0                                  ... No further explanation needed
     * dst.y = max(src.y, 0.0);                     ... If x < 0.0, use 0.0, otherwise x. Same as the conditional
     * dst.z = x > 0.0 ? pow(max(y, 0.0), p) : 0;   ... 0 ^ power is 0, and otherwise we use y anyway
     * dst.w = 1.0.                                 ... Nothing fancy.
     *
     * So we still have one conditional in there. So do this:
     * dst.z = pow(max(0.0, src.y) * step(0.0, src.x), power);
     *
     * step(0.0, x) will return 1 if src.x > 0.0, and 0 otherwise. So if y is 0 we get pow(0.0 * 1.0, power),
     * which sets dst.z to 0. If y > 0, but x = 0.0, we get pow(y * 0.0, power), which results in 0 too.
     * if both x and y are > 0, we get pow(y * 1.0, power), as it is supposed to.
     *
     * Unfortunately pow(0.0 ^ 0.0) returns NaN on most GPUs, but lit with src.y = 0 and src.w = 0 returns
     * a non-NaN value in dst.z. What we return doesn't matter, as long as it is not NaN. Return 0, which is
     * what all Windows HW drivers and GL_ARB_vertex_program's LIT do.
     */
    shader_addline(
        (*(*ins).ctx).buffer,
        b"vec4(1.0, max(%s, 0.0), %s == 0.0 ? 0.0 : pow(max(0.0, %s) * step(0.0, %s), clamp(%s, -128.0, 128.0)), 1.0)%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src3_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src3_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_dst(ins: *const wined3d_shader_instruction) {
    let mut src0y_param: glsl_src_param = core::mem::zeroed();
    let mut src0z_param: glsl_src_param = core::mem::zeroed();
    let mut src1y_param: glsl_src_param = core::mem::zeroed();
    let mut src1w_param: glsl_src_param = core::mem::zeroed();
    let mut dst_mask: [::core::ffi::c_char; 6] = [0 as ::core::ffi::c_char; 6];

    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_get_write_mask(
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src0y_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_2,
        core::ptr::addr_of_mut!(src0z_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src1y_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_3,
        core::ptr::addr_of_mut!(src1w_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"vec4(1.0, %s * %s, %s, %s))%s;\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0y_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src1y_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0z_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src1w_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_sincos(ins: *const wined3d_shader_instruction) {
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;

    if ((*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int)
        < 4
    {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(src0_param),
        );

        write_mask = shader_glsl_append_dst(buffer, ins);
        match write_mask {
            WINED3DSP_WRITEMASK_0 => {
                shader_addline(
                    buffer,
                    b"cos(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
            WINED3DSP_WRITEMASK_1 => {
                shader_addline(
                    buffer,
                    b"sin(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
            // C's `case WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1:` is the OR'd VALUE
            // (.xy); in a pattern `|` is alternation, which the two arms above already took.
            m if m == (WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1) => {
                shader_addline(
                    buffer,
                    b"vec2(cos(%s), sin(%s)));\n\0" as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
            _ => {
                ERR!("Write mask should be .x, .y or .xy\n");
            }
        }

        return;
    }

    if (*(*ins).dst.offset(0 as isize)).reg.type_
        as ::core::ffi::c_uint
        != WINED3DSPR_NULL as ::core::ffi::c_uint
    {
        if (*(*ins).dst.offset(1 as isize)).reg.type_
            as ::core::ffi::c_uint
            != WINED3DSPR_NULL as ::core::ffi::c_uint
        {
            let mut dst_mask: [::core::ffi::c_char; 6] =
                [0; 6];

            write_mask = shader_glsl_get_write_mask(
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_addline(
                buffer,
                b"tmp0%s = sin(%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            );

            write_mask = shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(1 as isize) as *const wined3d_shader_dst_param,
                1 as ::core::ffi::c_uint,
                (*(*ins).dst.offset(1 as isize)).reg.data_type,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_addline(
                buffer,
                b"cos(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            );

            shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                0 as ::core::ffi::c_uint,
                (*(*ins).dst.offset(0 as isize)).reg.data_type,
            );
            shader_addline(
                buffer,
                b"tmp0%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
            );
        } else {
            write_mask = shader_glsl_append_dst_ext(
                buffer,
                ins,
                (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
                0 as ::core::ffi::c_uint,
                (*(*ins).dst.offset(0 as isize)).reg.data_type,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(src0_param),
            );
            shader_addline(
                buffer,
                b"sin(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
            );
        }
    } else if (*(*ins).dst.offset(1 as isize)).reg.type_
        as ::core::ffi::c_uint
        != WINED3DSPR_NULL as ::core::ffi::c_uint
    {
        write_mask = shader_glsl_append_dst_ext(
            buffer,
            ins,
            (*ins).dst.offset(1 as isize) as *const wined3d_shader_dst_param,
            1 as ::core::ffi::c_uint,
            (*(*ins).dst.offset(1 as isize)).reg.data_type,
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            write_mask,
            core::ptr::addr_of_mut!(src0_param),
        );
        shader_addline(
            buffer,
            b"cos(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_sgn(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;

    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        write_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"sign(%s));\n\0" as *const u8 as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_loop(ins: *const wined3d_shader_instruction) {
    let state: *mut wined3d_shader_parser_state = (*(*ins).ctx).state;
    let priv_: *mut shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let shader: *const wined3d_shader = (*(*ins).ctx).shader;
    let mut constant: *const wined3d_shader_lconst = core::ptr::null::<wined3d_shader_lconst>();
    let mut reg_name: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut control_values: *const ::core::ffi::c_uint = core::ptr::null::<::core::ffi::c_uint>();

    if ((*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int)
        < 4 as ::core::ffi::c_int
    {
        if (*(*ins).src.offset(1 as isize)).reg.type_ as ::core::ffi::c_uint
            == WINED3DSPR_CONSTINT as ::core::ffi::c_uint
        {
            constant = ((*shader).constantsI.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(wined3d_shader_lconst, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut wined3d_shader_lconst;
            while &raw const (*constant).entry != &raw const (*shader).constantsI {
                if (*constant).idx
                    == (*(*ins).src.offset(1 as isize))
                        .reg
                        .idx[0 as usize]
                        .offset
                {
                    control_values = &raw const (*constant).value as *const ::core::ffi::c_uint;
                    break;
                } else {
                    constant = ((*constant).entry.next as *mut ::core::ffi::c_char).offset(
                        -(core::mem::offset_of!(wined3d_shader_lconst, entry)
                            as ::core::ffi::c_ulonglong as isize),
                    ) as *mut wined3d_shader_lconst;
                }
            }
        }

        if !control_values.is_null() {
            let mut loop_control: wined3d_shader_loop_control = wined3d_shader_loop_control {
                count: 0,
                start: 0,
                step: 0,
            };
            loop_control.count = *control_values.offset(0 as isize);
            loop_control.start = *control_values.offset(1 as isize);
            loop_control.step =
                *control_values.offset(2 as isize) as ::core::ffi::c_int;

            if loop_control.step > 0 as ::core::ffi::c_int {
                shader_addline(
                    buffer,
                    b"for (aL%u = %u; aL%u < (%u * %d + %u); aL%u += %d)\n{\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*state).current_loop_depth,
                    loop_control.start,
                    (*state).current_loop_depth,
                    loop_control.count,
                    loop_control.step,
                    loop_control.start,
                    (*state).current_loop_depth,
                    loop_control.step,
                );
            } else if loop_control.step < 0 as ::core::ffi::c_int {
                shader_addline(
                    buffer,
                    b"for (aL%u = %u; aL%u > (%u * %d + %u); aL%u += %d)\n{\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*state).current_loop_depth,
                    loop_control.start,
                    (*state).current_loop_depth,
                    loop_control.count,
                    loop_control.step,
                    loop_control.start,
                    (*state).current_loop_depth,
                    loop_control.step,
                );
            } else {
                shader_addline(
                    buffer,
                    b"for (aL%u = %u, tmpInt%u = 0; tmpInt%u < %u; tmpInt%u++)\n{\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*state).current_loop_depth,
                    loop_control.start,
                    (*state).current_loop_depth,
                    (*state).current_loop_depth,
                    loop_control.count,
                    (*state).current_loop_depth,
                );
            }
        } else {
            reg_name = string_buffer_get((*priv_).string_buffers);
            shader_glsl_get_register_name(
                &raw const (*(*ins).src.offset(1 as isize)).reg,
                (*(*ins).src.offset(1 as isize))
                    .reg
                    .data_type,
                reg_name,
                core::ptr::null_mut::<BOOL>(),
                (*ins).ctx,
            );

            shader_addline(
                buffer,
                b"for (tmpInt%u = 0, aL%u = %s.y; tmpInt%u < %s.x; tmpInt%u++, aL%u += %s.z)\n{\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*state).current_loop_depth,
                (*state).current_loop_reg,
                (*reg_name).buffer,
                (*state).current_loop_depth,
                (*reg_name).buffer,
                (*state).current_loop_depth,
                (*state).current_loop_reg,
                (*reg_name).buffer,
            );

            string_buffer_release((*priv_).string_buffers, reg_name);
        }

        (*state).current_loop_reg = (*state).current_loop_reg.wrapping_add(1);
    } else {
        shader_addline(
            buffer,
            b"for (;;)\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    (*state).current_loop_depth = (*state).current_loop_depth.wrapping_add(1);
}

unsafe extern "C" fn shader_glsl_end(ins: *const wined3d_shader_instruction) {
    let state: *mut wined3d_shader_parser_state = (*(*ins).ctx).state;

    shader_addline((*(*ins).ctx).buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);

    if (*ins).handler_idx == WINED3DSIH_ENDLOOP {
        (*state).current_loop_depth = (*state).current_loop_depth.wrapping_sub(1);
        (*state).current_loop_reg = (*state).current_loop_reg.wrapping_sub(1);
    }

    if (*ins).handler_idx == WINED3DSIH_ENDREP {
        (*state).current_loop_depth = (*state).current_loop_depth.wrapping_sub(1);
    }
}

unsafe extern "C" fn shader_glsl_rep(ins: *const wined3d_shader_instruction) {
    let mut state: *mut wined3d_shader_parser_state = (*(*ins).ctx).state;
    let shader: *const wined3d_shader = (*(*ins).ctx).shader;
    let mut constant: *const wined3d_shader_lconst = core::ptr::null::<wined3d_shader_lconst>();
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut control_values: *const core::ffi::c_uint = core::ptr::null::<core::ffi::c_uint>();

    /* Try to hardcode local values to help the GLSL compiler to unroll and optimize the loop */
    if (*(*ins).src.offset(0 as isize)).reg.type_ as core::ffi::c_uint
        == WINED3DSPR_CONSTINT as core::ffi::c_uint
    {
        constant = ((*shader).constantsI.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(wined3d_shader_lconst, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut wined3d_shader_lconst;
        while core::ptr::addr_of!((*constant).entry) != core::ptr::addr_of!((*shader).constantsI) {
            if (*constant).idx
                == (*(*ins).src.offset(0 as isize))
                    .reg
                    .idx[0 as usize]
                    .offset
            {
                control_values =
                    core::ptr::addr_of!((*constant).value) as *const core::ffi::c_uint;
                break;
            } else {
                constant = ((*constant).entry.next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(wined3d_shader_lconst, entry)
                        as core::ffi::c_ulonglong as isize),
                ) as *mut wined3d_shader_lconst;
            }
        }
    }

    if !control_values.is_null() {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"for (tmpInt%d = 0; tmpInt%d < %d; tmpInt%d++) {\n\0" as *const u8
                as *const core::ffi::c_char,
            (*state).current_loop_depth,
            (*state).current_loop_depth,
            *control_values.offset(0 as isize),
            (*state).current_loop_depth,
        );
    } else {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(src0_param),
        );
        shader_addline(
            (*(*ins).ctx).buffer,
            b"for (tmpInt%d = 0; tmpInt%d < %s; tmpInt%d++) {\n\0" as *const u8
                as *const core::ffi::c_char,
            (*state).current_loop_depth,
            (*state).current_loop_depth,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            (*state).current_loop_depth,
        );
    }

    (*state).current_loop_depth = (*state).current_loop_depth.wrapping_add(1);
}

unsafe extern "C" fn shader_glsl_switch(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0 as usize),
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"switch (%s)\n{\n\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_case(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0 as usize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"case %s:\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_default(ins: *const wined3d_shader_instruction) {
    shader_addline((*(*ins).ctx).buffer, b"default:\n\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_generate_condition(ins: *const wined3d_shader_instruction) {
    let mut src_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut condition: *const i8;
    condition = if (*ins).flags == WINED3D_SHADER_CONDITIONAL_OP_NZ {
        b"bool\0".as_ptr() as *const i8
    } else {
        b"!bool\0".as_ptr() as *const i8
    };
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"if (%s(%s))\n\0".as_ptr() as *const i8,
        condition,
        core::ptr::addr_of_mut!(src_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_if(ins: *const wined3d_shader_instruction) {
    shader_glsl_generate_condition(ins);
    shader_addline((*(*ins).ctx).buffer, b"{\n\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_ifc(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src1_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"if (%s %s %s) {\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src0_param.param_str) as *const i8,
        shader_glsl_get_rel_op((*ins).flags as wined3d_shader_rel_op),
        core::ptr::addr_of_mut!(src1_param.param_str) as *const i8,
    );
}

unsafe extern "C" fn shader_glsl_else(ins: *const wined3d_shader_instruction) {
    shader_addline(
        (*(*ins).ctx).buffer,
        b"} else {\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_emit(ins: *const wined3d_shader_instruction) {
    let stream: u32 = if (*ins).handler_idx == WINED3DSIH_EMIT {
        0
    } else {
        (*(*ins).src.offset(0 as isize)).reg.idx[0 as usize].offset
    };
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let priv_0: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;

    shader_addline(
        (*(*ins).ctx).buffer,
        b"setup_gs_output(gs_out);\n\0".as_ptr() as *const core::ffi::c_char,
    );
    if (*(*priv_0).gl_info).supported[ARB_CLIP_CONTROL as usize] == 0 {
        shader_glsl_fixup_position((*(*ins).ctx).buffer, (*reg_maps).viewport_array() as BOOL);
    }

    if stream == 0 {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"EmitVertex();\n\0".as_ptr() as *const core::ffi::c_char,
        );
    } else {
        FIXME!("Unhandled primitive stream %u.\n", stream);
    }
}

unsafe extern "C" fn shader_glsl_break(ins: *const wined3d_shader_instruction) {
    shader_addline(
        (*(*ins).ctx).buffer,
        b"break;\n\0".as_ptr() as *const i8,
    );
}

unsafe extern "C" fn shader_glsl_breakc(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src1_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"if (%s %s %s) break;\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
        shader_glsl_get_rel_op((*ins).flags as wined3d_shader_rel_op),
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_conditional_op(ins: *const wined3d_shader_instruction) {
    let op: *const core::ffi::c_char;

    match (*ins).handler_idx {
        WINED3DSIH_BREAKP => {
            op = b"break;\0".as_ptr() as *const core::ffi::c_char;
        }
        WINED3DSIH_CONTINUEP => {
            op = b"continue;\0".as_ptr() as *const core::ffi::c_char;
        }
        WINED3DSIH_RETP => {
            op = b"return;\0".as_ptr() as *const core::ffi::c_char;
        }
        _ => {
            ERR!(
                "Unhandled opcode %#x.\n",
                (*ins).handler_idx
            );
            return;
        }
    }

    shader_glsl_generate_condition(ins);
    if (*ins).handler_idx == WINED3DSIH_RETP {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"{\n\0".as_ptr() as *const core::ffi::c_char,
        );
        shader_glsl_generate_shader_epilogue((*ins).ctx);
    }
    shader_addline(
        (*(*ins).ctx).buffer,
        b"    %s\n\0".as_ptr() as *const core::ffi::c_char,
        op,
    );
    if (*ins).handler_idx == WINED3DSIH_RETP {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"}\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_continue(ins: *const wined3d_shader_instruction) {
    shader_addline((*(*ins).ctx).buffer, b"continue;\n\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_label(ins: *const wined3d_shader_instruction) {
    shader_addline(
        (*(*ins).ctx).buffer,
        b"}\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"void subroutine%u()\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*ins).src.offset(0 as isize))
            .reg
            .idx[0 as usize]
            .offset,
    );
    (*(*(*ins).ctx).state).in_subroutine = TRUE as BOOL;
}

unsafe extern "C" fn shader_glsl_call(ins: *const wined3d_shader_instruction) {
    shader_addline(
        (*(*ins).ctx).buffer,
        b"subroutine%u();\n\0".as_ptr() as *const i8,
        (*(*ins).src.offset(0 as isize)).reg.idx[0 as usize].offset,
    );
}

unsafe extern "C" fn shader_glsl_callnz(ins: *const wined3d_shader_instruction) {
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(1 as usize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"if (%s) subroutine%u();\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut i8,
        (*(*ins).src.add(0 as usize))
            .reg
            .idx[0 as usize]
            .offset,
    );
}

unsafe extern "C" fn shader_glsl_ret(ins: *const wined3d_shader_instruction) {
    let version: *const wined3d_shader_version =
        core::ptr::addr_of!((*(*(*ins).ctx).shader).reg_maps.shader_version);

    if (*version).major as i32 >= 4 && (*(*(*ins).ctx).state).in_subroutine == 0 {
        shader_glsl_generate_shader_epilogue((*ins).ctx);
        shader_addline((*(*ins).ctx).buffer, b"return;\n\0".as_ptr() as *const i8);
    }
}

unsafe extern "C" fn shader_glsl_tex(ins: *const wined3d_shader_instruction) {
    let shader_version: DWORD = WINED3D_SHADER_VERSION!(
        (*(*(*ins).ctx).reg_maps).shader_version.major,
        (*(*(*ins).ctx).reg_maps).shader_version.minor,
    );
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: core::ptr::null_mut(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut sample_flags: DWORD = 0;
    let mut resource_idx: core::ffi::c_uint;
    let mut mask: DWORD = 0;
    let mut swizzle: DWORD;
    let priv_: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let mut resource_type: wined3d_shader_resource_type;

    if shader_version < WINED3D_SHADER_VERSION!(2, 0) {
        resource_idx = (*(*ins).dst.offset(0 as isize))
            .reg
            .idx[0 as usize]
            .offset;
    } else {
        resource_idx = (*(*ins).src.offset(1 as isize))
            .reg
            .idx[0 as usize]
            .offset;
    }

    resource_type = if (*(*(*ins).ctx).reg_maps).shader_version.type_ == WINED3D_SHADER_TYPE_PIXEL {
        pixelshader_get_resource_type(
            (*(*ins).ctx).reg_maps,
            resource_idx,
            (*(*priv_).cur_ps_args).tex_types,
        )
    } else {
        (*(*(*ins).ctx).reg_maps).resource_info[resource_idx as usize].type_
    };

    if shader_version < WINED3D_SHADER_VERSION!(1, 4) {
        if ((*(*priv_).cur_ps_args).projected() & (1 << resource_idx)) != 0
            && resource_type != WINED3D_SHADER_RESOURCE_TEXTURE_CUBE
        {
            sample_flags |= WINED3D_GLSL_SAMPLE_PROJECTED;
            mask = WINED3DSP_WRITEMASK_3;
        }
    } else if shader_version < WINED3D_SHADER_VERSION!(2, 0) {
        let src_mod: wined3d_shader_src_modifier =
            (*(*ins).src.offset(0 as isize)).modifiers;

        if src_mod == WINED3DSPSM_DZ {
            sample_flags |= WINED3D_GLSL_SAMPLE_PROJECTED;
            mask = WINED3DSP_WRITEMASK_2;
        } else if src_mod == WINED3DSPSM_DW {
            sample_flags |= WINED3D_GLSL_SAMPLE_PROJECTED;
            mask = WINED3DSP_WRITEMASK_3;
        }
    } else {
        if ((*ins).flags & WINED3DSI_TEXLD_PROJECT) != 0 && resource_type != WINED3D_SHADER_RESOURCE_TEXTURE_CUBE {
            sample_flags |= WINED3D_GLSL_SAMPLE_PROJECTED;
            mask = WINED3DSP_WRITEMASK_3;
        }
    }

    shader_glsl_get_sample_function(
        (*ins).ctx,
        resource_idx as DWORD,
        resource_idx as DWORD,
        sample_flags as u32,
        &mut sample_function,
    );
    mask |= sample_function.coord_mask;
    sample_function.coord_mask = mask;

    if shader_version < WINED3D_SHADER_VERSION!(2, 0) {
        swizzle = WINED3DSP_NOSWIZZLE;
    } else {
        swizzle = (*(*ins).src.offset(1 as isize)).swizzle;
    }

    if shader_version < WINED3D_SHADER_VERSION!(1, 4) {
        let mut coord_mask: [core::ffi::c_char; 6] = [0; 6];
        shader_glsl_write_mask_to_str(mask, coord_mask.as_mut_ptr());
        shader_glsl_gen_sample_code(
            ins,
            resource_idx,
            &mut sample_function,
            swizzle,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            b"T%u%s\0".as_ptr() as *const core::ffi::c_char,
            resource_idx,
            coord_mask.as_mut_ptr(),
        );
    } else {
        let mut coord_param: glsl_src_param = glsl_src_param {
            param_str: [0; 200],
        };
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            mask,
            &mut coord_param,
        );
        if ((*ins).flags & WINED3DSI_TEXLD_BIAS) != 0 {
            let mut bias: glsl_src_param = glsl_src_param {
                param_str: [0; 200],
            };
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                WINED3DSP_WRITEMASK_3,
                &mut bias,
            );
            shader_glsl_gen_sample_code(
                ins,
                resource_idx,
                &mut sample_function,
                swizzle,
                core::ptr::null(),
                core::ptr::null(),
                bias.param_str.as_mut_ptr(),
                core::ptr::null(),
                b"%s\0".as_ptr() as *const core::ffi::c_char,
                coord_param.param_str.as_mut_ptr(),
            );
        } else {
            shader_glsl_gen_sample_code(
                ins,
                resource_idx,
                &mut sample_function,
                swizzle,
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                b"%s\0".as_ptr() as *const core::ffi::c_char,
                coord_param.param_str.as_mut_ptr(),
            );
        }
    }

    shader_glsl_release_sample_function((*ins).ctx, &mut sample_function);
}

unsafe extern "C" fn shader_glsl_texldd(ins: *const wined3d_shader_instruction) {
    let priv_0: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut coord_param: glsl_src_param = core::mem::zeroed();
    let mut dx_param: glsl_src_param = core::mem::zeroed();
    let mut dy_param: glsl_src_param = core::mem::zeroed();
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let mut sampler_idx: DWORD = 0;
    let swizzle: DWORD = (*(*ins).src.offset(1 as isize)).swizzle;

    if shader_glsl_has_core_grad(gl_info) == 0
        && (*gl_info).supported[ARB_SHADER_TEXTURE_LOD as usize] == 0
    {
        FIXME!("texldd used, but not supported by hardware. Falling back to regular tex.\n");
        shader_glsl_tex(ins);
        return;
    }

    sampler_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset as DWORD;

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx,
        sampler_idx,
        WINED3D_GLSL_SAMPLE_GRAD as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD,
        core::ptr::addr_of_mut!(coord_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
        sample_function.deriv_mask as DWORD,
        core::ptr::addr_of_mut!(dx_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(3 as isize) as *const wined3d_shader_src_param,
        sample_function.deriv_mask as DWORD,
        core::ptr::addr_of_mut!(dy_param),
    );

    shader_glsl_gen_sample_code(
        ins,
        sampler_idx as core::ffi::c_uint,
        core::ptr::addr_of_mut!(sample_function),
        swizzle,
        core::ptr::addr_of_mut!(dx_param.param_str) as *mut core::ffi::c_char,
        core::ptr::addr_of_mut!(dy_param.param_str) as *mut core::ffi::c_char,
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"%s\0" as *const u8 as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(coord_param.param_str) as *mut core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));
}

unsafe extern "C" fn shader_glsl_texldl(ins: *const wined3d_shader_instruction) {
    let shader_version: *const wined3d_shader_version =
        core::ptr::addr_of!((*(*(*ins).ctx).reg_maps).shader_version);
    let priv_0: *const shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut coord_param: glsl_src_param = core::mem::zeroed();
    let mut lod_param: glsl_src_param = core::mem::zeroed();
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let swizzle: DWORD = (*(*ins).src.offset(1 as isize)).swizzle;
    let mut sampler_idx: DWORD = 0;

    sampler_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset as DWORD;

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx,
        sampler_idx,
        WINED3D_GLSL_SAMPLE_LOD as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD,
        core::ptr::addr_of_mut!(coord_param),
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_3,
        core::ptr::addr_of_mut!(lod_param),
    );

    if (*shader_version).type_ as core::ffi::c_uint
        == WINED3D_SHADER_TYPE_PIXEL as core::ffi::c_uint
        && shader_glsl_has_core_grad(gl_info) == 0
        && (*gl_info).supported[ARB_SHADER_TEXTURE_LOD as usize] == 0
    {
        /* Plain GLSL only supports Lod sampling functions in vertex shaders.
         * However, the NVIDIA drivers allow them in fragment shaders as well,
         * even without the appropriate extension. */
        WARN!("Using %s in fragment shader.\n", (*sample_function.name).buffer);
    }
    shader_glsl_gen_sample_code(
        ins,
        sampler_idx as core::ffi::c_uint,
        core::ptr::addr_of_mut!(sample_function),
        swizzle,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(lod_param.param_str) as *mut core::ffi::c_char,
        core::ptr::null(),
        b"%s\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(coord_param.param_str) as *mut core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));
}

unsafe extern "C" fn shader_glsl_find_sampler(
    sampler_map: *const wined3d_shader_sampler_map,
    resource_idx: ::core::ffi::c_uint,
    sampler_idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let entries: *mut wined3d_shader_sampler_map_entry = (*sampler_map).entries;
    let mut i: ::core::ffi::c_uint = 0;

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ((*sampler_map).count as usize) {
        if (*entries.add(i as usize)).resource_idx == resource_idx
            && (*entries.add(i as usize)).sampler_idx == sampler_idx
        {
            return (*entries.add(i as usize)).bind_idx;
        }
        i = i.wrapping_add(1);
    }

    ERR!(
        "No GLSL sampler found for resource %u / sampler %u.\n",
        resource_idx,
        sampler_idx
    );

    return !(0 as ::core::ffi::c_uint);
}

unsafe extern "C" fn shader_glsl_atomic(ins: *const wined3d_shader_instruction) {
    let is_imm_instruction: BOOL = (WINED3DSIH_IMM_ATOMIC_AND as ::core::ffi::c_uint
        <= (*ins).handler_idx as ::core::ffi::c_uint
        && (*ins).handler_idx as ::core::ffi::c_uint
            <= WINED3DSIH_IMM_ATOMIC_XOR as ::core::ffi::c_uint) as ::core::ffi::c_int;
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*reg_maps).shader_version);
    let priv_: *mut shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let mut structure_idx: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut offset: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut data: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut data2: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut address: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut op: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    let mut resource: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    let mut coord_mask: DWORD = 0;
    let mut is_tgsm: BOOL = 0;

    resource_idx = (*(*ins).dst.offset(is_imm_instruction as isize)).reg.idx
        [0 as usize]
        .offset;
    is_tgsm = ((*(*ins).dst.offset(is_imm_instruction as isize)).reg.type_
        as ::core::ffi::c_uint
        == WINED3DSPR_GROUPSHAREDMEM as ::core::ffi::c_uint) as ::core::ffi::c_int as BOOL;
    if is_tgsm != 0 {
        if resource_idx >= (*reg_maps).tgsm_count {
            ERR!("Invalid TGSM index %u.\n", resource_idx);
            return;
        }
        resource = b"g\0".as_ptr() as *const ::core::ffi::c_char;
        data_type = WINED3D_DATA_UINT;
        coord_mask = 1;
        stride = (*(*reg_maps).tgsm.offset(resource_idx as isize)).stride;
    } else {
        if resource_idx as usize >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as usize {
            ERR!("Invalid UAV index %u.\n", resource_idx);
            return;
        }
        resource_type = (*reg_maps).uav_resource_info[resource_idx as usize].type_;
        if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
            ERR!("Unexpected resource type %#x.\n", resource_type as ::core::ffi::c_uint);
            return;
        }
        resource = b"image\0".as_ptr() as *const ::core::ffi::c_char;
        data_type = (*reg_maps).uav_resource_info[resource_idx as usize].data_type;
        coord_mask = wined3d_mask_from_size(resource_type_info[resource_type as usize].coord_size)
            as DWORD;
        stride = (*reg_maps).uav_resource_info[resource_idx as usize].stride;
    }

    match (*ins).handler_idx as ::core::ffi::c_uint {
        WINED3DSIH_ATOMIC_AND | WINED3DSIH_IMM_ATOMIC_AND => {
            if is_tgsm != 0 {
                op = b"atomicAnd\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicAnd\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        WINED3DSIH_ATOMIC_CMP_STORE | WINED3DSIH_IMM_ATOMIC_CMP_EXCH => {
            if is_tgsm != 0 {
                op = b"atomicCompSwap\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicCompSwap\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        WINED3DSIH_ATOMIC_IADD | WINED3DSIH_IMM_ATOMIC_IADD => {
            if is_tgsm != 0 {
                op = b"atomicAdd\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicAdd\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        WINED3DSIH_ATOMIC_IMAX | WINED3DSIH_IMM_ATOMIC_IMAX => {
            if is_tgsm != 0 {
                op = b"atomicMax\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicMax\0".as_ptr() as *const ::core::ffi::c_char;
            }
            if data_type as ::core::ffi::c_uint != WINED3D_DATA_INT as ::core::ffi::c_uint {
                return;
            }
        }
        WINED3DSIH_ATOMIC_IMIN | WINED3DSIH_IMM_ATOMIC_IMIN => {
            if is_tgsm != 0 {
                op = b"atomicMin\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicMin\0".as_ptr() as *const ::core::ffi::c_char;
            }
            if data_type as ::core::ffi::c_uint != WINED3D_DATA_INT as ::core::ffi::c_uint {
                return;
            }
        }
        WINED3DSIH_ATOMIC_OR | WINED3DSIH_IMM_ATOMIC_OR => {
            if is_tgsm != 0 {
                op = b"atomicOr\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicOr\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        WINED3DSIH_ATOMIC_UMAX | WINED3DSIH_IMM_ATOMIC_UMAX => {
            if is_tgsm != 0 {
                op = b"atomicMax\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicMax\0".as_ptr() as *const ::core::ffi::c_char;
            }
            if data_type as ::core::ffi::c_uint != WINED3D_DATA_UINT as ::core::ffi::c_uint {
                return;
            }
        }
        WINED3DSIH_ATOMIC_UMIN | WINED3DSIH_IMM_ATOMIC_UMIN => {
            if is_tgsm != 0 {
                op = b"atomicMin\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicMin\0".as_ptr() as *const ::core::ffi::c_char;
            }
            if data_type as ::core::ffi::c_uint != WINED3D_DATA_UINT as ::core::ffi::c_uint {
                return;
            }
        }
        WINED3DSIH_ATOMIC_XOR | WINED3DSIH_IMM_ATOMIC_XOR => {
            if is_tgsm != 0 {
                op = b"atomicXor\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicXor\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        WINED3DSIH_IMM_ATOMIC_EXCH => {
            if is_tgsm != 0 {
                op = b"atomicExchange\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                op = b"imageAtomicExchange\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        _ => {
            ERR!("Unhandled opcode %#x.\n", (*ins).handler_idx as ::core::ffi::c_uint);
            return;
        }
    }

    address = string_buffer_get((*priv_).string_buffers);
    if stride != 0 {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(structure_idx),
        );
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_1,
            core::ptr::addr_of_mut!(offset),
        );
        string_buffer_sprintf(
            address,
            b"%s * %u + %s / 4\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(structure_idx.param_str) as *mut ::core::ffi::c_char,
            stride,
            core::ptr::addr_of_mut!(offset.param_str) as *mut ::core::ffi::c_char,
        );
    } else {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            coord_mask,
            core::ptr::addr_of_mut!(offset),
        );
        string_buffer_sprintf(
            address,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(offset.param_str) as *mut ::core::ffi::c_char,
        );
        if is_tgsm != 0
            || (*reg_maps).uav_resource_info[resource_idx as usize].flags
                & WINED3D_VIEW_BUFFER_RAW as ::core::ffi::c_uint
                != 0
        {
            shader_addline(address, b"/ 4\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }

    if is_imm_instruction != 0 {
        shader_glsl_append_dst_ext(
            (*(*ins).ctx).buffer,
            ins,
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            0 as ::core::ffi::c_uint,
            data_type,
        );
    }

    if is_tgsm != 0 {
        shader_addline(
            buffer,
            b"%s(%s_%s%u[%s], \0".as_ptr() as *const ::core::ffi::c_char,
            op,
            shader_glsl_get_prefix((*version).type_),
            resource,
            resource_idx,
            (*address).buffer,
        );
    } else {
        shader_addline(
            buffer,
            b"%s(%s_%s%u, %s, \0".as_ptr() as *const ::core::ffi::c_char,
            op,
            shader_glsl_get_prefix((*version).type_),
            resource,
            resource_idx,
            (*address).buffer,
        );
    }

    shader_glsl_add_src_param_ext(
        (*ins).ctx,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(data),
        data_type,
    );
    shader_addline(
        buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(data.param_str) as *mut ::core::ffi::c_char,
    );
    if (*ins).src_count >= 3 as ::core::ffi::c_uint {
        shader_glsl_add_src_param_ext(
            (*ins).ctx,
            (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            core::ptr::addr_of_mut!(data2),
            data_type,
        );
        shader_addline(
            buffer,
            b", %s\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(data2.param_str) as *mut ::core::ffi::c_char,
        );
    }

    if is_imm_instruction != 0 {
        shader_addline(buffer, b")\0".as_ptr() as *const ::core::ffi::c_char);
    }
    shader_addline(buffer, b");\n\0".as_ptr() as *const ::core::ffi::c_char);

    string_buffer_release((*priv_).string_buffers, address);
}

unsafe extern "C" fn shader_glsl_uav_counter(ins: *const wined3d_shader_instruction) {
    let prefix: *const ::core::ffi::c_char =
        shader_glsl_get_prefix((*(*(*ins).ctx).reg_maps).shader_version.type_);
    let mut op: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();

    if (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_IMM_ATOMIC_ALLOC as ::core::ffi::c_uint {
        op = b"atomicCounterIncrement\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        op = b"atomicCounterDecrement\0" as *const u8 as *const ::core::ffi::c_char;
    }

    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_addline(
        (*(*ins).ctx).buffer,
        b"%s(%s_counter%u));\n\0" as *const u8 as *const ::core::ffi::c_char,
        op,
        prefix,
        (*(*ins).src.offset(0 as isize))
            .reg
            .idx[0 as usize]
            .offset,
    );
}

unsafe extern "C" fn shader_glsl_ld_uav(ins: *const wined3d_shader_instruction) {
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let version: *const wined3d_shader_version = &raw const (*reg_maps).shader_version;
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut image_coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut coord_mask: DWORD = 0;
    let mut write_mask: DWORD = 0;
    let mut uav_idx: ::core::ffi::c_uint = 0;
    let mut dst_swizzle: [::core::ffi::c_char; 6] = [0; 6];

    uav_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    if uav_idx >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as ::core::ffi::c_uint {
        ERR!("Invalid UAV index %u.\n", uav_idx);
        return;
    }
    resource_type = (*reg_maps).uav_resource_info[uav_idx as usize].type_;
    if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
        ERR!("Unexpected resource type %#x.\n", resource_type as ::core::ffi::c_uint);
        resource_type = WINED3D_SHADER_RESOURCE_TEXTURE_2D;
    }
    data_type = (*reg_maps).uav_resource_info[uav_idx as usize].data_type;
    coord_mask = wined3d_mask_from_size(resource_type_info[resource_type as usize].coord_size) as DWORD;

    write_mask = shader_glsl_append_dst_ext(
        (*(*ins).ctx).buffer,
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        0 as ::core::ffi::c_uint,
        data_type,
    );
    shader_glsl_get_swizzle(
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        (FALSE) as BOOL,
        write_mask,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        coord_mask,
        &raw mut image_coord_param,
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"imageLoad(%s_image%u, %s)%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
        shader_glsl_get_prefix((*version).type_),
        uav_idx,
        &raw mut image_coord_param.param_str as *mut ::core::ffi::c_char,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_ld_raw_structured(ins: *const wined3d_shader_instruction) {
    let prefix: *const ::core::ffi::c_char =
        shader_glsl_get_prefix((*(*(*ins).ctx).reg_maps).shader_version.type_);
    let src: *const wined3d_shader_src_param = (*ins)
        .src
        .offset((*ins).src_count.wrapping_sub(1) as isize)
        as *const wined3d_shader_src_param;
    let mut i: ::core::ffi::c_uint = 0;
    let mut swizzle: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut bind_idx: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut src_idx: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let priv_0: *mut shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut structure_idx: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut offset: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut address: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut dst: wined3d_shader_dst_param = core::mem::zeroed();
    let mut function: *const ::core::ffi::c_char =
        core::ptr::null::<::core::ffi::c_char>();
    let mut resource: *const ::core::ffi::c_char =
        core::ptr::null::<::core::ffi::c_char>();

    resource_idx = (*src).reg.idx[0 as usize].offset;
    if (*src).reg.type_ as ::core::ffi::c_uint
        == WINED3DSPR_RESOURCE as ::core::ffi::c_uint
    {
        if resource_idx as usize >= ARRAY_SIZE!((*reg_maps).resource_info) as usize {
            ERR!("Invalid resource index %u.\n", resource_idx);
            return;
        }
        stride = (*reg_maps).resource_info[resource_idx as usize].stride;
        bind_idx = shader_glsl_find_sampler(
            core::ptr::addr_of!((*reg_maps).sampler_map),
            resource_idx,
            (WINED3D_SAMPLER_DEFAULT) as u32,
        );
        function = b"texelFetch\0".as_ptr() as *const ::core::ffi::c_char;
        resource = b"sampler\0".as_ptr() as *const ::core::ffi::c_char;
    } else if (*src).reg.type_ as ::core::ffi::c_uint
        == WINED3DSPR_UAV as ::core::ffi::c_uint
    {
        if resource_idx as usize >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as usize {
            ERR!("Invalid UAV index %u.\n", resource_idx);
            return;
        }
        stride = (*reg_maps).uav_resource_info[resource_idx as usize].stride;
        bind_idx = resource_idx;
        function = b"imageLoad\0".as_ptr() as *const ::core::ffi::c_char;
        resource = b"image\0".as_ptr() as *const ::core::ffi::c_char;
    } else {
        if resource_idx >= (*reg_maps).tgsm_count {
            ERR!("Invalid TGSM index %u.\n", resource_idx);
            return;
        }
        stride = (*(*reg_maps).tgsm.offset(resource_idx as isize)).stride;
        bind_idx = resource_idx;
        function = core::ptr::null::<::core::ffi::c_char>();
        resource = b"g\0".as_ptr() as *const ::core::ffi::c_char;
    }

    address = string_buffer_get((*priv_0).string_buffers);
    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_LD_STRUCTURED as ::core::ffi::c_uint
    {
        let fresh44 = src_idx;
        src_idx = src_idx.wrapping_add(1);
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(fresh44 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0 as DWORD,
            core::ptr::addr_of_mut!(structure_idx),
        );
        shader_addline(
            address,
            b"%s * %u + \0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(structure_idx.param_str) as *mut ::core::ffi::c_char,
            stride,
        );
    }
    let fresh45 = src_idx;
    src_idx = src_idx.wrapping_add(1);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(fresh45 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 as DWORD,
        core::ptr::addr_of_mut!(offset),
    );
    shader_addline(
        address,
        b"%s / 4\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(offset.param_str) as *mut ::core::ffi::c_char,
    );

    dst = *(*ins).dst.offset(0 as isize);
    if shader_glsl_get_write_mask_size(dst.write_mask as DWORD) > 1 as ::core::ffi::c_uint
    {
        shader_addline(
            buffer,
            b"tmp0.x = intBitsToFloat(%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*address).buffer,
        );
        string_buffer_sprintf(
            address,
            b"floatBitsToInt(tmp0.x)\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }

    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        dst.write_mask = (*(*ins).dst.offset(0 as isize)).write_mask
            & (WINED3DSP_WRITEMASK_0 as DWORD) << i;
        if !(shader_glsl_append_dst_ext(
            (*(*ins).ctx).buffer,
            ins,
            core::ptr::addr_of_mut!(dst),
            0 as ::core::ffi::c_uint,
            dst.reg.data_type,
        ) == 0)
        {
            swizzle = shader_glsl_swizzle_get_component((*src).swizzle, i);
            if !function.is_null() {
                shader_addline(
                    buffer,
                    b"%s(%s_%s%u, %s + %u).x);\n\0".as_ptr() as *const ::core::ffi::c_char,
                    function,
                    prefix,
                    resource,
                    bind_idx,
                    (*address).buffer,
                    swizzle,
                );
            } else {
                shader_addline(
                    buffer,
                    b"%s_%s%u[%s + %u]);\n\0".as_ptr() as *const ::core::ffi::c_char,
                    prefix,
                    resource,
                    bind_idx,
                    (*address).buffer,
                    swizzle,
                );
            }
        }
        i = i.wrapping_add(1);
    }

    string_buffer_release((*priv_0).string_buffers, address);
}

unsafe extern "C" fn shader_glsl_store_uav(ins: *const wined3d_shader_instruction) {
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let version: *const wined3d_shader_version = &raw const (*reg_maps).shader_version;
    let mut image_coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut image_data_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut resource_type: wined3d_shader_resource_type;
    let mut data_type: wined3d_data_type;
    let mut uav_idx: core::ffi::c_uint;
    let mut coord_mask: DWORD;

    uav_idx = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    if uav_idx as usize >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as usize {
        ERR!("Invalid UAV index %u.\n", uav_idx);
        return;
    }
    resource_type = (*reg_maps).uav_resource_info[uav_idx as usize].type_;
    if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
        ERR!("Unexpected resource type %#x.\n", resource_type as core::ffi::c_uint);
        return;
    }
    data_type = (*reg_maps).uav_resource_info[uav_idx as usize].data_type;
    coord_mask = wined3d_mask_from_size(resource_type_info[resource_type as usize].coord_size)
        as DWORD;

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        coord_mask,
        &raw mut image_coord_param,
    );
    shader_glsl_add_src_param_ext(
        (*ins).ctx,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_ALL,
        &raw mut image_data_param,
        data_type,
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"imageStore(%s_image%u, %s, %s);\n\0" as *const u8 as *const core::ffi::c_char,
        shader_glsl_get_prefix((*version).type_),
        uav_idx,
        &raw mut image_coord_param.param_str as *mut core::ffi::c_char,
        &raw mut image_data_param.param_str as *mut core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_store_raw_structured(ins: *const wined3d_shader_instruction) {
    let prefix: *const ::core::ffi::c_char =
        shader_glsl_get_prefix((*(*(*ins).ctx).reg_maps).shader_version.type_);
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let priv_0: *mut shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut structure_idx: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut offset: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut data: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut src_idx: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let address: *mut wined3d_string_buffer = ::core::ptr::null_mut::<wined3d_string_buffer>();
    let mut address = address;
    let mut write_mask: DWORD = 0;
    let mut is_tgsm: BOOL = 0;

    resource_idx = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    is_tgsm = ((*(*ins).dst.offset(0 as isize))
        .reg
        .type_ as ::core::ffi::c_uint
        == WINED3DSPR_GROUPSHAREDMEM as ::core::ffi::c_uint) as ::core::ffi::c_int as BOOL;
    if is_tgsm != 0 {
        if resource_idx >= (*reg_maps).tgsm_count {
            ERR!("Invalid TGSM index %u.\n", resource_idx);
            return;
        }
        stride = (*(*reg_maps).tgsm.offset(resource_idx as isize)).stride;
    } else {
        if resource_idx as usize >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as usize {
            ERR!("Invalid UAV index %u.\n", resource_idx);
            return;
        }
        stride = (*reg_maps).uav_resource_info[resource_idx as usize].stride;
    }

    address = string_buffer_get((*priv_0).string_buffers);
    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_STORE_STRUCTURED as ::core::ffi::c_uint
    {
        let fresh42 = src_idx;
        src_idx = src_idx.wrapping_add(1);
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(fresh42 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0 as DWORD,
            core::ptr::addr_of_mut!(structure_idx),
        );
        shader_addline(
            address,
            b"%s * %u + \0" as *const u8 as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(structure_idx.param_str) as *mut ::core::ffi::c_char,
            stride,
        );
    }
    let fresh43 = src_idx;
    src_idx = src_idx.wrapping_add(1);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(fresh43 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 as DWORD,
        core::ptr::addr_of_mut!(offset),
    );
    shader_addline(
        address,
        b"%s / 4\0" as *const u8 as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(offset.param_str) as *mut ::core::ffi::c_char,
    );

    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        write_mask = ((*(*ins).dst.offset(0 as isize)).write_mask
            & (WINED3DSP_WRITEMASK_0 as uint32_t) << i) as DWORD;
        if write_mask != 0 {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(src_idx as isize) as *const wined3d_shader_src_param,
                write_mask,
                core::ptr::addr_of_mut!(data),
            );
            if is_tgsm != 0 {
                shader_addline(
                    buffer,
                    b"%s_g%u[%s + %u] = %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                    prefix,
                    resource_idx,
                    (*address).buffer,
                    i,
                    core::ptr::addr_of_mut!(data.param_str) as *mut ::core::ffi::c_char,
                );
            } else {
                shader_addline(
                    buffer,
                    b"imageStore(%s_image%u, %s + %u, uvec4(%s, 0, 0, 0));\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    prefix,
                    resource_idx,
                    (*address).buffer,
                    i,
                    core::ptr::addr_of_mut!(data.param_str) as *mut ::core::ffi::c_char,
                );
            }
        }
        i = i.wrapping_add(1);
    }

    string_buffer_release((*priv_0).string_buffers, address);
}

unsafe extern "C" fn shader_glsl_sync(ins: *const wined3d_shader_instruction) {
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut sync_flags: u32 = (*ins).flags as u32;

    if sync_flags & WINED3DSSF_THREAD_GROUP != 0 {
        shader_addline(buffer, b"barrier();\n\0".as_ptr() as *const i8);
        sync_flags &= !(WINED3DSSF_THREAD_GROUP | WINED3DSSF_GROUP_SHARED_MEMORY);
    }

    if sync_flags & WINED3DSSF_GROUP_SHARED_MEMORY != 0 {
        shader_addline(buffer, b"memoryBarrierShared();\n\0".as_ptr() as *const i8);
        sync_flags &= !WINED3DSSF_GROUP_SHARED_MEMORY;
    }

    if sync_flags & WINED3DSSF_GLOBAL_UAV != 0 {
        shader_addline(buffer, b"memoryBarrier();\n\0".as_ptr() as *const i8);
        sync_flags &= !WINED3DSSF_GLOBAL_UAV;
    }

    if sync_flags != 0 {
        FIXME!("Unhandled sync flags %#x.\n", sync_flags);
    }
}

unsafe extern "C" fn shader_glsl_get_resource_info(ins: *const wined3d_shader_instruction, reg: *const wined3d_shader_register) -> *const wined3d_shader_resource_info {
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let idx: u32 = (*reg).idx[0 as usize].offset;

    if (*reg).type_ as u32 == WINED3DSPR_RESOURCE as u32 {
        if idx as usize >= ARRAY_SIZE!((*reg_maps).resource_info) as usize {
            ERR!("Invalid resource index %u.\n", idx);
            return core::ptr::null();
        }
        return (core::ptr::addr_of!((*reg_maps).resource_info) as *const wined3d_shader_resource_info)
            .offset(idx as isize) as *const wined3d_shader_resource_info;
    }

    if (*reg).type_ as u32 == WINED3DSPR_UAV as u32 {
        if idx as usize >= ARRAY_SIZE!((*reg_maps).uav_resource_info) as usize {
            ERR!("Invalid UAV index %u.\n", idx);
            return core::ptr::null();
        }
        return (core::ptr::addr_of!((*reg_maps).uav_resource_info) as *const wined3d_shader_resource_info)
            .offset(idx as isize) as *const wined3d_shader_resource_info;
    }

    FIXME!("Unhandled register type %#x.\n", (*reg).type_ as u32);
    return core::ptr::null();
}

unsafe extern "C" fn shader_glsl_bufinfo(ins: *const wined3d_shader_instruction) {
    let prefix: *const ::core::ffi::c_char = shader_glsl_get_prefix((*(*(*ins).ctx).reg_maps).shader_version.type_);
    let mut resource_info: *const wined3d_shader_resource_info = core::ptr::null();
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut dst_swizzle: [::core::ffi::c_char; 6] = [0; 6];
    let write_mask: DWORD;

    write_mask = shader_glsl_append_dst(buffer, ins);
    shader_glsl_get_swizzle(
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        (FALSE) as BOOL,
        write_mask,
        dst_swizzle.as_mut_ptr(),
    );

    resource_info = shader_glsl_get_resource_info(
        ins,
        core::ptr::addr_of!((*(*ins).src.offset(0 as isize)).reg),
    );
    if resource_info.is_null() {
        return;
    }
    resource_idx = (*(*ins).src.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;

    shader_addline(buffer, b"ivec2(\0".as_ptr() as *const ::core::ffi::c_char);
    if ((*(*ins).src.offset(0 as isize)).reg.type_ as ::core::ffi::c_uint)
        == (WINED3DSPR_RESOURCE as ::core::ffi::c_uint)
    {
        let bind_idx: ::core::ffi::c_uint = shader_glsl_find_sampler(
            core::ptr::addr_of!((*(*(*ins).ctx).reg_maps).sampler_map),
            resource_idx,
            WINED3D_SAMPLER_DEFAULT as ::core::ffi::c_uint,
        );
        shader_addline(
            buffer,
            b"textureSize(%s_sampler%u)\0".as_ptr() as *const ::core::ffi::c_char,
            prefix,
            bind_idx,
        );
    } else {
        shader_addline(
            buffer,
            b"imageSize(%s_image%u)\0".as_ptr() as *const ::core::ffi::c_char,
            prefix,
            resource_idx,
        );
    }
    if (*resource_info).stride != 0 {
        shader_addline(
            buffer,
            b" / %u\0".as_ptr() as *const ::core::ffi::c_char,
            (*resource_info).stride,
        );
    } else if ((*resource_info).flags & (WINED3D_VIEW_BUFFER_RAW as ::core::ffi::c_uint)) != 0 {
        shader_addline(buffer, b" * 4\0".as_ptr() as *const ::core::ffi::c_char);
    }
    shader_addline(
        buffer,
        b", %u)%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        (*resource_info).stride,
        dst_swizzle.as_mut_ptr(),
    );
}

unsafe extern "C" fn is_multisampled(resource_type: wined3d_shader_resource_type) -> BOOL {
    return (resource_type as ::core::ffi::c_uint == WINED3D_SHADER_RESOURCE_TEXTURE_2DMS as ::core::ffi::c_int as ::core::ffi::c_uint
        || resource_type as ::core::ffi::c_uint == WINED3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY as ::core::ffi::c_int as ::core::ffi::c_uint) as BOOL;
}

unsafe extern "C" fn is_mipmapped(resource_type: wined3d_shader_resource_type) -> BOOL {
    return (resource_type as ::core::ffi::c_uint != WINED3D_SHADER_RESOURCE_BUFFER as ::core::ffi::c_uint
        && is_multisampled(resource_type) == 0) as BOOL;
}

unsafe extern "C" fn shader_glsl_resinfo(ins: *const wined3d_shader_instruction) {
    let version: *const wined3d_shader_version = &raw const (*(*(*ins).ctx).reg_maps).shader_version;
    let priv_0: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut reg_type: wined3d_shader_register_type = WINED3DSPR_TEMP;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut bind_idx: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut dst_data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut lod_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut supports_mipmaps: BOOL = 0;
    let mut dst_swizzle: [::core::ffi::c_char; 6] = [0; 6];
    let mut write_mask: DWORD = 0;

    dst_data_type = (*(*ins).dst.offset(0 as isize)).reg.data_type;
    if (*ins).flags == WINED3DSI_RESINFO_UINT as u32 {
        dst_data_type = WINED3D_DATA_UINT;
    } else if (*ins).flags != 0 {
        FIXME!("Unhandled flags %#x.\n", (*ins).flags);
    }

    reg_type = (*(*ins).src.offset(1 as isize)).reg.type_;
    resource_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        &raw mut lod_param,
    );
    if reg_type as ::core::ffi::c_uint == WINED3DSPR_RESOURCE as ::core::ffi::c_uint {
        resource_type = (*(*(*ins).ctx).reg_maps).resource_info[resource_idx as usize].type_;
        bind_idx = shader_glsl_find_sampler(
            &raw const (*(*(*ins).ctx).reg_maps).sampler_map,
            resource_idx,
            (WINED3D_SAMPLER_DEFAULT) as u32,
        );
    } else {
        resource_type = (*(*(*ins).ctx).reg_maps).uav_resource_info[resource_idx as usize].type_;
        bind_idx = resource_idx;
    }

    if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
        ERR!("Unexpected resource type %#x.\n", resource_type as ::core::ffi::c_uint);
        return;
    }

    write_mask = shader_glsl_append_dst_ext(
        buffer,
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        0 as ::core::ffi::c_uint,
        dst_data_type,
    );
    shader_glsl_get_swizzle(
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        FALSE as BOOL,
        write_mask,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );

    if dst_data_type as ::core::ffi::c_uint == WINED3D_DATA_UINT as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"uvec4(\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"vec4(\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    if reg_type as ::core::ffi::c_uint == WINED3DSPR_RESOURCE as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"textureSize(%s_sampler%u\0" as *const u8 as *const ::core::ffi::c_char,
            shader_glsl_get_prefix((*version).type_),
            bind_idx,
        );
    } else {
        shader_addline(
            buffer,
            b"imageSize(%s_image%u\0" as *const u8 as *const ::core::ffi::c_char,
            shader_glsl_get_prefix((*version).type_),
            bind_idx,
        );
    }

    supports_mipmaps = (is_mipmapped(resource_type) != 0
        && reg_type as ::core::ffi::c_uint != WINED3DSPR_UAV as ::core::ffi::c_uint)
        as ::core::ffi::c_int as BOOL;
    if supports_mipmaps != 0 {
        shader_addline(
            buffer,
            b", %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut lod_param.param_str as *mut ::core::ffi::c_char,
        );
    }
    shader_addline(buffer, b"), \0" as *const u8 as *const ::core::ffi::c_char);

    i = 0 as ::core::ffi::c_uint;
    while i
        < (3 as ::core::ffi::c_uint)
            .wrapping_sub(resource_type_info[resource_type as usize].resinfo_size)
    {
        shader_addline(buffer, b"0, \0" as *const u8 as *const ::core::ffi::c_char);
        i = i.wrapping_add(1);
    }

    if supports_mipmaps != 0 {
        if (*gl_info).supported[ARB_TEXTURE_QUERY_LEVELS as usize] != 0 {
            shader_addline(
                buffer,
                b"textureQueryLevels(%s_sampler%u)\0" as *const u8 as *const ::core::ffi::c_char,
                shader_glsl_get_prefix((*version).type_),
                bind_idx,
            );
        } else {
            shader_addline(buffer, b"1\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else {
        shader_addline(buffer, b"1\0" as *const u8 as *const ::core::ffi::c_char);
    }

    shader_addline(
        buffer,
        b")%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_sample_info(ins: *const wined3d_shader_instruction) {
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let priv_: *const shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let gl_info: *const wined3d_gl_info = (*priv_).gl_info;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let dst: *const wined3d_shader_dst_param = (*ins).dst;
    let src: *const wined3d_shader_src_param = (*ins).src;
    let mut resource_type: wined3d_shader_resource_type = WINED3D_SHADER_RESOURCE_NONE;
    let mut dst_data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut resource_idx: u32;
    let mut bind_idx: u32;
    let mut dst_swizzle: [core::ffi::c_char; 6] = [0; 6];
    let mut write_mask: DWORD;

    dst_data_type = (*dst).reg.data_type;
    if (*ins).flags == WINED3DSI_SAMPLE_INFO_UINT {
        dst_data_type = WINED3D_DATA_UINT;
    } else if (*ins).flags != 0 {
        FIXME!("Unhandled flags %#x.\n", (*ins).flags);
    }

    write_mask = shader_glsl_append_dst_ext(buffer, ins, dst, 0, dst_data_type);
    shader_glsl_get_swizzle(
        src,
        (FALSE) as BOOL,
        write_mask,
        core::ptr::addr_of_mut!(dst_swizzle) as *mut core::ffi::c_char,
    );

    if dst_data_type == WINED3D_DATA_UINT {
        shader_addline(
            buffer,
            b"uvec4(\0".as_ptr() as *const core::ffi::c_char,
        );
    } else {
        shader_addline(
            buffer,
            b"vec4(\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    if (*src).reg.type_ == WINED3DSPR_RASTERIZER {
        if (*gl_info).supported[ARB_SAMPLE_SHADING as usize] != 0 {
            shader_addline(
                buffer,
                b"gl_NumSamples\0".as_ptr() as *const core::ffi::c_char,
            );
        } else {
            ERR!("OpenGL implementation does not support ARB_sample_shading.\n");
            shader_addline(
                buffer,
                b"1\0".as_ptr() as *const core::ffi::c_char,
            );
        }
    } else {
        resource_idx = (*src).reg.idx[0 as usize].offset;
        resource_type = (*reg_maps).resource_info[resource_idx as usize].type_;
        if resource_type as usize >= ARRAY_SIZE!(resource_type_info) as usize {
            ERR!("Unexpected resource type %#x.\n", resource_type as u32);
            return;
        }
        bind_idx = shader_glsl_find_sampler(
            core::ptr::addr_of!((*reg_maps).sampler_map),
            resource_idx,
            (WINED3D_SAMPLER_DEFAULT) as u32,
        );

        if (*gl_info).supported[ARB_SHADER_TEXTURE_IMAGE_SAMPLES as usize] != 0 {
            shader_addline(
                buffer,
                b"textureSamples(%s_sampler%u)\0".as_ptr() as *const core::ffi::c_char,
                shader_glsl_get_prefix((*reg_maps).shader_version.type_),
                bind_idx,
            );
        } else {
            ERR!("textureSamples() is not supported.\n");
            shader_addline(
                buffer,
                b"1\0".as_ptr() as *const core::ffi::c_char,
            );
        }
    }

    shader_addline(
        buffer,
        b", 0, 0, 0)%s);\n\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_swizzle) as *mut core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_interpolate(ins: *const wined3d_shader_instruction) {
    let input: *const wined3d_shader_src_param =
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut sample_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dst_swizzle: [core::ffi::c_char; 6] = [0; 6];
    let mut write_mask: DWORD = 0;

    write_mask = shader_glsl_append_dst(buffer, ins);
    shader_glsl_get_swizzle(
        input,
        (FALSE) as BOOL,
        write_mask,
        dst_swizzle.as_mut_ptr(),
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(sample_param),
    );
    shader_addline(
        buffer,
        b"interpolateAtSample(shader_in.reg%u, %s)%s);\n\0" as *const u8 as *const core::ffi::c_char,
        (*input).reg.idx[0 as usize].offset,
        core::ptr::addr_of_mut!(sample_param.param_str) as *mut core::ffi::c_char,
        dst_swizzle.as_mut_ptr(),
    );
}

unsafe extern "C" fn shader_glsl_ld(ins: *const wined3d_shader_instruction) {
    let mut coord_param: glsl_src_param = core::mem::zeroed();
    let mut lod_param: glsl_src_param = core::mem::zeroed();
    let mut sample_param: glsl_src_param = core::mem::zeroed();
    let mut offset_param: glsl_src_param = core::mem::zeroed();
    let reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let mut resource_idx: core::ffi::c_uint;
    let mut sampler_idx: core::ffi::c_uint;
    let mut sampler_bind_idx: core::ffi::c_uint;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let mut has_lod_param: BOOL;
    let mut just_add_offset: bool = false;
    let mut flags: DWORD = WINED3D_GLSL_SAMPLE_LOAD as DWORD;

    resource_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    sampler_idx = WINED3D_SAMPLER_DEFAULT as core::ffi::c_uint;

    if resource_idx as usize >= ARRAY_SIZE!((*reg_maps).resource_info) as usize {
        ERR!(
            b"Invalid resource index %u.\n\0".as_ptr() as *const core::ffi::c_char,
            resource_idx,
        );
        return;
    }
    has_lod_param = is_mipmapped((*reg_maps).resource_info[resource_idx as usize].type_);

    if wined3d_shader_instruction_has_texel_offset(ins) != 0 {
        if has_lod_param != 0 {
            flags |= WINED3D_GLSL_SAMPLE_OFFSET as DWORD;
        } else {
            just_add_offset = true;
        }
    }

    shader_glsl_get_sample_function(
        (*ins).ctx,
        resource_idx as DWORD,
        sampler_idx as DWORD,
        flags as uint32_t,
        &raw mut sample_function,
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD,
        &raw mut coord_param,
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_3 as DWORD,
        &raw mut lod_param,
    );
    sampler_bind_idx = shader_glsl_find_sampler(
        core::ptr::addr_of!((*reg_maps).sampler_map),
        resource_idx,
        sampler_idx,
    );

    if just_add_offset {
        shader_glsl_add_offset_immdata_param(
            (*ins).ctx,
            core::ptr::addr_of!((*ins).texel_offset),
            (*reg_maps).resource_info[resource_idx as usize].type_,
            &raw mut offset_param,
        );

        if is_multisampled((*reg_maps).resource_info[resource_idx as usize].type_) != 0 {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
                WINED3DSP_WRITEMASK_0 as DWORD,
                &raw mut sample_param,
            );
            shader_glsl_gen_sample_code(
                ins,
                sampler_bind_idx,
                &raw const sample_function,
                (*(*ins).src.offset(1 as isize)).swizzle,
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                b"%s + %s, %s\0".as_ptr() as *const core::ffi::c_char,
                coord_param.param_str.as_ptr(),
                offset_param.param_str.as_ptr(),
                sample_param.param_str.as_ptr(),
            );
        } else {
            shader_glsl_gen_sample_code(
                ins,
                sampler_bind_idx,
                &raw const sample_function,
                (*(*ins).src.offset(1 as isize)).swizzle,
                core::ptr::null(),
                core::ptr::null(),
                if has_lod_param != 0 {
                    lod_param.param_str.as_ptr()
                } else {
                    core::ptr::null()
                },
                core::ptr::null(),
                b"%s + %s\0".as_ptr() as *const core::ffi::c_char,
                coord_param.param_str.as_ptr(),
                offset_param.param_str.as_ptr(),
            );
        }
    } else if is_multisampled((*reg_maps).resource_info[resource_idx as usize].type_) != 0 {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0 as DWORD,
            &raw mut sample_param,
        );
        shader_glsl_gen_sample_code(
            ins,
            sampler_bind_idx,
            &raw const sample_function,
            (*(*ins).src.offset(1 as isize)).swizzle,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::addr_of!((*ins).texel_offset),
            b"%s, %s\0".as_ptr() as *const core::ffi::c_char,
            coord_param.param_str.as_ptr(),
            sample_param.param_str.as_ptr(),
        );
    } else {
        shader_glsl_gen_sample_code(
            ins,
            sampler_bind_idx,
            &raw const sample_function,
            (*(*ins).src.offset(1 as isize)).swizzle,
            core::ptr::null(),
            core::ptr::null(),
            if has_lod_param != 0 {
                lod_param.param_str.as_ptr()
            } else {
                core::ptr::null()
            },
            core::ptr::addr_of!((*ins).texel_offset),
            b"%s\0".as_ptr() as *const core::ffi::c_char,
            coord_param.param_str.as_ptr(),
        );
    }
    shader_glsl_release_sample_function((*ins).ctx, &raw mut sample_function);
}

unsafe extern "C" fn shader_glsl_sample(mut ins: *const wined3d_shader_instruction) {
    let mut lod_param_str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut dx_param_str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut dy_param_str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut lod_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dx_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dy_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    let mut sampler_bind_idx: ::core::ffi::c_uint = 0;
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: ::core::ptr::null_mut::<wined3d_string_buffer>(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut flags: DWORD = 0 as DWORD;

    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_SAMPLE_GRAD as ::core::ffi::c_uint
    {
        flags |= WINED3D_GLSL_SAMPLE_GRAD as DWORD;
    }
    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_SAMPLE_LOD as ::core::ffi::c_uint
    {
        flags |= WINED3D_GLSL_SAMPLE_LOD as DWORD;
    }
    if wined3d_shader_instruction_has_texel_offset(ins) != 0 {
        flags |= WINED3D_GLSL_SAMPLE_OFFSET as DWORD;
    }

    resource_idx = (*(*ins).src.offset(1 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    sampler_idx = (*(*ins).src.offset(2 as isize))
        .reg
        .idx[0 as usize]
        .offset;

    shader_glsl_get_sample_function(
        (*ins).ctx,
        resource_idx as DWORD,
        sampler_idx as DWORD,
        flags as uint32_t,
        &raw mut sample_function,
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD,
        &raw mut coord_param,
    );

    match (*ins).handler_idx as ::core::ffi::c_uint {
        WINED3DSIH_SAMPLE => {}
        WINED3DSIH_SAMPLE_B => {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(3 as isize)
                    as *const wined3d_shader_src_param,
                WINED3DSP_WRITEMASK_0 as DWORD,
                &raw mut lod_param,
            );
            lod_param_str = &raw mut lod_param.param_str as *mut ::core::ffi::c_char;
        }
        WINED3DSIH_SAMPLE_GRAD => {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(3 as isize)
                    as *const wined3d_shader_src_param,
                sample_function.deriv_mask as DWORD,
                &raw mut dx_param,
            );
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(4 as isize)
                    as *const wined3d_shader_src_param,
                sample_function.deriv_mask as DWORD,
                &raw mut dy_param,
            );
            dx_param_str = &raw mut dx_param.param_str as *mut ::core::ffi::c_char;
            dy_param_str = &raw mut dy_param.param_str as *mut ::core::ffi::c_char;
        }
        WINED3DSIH_SAMPLE_LOD => {
            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(3 as isize)
                    as *const wined3d_shader_src_param,
                WINED3DSP_WRITEMASK_0 as DWORD,
                &raw mut lod_param,
            );
            lod_param_str = &raw mut lod_param.param_str as *mut ::core::ffi::c_char;
        }
        _ => {
            ERR!(
                "Unhandled opcode %s.\n",
                debug_d3dshaderinstructionhandler((*ins).handler_idx)
            );
        }
    }

    sampler_bind_idx = shader_glsl_find_sampler(
        &raw const (*(*(*ins).ctx).reg_maps).sampler_map,
        resource_idx,
        sampler_idx,
    );
    shader_glsl_gen_sample_code(
        ins,
        sampler_bind_idx,
        &raw mut sample_function,
        (*(*ins).src.offset(1 as isize)).swizzle,
        dx_param_str,
        dy_param_str,
        lod_param_str,
        &raw const (*ins).texel_offset,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut coord_param.param_str as *mut ::core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, &raw mut sample_function);
}

unsafe extern "C" fn shader_glsl_gen_sample_c_lz_emulation(
    ins: *const wined3d_shader_instruction,
    sampler_bind_idx: ::core::ffi::c_uint,
    sample_function: *const glsl_sample_function,
    coord_size: ::core::ffi::c_uint,
    coord_param: *const ::core::ffi::c_char,
    ref_param: *const ::core::ffi::c_char,
) {
    let version: *const wined3d_shader_version =
        core::ptr::addr_of!((*(*(*ins).ctx).reg_maps).shader_version);
    let deriv_size: ::core::ffi::c_uint =
        wined3d_popcount((*sample_function).deriv_mask);
    let offset: *const wined3d_shader_texel_offset = core::ptr::addr_of!((*ins).texel_offset);
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut dst_swizzle: [::core::ffi::c_char; 6] =
        [0; 6];

    WARN!("Emitting textureGrad() for sample_c_lz.\n");

    shader_glsl_swizzle_to_str(
        WINED3DSP_NOSWIZZLE,
        (FALSE) as BOOL,
        (*(*ins).dst.offset(0 as isize)).write_mask as DWORD,
        core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
    );
    shader_glsl_append_dst_ext(
        buffer,
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        0,
        (*sample_function).data_type,
    );
    shader_addline(
        buffer,
        b"vec4(textureGrad%s(%s_sampler%u, vec%u(%s, %s), vec%u(0.0), vec%u(0.0)\0".as_ptr()
            as *const ::core::ffi::c_char,
        if (*sample_function).offset_size != 0 {
            b"Offset\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        shader_glsl_get_prefix((*version).type_),
        sampler_bind_idx,
        coord_size,
        coord_param,
        ref_param,
        deriv_size,
        deriv_size,
    );
    if (*sample_function).offset_size != 0 {
        let mut offset_immdata: [::core::ffi::c_int; 4] = [
            (*offset).u as ::core::ffi::c_int,
            (*offset).v as ::core::ffi::c_int,
            (*offset).w as ::core::ffi::c_int,
            0,
        ];
        shader_addline(buffer, b", \0".as_ptr() as *const ::core::ffi::c_char);
        shader_glsl_append_imm_ivec(
            buffer,
            core::ptr::addr_of_mut!(offset_immdata) as *mut ::core::ffi::c_int,
            (*sample_function).offset_size,
        );
    }
    shader_addline(
        buffer,
        b"))%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_sample_c(ins: *const wined3d_shader_instruction) {
    let priv_: *const shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    let mut sampler_bind_idx: ::core::ffi::c_uint = 0;
    let mut resource_info: *const wined3d_shader_resource_info =
        ::core::ptr::null::<wined3d_shader_resource_info>();
    let gl_info: *const wined3d_gl_info = (*priv_).gl_info;
    let mut coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut compare_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: ::core::ptr::null_mut::<wined3d_string_buffer>(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut lod_param: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut coord_size: ::core::ffi::c_uint = 0;
    let mut flags: DWORD = 0 as DWORD;

    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_SAMPLE_C_LZ as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        lod_param = b"0\0" as *const u8 as *const ::core::ffi::c_char;
        flags |= WINED3D_GLSL_SAMPLE_LOD as DWORD;
    }

    if wined3d_shader_instruction_has_texel_offset(ins) != 0 {
        flags |= WINED3D_GLSL_SAMPLE_OFFSET as DWORD;
    }

    resource_info = shader_glsl_get_resource_info(
        ins,
        &raw const (*(*ins).src.offset(1 as ::core::ffi::c_int as isize)).reg,
    );
    if resource_info.is_null() {
        return;
    }
    resource_idx = (*(*ins).src.offset(1 as ::core::ffi::c_int as isize))
        .reg
        .idx[0 as ::core::ffi::c_int as usize]
        .offset;
    sampler_idx = (*(*ins).src.offset(2 as ::core::ffi::c_int as isize))
        .reg
        .idx[0 as ::core::ffi::c_int as usize]
        .offset;

    shader_glsl_get_sample_function(
        (*ins).ctx,
        resource_idx as DWORD,
        sampler_idx as DWORD,
        flags as uint32_t,
        &raw mut sample_function,
    );
    coord_size = shader_glsl_get_write_mask_size(sample_function.coord_mask as DWORD);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as ::core::ffi::c_int as isize)
            as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD >> 1 as ::core::ffi::c_int,
        &raw mut coord_param,
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(3 as ::core::ffi::c_int as isize)
            as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 as DWORD,
        &raw mut compare_param,
    );
    sampler_bind_idx = shader_glsl_find_sampler(
        &raw const (*(*(*ins).ctx).reg_maps).sampler_map,
        resource_idx,
        sampler_idx,
    );
    if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_SAMPLE_C_LZ as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*gl_info).supported[EXT_TEXTURE_SHADOW_LOD as ::core::ffi::c_int as usize] == 0
        && ((*resource_info).type_ as ::core::ffi::c_uint
            == WINED3D_SHADER_RESOURCE_TEXTURE_2DARRAY as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*resource_info).type_ as ::core::ffi::c_uint
                == WINED3D_SHADER_RESOURCE_TEXTURE_CUBE as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        shader_glsl_gen_sample_c_lz_emulation(
            ins,
            sampler_bind_idx,
            &raw mut sample_function,
            coord_size,
            &raw mut coord_param.param_str as *mut ::core::ffi::c_char,
            &raw mut compare_param.param_str as *mut ::core::ffi::c_char,
        );
    } else {
        shader_glsl_gen_sample_code(
            ins,
            sampler_bind_idx,
            &raw mut sample_function,
            WINED3DSP_NOSWIZZLE as DWORD,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            lod_param,
            &raw const (*ins).texel_offset,
            b"vec%u(%s, %s)\0" as *const u8 as *const ::core::ffi::c_char,
            coord_size,
            &raw mut coord_param.param_str as *mut ::core::ffi::c_char,
            &raw mut compare_param.param_str as *mut ::core::ffi::c_char,
        );
    }
    shader_glsl_release_sample_function((*ins).ctx, &raw mut sample_function);
}

unsafe extern "C" fn shader_glsl_gather4(ins: *const wined3d_shader_instruction) {
    let mut resource_param_idx: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    let mut sampler_bind_idx: ::core::ffi::c_uint = 0;
    let mut component_idx: ::core::ffi::c_uint = 0;
    let mut reg_maps: *const wined3d_shader_reg_maps = (*(*ins).ctx).reg_maps;
    let mut prefix: *const ::core::ffi::c_char =
        shader_glsl_get_prefix((*reg_maps).shader_version.type_);
    let mut priv_0: *const shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let mut coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut compare_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut offset_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let mut resource_info: *const wined3d_shader_resource_info =
        ::core::ptr::null::<wined3d_shader_resource_info>();
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut coord_size: ::core::ffi::c_uint = 0;
    let mut offset_size: ::core::ffi::c_uint = 0;
    let mut dst_swizzle: [::core::ffi::c_char; 6] =
        [0 as ::core::ffi::c_char; 6];
    let mut has_offset: BOOL = 0;

    if (*gl_info).supported[ARB_TEXTURE_GATHER as usize] == 0 {
        FIXME!("OpenGL implementation does not support textureGather.\n");
        return;
    }

    has_offset = ((*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO
        || (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO_C
        || wined3d_shader_instruction_has_texel_offset(ins) != 0) as ::core::ffi::c_int as BOOL;

    resource_param_idx = (if (*ins).handler_idx as ::core::ffi::c_uint
        == WINED3DSIH_GATHER4_PO
        || (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO_C
    {
        2
    } else {
        1
    }) as ::core::ffi::c_uint;
    resource_idx = (*(*ins).src.offset(resource_param_idx as isize)).reg.idx
        [0 as usize]
        .offset;
    sampler_idx = (*(*ins)
        .src
        .offset(resource_param_idx.wrapping_add(1) as isize))
    .reg
    .idx[0 as usize]
        .offset;
    component_idx = shader_glsl_swizzle_get_component(
        (*(*ins)
            .src
            .offset(resource_param_idx.wrapping_add(1) as isize))
        .swizzle,
        0,
    );
    sampler_bind_idx = shader_glsl_find_sampler(
        &raw const (*reg_maps).sampler_map,
        resource_idx,
        sampler_idx,
    );

    resource_info = shader_glsl_get_resource_info(
        ins,
        &raw const (*(*ins).src.offset(resource_param_idx as isize)).reg,
    );
    if resource_info.is_null() {
        return;
    }

    if (*resource_info).type_ as usize >= ARRAY_SIZE!(resource_type_info) as usize {
        ERR!(
            "Unexpected resource type %#x.\n",
            (*resource_info).type_ as ::core::ffi::c_uint
        );
        return;
    }
    shader_glsl_get_coord_size(
        (*resource_info).type_,
        &raw mut coord_size,
        &raw mut offset_size,
    );

    shader_glsl_swizzle_to_str(
        (*(*ins).src.offset(resource_param_idx as isize)).swizzle,
        (FALSE) as BOOL,
        (*(*ins).dst.offset(0 as isize)).write_mask as DWORD,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );
    shader_glsl_append_dst_ext(
        buffer,
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        0,
        (*resource_info).data_type,
    );

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        wined3d_mask_from_size(coord_size) as DWORD,
        &raw mut coord_param,
    );

    shader_addline(
        buffer,
        b"textureGather%s(%s_sampler%u, %s\0" as *const u8 as *const ::core::ffi::c_char,
        if has_offset != 0 {
            b"Offset\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        prefix,
        sampler_bind_idx,
        &raw mut coord_param.param_str as *mut ::core::ffi::c_char,
    );
    if (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_C
        || (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO_C
    {
        shader_glsl_add_src_param(
            ins,
            (*ins)
                .src
                .offset(resource_param_idx.wrapping_add(2) as isize)
                as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_0,
            &raw mut compare_param,
        );
        shader_addline(
            buffer,
            b", %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut compare_param.param_str as *mut ::core::ffi::c_char,
        );
    }
    if (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO
        || (*ins).handler_idx as ::core::ffi::c_uint == WINED3DSIH_GATHER4_PO_C
    {
        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
            wined3d_mask_from_size(offset_size) as DWORD,
            &raw mut offset_param,
        );
        shader_addline(
            buffer,
            b", %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut offset_param.param_str as *mut ::core::ffi::c_char,
        );
    } else if has_offset != 0 {
        let mut offset_immdata: [::core::ffi::c_int; 4] = [
            (*ins).texel_offset.u as ::core::ffi::c_int,
            (*ins).texel_offset.v as ::core::ffi::c_int,
            (*ins).texel_offset.w as ::core::ffi::c_int,
            0,
        ];
        shader_addline(buffer, b", \0" as *const u8 as *const ::core::ffi::c_char);
        shader_glsl_append_imm_ivec(
            buffer,
            &raw mut offset_immdata as *mut ::core::ffi::c_int,
            offset_size,
        );
    }
    if component_idx != 0 {
        shader_addline(
            buffer,
            b", %u\0" as *const u8 as *const ::core::ffi::c_char,
            component_idx,
        );
    }

    shader_addline(
        buffer,
        b")%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dst_swizzle as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_texcoord(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let write_mask: DWORD = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);

    if !((*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int
        == 1
        && (*(*(*ins).ctx).reg_maps).shader_version.minor as ::core::ffi::c_int
            == 4)
    {
        let mut dst_mask: [::core::ffi::c_char; 6] =
            [0; 6];
        shader_glsl_get_write_mask(
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"clamp(ffp_texcoord[%u], 0.0, 1.0)%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*ins).dst.offset(0 as isize))
                .reg
                .idx[0 as usize]
                .offset,
            core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
        );
    } else {
        let src_mod: wined3d_shader_src_modifier =
            (*(*ins).src.offset(0 as isize)).modifiers;
        let reg: ::core::ffi::c_uint = (*(*ins).src.offset(0 as isize))
            .reg
            .idx[0 as usize]
            .offset;
        let mut dst_swizzle: [::core::ffi::c_char; 6] =
            [0; 6];

        shader_glsl_get_swizzle(
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            (FALSE) as BOOL,
            write_mask,
            core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
        );

        if src_mod as ::core::ffi::c_uint == WINED3DSPSM_DZ as ::core::ffi::c_uint
            || src_mod as ::core::ffi::c_uint == WINED3DSPSM_DW as ::core::ffi::c_uint
        {
            let mask_size: ::core::ffi::c_uint = shader_glsl_get_write_mask_size(write_mask);
            let mut div_param: glsl_src_param = glsl_src_param {
                param_str: [0; 200],
            };
            let src_writemask: DWORD = if src_mod as ::core::ffi::c_uint
                == WINED3DSPSM_DZ as ::core::ffi::c_uint
            {
                WINED3DSP_WRITEMASK_2
            } else {
                WINED3DSP_WRITEMASK_3
            };

            shader_glsl_add_src_param(
                ins,
                (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
                src_writemask,
                core::ptr::addr_of_mut!(div_param),
            );

            if mask_size > 1 as ::core::ffi::c_uint {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u]%s / vec%d(%s));\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    reg,
                    core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
                    mask_size,
                    core::ptr::addr_of_mut!(div_param.param_str) as *mut ::core::ffi::c_char,
                );
            } else {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u]%s / %s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                    reg,
                    core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(div_param.param_str) as *mut ::core::ffi::c_char,
                );
            }
        } else {
            shader_addline(
                buffer,
                b"ffp_texcoord[%u]%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                reg,
                core::ptr::addr_of_mut!(dst_swizzle) as *mut ::core::ffi::c_char,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_texdp3tex(ins: *const wined3d_shader_instruction) {
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut sampler_idx: ::core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: ::core::ptr::null_mut::<wined3d_string_buffer>(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut mask_size: UINT = 0;

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx as DWORD,
        sampler_idx as DWORD,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    mask_size = shader_glsl_get_write_mask_size(sample_function.coord_mask as DWORD) as UINT;

    match mask_size {
        1 => {
            shader_glsl_gen_sample_code(
                ins,
                sampler_idx,
                core::ptr::addr_of_mut!(sample_function),
                WINED3DSP_NOSWIZZLE,
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<wined3d_shader_texel_offset>(),
                b"dot(ffp_texcoord[%u].xyz, %s)\0".as_ptr() as *const core::ffi::c_char,
                sampler_idx,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            );
        }

        2 => {
            shader_glsl_gen_sample_code(
                ins,
                sampler_idx,
                core::ptr::addr_of_mut!(sample_function),
                WINED3DSP_NOSWIZZLE,
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<wined3d_shader_texel_offset>(),
                b"vec2(dot(ffp_texcoord[%u].xyz, %s), 0.0)\0".as_ptr() as *const core::ffi::c_char,
                sampler_idx,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            );
        }

        3 => {
            shader_glsl_gen_sample_code(
                ins,
                sampler_idx,
                core::ptr::addr_of_mut!(sample_function),
                WINED3DSP_NOSWIZZLE,
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<core::ffi::c_char>(),
                core::ptr::null::<wined3d_shader_texel_offset>(),
                b"vec3(dot(ffp_texcoord[%u].xyz, %s), 0.0, 0.0)\0".as_ptr() as *const core::ffi::c_char,
                sampler_idx,
                core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            );
        }

        _ => {
            FIXME!("Unexpected mask size %u\n", mask_size);
        }
    }

    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));
}

unsafe extern "C" fn shader_glsl_texdp3(ins: *const wined3d_shader_instruction) {
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut dstreg: ::core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dst_mask: DWORD = 0;
    let mut mask_size: ::core::ffi::c_uint = 0;

    dst_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(dst_mask);
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    if mask_size > 1 as ::core::ffi::c_uint {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"vec%d(dot(T%u.xyz, %s)));\n\0".as_ptr() as *const i8,
            mask_size,
            dstreg,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
        );
    } else {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"dot(T%u.xyz, %s));\n\0".as_ptr() as *const i8,
            dstreg,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
        );
    }
}

unsafe extern "C" fn shader_glsl_texdepth(ins: *const wined3d_shader_instruction) {
    let mut dst_param: glsl_dst_param = core::mem::zeroed();

    shader_glsl_add_dst_param(
        ins,
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        core::ptr::addr_of_mut!(dst_param),
    );

    /* Tests show that texdepth never returns anything below 0.0, and that r5.y is clamped to 1.0.
     * Negative input is accepted, -0.25 / -0.5 returns 0.5. GL should clamp gl_FragDepth to [0;1], but
     * this doesn't always work, so clamp the results manually. Whether or not the x value is clamped at 1
     * too is irrelevant, since if x = 0, any y value < 1.0 (and > 1.0 is not allowed) results in a result
     * >= 1.0 or < 0.0
     */
    shader_addline(
        (*(*ins).ctx).buffer,
        b"gl_FragDepth = clamp((%s.x / min(%s.y, 1.0)), 0.0, 1.0);\n\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!(dst_param.reg_name) as *mut i8,
        core::ptr::addr_of_mut!(dst_param.reg_name) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_texm3x2depth(ins: *const wined3d_shader_instruction) {
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut dstreg: ::core::ffi::c_uint = (*(*ins).dst.add(0 as usize)).reg.idx[0 as usize].offset;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0 as usize),
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    shader_addline(
        (*(*ins).ctx).buffer,
        b"tmp0.y = dot(T%u.xyz, %s);\n\0".as_ptr() as *const i8,
        dstreg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"gl_FragDepth = (tmp0.y == 0.0) ? 1.0 : clamp(tmp0.x / tmp0.y, 0.0, 1.0);\n\0".as_ptr() as *const i8,
    );
}

unsafe extern "C" fn shader_glsl_texm3x2pad(ins: *const wined3d_shader_instruction) {
    let src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let reg = (*(*ins).dst.offset(0 as isize)).reg.idx[0 as usize].offset;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        buffer,
        b"tmp0.x = dot(T%u.xyz, %s);\n\0".as_ptr() as *const i8,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
    );
}

unsafe extern "C" fn shader_glsl_texm3x3pad(ins: *const wined3d_shader_instruction) {
    let src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let tex_mx: *mut wined3d_shader_tex_mx = (*(*ins).ctx).tex_mx;
    let reg: u32 = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        buffer,
        b"tmp0.%c = dot(T%u.xyz, %s);\n\0".as_ptr() as *const i8,
        ('x' as i32 as u32).wrapping_add((*tex_mx).current_row),
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut i8,
    );
    let fresh41 = (*tex_mx).current_row;
    (*tex_mx).current_row = (*tex_mx).current_row.wrapping_add(1);
    (*tex_mx).texcoord_w[fresh41 as usize] = reg;
}

unsafe extern "C" fn shader_glsl_texm3x2tex(ins: *const wined3d_shader_instruction) {
    let src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let reg: ::core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        buffer,
        b"tmp0.y = dot(T%u.xyz, %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
    );

    shader_glsl_get_sample_function(
        (*ins).ctx,
        reg as DWORD,
        reg as DWORD,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );

    /* Sample the texture using the calculated coordinates */
    shader_glsl_gen_sample_code(
        ins,
        reg,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE,
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"tmp0.xy\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));
}

unsafe extern "C" fn shader_glsl_texm3x3tex(ins: *const wined3d_shader_instruction) {
    let src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let tex_mx: *mut wined3d_shader_tex_mx = (*(*ins).ctx).tex_mx;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let reg: core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut src0_param: glsl_src_param = core::mem::zeroed();

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"tmp0.z = dot(T%u.xyz, %s);\n\0".as_ptr() as *const core::ffi::c_char,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
    );

    /* Dependent read, not valid with conditional NP2 */
    shader_glsl_get_sample_function(
        (*ins).ctx,
        reg as DWORD,
        reg as DWORD,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );

    /* Sample the texture using the calculated coordinates */
    shader_glsl_gen_sample_code(
        ins,
        reg,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null(),
        b"tmp0.xyz\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));

    (*tex_mx).current_row = 0 as core::ffi::c_uint;
}

unsafe extern "C" fn shader_glsl_texm3x3(ins: *const wined3d_shader_instruction) {
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut tex_mx: *mut wined3d_shader_tex_mx = (*(*ins).ctx).tex_mx;
    let mut reg: ::core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut dst_mask: [::core::ffi::c_char; 6] = [0; 6];

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_glsl_get_write_mask(
        (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );
    shader_addline(
        (*(*ins).ctx).buffer,
        b"vec4(tmp0.xy, dot(T%u.xyz, %s), 1.0)%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(dst_mask) as *mut ::core::ffi::c_char,
    );

    (*tex_mx).current_row = 0;
}

unsafe extern "C" fn shader_glsl_texm3x3spec(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();
    let mut buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let mut tex_mx: *mut wined3d_shader_tex_mx = (*(*ins).ctx).tex_mx;
    let mut src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let mut reg: ::core::ffi::c_uint = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;
    let mut coord_mask: [::core::ffi::c_char; 6] = [0; 6];

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        src_mask,
        core::ptr::addr_of_mut!(src1_param),
    );

    /* Perform the last matrix multiply operation */
    shader_addline(
        buffer,
        b"tmp0.z = dot(T%u.xyz, %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
    );
    /* Reflection calculation */
    shader_addline(
        buffer,
        b"tmp0.xyz = -reflect((%s), normalize(tmp0.xyz));\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
    );

    /* Dependent read, not valid with conditional NP2 */
    shader_glsl_get_sample_function(
        (*ins).ctx,
        reg as DWORD,
        reg as DWORD,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_write_mask_to_str(
        sample_function.coord_mask as DWORD,
        core::ptr::addr_of_mut!(coord_mask) as *mut ::core::ffi::c_char,
    );

    /* Sample the texture */
    shader_glsl_gen_sample_code(
        ins,
        reg,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE,
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"tmp0%s\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(coord_mask) as *mut ::core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));

    (*tex_mx).current_row = 0;
}

unsafe extern "C" fn shader_glsl_texm3x3vspec(ins: *const wined3d_shader_instruction) {
    let buffer: *mut wined3d_string_buffer = (*(*ins).ctx).buffer;
    let tex_mx: *mut wined3d_shader_tex_mx = (*(*ins).ctx).tex_mx;
    let src_mask: DWORD = WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1 | WINED3DSP_WRITEMASK_2;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let reg: ::core::ffi::c_uint = (*(*ins).dst.add(0)).reg.idx[0].offset;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut coord_mask: [::core::ffi::c_char; 6] = [0; 6];

    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0),
        src_mask,
        core::ptr::addr_of_mut!(src0_param),
    );

    /* Perform the last matrix multiply operation */
    shader_addline(
        buffer,
        b"tmp0.z = dot(vec3(T%u), vec3(%s));\n\0".as_ptr() as *const ::core::ffi::c_char,
        reg,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
    );

    /* Construct the eye-ray vector from w coordinates */
    shader_addline(
        buffer,
        b"tmp1.xyz = normalize(vec3(ffp_texcoord[%u].w, ffp_texcoord[%u].w, ffp_texcoord[%u].w));\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
        (*tex_mx).texcoord_w[0],
        (*tex_mx).texcoord_w[1],
        reg,
    );
    shader_addline(
        buffer,
        b"tmp0.xyz = -reflect(tmp1.xyz, normalize(tmp0.xyz));\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    /* Dependent read, not valid with conditional NP2 */
    shader_glsl_get_sample_function(
        (*ins).ctx,
        reg as DWORD,
        reg as DWORD,
        0,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_write_mask_to_str(
        sample_function.coord_mask as DWORD,
        core::ptr::addr_of_mut!(coord_mask) as *mut ::core::ffi::c_char,
    );

    /* Sample the texture using the calculated coordinates */
    shader_glsl_gen_sample_code(
        ins,
        reg,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE,
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"tmp0%s\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(coord_mask) as *mut ::core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));

    (*tex_mx).current_row = 0;
}

unsafe extern "C" fn shader_glsl_texbem(ins: *const wined3d_shader_instruction) {
    let priv_0: *const shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *const shader_glsl_ctx_priv;
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: core::ptr::null_mut(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut coord_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut sampler_idx: core::ffi::c_uint;
    let mut mask: DWORD;
    let mut coord_mask: [core::ffi::c_char; 6] = [0; 6];

    sampler_idx = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset;

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx as DWORD,
        sampler_idx as DWORD,
        0 as uint32_t,
        &mut sample_function,
    );
    mask = sample_function.coord_mask as DWORD;

    shader_glsl_write_mask_to_str(mask, coord_mask.as_mut_ptr());

    if ((*(*priv_0).cur_ps_args).projected()
        & ((1 as core::ffi::c_uint) << sampler_idx))
        != 0
    {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"T%u%s /= T%u.w;\n\0".as_ptr() as *const core::ffi::c_char,
            sampler_idx,
            coord_mask.as_mut_ptr(),
            sampler_idx,
        );
    }

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1,
        &mut coord_param,
    );

    shader_glsl_gen_sample_code(
        ins,
        sampler_idx,
        &mut sample_function,
        WINED3DSP_NOSWIZZLE,
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"T%u%s + vec4(bumpenv_mat%u * %s, 0.0, 0.0)%s\0".as_ptr() as *const core::ffi::c_char,
        sampler_idx,
        coord_mask.as_mut_ptr(),
        sampler_idx,
        coord_param.param_str.as_mut_ptr(),
        coord_mask.as_mut_ptr(),
    );

    if (*ins).handler_idx as core::ffi::c_uint == WINED3DSIH_TEXBEML as core::ffi::c_uint {
        let mut luminance_param: glsl_src_param = glsl_src_param {
            param_str: [0; 200],
        };
        let mut dst_param: glsl_dst_param = glsl_dst_param {
            reg_name: [0; 150],
            mask_str: [0; 6],
        };

        shader_glsl_add_src_param(
            ins,
            (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
            WINED3DSP_WRITEMASK_2,
            &mut luminance_param,
        );
        shader_glsl_add_dst_param(
            ins,
            (*ins).dst.offset(0 as isize) as *const wined3d_shader_dst_param,
            &mut dst_param,
        );

        shader_addline(
            (*(*ins).ctx).buffer,
            b"%s%s *= (%s * bumpenv_lum_scale%u + bumpenv_lum_offset%u);\n\0".as_ptr()
                as *const core::ffi::c_char,
            dst_param.reg_name.as_mut_ptr(),
            dst_param.mask_str.as_mut_ptr(),
            luminance_param.param_str.as_mut_ptr(),
            sampler_idx,
            sampler_idx,
        );
    }

    shader_glsl_release_sample_function((*ins).ctx, &mut sample_function);
}

unsafe extern "C" fn shader_glsl_bem(ins: *const wined3d_shader_instruction) {
    let sampler_idx: ::core::ffi::c_uint =
        (*(*ins).dst.add(0)).reg.idx[0].offset;
    let mut src0_param: glsl_src_param = core::mem::zeroed();
    let mut src1_param: glsl_src_param = core::mem::zeroed();

    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(0) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.add(1) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src1_param),
    );

    shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    shader_addline(
        (*(*ins).ctx).buffer,
        b"%s + bumpenv_mat%u * %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
        sampler_idx,
        core::ptr::addr_of_mut!(src1_param.param_str) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_texreg2ar(ins: *const wined3d_shader_instruction) {
    let mut priv_: *mut shader_glsl_ctx_priv =
        (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let mut sampler_idx: DWORD = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset as DWORD;
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: core::ptr::null_mut::<wined3d_string_buffer>(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut reg_name: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();

    reg_name = string_buffer_get((*priv_).string_buffers);
    shader_glsl_get_register_name(
        core::ptr::addr_of!((*(*ins).src.offset(0 as isize)).reg),
        (*(*ins).src.offset(0 as isize)).reg.data_type,
        reg_name,
        core::ptr::null_mut::<BOOL>(),
        (*ins).ctx,
    );

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx,
        sampler_idx,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_gen_sample_code(
        ins,
        sampler_idx as core::ffi::c_uint,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE as DWORD,
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"%s.wx\0".as_ptr() as *const core::ffi::c_char,
        (*reg_name).buffer,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));

    string_buffer_release((*priv_).string_buffers, reg_name);
}

unsafe extern "C" fn shader_glsl_texreg2gb(ins: *const wined3d_shader_instruction) {
    let priv_0: *mut shader_glsl_ctx_priv = (*(*ins).ctx).backend_data as *mut shader_glsl_ctx_priv;
    let sampler_idx: DWORD = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset as DWORD;
    let mut sample_function: glsl_sample_function = core::mem::zeroed();
    let mut reg_name: *mut wined3d_string_buffer = core::ptr::null_mut();

    reg_name = string_buffer_get((*priv_0).string_buffers);
    shader_glsl_get_register_name(
        core::ptr::addr_of!((*(*ins).src.offset(0 as isize)).reg),
        (*(*ins).src.offset(0 as isize)).reg.data_type,
        reg_name,
        core::ptr::null_mut::<BOOL>(),
        (*ins).ctx,
    );

    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx,
        sampler_idx,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_gen_sample_code(
        ins,
        sampler_idx as core::ffi::c_uint,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE as DWORD,
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<core::ffi::c_char>(),
        core::ptr::null::<wined3d_shader_texel_offset>(),
        b"%s.yz\0".as_ptr() as *const core::ffi::c_char,
        (*reg_name).buffer,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));

    string_buffer_release((*priv_0).string_buffers, reg_name);
}

unsafe extern "C" fn shader_glsl_texreg2rgb(ins: *const wined3d_shader_instruction) {
    let sampler_idx: DWORD = (*(*ins).dst.offset(0 as isize))
        .reg
        .idx[0 as usize]
        .offset as DWORD;
    let mut sample_function: glsl_sample_function = glsl_sample_function {
        name: core::ptr::null_mut(),
        coord_mask: 0,
        deriv_mask: 0,
        data_type: WINED3D_DATA_FLOAT,
        output_single_component: 0,
        offset_size: 0,
    };
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };

    /* Dependent read, not valid with conditional NP2 */
    shader_glsl_get_sample_function(
        (*ins).ctx,
        sampler_idx,
        sampler_idx,
        0 as uint32_t,
        core::ptr::addr_of_mut!(sample_function),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        sample_function.coord_mask as DWORD,
        core::ptr::addr_of_mut!(src0_param),
    );

    shader_glsl_gen_sample_code(
        ins,
        sampler_idx as ::core::ffi::c_uint,
        core::ptr::addr_of_mut!(sample_function),
        WINED3DSP_NOSWIZZLE,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null(),
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(src0_param.param_str) as *mut ::core::ffi::c_char,
    );
    shader_glsl_release_sample_function((*ins).ctx, core::ptr::addr_of_mut!(sample_function));
}

unsafe extern "C" fn shader_glsl_texkill(ins: *const wined3d_shader_instruction) {
    if (*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int
        >= 4 as ::core::ffi::c_int
    {
        shader_glsl_generate_condition(ins);
        shader_addline(
            (*(*ins).ctx).buffer,
            b"    discard;\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        let mut dst_param: glsl_dst_param = glsl_dst_param {
            reg_name: [0; 150],
            mask_str: [0; 6],
        };

        /* The argument is a destination parameter, and no writemasks are allowed */
        shader_glsl_add_dst_param(
            ins,
            (*ins).dst.add(0 as usize) as *const wined3d_shader_dst_param,
            core::ptr::addr_of_mut!(dst_param),
        );

        /* 2.0 shaders compare all 4 components in texkill. */
        if (*(*(*ins).ctx).reg_maps).shader_version.major as ::core::ffi::c_int
            >= 2 as ::core::ffi::c_int
        {
            shader_addline(
                (*(*ins).ctx).buffer,
                b"if (any(lessThan(%s.xyzw, vec4(0.0)))) discard;\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_param.reg_name) as *mut ::core::ffi::c_char,
            );
        }
        /* 1.x shaders only compare the first 3 components, probably due to
         * the nature of the texkill instruction as a tex* instruction, and
         * phase, which kills all .w components. Even if all 4 components are
         * defined, only the first 3 are used. */
        else {
            shader_addline(
                (*(*ins).ctx).buffer,
                b"if (any(lessThan(%s.xyz, vec3(0.0)))) discard;\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                core::ptr::addr_of_mut!(dst_param.reg_name) as *mut ::core::ffi::c_char,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_dp2add(ins: *const wined3d_shader_instruction) {
    let mut src0_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src1_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut src2_param: glsl_src_param = glsl_src_param {
        param_str: [0; 200],
    };
    let mut write_mask: DWORD = 0;
    let mut mask_size: core::ffi::c_uint = 0;

    write_mask = shader_glsl_append_dst((*(*ins).ctx).buffer, ins);
    mask_size = shader_glsl_get_write_mask_size(write_mask);

    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(0 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src0_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(1 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0 | WINED3DSP_WRITEMASK_1,
        core::ptr::addr_of_mut!(src1_param),
    );
    shader_glsl_add_src_param(
        ins,
        (*ins).src.offset(2 as isize) as *const wined3d_shader_src_param,
        WINED3DSP_WRITEMASK_0,
        core::ptr::addr_of_mut!(src2_param),
    );

    if mask_size > 1 as core::ffi::c_uint {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"vec%d(dot(%s, %s) + %s));\n\0".as_ptr() as *const core::ffi::c_char,
            mask_size,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!(src2_param.param_str) as *mut core::ffi::c_char,
        );
    } else {
        shader_addline(
            (*(*ins).ctx).buffer,
            b"dot(%s, %s) + %s);\n\0".as_ptr() as *const core::ffi::c_char,
            core::ptr::addr_of_mut!(src0_param.param_str) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!(src1_param.param_str) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!(src2_param.param_str) as *mut core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_input_pack(
    shader: *const wined3d_shader,
    buffer: *mut wined3d_string_buffer,
    input_signature: *const wined3d_shader_signature,
    reg_maps: *const wined3d_shader_reg_maps,
    args: *const ps_compile_args,
    gl_info: *const wined3d_gl_info,
    unroll: BOOL,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*input_signature).element_count {
        let input: *const wined3d_shader_signature_element =
            (*input_signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;
        let mut semantic_name: *const ::core::ffi::c_char =
            ::core::ptr::null::<::core::ffi::c_char>();
        let mut semantic_idx: UINT = 0;
        let mut reg_mask: [::core::ffi::c_char; 6] =
            [0; 6];

        /* Unused */
        if ((*reg_maps).input_registers as ::core::ffi::c_uint
            & ((1 as ::core::ffi::c_uint) << (*input).register_idx))
            != 0
        {
            semantic_name = (*input).semantic_name;
            semantic_idx = (*input).semantic_idx as UINT;
            shader_glsl_write_mask_to_str(
                (*input).mask as DWORD,
                &raw mut reg_mask as *mut ::core::ffi::c_char,
            );

            if (*args).vp_mode as ::core::ffi::c_uint
                == WINED3D_VP_MODE_SHADER as ::core::ffi::c_uint
            {
                if (*input).sysval_semantic as ::core::ffi::c_uint
                    == WINED3D_SV_POSITION as ::core::ffi::c_uint
                    && semantic_idx == 0
                {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = vpos%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                } else if (*args).pointsprite() as ::core::ffi::c_int != 0
                    && shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_TEXCOORD) != 0
                {
                    shader_addline(
                        buffer,
                        b"ps_in[%u] = vec4(gl_PointCoord.xy, 0.0, 0.0);\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*input).register_idx,
                    );
                } else if (*input).sysval_semantic as ::core::ffi::c_uint
                    == WINED3D_SV_IS_FRONT_FACE as ::core::ffi::c_uint
                {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = uintBitsToFloat(gl_FrontFacing ? 0xffffffffu : 0u);\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*input).register_idx,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                } else if (*input).sysval_semantic as ::core::ffi::c_uint
                    == WINED3D_SV_SAMPLE_INDEX as ::core::ffi::c_uint
                {
                    if (*gl_info).supported[ARB_SAMPLE_SHADING as usize] != 0 {
                        shader_addline(
                            buffer,
                            b"ps_in[%u]%s = intBitsToFloat(gl_SampleID);\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*input).register_idx,
                            &raw mut reg_mask as *mut ::core::ffi::c_char,
                        );
                    } else {
                        FIXME!("ARB_sample_shading is not supported.\n");
                    }
                } else if (*input).sysval_semantic as ::core::ffi::c_uint
                    == WINED3D_SV_RENDER_TARGET_ARRAY_INDEX as ::core::ffi::c_uint
                    && semantic_idx == 0
                {
                    if (*gl_info).supported[ARB_FRAGMENT_LAYER_VIEWPORT as usize] != 0 {
                        shader_addline(
                            buffer,
                            b"ps_in[%u]%s = intBitsToFloat(gl_Layer);\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*input).register_idx,
                            &raw mut reg_mask as *mut ::core::ffi::c_char,
                        );
                    } else {
                        FIXME!("ARB_fragment_layer_viewport is not supported.\n");
                    }
                } else if (*input).sysval_semantic as ::core::ffi::c_uint
                    == WINED3D_SV_VIEWPORT_ARRAY_INDEX as ::core::ffi::c_uint
                    && semantic_idx == 0
                {
                    if (*gl_info).supported[ARB_VIEWPORT_ARRAY as usize] != 0 {
                        shader_addline(
                            buffer,
                            b"ps_in[%u]%s = intBitsToFloat(gl_ViewportIndex);\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*input).register_idx,
                            &raw mut reg_mask as *mut ::core::ffi::c_char,
                        );
                    } else {
                        FIXME!("ARB_viewport_array is not supported.\n");
                    }
                } else {
                    if (*input).sysval_semantic as u64 != 0 {
                        FIXME!(
                            "Unhandled sysval semantic %#x.\n",
                            (*input).sysval_semantic as ::core::ffi::c_uint
                        );
                    }
                    shader_addline(
                        buffer,
                        if unroll != 0 {
                            b"ps_in[%u]%s = %s%u%s;\n\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"ps_in[%u]%s = %s[%u]%s;\n\0" as *const u8
                                as *const ::core::ffi::c_char
                        },
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        shader_glsl_shader_input_name(gl_info),
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                }
            } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_TEXCOORD) != 0 {
                if (*args).pointsprite() != 0 {
                    shader_addline(
                        buffer,
                        b"ps_in[%u] = vec4(gl_PointCoord.xy, 0.0, 0.0);\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                    );
                } else if (*args).vp_mode as ::core::ffi::c_uint
                    == WINED3D_VP_MODE_NONE as ::core::ffi::c_uint
                    && (*args).texcoords_initialized as ::core::ffi::c_uint
                        & ((1 as ::core::ffi::c_uint) << semantic_idx)
                        != 0
                {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = %s[%u]%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        if needs_legacy_glsl_syntax(gl_info) != 0 {
                            b"gl_TexCoord\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"ffp_varying_texcoord\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        semantic_idx,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                } else {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = vec4(0.0, 0.0, 0.0, 0.0)%s;\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                }
            } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_COLOR) != 0 {
                if semantic_idx == 0 {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = vec4(ffp_varying_diffuse)%s;\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                } else if semantic_idx == 1 as UINT {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = vec4(ffp_varying_specular)%s;\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                } else {
                    shader_addline(
                        buffer,
                        b"ps_in[%u]%s = vec4(0.0, 0.0, 0.0, 0.0)%s;\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                        &raw mut reg_mask as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                shader_addline(
                    buffer,
                    b"ps_in[%u]%s = vec4(0.0, 0.0, 0.0, 0.0)%s;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*shader).u.ps.input_reg_map[(*input).register_idx as usize],
                    &raw mut reg_mask as *mut ::core::ffi::c_char,
                    &raw mut reg_mask as *mut ::core::ffi::c_char,
                );
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn add_glsl_program_entry(priv_: *mut shader_glsl_priv, entry: *mut glsl_shader_prog_link) {
    let mut key: glsl_program_key = glsl_program_key {
        vs_id: 0,
        hs_id: 0,
        ds_id: 0,
        gs_id: 0,
        ps_id: 0,
        cs_id: 0,
    };
    key.vs_id = (*entry).vs.id;
    key.hs_id = (*entry).hs.id;
    key.ds_id = (*entry).ds.id;
    key.gs_id = (*entry).gs.id;
    key.ps_id = (*entry).ps.id;
    key.cs_id = (*entry).cs.id;

    if wine_rb_put(
        core::ptr::addr_of_mut!((*priv_).program_lookup),
        core::ptr::addr_of_mut!(key) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*entry).program_lookup_entry),
    ) == -1
    {
        ERR!("Failed to insert program entry.\n");
    }
}

unsafe extern "C" fn get_glsl_program_entry(
    priv_0: *const shader_glsl_priv,
    key: *const glsl_program_key,
) -> *mut glsl_shader_prog_link {
    let mut entry: *mut wine_rb_entry;
    entry = wine_rb_get(
        core::ptr::addr_of!((*priv_0).program_lookup) as *const wine_rb_tree,
        key as *const core::ffi::c_void,
    );
    return if !entry.is_null() {
        (entry as *mut u8).offset(-(core::mem::offset_of!(glsl_shader_prog_link, program_lookup_entry) as isize))
            as *mut glsl_shader_prog_link
    } else {
        core::ptr::null_mut::<glsl_shader_prog_link>()
    };
}

unsafe extern "C" fn delete_glsl_program_entry(
    priv_0: *mut shader_glsl_priv,
    gl_info: *const wined3d_gl_info,
    entry: *mut glsl_shader_prog_link,
) {
    wine_rb_remove(
        core::ptr::addr_of_mut!((*priv_0).program_lookup),
        core::ptr::addr_of_mut!((*entry).program_lookup_entry),
    );

    ((*gl_info).gl_ops.ext.p_glDeleteProgram.unwrap_unchecked())((*entry).id);
    if (*entry).vs.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).vs.shader_entry));
    }
    if (*entry).hs.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).hs.shader_entry));
    }
    if (*entry).ds.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).ds.shader_entry));
    }
    if (*entry).gs.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).gs.shader_entry));
    }
    if (*entry).ps.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).ps.shader_entry));
    }
    if (*entry).cs.id != 0 {
        list_remove(core::ptr::addr_of_mut!((*entry).cs.shader_entry));
    }
    free(entry as *mut core::ffi::c_void);
}

unsafe extern "C" fn shader_glsl_setup_vs3_output(
    priv_: *mut shader_glsl_priv,
    gl_info: *const wined3d_gl_info,
    map: *const u32,
    input_signature: *const wined3d_shader_signature,
    reg_maps_in: *const wined3d_shader_reg_maps,
    output_signature: *const wined3d_shader_signature,
    reg_maps_out: *const wined3d_shader_reg_maps,
) {
    let destination: *mut wined3d_string_buffer =
        string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
    let out_array_name: *const i8 = shader_glsl_shader_output_name(gl_info);
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_).shader_buffer);
    let in_count: u32 = vec4_varyings(3, gl_info);
    let max_varyings: u32 = if needs_legacy_glsl_syntax(gl_info) != 0 {
        in_count.wrapping_add(2)
    } else {
        in_count
    };
    let mut in_idx: u32;
    let mut set: *mut DWORD = core::ptr::null_mut();
    let mut i: u32;
    let mut j: u32;
    let mut reg_mask: [i8; 6] = [0; 6];

    set = calloc((max_varyings as usize) as _, (core::mem::size_of::<DWORD>() as usize) as _)
        as *mut DWORD;

    i = 0;
    while i < (*input_signature).element_count {
        let input: *const wined3d_shader_signature_element =
            (*input_signature).elements.offset(i as isize);

        'body: {
            if ((*reg_maps_in).input_registers & (1 << (*input).register_idx))
                == 0
            {
                break 'body;
            }

            in_idx = *map.offset((*input).register_idx as isize);
            /* Declared, but not read register */
            if in_idx == !0 {
                break 'body;
            }
            if in_idx >= max_varyings {
                FIXME!("More input varyings declared than supported, expect issues.\n");
                break 'body;
            }

            if in_idx == in_count {
                string_buffer_sprintf(
                    destination,
                    b"gl_FrontColor\0".as_ptr() as *const i8,
                );
            } else if in_idx == in_count.wrapping_add(1) {
                string_buffer_sprintf(
                    destination,
                    b"gl_FrontSecondaryColor\0".as_ptr() as *const i8,
                );
            } else {
                string_buffer_sprintf(
                    destination,
                    b"%s[%u]\0".as_ptr() as *const i8,
                    out_array_name,
                    in_idx,
                );
            }

            if *set.offset(in_idx as isize) == 0 {
                *set.offset(in_idx as isize) = !0 as DWORD;
            }

            j = 0;
            while j < (*output_signature).element_count {
                let output: *const wined3d_shader_signature_element =
                    (*output_signature).elements.offset(j as isize);
                let mut mask: DWORD = 0;

                'jbody: {
                    if ((*reg_maps_out).output_registers
                        & (1 << (*output).register_idx))
                        == 0
                        || (*input).semantic_idx != (*output).semantic_idx
                        || strcmp((*input).semantic_name, (*output).semantic_name)
                            != 0
                        || {
                            mask = ((*input).mask & (*output).mask) as DWORD;
                            mask == 0
                        }
                    {
                        break 'jbody;
                    }

                    if *set.offset(in_idx as isize) == !0 {
                        *set.offset(in_idx as isize) = 0 as DWORD;
                    }
                    *set.offset(in_idx as isize) |= mask
                        & (*reg_maps_out).u.output_registers_mask[(*output).register_idx as usize]
                            as DWORD;
                    shader_glsl_write_mask_to_str(mask, core::ptr::addr_of_mut!(reg_mask) as *mut i8);

                    shader_addline(
                        buffer,
                        b"%s%s = outputs[%u]%s;\n\0".as_ptr() as *const i8,
                        (*destination).buffer,
                        core::ptr::addr_of_mut!(reg_mask) as *mut i8,
                        (*output).register_idx,
                        core::ptr::addr_of_mut!(reg_mask) as *mut i8,
                    );
                }

                j = j.wrapping_add(1);
            }
        }

        i = i.wrapping_add(1);
    }

    i = 0;
    while i < max_varyings {
        let mut size: u32;

        'ibody: {
            if *set.offset(i as isize) == 0
                || *set.offset(i as isize) == WINED3DSP_WRITEMASK_ALL
            {
                break 'ibody;
            }

            if *set.offset(i as isize) == !0 {
                *set.offset(i as isize) = 0 as DWORD;
            }

            size = 0;
            if (*set.offset(i as isize) & WINED3DSP_WRITEMASK_0) == 0 {
                reg_mask[size as usize] = b'x' as i8;
                size = size.wrapping_add(1);
            }
            if (*set.offset(i as isize) & WINED3DSP_WRITEMASK_1) == 0 {
                reg_mask[size as usize] = b'y' as i8;
                size = size.wrapping_add(1);
            }
            if (*set.offset(i as isize) & WINED3DSP_WRITEMASK_2) == 0 {
                reg_mask[size as usize] = b'z' as i8;
                size = size.wrapping_add(1);
            }
            if (*set.offset(i as isize) & WINED3DSP_WRITEMASK_3) == 0 {
                reg_mask[size as usize] = b'w' as i8;
                size = size.wrapping_add(1);
            }
            reg_mask[size as usize] = 0;

            if i == in_count {
                string_buffer_sprintf(
                    destination,
                    b"gl_FrontColor\0".as_ptr() as *const i8,
                );
            } else if i == in_count.wrapping_add(1) {
                string_buffer_sprintf(
                    destination,
                    b"gl_FrontSecondaryColor\0".as_ptr() as *const i8,
                );
            } else {
                string_buffer_sprintf(
                    destination,
                    b"%s[%u]\0".as_ptr() as *const i8,
                    out_array_name,
                    i,
                );
            }

            if size == 1 {
                shader_addline(
                    buffer,
                    b"%s.%s = 0.0;\n\0".as_ptr() as *const i8,
                    (*destination).buffer,
                    core::ptr::addr_of_mut!(reg_mask) as *mut i8,
                );
            } else {
                shader_addline(
                    buffer,
                    b"%s.%s = vec%u(0.0);\n\0".as_ptr() as *const i8,
                    (*destination).buffer,
                    core::ptr::addr_of_mut!(reg_mask) as *mut i8,
                    size,
                );
            }
        }

        i = i.wrapping_add(1);
    }

    free(set as *mut core::ffi::c_void);
    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), destination);
}

unsafe extern "C" fn shader_glsl_setup_sm4_shader_output(
    priv_0: *mut shader_glsl_priv,
    input_count: u32,
    output_signature: *const wined3d_shader_signature,
    reg_maps_out: *const wined3d_shader_reg_maps,
    output_variable_name: *const i8,
    rasterizer_setup: BOOL,
) {
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let mut reg_mask: [i8; 6] = [0; 6];
    let mut i: u32;

    i = 0;
    while i < (*output_signature).element_count {
        let output: *const wined3d_shader_signature_element =
            (*output_signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;

        'body: {
            if (*reg_maps_out).output_registers as u32
                & (1 << (*output).register_idx) as u32
                == 0
            {
                break 'body;
            }

            if (*output).stream_idx != 0 {
                break 'body;
            }

            if (*output).register_idx >= input_count {
                break 'body;
            }

            shader_glsl_write_mask_to_str(
                (*output).mask as DWORD,
                core::ptr::addr_of_mut!(reg_mask) as *mut i8,
            );

            shader_addline(
                buffer,
                if rasterizer_setup != 0 {
                    b"%s.reg%u%s = outputs[%u]%s;\n\0".as_ptr() as *const i8
                } else {
                    b"%s.reg[%u]%s = outputs[%u]%s;\n\0".as_ptr() as *const i8
                },
                output_variable_name,
                (*output).register_idx,
                core::ptr::addr_of_mut!(reg_mask) as *mut i8,
                (*output).register_idx,
                core::ptr::addr_of_mut!(reg_mask) as *mut i8,
            );
        }

        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_generate_clip_or_cull_distances(
    buffer: *mut wined3d_string_buffer,
    element: *const wined3d_shader_signature_element,
    clip_or_cull_distance_mask: DWORD,
) {
    let mut i: ::core::ffi::c_uint;
    let mut clip_or_cull_index: ::core::ffi::c_uint;
    let name: *const ::core::ffi::c_char;
    let mut reg_mask: [::core::ffi::c_char; 6] = [0; 6];

    name = if (*element).sysval_semantic as ::core::ffi::c_uint
        == WINED3D_SV_CLIP_DISTANCE as ::core::ffi::c_uint
    {
        b"Clip\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"Cull\0" as *const u8 as *const ::core::ffi::c_char
    };
    /* Assign consecutive indices starting from 0. */
    clip_or_cull_index = if (*element).semantic_idx != 0 {
        wined3d_popcount(
            (clip_or_cull_distance_mask as ::core::ffi::c_uint)
                & (0xf as ::core::ffi::c_uint),
        )
    } else {
        0 as ::core::ffi::c_uint
    };
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        if ((*element).mask & (WINED3DSP_WRITEMASK_0 << i)) == 0 {
            // The C is a `for (...; ++i)`: `continue` still steps.
            i = i.wrapping_add(1);
            continue;
        }

        shader_glsl_write_mask_to_str(
            WINED3DSP_WRITEMASK_0 << i,
            core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"gl_%sDistance[%u] = outputs[%u]%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
            name,
            clip_or_cull_index,
            (*element).register_idx,
            core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
        );
        clip_or_cull_index = clip_or_cull_index.wrapping_add(1);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_setup_sm3_rasterizer_input(
    priv_: *mut shader_glsl_priv,
    gl_info: *const wined3d_gl_info,
    map: *const ::core::ffi::c_uint,
    input_signature: *const wined3d_shader_signature,
    reg_maps_in: *const wined3d_shader_reg_maps,
    input_count: ::core::ffi::c_uint,
    output_signature: *const wined3d_shader_signature,
    reg_maps_out: *const wined3d_shader_reg_maps,
    per_vertex_point_size: BOOL,
) {
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_).shader_buffer);
    let mut semantic_name: *const ::core::ffi::c_char = core::ptr::null();
    let mut semantic_idx: ::core::ffi::c_uint = 0;
    let mut reg_mask: [::core::ffi::c_char; 6] = [0; 6];
    let mut i: ::core::ffi::c_uint = 0;

    /* First, sort out position and point size system values. */
    i = 0 as ::core::ffi::c_uint;
    while i < (*output_signature).element_count {
        let output: *const wined3d_shader_signature_element =
            (*output_signature).elements.offset(i as isize);

        'body: {
            if ((*reg_maps_out).output_registers as ::core::ffi::c_uint
                & ((1 as ::core::ffi::c_uint) << (*output).register_idx))
                == 0
            {
                break 'body;
            }

            if (*output).stream_idx != 0 {
                break 'body;
            }

            semantic_name = (*output).semantic_name;
            semantic_idx = (*output).semantic_idx;
            shader_glsl_write_mask_to_str(
                (*output).mask as DWORD,
                core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
            );

            if (*output).sysval_semantic as ::core::ffi::c_uint
                == WINED3D_SV_POSITION as ::core::ffi::c_uint
                && semantic_idx == 0
            {
                shader_addline(
                    buffer,
                    b"gl_Position%s = outputs[%u]%s;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
                    (*output).register_idx,
                    core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
                );
            } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_PSIZE as ::core::ffi::c_uint) != 0
                && per_vertex_point_size != 0
            {
                shader_addline(
                    buffer,
                    b"gl_PointSize = clamp(outputs[%u].%c, ffp_point.size_min, ffp_point.size_max);\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*output).register_idx,
                    reg_mask[1 as usize] as ::core::ffi::c_int,
                );
            } else if (*output).sysval_semantic as ::core::ffi::c_uint
                == WINED3D_SV_RENDER_TARGET_ARRAY_INDEX as ::core::ffi::c_uint
                && semantic_idx == 0
            {
                shader_addline(
                    buffer,
                    b"gl_Layer = floatBitsToInt(outputs[%u])%s;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*output).register_idx,
                    core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
                );
            } else if (*output).sysval_semantic as ::core::ffi::c_uint
                == WINED3D_SV_VIEWPORT_ARRAY_INDEX as ::core::ffi::c_uint
                && semantic_idx == 0
            {
                shader_addline(
                    buffer,
                    b"gl_ViewportIndex = floatBitsToInt(outputs[%u])%s;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*output).register_idx,
                    core::ptr::addr_of_mut!(reg_mask) as *mut ::core::ffi::c_char,
                );
            } else if (*output).sysval_semantic as ::core::ffi::c_uint
                == WINED3D_SV_CLIP_DISTANCE as ::core::ffi::c_uint
            {
                shader_glsl_generate_clip_or_cull_distances(
                    buffer,
                    output,
                    (*reg_maps_out).clip_distance_mask(),
                );
            } else if (*output).sysval_semantic as ::core::ffi::c_uint
                == WINED3D_SV_CULL_DISTANCE as ::core::ffi::c_uint
            {
                shader_glsl_generate_clip_or_cull_distances(
                    buffer,
                    output,
                    (*reg_maps_out).cull_distance_mask(),
                );
            } else if (*output).sysval_semantic as ::core::ffi::c_uint != 0 {
                FIXME!(
                    "Unhandled sysval semantic %#x.\n",
                    (*output).sysval_semantic as ::core::ffi::c_uint
                );
            }
        }

        i = i.wrapping_add(1);
    }

    /* Then, setup the pixel shader input. */
    if ((*reg_maps_out).shader_version.major as ::core::ffi::c_int)
        < 4 as ::core::ffi::c_int
    {
        shader_glsl_setup_vs3_output(
            priv_,
            gl_info,
            map,
            input_signature,
            reg_maps_in,
            output_signature,
            reg_maps_out,
        );
    } else {
        shader_glsl_setup_sm4_shader_output(
            priv_,
            input_count,
            output_signature,
            reg_maps_out,
            b"shader_out\0" as *const u8 as *const ::core::ffi::c_char,
            (TRUE) as BOOL,
        );
    }
}

unsafe extern "C" fn shader_glsl_generate_vs3_rasterizer_input_setup(
    priv_0: *mut shader_glsl_priv,
    vs: *const wined3d_shader,
    ps: *const wined3d_shader,
    per_vertex_point_size: BOOL,
    flatshading: BOOL,
    gl_info: *const wined3d_gl_info,
) -> GLuint {
    let legacy_syntax: BOOL = needs_legacy_glsl_syntax(gl_info);
    let mut ps_major: DWORD = if !ps.is_null() {
        (*ps).reg_maps.shader_version.major as DWORD
    } else {
        0 as DWORD
    };
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let mut semantic_name: *const core::ffi::c_char = core::ptr::null();
    let mut semantic_idx: UINT = 0;
    let mut reg_mask: [core::ffi::c_char; 6] = [0; 6];
    let mut i: core::ffi::c_uint = 0;
    let mut ret: GLuint = 0;

    string_buffer_clear(buffer);

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_addline(buffer, b"invariant gl_Position;\n\0".as_ptr() as *const core::ffi::c_char);

    if per_vertex_point_size != 0 {
        shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float size_min;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float size_max;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"} ffp_point;\n\0".as_ptr() as *const core::ffi::c_char);
    }

    if ps_major < 3 as DWORD {
        let mut colors_written_mask: [DWORD; 2] = [0; 2];
        let mut texcoords_written_mask: [DWORD; (WINED3D_MAX_FFP_TEXTURES as _)] = [0; (WINED3D_MAX_FFP_TEXTURES as _)];

        if legacy_syntax == 0 {
            declare_out_varying(
                gl_info,
                buffer,
                flatshading,
                b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char,
            );
            declare_out_varying(
                gl_info,
                buffer,
                flatshading,
                b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char,
            );
            declare_out_varying(
                gl_info,
                buffer,
                (FALSE) as BOOL,
                b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char,
                WINED3D_MAX_FFP_TEXTURES,
            );
            declare_out_varying(
                gl_info,
                buffer,
                (FALSE) as BOOL,
                b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char,
            );
        }

        shader_addline(
            buffer,
            b"void setup_vs_output(in vec4 outputs[%u])\n{\n\0".as_ptr() as *const core::ffi::c_char,
            (*(*vs).limits).packed_output,
        );

        i = 0 as core::ffi::c_uint;
        while i < (*vs).output_signature.element_count {
            let output: *const wined3d_shader_signature_element =
                (*vs).output_signature.elements.offset(i as isize);
            let mut write_mask: DWORD = 0;

            if !(((*vs).reg_maps.output_registers as core::ffi::c_uint
                & ((1 as core::ffi::c_uint) << (*output).register_idx))
                == 0)
            {
                semantic_name = (*output).semantic_name;
                semantic_idx = (*output).semantic_idx as UINT;
                write_mask = (*output).mask as DWORD;
                shader_glsl_write_mask_to_str(write_mask, core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char);

                if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_COLOR) != 0
                    && semantic_idx < 2 as UINT
                {
                    if legacy_syntax != 0 {
                        shader_addline(
                            buffer,
                            b"gl_Front%sColor%s = outputs[%u]%s;\n\0".as_ptr() as *const core::ffi::c_char,
                            if semantic_idx != 0 {
                                b"Secondary\0".as_ptr() as *const core::ffi::c_char
                            } else {
                                b"\0".as_ptr() as *const core::ffi::c_char
                            },
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                            (*output).register_idx,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        );
                    } else {
                        shader_addline(
                            buffer,
                            b"ffp_varying_%s%s = clamp(outputs[%u]%s, 0.0, 1.0);\n\0".as_ptr() as *const core::ffi::c_char,
                            if semantic_idx != 0 {
                                b"specular\0".as_ptr() as *const core::ffi::c_char
                            } else {
                                b"diffuse\0".as_ptr() as *const core::ffi::c_char
                            },
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                            (*output).register_idx,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        );
                    }

                    colors_written_mask[semantic_idx as usize] = write_mask;
                } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_POSITION) != 0
                    && semantic_idx == 0
                {
                    shader_addline(
                        buffer,
                        b"gl_Position%s = outputs[%u]%s;\n\0".as_ptr() as *const core::ffi::c_char,
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        (*output).register_idx,
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                    );
                } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_TEXCOORD) != 0 {
                    if semantic_idx < WINED3D_MAX_FFP_TEXTURES as UINT {
                        shader_addline(
                            buffer,
                            b"%s[%u]%s = outputs[%u]%s;\n\0".as_ptr() as *const core::ffi::c_char,
                            if legacy_syntax != 0 {
                                b"gl_TexCoord\0".as_ptr() as *const core::ffi::c_char
                            } else {
                                b"ffp_varying_texcoord\0".as_ptr() as *const core::ffi::c_char
                            },
                            semantic_idx,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                            (*output).register_idx,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        );
                        texcoords_written_mask[semantic_idx as usize] = write_mask;
                    }
                } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_PSIZE) != 0
                    && per_vertex_point_size != 0
                {
                    shader_addline(
                        buffer,
                        b"gl_PointSize = clamp(outputs[%u].%c, ffp_point.size_min, ffp_point.size_max);\n\0".as_ptr()
                            as *const core::ffi::c_char,
                        (*output).register_idx,
                        reg_mask[1 as usize] as core::ffi::c_int,
                    );
                } else if shader_match_semantic(semantic_name, WINED3D_DECL_USAGE_FOG) != 0 {
                    shader_addline(
                        buffer,
                        b"%s = outputs[%u].%c;\n\0".as_ptr() as *const core::ffi::c_char,
                        if legacy_syntax != 0 {
                            b"gl_FogFragCoord\0".as_ptr() as *const core::ffi::c_char
                        } else {
                            b"ffp_varying_fogcoord\0".as_ptr() as *const core::ffi::c_char
                        },
                        (*output).register_idx,
                        reg_mask[1 as usize] as core::ffi::c_int,
                    );
                }
            }
            i = i.wrapping_add(1);
        }

        i = 0 as core::ffi::c_uint;
        while i < 2 as core::ffi::c_uint {
            if colors_written_mask[i as usize] != WINED3DSP_WRITEMASK_ALL {
                shader_glsl_write_mask_to_str(
                    !colors_written_mask[i as usize] & WINED3DSP_WRITEMASK_ALL,
                    core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                );
                if i == 0 {
                    shader_addline(
                        buffer,
                        b"%s%s = vec4(1.0)%s;\n\0".as_ptr() as *const core::ffi::c_char,
                        if legacy_syntax != 0 {
                            b"gl_FrontColor\0".as_ptr() as *const core::ffi::c_char
                        } else {
                            b"ffp_varying_diffuse\0".as_ptr() as *const core::ffi::c_char
                        },
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                    );
                } else {
                    shader_addline(
                        buffer,
                        b"%s%s = vec4(0.0)%s;\n\0".as_ptr() as *const core::ffi::c_char,
                        if legacy_syntax != 0 {
                            b"gl_FrontSecondaryColor\0".as_ptr() as *const core::ffi::c_char
                        } else {
                            b"ffp_varying_specular\0".as_ptr() as *const core::ffi::c_char
                        },
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                    );
                }
            }
            i = i.wrapping_add(1);
        }

        i = 0 as core::ffi::c_uint;
        while i < WINED3D_MAX_FFP_TEXTURES as core::ffi::c_uint {
            if !(!ps.is_null()
                && (((*ps).reg_maps.texcoord as core::ffi::c_uint)
                    & ((1 as core::ffi::c_uint) << i))
                    == 0)
            {
                if texcoords_written_mask[i as usize] != WINED3DSP_WRITEMASK_ALL {
                    if !(shader_glsl_full_ffp_varyings(gl_info) == 0 && texcoords_written_mask[i as usize] == 0) {
                        shader_glsl_write_mask_to_str(
                            !texcoords_written_mask[i as usize] & WINED3DSP_WRITEMASK_ALL,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        );
                        shader_addline(
                            buffer,
                            b"%s[%u]%s = vec4(0.0)%s;\n\0".as_ptr() as *const core::ffi::c_char,
                            if legacy_syntax != 0 {
                                b"gl_TexCoord\0".as_ptr() as *const core::ffi::c_char
                            } else {
                                b"ffp_varying_texcoord\0".as_ptr() as *const core::ffi::c_char
                            },
                            i,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                            core::ptr::addr_of_mut!(reg_mask) as *mut core::ffi::c_char,
                        );
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        let mut in_count: core::ffi::c_uint = min!(
            vec4_varyings(ps_major, gl_info),
            (*(*ps).limits).packed_input,
        );

        shader_glsl_declare_shader_outputs(
            gl_info,
            buffer,
            in_count,
            (FALSE) as BOOL,
            core::ptr::null::<uint32_t>(),
        );
        shader_addline(
            buffer,
            b"void setup_vs_output(in vec4 outputs[%u])\n{\n\0".as_ptr() as *const core::ffi::c_char,
            (*(*vs).limits).packed_output,
        );
        shader_glsl_setup_sm3_rasterizer_input(
            priv_0,
            gl_info,
            core::ptr::addr_of!((*ps).u.ps.input_reg_map) as *const core::ffi::c_uint,
            core::ptr::addr_of!((*ps).input_signature),
            core::ptr::addr_of!((*ps).reg_maps),
            0 as core::ffi::c_uint,
            core::ptr::addr_of!((*vs).output_signature),
            core::ptr::addr_of!((*vs).reg_maps),
            per_vertex_point_size,
        );
    }

    shader_addline(buffer, b"}\n\0".as_ptr() as *const core::ffi::c_char);

    ret = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_VERTEX_SHADER);
    checkGLcall!(gl_info, "glCreateShader(GL_VERTEX_SHADER)");
    shader_glsl_compile(gl_info, ret, (*buffer).buffer);

    return ret;
}

unsafe extern "C" fn shader_glsl_generate_stream_output_setup(
    mut buffer: *mut wined3d_string_buffer,
    mut shader: *const wined3d_shader,
) {
    let mut so_desc: *const wined3d_stream_output_desc = (*shader).u.gs.so_desc;
    let mut i: ::core::ffi::c_uint = 0;
    let mut register_idx: ::core::ffi::c_uint = 0;
    let mut component_idx: ::core::ffi::c_uint = 0;
    shader_addline(
        buffer,
        b"out shader_in_out\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*so_desc).element_count {
        let mut e: *const wined3d_stream_output_element =
            (*so_desc).elements.offset(i as isize) as *const wined3d_stream_output_element;
        if (*e).stream_idx != 0 {
            // Unhandled stream: skip this element (continue).
        } else if (*e).semantic_name.is_null() {
            // No semantic name: skip this element (continue).
        } else if shader_get_stream_output_register_info(shader, e, &raw mut register_idx, &raw mut component_idx)
            == 0
        {
            // Register info unavailable: skip this element (continue).
        } else {
            if component_idx != 0
                || (*e).component_count as ::core::ffi::c_int
                    != 4 as ::core::ffi::c_int
            {
                if (*e).component_count as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
                {
                    shader_addline(
                        buffer,
                        b"float\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    shader_addline(
                        buffer,
                        b"vec%u\0" as *const u8 as *const ::core::ffi::c_char,
                        (*e).component_count as ::core::ffi::c_uint,
                    );
                }
                shader_addline(
                    buffer,
                    b" reg%u_%u_%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                    register_idx,
                    component_idx,
                    component_idx
                        .wrapping_add((*e).component_count as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint),
                );
            } else {
                shader_addline(
                    buffer,
                    b"vec4 reg%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                    register_idx,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    shader_addline(
        buffer,
        b"} shader_out;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );

    shader_addline(
        buffer,
        b"void setup_gs_output(in vec4 outputs[%u])\n{\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*(*shader).limits).packed_output,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*so_desc).element_count {
        let mut e_0: *const wined3d_stream_output_element =
            (*so_desc).elements.offset(i as isize) as *const wined3d_stream_output_element;
        if (*e_0).stream_idx != 0 {
            // Unhandled stream: skip this element (continue).
        } else if (*e_0).semantic_name.is_null() {
            // No semantic name: skip this element (continue).
        } else if shader_get_stream_output_register_info(
            shader,
            e_0,
            &raw mut register_idx,
            &raw mut component_idx,
        ) == 0
        {
            // Register info unavailable: skip this element (continue).
        } else {
            if component_idx != 0
                || (*e_0).component_count as ::core::ffi::c_int
                    != 4 as ::core::ffi::c_int
            {
                let mut write_mask: DWORD = 0;
                let mut str_mask: [::core::ffi::c_char; 6] =
                    [0; 6];
                write_mask = (wined3d_mask_from_size((*e_0).component_count as ::core::ffi::c_uint)
                    << component_idx) as DWORD;
                shader_glsl_write_mask_to_str(write_mask, &raw mut str_mask as *mut ::core::ffi::c_char);
                shader_addline(
                    buffer,
                    b"shader_out.reg%u_%u_%u = outputs[%u]%s;\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    register_idx,
                    component_idx,
                    component_idx
                        .wrapping_add((*e_0).component_count as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint),
                    register_idx,
                    &raw mut str_mask as *mut ::core::ffi::c_char,
                );
            } else {
                shader_addline(
                    buffer,
                    b"shader_out.reg%u = outputs[%u];\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    register_idx,
                    register_idx,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn shader_glsl_generate_sm4_output_setup(
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    mut input_count: ::core::ffi::c_uint,
    gl_info: *const wined3d_gl_info,
    rasterizer_setup: BOOL,
    interpolation_mode: *const uint32_t,
) {
    let prefix: *const ::core::ffi::c_char =
        shader_glsl_get_prefix((*shader).reg_maps.shader_version.type_);
    let buffer: *mut wined3d_string_buffer = &raw mut (*priv_0).shader_buffer;

    if rasterizer_setup != 0 {
        input_count = min!(
            vec4_varyings(4, gl_info),
            input_count,
        );
    }

    if input_count != 0 {
        shader_glsl_declare_shader_outputs(
            gl_info,
            buffer,
            input_count,
            rasterizer_setup,
            interpolation_mode,
        );
    }

    shader_addline(
        buffer,
        b"void setup_%s_output(in vec4 outputs[%u])\n{\n\0" as *const u8
            as *const ::core::ffi::c_char,
        prefix,
        (*(*shader).limits).packed_output,
    );

    if rasterizer_setup != 0 {
        shader_glsl_setup_sm3_rasterizer_input(
            priv_0,
            gl_info,
            ::core::ptr::null::<::core::ffi::c_uint>(),
            ::core::ptr::null::<wined3d_shader_signature>(),
            ::core::ptr::null::<wined3d_shader_reg_maps>(),
            input_count,
            &raw const (*shader).output_signature,
            &raw const (*shader).reg_maps,
            (FALSE) as BOOL,
        );
    } else {
        shader_glsl_setup_sm4_shader_output(
            priv_0,
            input_count,
            &raw const (*shader).output_signature,
            &raw const (*shader).reg_maps,
            b"shader_out\0" as *const u8 as *const ::core::ffi::c_char,
            rasterizer_setup,
        );
    }

    shader_addline(
        buffer,
        b"}\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_generate_patch_constant_name(
    buffer: *mut wined3d_string_buffer,
    constant: *const wined3d_shader_signature_element,
    user_constant_idx: *mut core::ffi::c_uint,
    reg_mask: *const core::ffi::c_char,
) {
    if (*constant).sysval_semantic as u64 == 0 {
        let fresh36 = *user_constant_idx;
        *user_constant_idx = (*user_constant_idx).wrapping_add(1);
        shader_addline(
            buffer,
            b"user_patch_constant[%u]%s\0".as_ptr() as *const core::ffi::c_char,
            fresh36,
            reg_mask,
        );
        return;
    }
    match (*constant).sysval_semantic as core::ffi::c_uint {
        WINED3D_SV_TESS_FACTOR_QUADEDGE | WINED3D_SV_TESS_FACTOR_TRIEDGE | WINED3D_SV_TESS_FACTOR_LINEDET | WINED3D_SV_TESS_FACTOR_LINEDEN => {
            shader_addline(
                buffer,
                b"gl_TessLevelOuter[%u]\0".as_ptr() as *const core::ffi::c_char,
                (*constant).semantic_idx,
            );
        }
        WINED3D_SV_TESS_FACTOR_QUADINT | WINED3D_SV_TESS_FACTOR_TRIINT => {
            shader_addline(
                buffer,
                b"gl_TessLevelInner[%u]\0".as_ptr() as *const core::ffi::c_char,
                (*constant).semantic_idx,
            );
        }
        _ => {
            FIXME!(
                "Unhandled sysval semantic %#x.\n",
                (*constant).sysval_semantic as core::ffi::c_uint
            );
            shader_addline(
                buffer,
                b"vec4(0.0)%s\0".as_ptr() as *const core::ffi::c_char,
                reg_mask,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_generate_patch_constant_setup(
    buffer: *mut wined3d_string_buffer,
    signature: *const wined3d_shader_signature,
    input_setup: BOOL,
) {
    let mut i: ::core::ffi::c_uint;
    let mut register_count: ::core::ffi::c_uint;
    let mut user_constant_index: ::core::ffi::c_uint;
    let mut user_constant_count: ::core::ffi::c_uint;

    user_constant_count = 0 as ::core::ffi::c_uint;
    register_count = user_constant_count;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let constant: *const wined3d_shader_signature_element =
            (*signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;
        register_count = max!(
            (*constant).register_idx.wrapping_add(1 as ::core::ffi::c_uint),
            register_count,
        );
        if (*constant).sysval_semantic as u64 == 0 {
            user_constant_count = user_constant_count.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if user_constant_count != 0 {
        shader_addline(
            buffer,
            b"patch %s vec4 user_patch_constant[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            if input_setup != 0 {
                b"in\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"out\0" as *const u8 as *const ::core::ffi::c_char
            },
            user_constant_count,
        );
    }
    if input_setup != 0 {
        shader_addline(
            buffer,
            b"vec4 vpc[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            register_count,
        );
    }

    shader_addline(
        buffer,
        b"void setup_patch_constant_%s()\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
        if input_setup != 0 {
            b"input\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"output\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    i = 0 as ::core::ffi::c_uint;
    user_constant_index = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let constant: *const wined3d_shader_signature_element =
            (*signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;
        let mut reg_mask: [::core::ffi::c_char; 6] =
            [0; 6];

        shader_glsl_write_mask_to_str(
            (*constant).mask as DWORD,
            &raw mut reg_mask as *mut ::core::ffi::c_char,
        );

        if input_setup != 0 {
            shader_addline(
                buffer,
                b"vpc[%u]%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*constant).register_idx,
                &raw mut reg_mask as *mut ::core::ffi::c_char,
            );
        } else {
            shader_glsl_generate_patch_constant_name(
                buffer,
                constant,
                &raw mut user_constant_index,
                &raw mut reg_mask as *mut ::core::ffi::c_char,
            );
        }

        shader_addline(buffer, b" = \0" as *const u8 as *const ::core::ffi::c_char);

        if input_setup != 0 {
            shader_glsl_generate_patch_constant_name(
                buffer,
                constant,
                &raw mut user_constant_index,
                &raw mut reg_mask as *mut ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"hs_out[%u]%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*constant).register_idx,
                &raw mut reg_mask as *mut ::core::ffi::c_char,
            );
        }

        shader_addline(buffer, b";\n\0" as *const u8 as *const ::core::ffi::c_char);
        i = i.wrapping_add(1);
    }
    shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn shader_glsl_generate_srgb_write_correction(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
) {
    let output: *const ::core::ffi::c_char = get_fragment_output(gl_info);

    shader_addline(
        buffer,
        b"tmp0.xyz = pow(%s[0].xyz, vec3(srgb_const0.x));\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"tmp0.xyz = tmp0.xyz * vec3(srgb_const0.y) - vec3(srgb_const0.z);\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"tmp1.xyz = %s[0].xyz * vec3(srgb_const0.w);\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"bvec3 srgb_compare = lessThan(%s[0].xyz, vec3(srgb_const1.x));\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"%s[0].xyz = mix(tmp0.xyz, tmp1.xyz, vec3(srgb_compare));\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"%s[0] = clamp(%s[0], 0.0, 1.0);\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
        output,
    );
}

unsafe extern "C" fn shader_glsl_generate_fog_code(buffer: *mut wined3d_string_buffer, gl_info: *const wined3d_gl_info, mode: wined3d_ffp_ps_fog_mode) {
    let output: *const i8 = get_fragment_output(gl_info);

    match mode {
        WINED3D_FFP_PS_FOG_OFF => {
            return;
        }
        WINED3D_FFP_PS_FOG_LINEAR => {
            shader_addline(buffer, b"float fog = (ffp_fog.end - ffp_varying_fogcoord) * ffp_fog.scale;\n\0".as_ptr() as *const i8);
        }
        WINED3D_FFP_PS_FOG_EXP => {
            shader_addline(buffer, b"float fog = exp(-ffp_fog.density * ffp_varying_fogcoord);\n\0".as_ptr() as *const i8);
        }
        WINED3D_FFP_PS_FOG_EXP2 => {
            shader_addline(buffer, b"float fog = exp(-ffp_fog.density * ffp_fog.density * ffp_varying_fogcoord * ffp_varying_fogcoord);\n\0".as_ptr() as *const i8);
        }
        _ => {
            ERR!("Invalid fog mode %#x.\n", mode);
            return;
        }
    }

    shader_addline(buffer, b"%s[0].xyz = mix(ffp_fog.color.xyz, %s[0].xyz, clamp(fog, 0.0, 1.0));\n\0".as_ptr() as *const i8, output, output);
}

unsafe extern "C" fn shader_glsl_generate_alpha_test(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
    alpha_func: wined3d_cmp_func,
) {
    /* alpha_func is the PASS condition, not the DISCARD condition. Instead of
     * flipping all the operators here, just negate the comparison below. */
    let comparison_operator: [*const ::core::ffi::c_char; 8] = [
        b"\0".as_ptr() as *const ::core::ffi::c_char,   /* WINED3D_CMP_NEVER */
        b"<\0".as_ptr() as *const ::core::ffi::c_char,  /* WINED3D_CMP_LESS */
        b"==\0".as_ptr() as *const ::core::ffi::c_char, /* WINED3D_CMP_EQUAL */
        b"<=\0".as_ptr() as *const ::core::ffi::c_char, /* WINED3D_CMP_LESSEQUAL */
        b">\0".as_ptr() as *const ::core::ffi::c_char,  /* WINED3D_CMP_GREATER */
        b"!=\0".as_ptr() as *const ::core::ffi::c_char, /* WINED3D_CMP_NOTEQUAL */
        b">=\0".as_ptr() as *const ::core::ffi::c_char, /* WINED3D_CMP_GREATEREQUAL */
        b"\0".as_ptr() as *const ::core::ffi::c_char,   /* WINED3D_CMP_ALWAYS */
    ];

    if (alpha_func as ::core::ffi::c_uint) == WINED3D_CMP_ALWAYS as ::core::ffi::c_uint {
        return;
    }

    if (alpha_func as ::core::ffi::c_uint) != WINED3D_CMP_NEVER as ::core::ffi::c_uint {
        shader_addline(
            buffer,
            b"if (!(%s[0].a %s alpha_test_ref))\n\0".as_ptr() as *const ::core::ffi::c_char,
            get_fragment_output(gl_info),
            comparison_operator[((alpha_func as ::core::ffi::c_uint)
                .wrapping_sub(WINED3D_CMP_NEVER as ::core::ffi::c_uint))
                as usize],
        );
    }
    shader_addline(
        buffer,
        b"    discard;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_generate_colour_key_test(
    buffer: *mut wined3d_string_buffer,
    colour: *const ::core::ffi::c_char,
    colour_key_low: *const ::core::ffi::c_char,
    colour_key_high: *const ::core::ffi::c_char,
) {
    shader_addline(
        buffer,
        b"if (all(greaterThanEqual(%s, %s)) && all(lessThan(%s, %s)))\n\0".as_ptr() as *const ::core::ffi::c_char,
        colour,
        colour_key_low,
        colour,
        colour_key_high,
    );
    shader_addline(
        buffer,
        b"    discard;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
}

unsafe extern "C" fn shader_glsl_enable_extensions(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
) {
    if (*gl_info).supported[ARB_CULL_DISTANCE as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_cull_distance : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_GPU_SHADER5 as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_gpu_shader5 : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_ATOMIC_COUNTERS as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_atomic_counters : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_BIT_ENCODING as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_bit_encoding : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_IMAGE_LOAD_STORE as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_image_load_store : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_IMAGE_SIZE as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_image_size : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_STENCIL_EXPORT as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_stencil_export : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_STORAGE_BUFFER_OBJECT as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_storage_buffer_object : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_TEXTURE_IMAGE_SAMPLES as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_texture_image_samples : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADING_LANGUAGE_420PACK as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shading_language_420pack : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADING_LANGUAGE_PACKING as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shading_language_packing : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_TEXTURE_CUBE_MAP_ARRAY as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_texture_cube_map_array : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_TEXTURE_GATHER as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_texture_gather : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_TEXTURE_QUERY_LEVELS as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_texture_query_levels : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_UNIFORM_BUFFER_OBJECT as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_uniform_buffer_object : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_VIEWPORT_ARRAY as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_viewport_array : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[EXT_GPU_SHADER4 as usize] != 0 {
        shader_addline(buffer, b"#extension GL_EXT_gpu_shader4 : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[EXT_SHADER_INTEGER_MIX as usize] != 0 {
        shader_addline(buffer, b"#extension GL_EXT_shader_integer_mix : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[EXT_TEXTURE_ARRAY as usize] != 0 {
        shader_addline(buffer, b"#extension GL_EXT_texture_array : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
    if (*gl_info).supported[EXT_TEXTURE_SHADOW_LOD as usize] != 0 {
        shader_addline(buffer, b"#extension GL_EXT_texture_shadow_lod : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }
}

unsafe extern "C" fn shader_glsl_generate_color_output(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
    mut shader: *const wined3d_shader,
    mut args: *const ps_compile_args,
    mut string_buffers: *mut wined3d_string_buffer_list,
) {
    let mut output_signature: *const wined3d_shader_signature = &raw const (*shader).output_signature;
    let mut src: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut assignment: *mut wined3d_string_buffer = core::ptr::null_mut::<wined3d_string_buffer>();
    let mut dst_data_type: wined3d_data_type = WINED3D_DATA_FLOAT;
    let mut swizzle: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
    let mut i: core::ffi::c_uint = 0;

    if (*output_signature).element_count != 0 {
        src = string_buffer_get(string_buffers);
        assignment = string_buffer_get(string_buffers);
        i = 0;
        while i < (*output_signature).element_count {
            let mut output: *const wined3d_shader_signature_element =
                (*output_signature).elements.offset(i as isize);

            /* register_idx is set to ~0u for non-color outputs. */
            if !((*output).register_idx == !(0)) {
                if ((*output).component_type as usize) >= ARRAY_SIZE!(component_type_info) as usize {
                    // unhandled component type: skip this element
                } else {
                    dst_data_type =
                        component_type_info[(*output).component_type as usize].data_type;
                    shader_addline(
                        buffer,
                        b"color_out%u = \0" as *const u8 as *const core::ffi::c_char,
                        (*output).semantic_idx,
                    );
                    string_buffer_sprintf(
                        src,
                        b"ps_out[%u]\0" as *const u8 as *const core::ffi::c_char,
                        (*output).semantic_idx,
                    );
                    shader_glsl_sprintf_cast(
                        assignment,
                        (*src).buffer,
                        dst_data_type,
                        WINED3D_DATA_FLOAT,
                        4,
                    );
                    swizzle = if (*args).rt_alpha_swizzle()
                        & (1 << (*output).semantic_idx)
                        != 0
                    {
                        b".argb\0" as *const u8 as *const core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const core::ffi::c_char
                    };
                    shader_addline(
                        buffer,
                        b"%s%s;\n\0" as *const u8 as *const core::ffi::c_char,
                        (*assignment).buffer,
                        swizzle,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        string_buffer_release(string_buffers, src);
        string_buffer_release(string_buffers, assignment);
    } else {
        let mut mask: uint32_t = (*shader).reg_maps.rt_mask as uint32_t;
        while mask != 0 {
            i = wined3d_bit_scan(core::ptr::addr_of_mut!(mask)) as core::ffi::c_uint;
            swizzle = if (*args).rt_alpha_swizzle()
                & (1 << i)
                != 0
            {
                b".argb\0" as *const u8 as *const core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const core::ffi::c_char
            };
            shader_addline(
                buffer,
                b"color_out%u = ps_out[%u]%s;\n\0" as *const u8 as *const core::ffi::c_char,
                i,
                i,
                swizzle,
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_generate_ps_epilogue(
    gl_info: *const wined3d_gl_info,
    buffer: *mut wined3d_string_buffer,
    shader: *const wined3d_shader,
    args: *const ps_compile_args,
    string_buffers: *mut wined3d_string_buffer_list,
) {
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);

    /* Pixel shaders < 2.0 place the resulting color in R0 implicitly. */
    if ((*reg_maps).shader_version.major as i32) < 2 {
        shader_addline(
            buffer,
            b"%s[0] = R0;\n\0".as_ptr() as *const ::core::ffi::c_char,
            get_fragment_output(gl_info),
        );
    }

    if (*args).srgb_correction() != 0 {
        shader_glsl_generate_srgb_write_correction(buffer, gl_info);
    }

    /* SM < 3 does not replace the fog stage. */
    if ((*reg_maps).shader_version.major as i32) < 3 {
        shader_glsl_generate_fog_code(buffer, gl_info, (*args).fog);
    }

    shader_glsl_generate_alpha_test(
        buffer,
        gl_info,
        ((*args).alpha_test_func() as i32 + 1) as wined3d_cmp_func,
    );

    if (*reg_maps).sample_mask() != 0 {
        shader_addline(
            buffer,
            b"gl_SampleMask[0] = floatBitsToInt(sample_mask);\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }

    if (*reg_maps).stencil_ref() != 0 {
        shader_addline(
            buffer,
            b"gl_FragStencilRefARB = floatBitsToInt(stencil_ref);\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }

    if use_legacy_fragment_output(gl_info) == 0 {
        shader_glsl_generate_color_output(buffer, gl_info, shader, args, string_buffers);
    }
}

unsafe extern "C" fn shader_glsl_generate_fragment_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    args: *const ps_compile_args,
) -> GLuint {
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let string_buffers: *mut wined3d_string_buffer_list = core::ptr::addr_of_mut!((*priv_0).string_buffers);
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*reg_maps).shader_version);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let prefix: *const ::core::ffi::c_char = shader_glsl_get_prefix((*version).type_);
    let legacy_syntax: BOOL = needs_legacy_glsl_syntax(gl_info);
    let mut i: ::core::ffi::c_uint = 0;
    let mut extra_constants_needed: ::core::ffi::c_uint = 0;
    let mut priv_ctx: shader_glsl_ctx_priv = core::mem::zeroed();
    let mut shader_id: GLuint = 0;
    let mut map: uint32_t = 0;

    if (*priv_0).use_vkd3d {
        return shader_glsl_generate_vkd3d_shader(context_gl, priv_0, shader, GL_FRAGMENT_SHADER);
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.cur_ps_args = args;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_glsl_enable_extensions(buffer, gl_info);
    if (*gl_info).supported[ARB_CONSERVATIVE_DEPTH as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_conservative_depth : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_DERIVATIVE_CONTROL as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_derivative_control : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
        shader_addline(buffer, b"#extension GL_ARB_explicit_attrib_location : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_FRAGMENT_COORD_CONVENTIONS as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_fragment_coord_conventions : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_FRAGMENT_LAYER_VIEWPORT as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_fragment_layer_viewport : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SAMPLE_SHADING as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_sample_shading : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    if (*gl_info).supported[ARB_SHADER_TEXTURE_LOD as usize] != 0 {
        shader_addline(buffer, b"#extension GL_ARB_shader_texture_lod : enable\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    /* Base Declarations */
    shader_generate_glsl_declarations(context_gl, buffer, shader, reg_maps, core::ptr::addr_of_mut!(priv_ctx));

    if (*gl_info).supported[ARB_CONSERVATIVE_DEPTH as usize] != 0 {
        if (*shader).u.ps.depth_output == WINED3DSPR_DEPTHOUTGE {
            shader_addline(buffer, b"layout (depth_greater) out float gl_FragDepth;\n\0".as_ptr() as *const ::core::ffi::c_char);
        } else if (*shader).u.ps.depth_output == WINED3DSPR_DEPTHOUTLE {
            shader_addline(buffer, b"layout (depth_less) out float gl_FragDepth;\n\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }

    if (*version).major < 3 || (*args).vp_mode != WINED3D_VP_MODE_SHADER {
        shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    vec4 color;\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float density;\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float end;\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float scale;\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"} ffp_fog;\n\0".as_ptr() as *const ::core::ffi::c_char);

        if legacy_syntax != 0 {
            if glsl_is_color_reg_read(shader, 0) != 0 {
                shader_addline(buffer, b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            if glsl_is_color_reg_read(shader, 1) != 0 {
                shader_addline(buffer, b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            shader_addline(buffer, b"vec4 ffp_texcoord[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);
            shader_addline(buffer, b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            if glsl_is_color_reg_read(shader, 0) != 0 {
                declare_in_varying(gl_info, buffer, (*args).flatshading() as BOOL, b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            if glsl_is_color_reg_read(shader, 1) != 0 {
                declare_in_varying(gl_info, buffer, (*args).flatshading() as BOOL, b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            declare_in_varying(gl_info, buffer, (FALSE) as BOOL, b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);
            shader_addline(buffer, b"vec4 ffp_texcoord[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);
            declare_in_varying(gl_info, buffer, (FALSE) as BOOL, b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }

    if (*version).major >= 3 {
        let in_count: ::core::ffi::c_uint = min!(
            vec4_varyings((*version).major as DWORD, gl_info),
            (*(*shader).limits).packed_input,
        );

        if (*args).vp_mode == WINED3D_VP_MODE_SHADER && (*reg_maps).input_registers != 0 {
            shader_glsl_declare_shader_inputs(
                gl_info,
                buffer,
                in_count,
                core::ptr::addr_of!((*shader).u.ps.interpolation_mode) as *const uint32_t,
                ((*version).major >= 4) as BOOL,
            );
        }
        shader_addline(buffer, b"vec4 %s_in[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, prefix, in_count);
    }

    map = (*reg_maps).bumpmat as uint32_t;
    while map != 0 {
        i = wined3d_bit_scan(core::ptr::addr_of_mut!(map)) as ::core::ffi::c_uint;
        shader_addline(buffer, b"uniform mat2 bumpenv_mat%u;\n\0".as_ptr() as *const ::core::ffi::c_char, i);

        if (*reg_maps).luminanceparams as ::core::ffi::c_uint & (1 as ::core::ffi::c_uint) << i != 0 {
            shader_addline(buffer, b"uniform float bumpenv_lum_scale%u;\n\0".as_ptr() as *const ::core::ffi::c_char, i);
            shader_addline(buffer, b"uniform float bumpenv_lum_offset%u;\n\0".as_ptr() as *const ::core::ffi::c_char, i);
            extra_constants_needed = extra_constants_needed.wrapping_add(1);
        }

        extra_constants_needed = extra_constants_needed.wrapping_add(1);
    }

    if (*args).srgb_correction() != 0 {
        shader_addline(buffer, b"const vec4 srgb_const0 = \0".as_ptr() as *const ::core::ffi::c_char);
        shader_glsl_append_imm_vec(
            buffer,
            core::ptr::addr_of!(
                (*(core::ptr::addr_of!(wined3d_srgb_const) as *const wined3d_vec4)
                    .offset(0 as isize))
                .x
            ),
            4,
            gl_info,
        );
        shader_addline(buffer, b";\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"const vec4 srgb_const1 = \0".as_ptr() as *const ::core::ffi::c_char);
        shader_glsl_append_imm_vec(
            buffer,
            core::ptr::addr_of!(
                (*(core::ptr::addr_of!(wined3d_srgb_const) as *const wined3d_vec4)
                    .offset(1 as isize))
                .x
            ),
            4,
            gl_info,
        );
        shader_addline(buffer, b";\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*reg_maps).vpos() != 0 {
        if (*gl_info).supported[ARB_FRAGMENT_COORD_CONVENTIONS as usize] != 0 {
            if (*(*context_gl).c.d3d_info).wined3d_creation_flags & WINED3D_LEGACY as uint32_t != 0 {
                shader_addline(buffer, b"layout(pixel_center_integer) in vec4 gl_FragCoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
        }
        shader_addline(buffer, b"vec4 vpos;\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if ((*args).alpha_test_func() as ::core::ffi::c_int + 1) as u32 != WINED3D_CMP_ALWAYS {
        shader_addline(buffer, b"uniform float alpha_test_ref;\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if use_legacy_fragment_output(gl_info) == 0 {
        let output_signature: *const wined3d_shader_signature = core::ptr::addr_of!((*shader).output_signature);

        if (*args).dual_source_blend() != 0 {
            shader_addline(buffer, b"vec4 ps_out[2];\n\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            shader_addline(buffer, b"vec4 ps_out[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, (*gl_info).limits.buffers);
        }

        if (*output_signature).element_count != 0 {
            i = 0;
            while i < (*output_signature).element_count {
                let output: *const wined3d_shader_signature_element =
                    (*output_signature).elements.offset(i as isize);

                if (*output).register_idx != !(0 as ::core::ffi::c_uint) {
                    if ((*output).component_type as ::core::ffi::c_uint as usize) >= ARRAY_SIZE!(component_type_info) as usize {
                        FIXME!(b"Unhandled component type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char, (*output).component_type as ::core::ffi::c_uint);
                    } else {
                        if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
                            if (*args).dual_source_blend() != 0 {
                                shader_addline(buffer, b"layout(location = 0, index = %u) \0".as_ptr() as *const ::core::ffi::c_char, (*output).semantic_idx);
                            } else {
                                shader_addline(buffer, b"layout(location = %u) \0".as_ptr() as *const ::core::ffi::c_char, (*output).semantic_idx);
                            }
                        }
                        shader_addline(
                            buffer,
                            b"out %s4 color_out%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
                            component_type_info[(*output).component_type as usize].glsl_vector_type,
                            (*output).semantic_idx,
                        );
                    }
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut mask: uint32_t = (*reg_maps).rt_mask as uint32_t;
            while mask != 0 {
                i = wined3d_bit_scan(core::ptr::addr_of_mut!(mask)) as ::core::ffi::c_uint;
                if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
                    if (*args).dual_source_blend() != 0 {
                        shader_addline(buffer, b"layout(location = 0, index = %u) \0".as_ptr() as *const ::core::ffi::c_char, i);
                    } else {
                        shader_addline(buffer, b"layout(location = %u) \0".as_ptr() as *const ::core::ffi::c_char, i);
                    }
                }
                shader_addline(buffer, b"out vec4 color_out%u;\n\0".as_ptr() as *const ::core::ffi::c_char, i);
            }
        }
    }

    if (*(*shader).limits).constant_float.wrapping_add(extra_constants_needed) >= (*gl_info).limits.glsl_ps_float_constants {
        FIXME!(b"Insufficient uniforms to run this shader.\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*shader).u.ps.force_early_depth_stencil != 0 {
        shader_addline(buffer, b"layout(early_fragment_tests) in;\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    shader_addline(buffer, b"void main()\n{\n\0".as_ptr() as *const ::core::ffi::c_char);

    if (*reg_maps).sample_mask() != 0 {
        shader_addline(buffer, b"float sample_mask = uintBitsToFloat(0xffffffffu);\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*reg_maps).stencil_ref() != 0 {
        shader_addline(buffer, b"float stencil_ref = uintBitsToFloat(0xffffffffu);\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*reg_maps).vpos() != 0 {
        if (*gl_info).supported[ARB_FRAGMENT_COORD_CONVENTIONS as usize] == 0
            && (*(*context_gl).c.d3d_info).wined3d_creation_flags & WINED3D_LEGACY as uint32_t != 0
        {
            shader_addline(buffer, b"vpos = floor(gl_FragCoord);\n\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            shader_addline(buffer, b"vpos = gl_FragCoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
        }
        shader_addline(buffer, b"vpos.w = 1 / vpos.w;\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*reg_maps).shader_version.major < 3 || (*args).vp_mode != WINED3D_VP_MODE_SHADER {
        let mut i_0: ::core::ffi::c_uint = 0;

        if legacy_syntax != 0 {
            if glsl_is_color_reg_read(shader, 0) != 0 {
                shader_addline(buffer, b"ffp_varying_diffuse = gl_Color;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            if glsl_is_color_reg_read(shader, 1) != 0 {
                shader_addline(buffer, b"ffp_varying_specular = gl_SecondaryColor;\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
        }

        map = (*reg_maps).texcoord as uint32_t;
        while map != 0 {
            i_0 = wined3d_bit_scan(core::ptr::addr_of_mut!(map)) as ::core::ffi::c_uint;
            if (*args).pointsprite() != 0 {
                shader_addline(buffer, b"ffp_texcoord[%u] = vec4(gl_PointCoord.xy, 0.0, 0.0);\n\0".as_ptr() as *const ::core::ffi::c_char, i_0);
            } else if (*args).texcoords_initialized as ::core::ffi::c_uint & (1 as ::core::ffi::c_uint) << i_0 != 0 {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u] = %s[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
                    i_0,
                    if legacy_syntax != 0 {
                        b"gl_TexCoord\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"ffp_varying_texcoord\0".as_ptr() as *const ::core::ffi::c_char
                    },
                    i_0,
                );
            } else {
                shader_addline(buffer, b"ffp_texcoord[%u] = vec4(0.0);\n\0".as_ptr() as *const ::core::ffi::c_char, i_0);
            }
            shader_addline(buffer, b"vec4 T%u = ffp_texcoord[%u];\n\0".as_ptr() as *const ::core::ffi::c_char, i_0, i_0);
        }

        if legacy_syntax != 0 {
            shader_addline(buffer, b"ffp_varying_fogcoord = gl_FogFragCoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }

    /* Pack 3.0 inputs */
    if (*reg_maps).shader_version.major >= 3 {
        shader_glsl_input_pack(
            shader,
            buffer,
            core::ptr::addr_of!((*shader).input_signature),
            reg_maps,
            args,
            gl_info,
            ((*reg_maps).shader_version.major >= 4) as BOOL,
        );
    }

    /* Base Shader Body */
    if shader_generate_code(
        shader,
        buffer,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        core::ptr::null::<DWORD>(),
        core::ptr::null::<DWORD>(),
    ) < 0
    {
        return 0;
    }

    /* In SM4+ the shader epilogue is generated by the "ret" instruction. */
    if (*reg_maps).shader_version.major < 4 {
        shader_glsl_generate_ps_epilogue(gl_info, buffer, shader, args, string_buffers);
    }

    shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_FRAGMENT_SHADER);

    TRACE!(
        b"Compiling shader object %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        shader_id,
    );

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn shader_glsl_generate_vs_epilogue(
    gl_info: *const wined3d_gl_info,
    buffer: *mut wined3d_string_buffer,
    shader: *const wined3d_shader,
    args: *const vs_compile_args,
) {
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let legacy_syntax: BOOL = needs_legacy_glsl_syntax(gl_info);
    let mut i: ::core::ffi::c_uint = 0;

    /* Unpack outputs. */
    shader_addline(
        buffer,
        b"setup_vs_output(vs_out);\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    /* The D3DRS_FOGTABLEMODE render state defines if the shader-generated fog coord is used
     * or if the fragment depth is used. If the fragment depth is used(FOGTABLEMODE != NONE),
     * the fog frag coord is thrown away. If the fog frag coord is used, but not written by
     * the shader, it is set to 0.0(fully fogged, since start = 1.0, end = 0.0).
     */
    if ((*reg_maps).shader_version.major as ::core::ffi::c_int) < 3 {
        if ((*args).fog_src as ::core::ffi::c_int) as u32 == VS_FOG_Z {
            shader_addline(
                buffer,
                b"%s = gl_Position.z;\n\0".as_ptr() as *const ::core::ffi::c_char,
                if legacy_syntax != 0 {
                    b"gl_FogFragCoord\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"ffp_varying_fogcoord\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
        } else if ((*args).fog_src as ::core::ffi::c_int) as u32 == VS_FOG_W {
            shader_addline(
                buffer,
                b"%s = gl_Position.w;\n\0".as_ptr() as *const ::core::ffi::c_char,
                if legacy_syntax != 0 {
                    b"gl_FogFragCoord\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"ffp_varying_fogcoord\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
        } else if (*reg_maps).fog() == 0 {
            if ((*reg_maps).output_registers as ::core::ffi::c_uint)
                & ((1 as ::core::ffi::c_uint)
                    << (8 + 1))
                != 0
            {
                shader_addline(
                    buffer,
                    b"%s = ffp_varying_specular.w;\n\0".as_ptr() as *const ::core::ffi::c_char,
                    if legacy_syntax != 0 {
                        b"gl_FogFragCoord\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"ffp_varying_fogcoord\0".as_ptr() as *const ::core::ffi::c_char
                    },
                );
            } else {
                shader_addline(
                    buffer,
                    b"%s = 0.0;\n\0".as_ptr() as *const ::core::ffi::c_char,
                    if legacy_syntax != 0 {
                        b"gl_FogFragCoord\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"ffp_varying_fogcoord\0".as_ptr() as *const ::core::ffi::c_char
                    },
                );
            }
        }
    }

    /* We always store the clipplanes without y inversion. */
    if (*args).clip_enabled() != 0 {
        if legacy_syntax != 0 {
            shader_addline(
                buffer,
                b"gl_ClipVertex = gl_Position;\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            i = 0 as ::core::ffi::c_uint;
            while i < (*gl_info).limits.user_clip_distances {
                shader_addline(
                    buffer,
                    b"gl_ClipDistance[%u] = dot(gl_Position, clip_planes[%u]);\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    i,
                    i,
                );
                i = i.wrapping_add(1);
            }
        }
    }

    if (*args).point_size() as ::core::ffi::c_int != 0 && (*shader).reg_maps.point_size() == 0 {
        if (*reg_maps).shader_version.major as ::core::ffi::c_int >= 4 {
            shader_addline(
                buffer,
                b"gl_PointSize = 1.0;\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"gl_PointSize = clamp(ffp_point.size, ffp_point.size_min, ffp_point.size_max);\n\0"
                    .as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }

    if (*args).next_shader_type() as ::core::ffi::c_int == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
        && (*gl_info).supported[ARB_CLIP_CONTROL as usize] == 0
    {
        shader_glsl_fixup_position(buffer, (FALSE) as BOOL);
    }
}

unsafe extern "C" fn shader_glsl_generate_vertex_shader(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    args: *const vs_compile_args,
) -> GLuint {
    let string_buffers: *mut wined3d_string_buffer_list = core::ptr::addr_of_mut!((*priv_).string_buffers);
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let version: *const wined3d_shader_version = core::ptr::addr_of!((*reg_maps).shader_version);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_).shader_buffer);
    let mut priv_ctx: shader_glsl_ctx_priv = shader_glsl_ctx_priv {
        gl_info: core::ptr::null::<wined3d_gl_info>(),
        cur_vs_args: core::ptr::null::<vs_compile_args>(),
        cur_ds_args: core::ptr::null::<ds_compile_args>(),
        cur_ps_args: core::ptr::null::<ps_compile_args>(),
        string_buffers: core::ptr::null_mut::<wined3d_string_buffer_list>(),
    };
    let mut shader_id: GLuint = 0;
    let mut i: ::core::ffi::c_uint = 0;

    if (*priv_).use_vkd3d {
        return shader_glsl_generate_vkd3d_shader(context_gl, priv_, shader, GL_VERTEX_SHADER);
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.cur_vs_args = args;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_glsl_enable_extensions(buffer, gl_info);
    if (*gl_info).supported[ARB_DRAW_INSTANCED as usize] != 0 {
        shader_addline(
            buffer,
            b"#extension GL_ARB_draw_instanced : enable\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
        shader_addline(
            buffer,
            b"#extension GL_ARB_explicit_attrib_location : enable\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*gl_info).supported[ARB_SHADER_VIEWPORT_LAYER_ARRAY as usize] != 0 {
        shader_addline(
            buffer,
            b"#extension GL_ARB_shader_viewport_layer_array : enable\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    /* Base Declarations */
    shader_generate_glsl_declarations(context_gl, buffer, shader, reg_maps, core::ptr::addr_of_mut!(priv_ctx));

    i = 0;
    while i < (*shader).input_signature.element_count {
        shader_glsl_declare_generic_vertex_attribute(
            buffer,
            gl_info,
            (*shader).input_signature.elements.offset(i as isize) as *mut wined3d_shader_signature_element,
        );
        i = i.wrapping_add(1);
    }

    if (*args).point_size() as ::core::ffi::c_int != 0
        && (*shader).reg_maps.point_size() == 0
        && ((*reg_maps).shader_version.major as ::core::ffi::c_int) < 4
    {
        shader_addline(buffer, b"uniform struct\n{\n\0" as *const u8 as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float size;\n\0" as *const u8 as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float size_min;\n\0" as *const u8 as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    float size_max;\n\0" as *const u8 as *const ::core::ffi::c_char);
        shader_addline(buffer, b"} ffp_point;\n\0" as *const u8 as *const ::core::ffi::c_char);
    }

    if needs_legacy_glsl_syntax(gl_info) == 0 {
        if (*args).clip_enabled() != 0 {
            shader_addline(
                buffer,
                b"uniform vec4 clip_planes[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*gl_info).limits.user_clip_distances,
            );
        }

        if ((*version).major as ::core::ffi::c_int) < 3 {
            declare_out_varying(
                gl_info,
                buffer,
                (*args).flatshading() as BOOL,
                b"vec4 ffp_varying_diffuse;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            declare_out_varying(
                gl_info,
                buffer,
                (*args).flatshading() as BOOL,
                b"vec4 ffp_varying_specular;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            declare_out_varying(
                gl_info,
                buffer,
                (FALSE) as BOOL,
                b"vec4 ffp_varying_texcoord[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
                WINED3D_MAX_FFP_TEXTURES,
            );
            declare_out_varying(
                gl_info,
                buffer,
                (FALSE) as BOOL,
                b"float ffp_varying_fogcoord;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }

    if ((*version).major as ::core::ffi::c_int) < 4 {
        shader_addline(
            buffer,
            b"void setup_vs_output(in vec4[%u]);\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*shader).limits).packed_output,
        );
    }

    if (*args).next_shader_type() as ::core::ffi::c_int == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
        && (*gl_info).supported[ARB_CLIP_CONTROL as usize] == 0
    {
        shader_addline(buffer, b"uniform vec4 pos_fixup;\n\0" as *const u8 as *const ::core::ffi::c_char);
    }

    if (*reg_maps).shader_version.major as ::core::ffi::c_int >= 4 {
        shader_glsl_generate_sm4_output_setup(
            priv_,
            shader,
            (*args).next_shader_input_count,
            gl_info,
            ((*args).next_shader_type() as ::core::ffi::c_int == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int)
                as ::core::ffi::c_int,
            core::ptr::addr_of!((*args).interpolation_mode) as *const uint32_t,
        );
    }

    shader_addline(buffer, b"void main()\n{\n\0" as *const u8 as *const ::core::ffi::c_char);

    if (*reg_maps).input_rel_addressing() != 0 {
        let highest_input_register: ::core::ffi::c_uint =
            wined3d_log2i((*reg_maps).input_registers as ::core::ffi::c_uint);
        shader_addline(
            buffer,
            b"vec4 vs_in[%u];\n\0" as *const u8 as *const ::core::ffi::c_char,
            highest_input_register.wrapping_add(1),
        );
        i = 0;
        while i < (*shader).input_signature.element_count {
            let e: *const wined3d_shader_signature_element =
                (*shader).input_signature.elements.offset(i as isize) as *mut wined3d_shader_signature_element;
            shader_addline(
                buffer,
                b"vs_in[%u] = vs_in%u;\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*e).register_idx,
                (*e).register_idx,
            );
            i = i.wrapping_add(1);
        }
    }

    if shader_generate_code(
        shader,
        buffer,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        core::ptr::null::<DWORD>(),
        core::ptr::null::<DWORD>(),
    ) < 0
    {
        return 0;
    }

    /* In SM4+ the shader epilogue is generated by the "ret" instruction. */
    if ((*reg_maps).shader_version.major as ::core::ffi::c_int) < 4 {
        shader_glsl_generate_vs_epilogue(gl_info, buffer, shader, args);
    }

    shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_VERTEX_SHADER);

    WINE_TRACE!("Compiling shader object %u.\n", shader_id);

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn shader_glsl_generate_default_control_point_phase(
    shader: *const wined3d_shader,
    buffer: *mut wined3d_string_buffer,
    reg_maps: *const wined3d_shader_reg_maps,
) {
    let output_signature: *const wined3d_shader_signature =
        core::ptr::addr_of!((*shader).output_signature);
    let mut reg_mask: [core::ffi::c_char; 6] = [0; 6];
    let mut i: core::ffi::c_uint;

    i = 0;
    while i < (*output_signature).element_count {
        let output: *const wined3d_shader_signature_element =
            (*output_signature).elements.offset(i as isize) as *mut wined3d_shader_signature_element;

        shader_glsl_write_mask_to_str((*output).mask as DWORD, reg_mask.as_mut_ptr());
        shader_addline(
            buffer,
            b"shader_out[gl_InvocationID].reg[%u]%s = shader_in[gl_InvocationID].reg[%u]%s;\n\0"
                .as_ptr() as *const core::ffi::c_char,
            (*output).register_idx,
            reg_mask.as_mut_ptr(),
            (*output).register_idx,
            reg_mask.as_mut_ptr(),
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_generate_shader_phase(
    shader: *const wined3d_shader,
    buffer: *mut wined3d_string_buffer,
    reg_maps: *const wined3d_shader_reg_maps,
    priv_ctx: *mut shader_glsl_ctx_priv,
    phase: *const wined3d_shader_phase,
    phase_name: *const i8,
    phase_idx: u32,
) -> HRESULT {
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;
    shader_addline(
        buffer,
        b"void hs_%s_phase%u(%s)\n{\n\0".as_ptr() as *const i8,
        phase_name,
        phase_idx,
        if (*phase).instance_count != 0 {
            b"int phase_instance_id\0".as_ptr() as *const i8
        } else {
            b"\0".as_ptr() as *const i8
        },
    );
    i = 0 as u32;
    while i < (*phase).temporary_count {
        shader_addline(
            buffer,
            b"vec4 R%u;\n\0".as_ptr() as *const i8,
            i,
        );
        i = i.wrapping_add(1);
    }
    hr = shader_generate_code(
        shader,
        buffer,
        reg_maps,
        priv_ctx as *mut core::ffi::c_void,
        (*phase).start,
        (*phase).end,
    );
    shader_addline(buffer, b"}\n\0".as_ptr() as *const i8);
    return hr;
}

unsafe extern "C" fn shader_glsl_generate_shader_phase_invocation(
    buffer: *mut wined3d_string_buffer,
    phase: *const wined3d_shader_phase,
    phase_name: *const i8,
    phase_idx: u32,
) {
    if (*phase).instance_count != 0 {
        shader_addline(
            buffer,
            b"for (int i = 0; i < %u; ++i)\n{\n\0".as_ptr() as *const i8,
            (*phase).instance_count,
        );
        shader_addline(
            buffer,
            b"hs_%s_phase%u(i);\n\0".as_ptr() as *const i8,
            phase_name,
            phase_idx,
        );
        shader_addline(buffer, b"}\n\0".as_ptr() as *const i8);
    } else {
        shader_addline(
            buffer,
            b"hs_%s_phase%u();\n\0".as_ptr() as *const i8,
            phase_name,
            phase_idx,
        );
    }
}

unsafe extern "C" fn shader_glsl_generate_hull_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
) -> GLuint {
    let string_buffers: *mut wined3d_string_buffer_list = core::ptr::addr_of_mut!((*priv_0).string_buffers);
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let hs: *const wined3d_hull_shader = core::ptr::addr_of!((*shader).u.hs);
    let mut phase: *const wined3d_shader_phase;
    let mut priv_ctx: shader_glsl_ctx_priv = core::mem::zeroed();
    let mut shader_id: GLuint;
    let mut i: ::core::ffi::c_uint;

    if (*priv_0).use_vkd3d {
        return shader_glsl_generate_vkd3d_shader(
            context_gl,
            priv_0,
            shader,
            GL_TESS_CONTROL_SHADER as GLenum,
        );
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_glsl_enable_extensions(buffer, gl_info);
    shader_addline(
        buffer,
        b"#extension GL_ARB_tessellation_shader : enable\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    shader_generate_glsl_declarations(
        context_gl,
        buffer,
        shader,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx),
    );

    shader_addline(
        buffer,
        b"layout(vertices = %u) out;\n\0".as_ptr() as *const ::core::ffi::c_char,
        (*hs).output_vertex_count,
    );

    shader_addline(
        buffer,
        b"in shader_in_out { vec4 reg[%u]; } shader_in[];\n\0".as_ptr() as *const ::core::ffi::c_char,
        (*(*shader).limits).packed_input,
    );
    shader_addline(
        buffer,
        b"out shader_in_out { vec4 reg[%u]; } shader_out[];\n\0".as_ptr() as *const ::core::ffi::c_char,
        (*(*shader).limits).packed_output,
    );

    shader_glsl_generate_patch_constant_setup(
        buffer,
        core::ptr::addr_of!((*shader).patch_constant_signature),
        FALSE as BOOL,
    );

    if !(*hs).phases.control_point.is_null() {
        shader_addline(
            buffer,
            b"void setup_hs_output(in vec4 outputs[%u])\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*(*shader).limits).packed_output,
        );
        shader_glsl_setup_sm4_shader_output(
            priv_0,
            (*(*shader).limits).packed_output,
            core::ptr::addr_of!((*shader).output_signature),
            core::ptr::addr_of!((*shader).reg_maps),
            b"shader_out[gl_InvocationID]\0".as_ptr() as *const ::core::ffi::c_char,
            FALSE as BOOL,
        );
        shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    shader_addline(
        buffer,
        b"void hs_control_point_phase()\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    phase = (*hs).phases.control_point;
    if !phase.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*phase).temporary_count {
            shader_addline(
                buffer,
                b"vec4 R%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
                i,
            );
            i = i.wrapping_add(1);
        }
        if (shader_generate_code(
            shader,
            buffer,
            reg_maps,
            core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
            (*phase).start,
            (*phase).end,
        )) < 0 as ::core::ffi::c_int
        {
            return 0 as GLuint;
        }
        shader_addline(
            buffer,
            b"setup_hs_output(hs_out);\n\0".as_ptr() as *const ::core::ffi::c_char,
        );
    } else {
        shader_glsl_generate_default_control_point_phase(shader, buffer, reg_maps);
    }
    shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);

    i = 0 as ::core::ffi::c_uint;
    while i < (*hs).phases.fork_count {
        if (shader_glsl_generate_shader_phase(
            shader,
            buffer,
            reg_maps,
            core::ptr::addr_of_mut!(priv_ctx),
            (*hs).phases.fork.offset(i as isize) as *mut wined3d_shader_phase,
            b"fork\0".as_ptr() as *const ::core::ffi::c_char,
            i,
        )) < 0 as ::core::ffi::c_int
        {
            return 0 as GLuint;
        }
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*hs).phases.join_count {
        if (shader_glsl_generate_shader_phase(
            shader,
            buffer,
            reg_maps,
            core::ptr::addr_of_mut!(priv_ctx),
            (*hs).phases.join.offset(i as isize) as *mut wined3d_shader_phase,
            b"join\0".as_ptr() as *const ::core::ffi::c_char,
            i,
        )) < 0 as ::core::ffi::c_int
        {
            return 0 as GLuint;
        }
        i = i.wrapping_add(1);
    }

    shader_addline(buffer, b"void main()\n{\n\0".as_ptr() as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"hs_control_point_phase();\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if (*reg_maps).vocp() != 0 {
        shader_addline(buffer, b"barrier();\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*hs).phases.fork_count {
        shader_glsl_generate_shader_phase_invocation(
            buffer,
            (*hs).phases.fork.offset(i as isize) as *mut wined3d_shader_phase,
            b"fork\0".as_ptr() as *const ::core::ffi::c_char,
            i,
        );
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*hs).phases.join_count {
        shader_glsl_generate_shader_phase_invocation(
            buffer,
            (*hs).phases.join.offset(i as isize) as *mut wined3d_shader_phase,
            b"join\0".as_ptr() as *const ::core::ffi::c_char,
            i,
        );
        i = i.wrapping_add(1);
    }
    shader_addline(
        buffer,
        b"setup_patch_constant_output();\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_TESS_CONTROL_SHADER as GLenum);

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("Compiling shader object %u.\n", shader_id);
    }

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn shader_glsl_generate_ds_epilogue(
    gl_info: *const wined3d_gl_info,
    buffer: *mut wined3d_string_buffer,
    shader: *const wined3d_shader,
    args: *const ds_compile_args,
) {
    shader_addline(
        buffer,
        b"setup_ds_output(ds_out);\n\0" as *const u8 as *const ::core::ffi::c_char,
    );

    if (*args).next_shader_type() as ::core::ffi::c_int
        == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
        && (*gl_info).supported[ARB_CLIP_CONTROL as usize] == 0
    {
        shader_glsl_fixup_position(buffer, (FALSE) as BOOL);
    }
}

unsafe extern "C" fn shader_glsl_generate_domain_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    args: *const ds_compile_args,
) -> GLuint {
    let string_buffers: *mut wined3d_string_buffer_list = core::ptr::addr_of_mut!((*priv_0).string_buffers);
    let reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let mut priv_ctx: shader_glsl_ctx_priv = shader_glsl_ctx_priv {
        gl_info: core::ptr::null::<wined3d_gl_info>(),
        cur_vs_args: core::ptr::null::<vs_compile_args>(),
        cur_ds_args: core::ptr::null::<ds_compile_args>(),
        cur_ps_args: core::ptr::null::<ps_compile_args>(),
        string_buffers: core::ptr::null_mut::<wined3d_string_buffer_list>(),
    };
    let mut shader_id: GLuint = 0;

    if (*priv_0).use_vkd3d {
        return shader_glsl_generate_vkd3d_shader(context_gl, priv_0, shader, GL_TESS_EVALUATION_SHADER as GLenum);
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.cur_ds_args = args;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_glsl_enable_extensions(buffer, gl_info);
    shader_addline(
        buffer,
        b"#extension GL_ARB_tessellation_shader : enable\n\0" as *const u8 as *const ::core::ffi::c_char,
    );

    shader_generate_glsl_declarations(
        context_gl,
        buffer,
        shader,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx),
    );

    shader_addline(buffer, b"layout(\0" as *const u8 as *const ::core::ffi::c_char);
    match (*shader).u.ds.tessellator_domain as ::core::ffi::c_uint {
        WINED3D_TESSELLATOR_DOMAIN_LINE => {
            shader_addline(buffer, b"isolines\0" as *const u8 as *const ::core::ffi::c_char);
        }
        WINED3D_TESSELLATOR_DOMAIN_QUAD => {
            shader_addline(buffer, b"quads\0" as *const u8 as *const ::core::ffi::c_char);
        }
        WINED3D_TESSELLATOR_DOMAIN_TRIANGLE => {
            shader_addline(buffer, b"triangles\0" as *const u8 as *const ::core::ffi::c_char);
        }
        _ => {}
    }
    match (*args).tessellator_output_primitive as ::core::ffi::c_uint {
        WINED3D_TESSELLATOR_OUTPUT_TRIANGLE_CW => {
            shader_addline(buffer, b", ccw\0" as *const u8 as *const ::core::ffi::c_char);
        }
        WINED3D_TESSELLATOR_OUTPUT_TRIANGLE_CCW => {
            shader_addline(buffer, b", cw\0" as *const u8 as *const ::core::ffi::c_char);
        }
        WINED3D_TESSELLATOR_OUTPUT_POINT => {
            shader_addline(buffer, b", point_mode\0" as *const u8 as *const ::core::ffi::c_char);
        }
        WINED3D_TESSELLATOR_OUTPUT_LINE => {}
        _ => {}
    }
    match (*args).tessellator_partitioning as ::core::ffi::c_uint {
        WINED3D_TESSELLATOR_PARTITIONING_FRACTIONAL_ODD => {
            shader_addline(
                buffer,
                b", fractional_odd_spacing\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        WINED3D_TESSELLATOR_PARTITIONING_FRACTIONAL_EVEN => {
            shader_addline(
                buffer,
                b", fractional_even_spacing\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        WINED3D_TESSELLATOR_PARTITIONING_INTEGER | WINED3D_TESSELLATOR_PARTITIONING_POW2 => {
            shader_addline(buffer, b", equal_spacing\0" as *const u8 as *const ::core::ffi::c_char);
        }
        _ => {}
    }
    shader_addline(buffer, b") in;\n\0" as *const u8 as *const ::core::ffi::c_char);

    shader_addline(
        buffer,
        b"in shader_in_out { vec4 reg[%u]; } shader_in[];\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*shader).limits).packed_input,
    );

    if (*args).next_shader_type() as ::core::ffi::c_int == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int
        && (*gl_info).supported[ARB_CLIP_CONTROL as usize] == 0
    {
        shader_addline(buffer, b"uniform vec4 pos_fixup;\n\0" as *const u8 as *const ::core::ffi::c_char);
    }

    shader_glsl_generate_sm4_output_setup(
        priv_0,
        shader,
        (*args).output_count(),
        gl_info,
        ((*args).next_shader_type() as ::core::ffi::c_int == WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int)
            as ::core::ffi::c_int,
        core::ptr::addr_of!((*args).interpolation_mode) as *const uint32_t,
    );
    shader_glsl_generate_patch_constant_setup(
        buffer,
        core::ptr::addr_of!((*shader).patch_constant_signature),
        (TRUE) as BOOL,
    );

    shader_addline(buffer, b"void main()\n{\n\0" as *const u8 as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"setup_patch_constant_input();\n\0" as *const u8 as *const ::core::ffi::c_char,
    );

    if (shader_generate_code(
        shader,
        buffer,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        core::ptr::null::<DWORD>(),
        core::ptr::null::<DWORD>(),
    )) < 0 as ::core::ffi::c_int
    {
        return 0 as GLuint;
    }

    shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_TESS_EVALUATION_SHADER as GLenum);

    TRACE!("Compiling shader object %u.\n", shader_id);

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn shader_glsl_generate_geometry_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *const wined3d_shader,
    args: *const gs_compile_args,
) -> GLuint {
    let string_buffers: *mut wined3d_string_buffer_list = &raw mut (*priv_0).string_buffers;
    let reg_maps: *const wined3d_shader_reg_maps = &raw const (*shader).reg_maps;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let buffer: *mut wined3d_string_buffer = &raw mut (*priv_0).shader_buffer;
    let mut output: *const wined3d_shader_signature_element =
        ::core::ptr::null::<wined3d_shader_signature_element>();
    let mut primitive_type: wined3d_primitive_type = WINED3D_PT_UNDEFINED;
    let mut priv_ctx: shader_glsl_ctx_priv = shader_glsl_ctx_priv {
        gl_info: ::core::ptr::null::<wined3d_gl_info>(),
        cur_vs_args: ::core::ptr::null::<vs_compile_args>(),
        cur_ds_args: ::core::ptr::null::<ds_compile_args>(),
        cur_ps_args: ::core::ptr::null::<ps_compile_args>(),
        string_buffers: ::core::ptr::null_mut::<wined3d_string_buffer_list>(),
    };
    let mut max_vertices: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut shader_id: GLuint = 0;

    if !(*shader).function.is_null() && (*priv_0).use_vkd3d as ::core::ffi::c_int != 0 {
        return shader_glsl_generate_vkd3d_shader(
            context_gl,
            priv_0,
            shader,
            GL_GEOMETRY_SHADER,
        );
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);
    shader_glsl_enable_extensions(buffer, gl_info);
    shader_generate_glsl_declarations(
        context_gl,
        buffer,
        shader,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx),
    );

    primitive_type = (if (*shader).u.gs.input_type as ::core::ffi::c_uint != 0 {
        (*shader).u.gs.input_type as ::core::ffi::c_uint
    } else {
        (*args).primitive_type as ::core::ffi::c_uint
    }) as wined3d_primitive_type;
    shader_addline(
        buffer,
        b"layout(%s\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_primitive_type_from_d3d(primitive_type),
    );
    if (*shader).u.gs.instance_count > 1 {
        shader_addline(
            buffer,
            b", invocations = %u\0" as *const u8 as *const ::core::ffi::c_char,
            (*shader).u.gs.instance_count,
        );
    }
    shader_addline(
        buffer,
        b") in;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );

    primitive_type = (if (*shader).u.gs.output_type as ::core::ffi::c_uint != 0 {
        (*shader).u.gs.output_type as ::core::ffi::c_uint
    } else {
        (*args).primitive_type as ::core::ffi::c_uint
    }) as wined3d_primitive_type;
    max_vertices = (*shader).u.gs.vertices_out;
    if max_vertices == 0 {
        match (*args).primitive_type as ::core::ffi::c_uint {
            WINED3D_PT_POINTLIST => {
                max_vertices = 1;
            }
            WINED3D_PT_LINELIST => {
                max_vertices = 2;
            }
            WINED3D_PT_TRIANGLELIST => {
                max_vertices = 3;
            }
            _ => {
                WINE_FIXME!("Unhandled primitive type %s.\n", debug_d3dprimitivetype((*args).primitive_type));
            }
        }
    }
    shader_addline(
        buffer,
        b"layout(%s, max_vertices = %u) out;\n\0" as *const u8 as *const ::core::ffi::c_char,
        glsl_primitive_type_from_d3d(primitive_type),
        max_vertices,
    );
    shader_addline(
        buffer,
        b"in shader_in_out { vec4 reg[%u]; } shader_in[];\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*(*shader).limits).packed_input,
    );

    if (*gl_info).supported[ARB_CLIP_CONTROL as ::core::ffi::c_int as usize] == 0 {
        shader_addline(
            buffer,
            b"uniform vec4 pos_fixup\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if (*reg_maps).viewport_array() != 0 {
            shader_addline(
                buffer,
                b"[%u]\0" as *const u8 as *const ::core::ffi::c_char,
                WINED3D_MAX_VIEWPORTS,
            );
        }
        shader_addline(buffer, b";\n\0" as *const u8 as *const ::core::ffi::c_char);
    }

    if is_rasterization_disabled(shader) != 0 {
        shader_glsl_generate_stream_output_setup(buffer, shader);
    } else {
        shader_glsl_generate_sm4_output_setup(
            priv_0,
            shader,
            (*args).output_count,
            gl_info,
            (TRUE) as BOOL,
            &raw const (*args).interpolation_mode as *const uint32_t,
        );
    }

    shader_addline(
        buffer,
        b"void main()\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !(*shader).function.is_null() {
        if shader_generate_code(
            shader,
            buffer,
            reg_maps,
            core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
            ::core::ptr::null::<DWORD>(),
            ::core::ptr::null::<DWORD>(),
        ) < 0
        {
            return 0;
        }
    } else {
        i = 0;
        while i < max_vertices {
            j = 0;
            while j < (*shader).output_signature.element_count {
                output = (*shader).output_signature.elements.offset(j as isize)
                    as *mut wined3d_shader_signature_element;
                shader_addline(
                    buffer,
                    b"gs_out[%u] = shader_in[%u].reg[%u];\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*output).register_idx,
                    i,
                    (*output).register_idx,
                );
                j = j.wrapping_add(1);
            }
            shader_addline(
                buffer,
                b"setup_gs_output(gs_out);\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if (*gl_info).supported[ARB_CLIP_CONTROL as ::core::ffi::c_int as usize] == 0 {
                shader_glsl_fixup_position(buffer, (FALSE) as BOOL);
            }
            shader_addline(
                buffer,
                b"EmitVertex();\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i = i.wrapping_add(1);
        }
    }
    shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_GEOMETRY_SHADER);

    WINE_TRACE!("Compiling shader object %u.\n", shader_id);

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn shader_glsl_generate_shader_epilogue(ctx: *const wined3d_shader_context) {
    let priv_0: *const shader_glsl_ctx_priv = (*ctx).backend_data as *const shader_glsl_ctx_priv;
    let gl_info: *const wined3d_gl_info = (*priv_0).gl_info;
    let buffer: *mut wined3d_string_buffer = (*ctx).buffer;
    let shader: *const wined3d_shader = (*ctx).shader;
    match (*shader).reg_maps.shader_version.type_ as u32 {
        WINED3D_SHADER_TYPE_PIXEL => {
            shader_glsl_generate_ps_epilogue(
                gl_info,
                buffer,
                shader,
                (*priv_0).cur_ps_args,
                (*priv_0).string_buffers,
            );
        }
        WINED3D_SHADER_TYPE_VERTEX => {
            shader_glsl_generate_vs_epilogue(gl_info, buffer, shader, (*priv_0).cur_vs_args);
        }
        WINED3D_SHADER_TYPE_DOMAIN => {
            shader_glsl_generate_ds_epilogue(gl_info, buffer, shader, (*priv_0).cur_ds_args);
        }
        WINED3D_SHADER_TYPE_GEOMETRY | WINED3D_SHADER_TYPE_COMPUTE => {}
        _ => {
            FIXME!(
                "Unhandled shader type %#x.\n",
                (*shader).reg_maps.shader_version.type_ as u32
            );
        }
    }
}

unsafe extern "C" fn shader_glsl_generate_compute_shader(
    mut context_gl: *const wined3d_context_gl,
    mut priv_0: *mut shader_glsl_priv,
    mut shader: *const wined3d_shader,
) -> GLuint {
    let mut thread_group_size: *const wined3d_shader_thread_group_size =
        core::ptr::addr_of!((*shader).u.cs.thread_group_size);
    let mut string_buffers: *mut wined3d_string_buffer_list =
        core::ptr::addr_of_mut!((*priv_0).string_buffers);
    let mut reg_maps: *const wined3d_shader_reg_maps = core::ptr::addr_of!((*shader).reg_maps);
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let mut priv_ctx: shader_glsl_ctx_priv = shader_glsl_ctx_priv {
        gl_info: ::core::ptr::null::<wined3d_gl_info>(),
        cur_vs_args: ::core::ptr::null::<vs_compile_args>(),
        cur_ds_args: ::core::ptr::null::<ds_compile_args>(),
        cur_ps_args: ::core::ptr::null::<ps_compile_args>(),
        string_buffers: ::core::ptr::null_mut::<wined3d_string_buffer_list>(),
    };
    let mut shader_id: GLuint = 0;
    let mut i: ::core::ffi::c_uint = 0;

    if (*priv_0).use_vkd3d {
        return shader_glsl_generate_vkd3d_shader(
            context_gl,
            priv_0,
            shader,
            GL_COMPUTE_SHADER as GLenum,
        );
    }

    memset(
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<shader_glsl_ctx_priv>() as size_t,
    );
    priv_ctx.gl_info = gl_info;
    priv_ctx.string_buffers = string_buffers;

    shader_glsl_add_version_declaration(buffer, gl_info);

    shader_glsl_enable_extensions(buffer, gl_info);
    shader_addline(
        buffer,
        b"#extension GL_ARB_compute_shader : enable\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    shader_generate_glsl_declarations(
        context_gl,
        buffer,
        shader,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx),
    );

    i = 0 as ::core::ffi::c_uint;
    while i < (*reg_maps).tgsm_count {
        if (*(*reg_maps).tgsm.offset(i as isize)).size != 0 {
            shader_addline(
                buffer,
                b"shared uint cs_g%u[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
                i,
                (*(*reg_maps).tgsm.offset(i as isize)).size,
            );
        }
        i = i.wrapping_add(1);
    }

    shader_addline(
        buffer,
        b"layout(local_size_x = %u, local_size_y = %u, local_size_z = %u) in;\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        (*thread_group_size).x,
        (*thread_group_size).y,
        (*thread_group_size).z,
    );

    shader_addline(buffer, b"void main()\n{\n\0".as_ptr() as *const ::core::ffi::c_char);
    shader_generate_code(
        shader,
        buffer,
        reg_maps,
        core::ptr::addr_of_mut!(priv_ctx) as *mut ::core::ffi::c_void,
        ::core::ptr::null::<DWORD>(),
        ::core::ptr::null::<DWORD>(),
    );
    shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_COMPUTE_SHADER as GLenum);
    WINE_TRACE!("Compiling shader object %u.\n", shader_id);

    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    return shader_id;
}

unsafe extern "C" fn find_glsl_fragment_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
    args: *const ps_compile_args,
) -> GLuint {
    let mut gl_shaders: *mut glsl_ps_compiled_shader = core::ptr::null_mut();
    let mut new_array: *mut glsl_ps_compiled_shader = core::ptr::null_mut();
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut i: UINT;
    let mut new_size: DWORD;
    let mut ret: GLuint;

    if (*shader).backend_data.is_null() {
        (*shader).backend_data = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<glsl_shader_private>() as size_t) as _,
        );
        if (*shader).backend_data.is_null() {
            ERR!("Failed to allocate backend data.\n");
            return 0 as GLuint;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    gl_shaders = (*shader_data).gl_shaders.ps;

    /* Usually we have very few GL shaders for each d3d shader(just 1 or maybe 2),
     * so a linear search is more performant than a hashmap or a binary search
     * (cache coherency etc)
     */
    i = 0 as UINT;
    while i < (*shader_data).num_gl_shaders {
        if memcmp(
            core::ptr::addr_of_mut!((*gl_shaders.offset(i as isize)).args) as *const core::ffi::c_void,
            args as *const core::ffi::c_void,
            core::mem::size_of::<ps_compile_args>() as size_t,
        ) == 0
        {
            return (*gl_shaders.offset(i as isize)).id;
        }
        i = i.wrapping_add(1);
    }

    TRACE!(
        "No matching GL shader found for shader %p, compiling a new shader.\n",
        shader
    );

    if (*shader_data).shader_array_size == (*shader_data).num_gl_shaders {
        if (*shader_data).num_gl_shaders != 0 {
            new_size = (*shader_data).shader_array_size.wrapping_add(max!(
                1 as UINT,
                (*shader_data).shader_array_size.wrapping_div(2 as UINT),
            )) as DWORD;
            new_array = realloc(
                (*shader_data).gl_shaders.ps as *mut core::ffi::c_void,
                (new_size as size_t)
                    .wrapping_mul(core::mem::size_of::<glsl_ps_compiled_shader>() as size_t),
            ) as *mut glsl_ps_compiled_shader;
        } else {
            new_array = malloc(
                core::mem::size_of::<glsl_ps_compiled_shader>() as size_t,
            ) as *mut glsl_ps_compiled_shader;
            new_size = 1 as DWORD;
        }

        if new_array.is_null() {
            ERR!("Out of memory\n");
            return 0 as GLuint;
        }
        (*shader_data).gl_shaders.ps = new_array;
        (*shader_data).shader_array_size = new_size as UINT;
        gl_shaders = new_array;
    }

    (*gl_shaders.offset((*shader_data).num_gl_shaders as isize)).args = *args;

    string_buffer_clear(core::ptr::addr_of_mut!((*priv_0).shader_buffer));
    ret = shader_glsl_generate_fragment_shader(context_gl, priv_0, shader, args);
    let fresh33 = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = (*shader_data).num_gl_shaders.wrapping_add(1);
    (*gl_shaders.offset(fresh33 as isize)).id = ret;

    return ret;
}

unsafe extern "C" fn vs_args_equal(
    stored: *const vs_compile_args,
    new: *const vs_compile_args,
    use_map: DWORD,
) -> BOOL {
    if (*stored).swizzle_map & use_map != (*new).swizzle_map {
        return (FALSE) as BOOL;
    }
    if (*stored).clip_enabled() as ::core::ffi::c_int != (*new).clip_enabled() as ::core::ffi::c_int
    {
        return (FALSE) as BOOL;
    }
    if (*stored).point_size() as ::core::ffi::c_int != (*new).point_size() as ::core::ffi::c_int {
        return (FALSE) as BOOL;
    }
    if (*stored).flatshading() as ::core::ffi::c_int != (*new).flatshading() as ::core::ffi::c_int {
        return (FALSE) as BOOL;
    }
    if (*stored).next_shader_type() as ::core::ffi::c_int
        != (*new).next_shader_type() as ::core::ffi::c_int
    {
        return (FALSE) as BOOL;
    }
    if (*stored).next_shader_input_count != (*new).next_shader_input_count {
        return (FALSE) as BOOL;
    }
    if (*stored).fog_src as ::core::ffi::c_int != (*new).fog_src as ::core::ffi::c_int {
        return (FALSE) as BOOL;
    }
    return (memcmp(
        &raw const (*stored).interpolation_mode as *const uint32_t as *const ::core::ffi::c_void,
        &raw const (*new).interpolation_mode as *const uint32_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 3]>() as size_t,
    ) == 0) as ::core::ffi::c_int;
}

unsafe extern "C" fn find_glsl_vertex_shader(
    context_gl: *const wined3d_context_gl,
    priv_0: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
    args: *const vs_compile_args,
) -> GLuint {
    let mut gl_shaders: *mut glsl_vs_compiled_shader = core::ptr::null_mut();
    let mut new_array: *mut glsl_vs_compiled_shader = core::ptr::null_mut();
    let mut use_map: uint32_t = (*context_gl).c.stream_info.use_map as uint32_t;
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut new_size: core::ffi::c_uint = 0;
    let mut ret: GLuint = 0;

    if (*shader).backend_data.is_null() {
        (*shader).backend_data = calloc(
            1,
            (core::mem::size_of::<glsl_shader_private>() as size_t) as _,
        );
        if (*shader).backend_data.is_null() {
            ERR!("Failed to allocate backend data.\n");
            return 0;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    gl_shaders = (*shader_data).gl_shaders.vs;

    /* Usually we have very few GL shaders for each d3d shader(just 1 or maybe 2),
     * so a linear search is more performant than a hashmap or a binary search
     * (cache coherency etc)
     */
    i = 0 as core::ffi::c_uint;
    while i < (*shader_data).num_gl_shaders {
        if vs_args_equal(
            core::ptr::addr_of_mut!((*gl_shaders.offset(i as isize)).args),
            args,
            use_map as DWORD,
        ) != 0
        {
            return (*gl_shaders.offset(i as isize)).id;
        }
        i = i.wrapping_add(1);
    }

    TRACE!(
        "No matching GL shader found for shader %p, compiling a new shader.\n",
        shader
    );

    if (*shader_data).shader_array_size == (*shader_data).num_gl_shaders {
        if (*shader_data).num_gl_shaders != 0 {
            new_size = (*shader_data).shader_array_size.wrapping_add(max!(
                1 as core::ffi::c_uint,
                (*shader_data).shader_array_size.wrapping_div(2 as core::ffi::c_uint),
            ));
            new_array = realloc(
                (*shader_data).gl_shaders.vs as *mut core::ffi::c_void,
                (new_size as size_t)
                    .wrapping_mul(core::mem::size_of::<glsl_vs_compiled_shader>() as size_t),
            ) as *mut glsl_vs_compiled_shader;
        } else {
            new_array = malloc(
                core::mem::size_of::<glsl_vs_compiled_shader>() as size_t,
            ) as *mut glsl_vs_compiled_shader;
            new_size = 1 as core::ffi::c_uint;
        }

        if new_array.is_null() {
            ERR!("Out of memory\n");
            return 0;
        }
        (*shader_data).gl_shaders.vs = new_array;
        (*shader_data).shader_array_size = new_size;
        gl_shaders = new_array;
    }

    (*gl_shaders.offset((*shader_data).num_gl_shaders as isize)).args = *args;

    string_buffer_clear(core::ptr::addr_of_mut!((*priv_0).shader_buffer));
    ret = shader_glsl_generate_vertex_shader(context_gl, priv_0, shader, args);
    let fresh38 = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = (*shader_data).num_gl_shaders.wrapping_add(1);
    (*gl_shaders.offset(fresh38 as isize)).id = ret;

    return ret;
}

unsafe extern "C" fn find_glsl_hull_shader(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
) -> GLuint {
    let mut gl_shaders: *mut glsl_hs_compiled_shader = core::ptr::null_mut();
    let mut new_array: *mut glsl_hs_compiled_shader = core::ptr::null_mut();
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut new_size: core::ffi::c_uint = 0;
    let mut ret: GLuint = 0;

    if (*shader).backend_data.is_null() {
        (*shader).backend_data = calloc(
            1,
            (core::mem::size_of::<glsl_shader_private>()) as _,
        );
        if (*shader).backend_data.is_null() {
            ERR!("Failed to allocate backend data.\n");
            return 0;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    gl_shaders = (*shader_data).gl_shaders.hs;

    if (*shader_data).num_gl_shaders > 0 {
        assert!((*shader_data).num_gl_shaders == 1);
        return (*gl_shaders.offset(0 as isize)).id;
    }

    assert!((*shader_data).gl_shaders.hs.is_null());
    new_size = 1;
    new_array = malloc(core::mem::size_of::<glsl_hs_compiled_shader>())
        as *mut glsl_hs_compiled_shader;
    if new_array.is_null() {
        ERR!("Failed to allocate GL shaders array.\n");
        return 0;
    }
    (*shader_data).gl_shaders.hs = new_array;
    (*shader_data).shader_array_size = new_size;
    gl_shaders = new_array;

    string_buffer_clear(core::ptr::addr_of_mut!((*priv_).shader_buffer));
    ret = shader_glsl_generate_hull_shader(context_gl, priv_, shader);
    let fresh = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = fresh.wrapping_add(1);
    (*gl_shaders.offset(fresh as isize)).id = ret;

    return ret;
}

unsafe extern "C" fn find_glsl_domain_shader(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
    args: *const ds_compile_args,
) -> GLuint {
    let mut gl_shaders: *mut glsl_ds_compiled_shader = core::ptr::null_mut();
    let mut new_array: *mut glsl_ds_compiled_shader = core::ptr::null_mut();
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;
    let mut new_size: core::ffi::c_uint;
    let mut ret: GLuint;

    if (*shader).backend_data.is_null() {
        (*shader).backend_data = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<glsl_shader_private>()) as _,
        ) as *mut core::ffi::c_void;
        if (*shader).backend_data.is_null() {
            ERR!("Failed to allocate backend data.\n");
            return 0 as GLuint;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    gl_shaders = (*shader_data).gl_shaders.ds;

    i = 0 as core::ffi::c_uint;
    while i < (*shader_data).num_gl_shaders {
        if memcmp(
            core::ptr::addr_of!((*gl_shaders.offset(i as isize)).args) as *const core::ffi::c_void,
            args as *const core::ffi::c_void,
            core::mem::size_of::<ds_compile_args>(),
        ) == 0
        {
            return (*gl_shaders.offset(i as isize)).id;
        }
        i = i.wrapping_add(1);
    }

    TRACE!(
        "No matching GL shader found for shader %p, compiling a new shader.\n",
        shader
    );

    if (*shader_data).num_gl_shaders != 0 {
        new_size = (*shader_data)
            .shader_array_size
            .wrapping_add(1 as core::ffi::c_uint);
        new_array = realloc(
            (*shader_data).gl_shaders.ds as *mut core::ffi::c_void,
            (new_size as usize).wrapping_mul(core::mem::size_of::<glsl_ds_compiled_shader>()),
        ) as *mut glsl_ds_compiled_shader;
    } else {
        new_array = malloc(core::mem::size_of::<glsl_ds_compiled_shader>())
            as *mut glsl_ds_compiled_shader;
        new_size = 1 as core::ffi::c_uint;
    }

    if new_array.is_null() {
        ERR!("Failed to allocate GL shaders array.\n");
        return 0 as GLuint;
    }
    (*shader_data).gl_shaders.ds = new_array;
    (*shader_data).shader_array_size = new_size;
    gl_shaders = new_array;

    string_buffer_clear(core::ptr::addr_of_mut!((*priv_).shader_buffer));
    ret = shader_glsl_generate_domain_shader(context_gl, priv_, shader, args);
    (*gl_shaders.offset((*shader_data).num_gl_shaders as isize)).args = *args;
    let fresh35 = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = (*shader_data).num_gl_shaders.wrapping_add(1);
    (*gl_shaders.offset(fresh35 as isize)).id = ret;

    return ret;
}

unsafe extern "C" fn find_glsl_geometry_shader(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
    args: *const gs_compile_args,
) -> GLuint {
    let mut gl_shaders: *mut glsl_gs_compiled_shader = core::ptr::null_mut();
    let mut new_array: *mut glsl_gs_compiled_shader = core::ptr::null_mut();
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut new_size: core::ffi::c_uint = 0;
    let mut ret: GLuint = 0;

    if (*shader).backend_data.is_null() {
        (*shader).backend_data = calloc(
            1,
            (core::mem::size_of::<glsl_shader_private>() as usize) as _,
        );
        if (*shader).backend_data.is_null() {
            ERR!("Failed to allocate backend data.\n");
            return 0;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    gl_shaders = (*shader_data).gl_shaders.gs;

    i = 0;
    while i < (*shader_data).num_gl_shaders {
        if memcmp(
            core::ptr::addr_of_mut!((*gl_shaders.offset(i as isize)).args) as *const core::ffi::c_void,
            args as *const core::ffi::c_void,
            core::mem::size_of::<gs_compile_args>() as usize,
        ) == 0
        {
            return (*gl_shaders.offset(i as isize)).id;
        }
        i = i.wrapping_add(1);
    }

    if (*shader_data).num_gl_shaders != 0 {
        new_size = (*shader_data)
            .shader_array_size
            .wrapping_add(1);
        new_array = realloc(
            (*shader_data).gl_shaders.gs as *mut core::ffi::c_void,
            (new_size as usize).wrapping_mul(core::mem::size_of::<glsl_gs_compiled_shader>() as usize),
        ) as *mut glsl_gs_compiled_shader;
    } else {
        new_array = malloc(
            core::mem::size_of::<glsl_gs_compiled_shader>() as usize,
        ) as *mut glsl_gs_compiled_shader;
        new_size = 1;
    }

    if new_array.is_null() {
        ERR!("Failed to allocate GL shaders array.\n");
        return 0;
    }
    (*shader_data).gl_shaders.gs = new_array;
    (*shader_data).shader_array_size = new_size;
    gl_shaders = new_array;

    string_buffer_clear(core::ptr::addr_of_mut!((*priv_).shader_buffer));
    ret = shader_glsl_generate_geometry_shader(context_gl, priv_, shader, args);
    (*gl_shaders.offset((*shader_data).num_gl_shaders as isize)).args = *args;
    let fresh34 = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = (*shader_data).num_gl_shaders.wrapping_add(1);
    (*gl_shaders.offset(fresh34 as isize)).id = ret;

    return ret;
}

unsafe extern "C" fn shader_glsl_ffp_mcs(mut mcs: wined3d_material_color_source, mut material: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char {
    match mcs as ::core::ffi::c_uint {
        WINED3D_MCS_MATERIAL => {
            return material;
        }
        WINED3D_MCS_COLOR1 => {
            return b"ffp_attrib_diffuse\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3D_MCS_COLOR2 => {
            return b"ffp_attrib_specular\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            ERR!("Invalid material color source %#x.\n", mcs as ::core::ffi::c_uint);
            return b"<invalid>\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}

unsafe extern "C" fn shader_glsl_ffp_vertex_lighting_footer(
    mut buffer: *mut wined3d_string_buffer,
    mut settings: *const wined3d_ffp_vs_settings,
    mut idx: ::core::ffi::c_uint,
    mut legacy_lighting: BOOL,
) {
    shader_addline(
        buffer,
        b"diffuse += clamp(dot(dir, normal), 0.0, 1.0) * ffp_light[%u].diffuse.xyz * att;\n\0"
            .as_ptr() as *const i8,
        idx,
    );
    if (*settings).localviewer() != 0 {
        shader_addline(
            buffer,
            b"t = dot(normal, ffp_normalize(dir - ffp_normalize(ec_pos.xyz)));\n\0".as_ptr()
                as *const i8,
        );
    } else {
        shader_addline(
            buffer,
            b"t = dot(normal, ffp_normalize(dir + vec3(0.0, 0.0, -1.0)));\n\0".as_ptr()
                as *const i8,
        );
    }
    if (*settings).specular_enable() != 0 {
        shader_addline(
            buffer,
            b"if (dot(dir, normal) > 0.0 && t > 0.0%s) specular += pow(t, ffp_material.shininess) * ffp_light[%u].specular * att;\n\0"
                .as_ptr() as *const i8,
            if legacy_lighting != 0 {
                b" && ffp_material.shininess > 0.0\0".as_ptr() as *const i8
            } else {
                b"\0".as_ptr() as *const i8
            },
            idx,
        );
    }
}

unsafe extern "C" fn shader_glsl_ffp_vertex_lighting(
    mut buffer: *mut wined3d_string_buffer,
    mut settings: *const wined3d_ffp_vs_settings,
    mut legacy_lighting: BOOL,
) {
    let mut diffuse: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut specular: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut emissive: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ambient: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut idx: ::core::ffi::c_uint = 0;
    if (*settings).lighting() == 0 {
        if (*settings).diffuse() != 0 {
            shader_addline(
                buffer,
                b"ffp_varying_diffuse = ffp_attrib_diffuse;\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"ffp_varying_diffuse = vec4(1.0);\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        shader_addline(
            buffer,
            b"ffp_varying_specular = ffp_attrib_specular;\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    shader_addline(
        buffer,
        b"vec3 ambient = ffp_light_ambient;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"vec3 diffuse = vec3(0.0);\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"vec3 dir, dst;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"float att, t;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*settings).specular_enable() != 0 {
        shader_addline(
            buffer,
            b"vec4 specular = vec4(0.0);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    ambient = shader_glsl_ffp_mcs(
        (*settings).ambient_source() as wined3d_material_color_source,
        b"ffp_material.ambient\0" as *const u8 as *const ::core::ffi::c_char,
    );
    diffuse = shader_glsl_ffp_mcs(
        (*settings).diffuse_source() as wined3d_material_color_source,
        b"ffp_material.diffuse\0" as *const u8 as *const ::core::ffi::c_char,
    );
    specular = shader_glsl_ffp_mcs(
        (*settings).specular_source() as wined3d_material_color_source,
        b"ffp_material.specular\0" as *const u8 as *const ::core::ffi::c_char,
    );
    emissive = shader_glsl_ffp_mcs(
        (*settings).emissive_source() as wined3d_material_color_source,
        b"ffp_material.emissive\0" as *const u8 as *const ::core::ffi::c_char,
    );

    idx = 0;
    i = 0;
    while i < (*settings).point_light_count() {
        shader_addline(
            buffer,
            b"dir = ffp_light[%u].position.xyz - ec_pos.xyz;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        shader_addline(
            buffer,
            b"dst.z = dot(dir, dir);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"dst.y = sqrt(dst.z);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"dst.x = 1.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if legacy_lighting != 0 {
            shader_addline(
                buffer,
                b"dst.y = (ffp_light[%u].range - dst.y) / ffp_light[%u].range;\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
                idx,
            );
            shader_addline(
                buffer,
                b"dst.z = dst.y * dst.y;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            shader_addline(
                buffer,
                b"if (dst.y > 0.0)\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"if (dst.y <= ffp_light[%u].range)\n{\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
            );
        }
        shader_addline(
            buffer,
            b"att = dot(dst.xyz, vec3(ffp_light[%u].c_att, ffp_light[%u].l_att, ffp_light[%u].q_att));\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            idx,
            idx,
            idx,
        );
        if legacy_lighting == 0 {
            shader_addline(
                buffer,
                b"att = 1.0 / att;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        shader_addline(
            buffer,
            b"ambient += ffp_light[%u].ambient.xyz * att;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        if (*settings).normal() == 0 {
            shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            shader_addline(
                buffer,
                b"dir = ffp_normalize(dir);\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            shader_glsl_ffp_vertex_lighting_footer(buffer, settings, idx, legacy_lighting);
            shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
        idx = idx.wrapping_add(1);
    }

    i = 0;
    while i < (*settings).spot_light_count() {
        shader_addline(
            buffer,
            b"dir = ffp_light[%u].position.xyz - ec_pos.xyz;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        shader_addline(
            buffer,
            b"dst.z = dot(dir, dir);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"dst.y = sqrt(dst.z);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"dst.x = 1.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if legacy_lighting != 0 {
            shader_addline(
                buffer,
                b"dst.y = (ffp_light[%u].range - dst.y) / ffp_light[%u].range;\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
                idx,
            );
            shader_addline(
                buffer,
                b"dst.z = dst.y * dst.y;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            shader_addline(
                buffer,
                b"if (dst.y > 0.0)\n{\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            shader_addline(
                buffer,
                b"if (dst.y <= ffp_light[%u].range)\n{\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
            );
        }
        shader_addline(
            buffer,
            b"dir = ffp_normalize(dir);\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"t = dot(-dir, ffp_normalize(ffp_light[%u].direction));\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        shader_addline(
            buffer,
            b"if (t > ffp_light[%u].cos_htheta) att = 1.0;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        shader_addline(
            buffer,
            b"else if (t <= ffp_light[%u].cos_hphi) att = 0.0;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        shader_addline(
            buffer,
            b"else att = pow((t - ffp_light[%u].cos_hphi) / (ffp_light[%u].cos_htheta - ffp_light[%u].cos_hphi), ffp_light[%u].falloff);\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            idx,
            idx,
            idx,
            idx,
        );
        if legacy_lighting != 0 {
            shader_addline(
                buffer,
                b"att *= dot(dst.xyz, vec3(ffp_light[%u].c_att, ffp_light[%u].l_att, ffp_light[%u].q_att));\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                idx,
                idx,
                idx,
            );
        } else {
            shader_addline(
                buffer,
                b"att /= dot(dst.xyz, vec3(ffp_light[%u].c_att, ffp_light[%u].l_att, ffp_light[%u].q_att));\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                idx,
                idx,
                idx,
            );
        }
        shader_addline(
            buffer,
            b"ambient += ffp_light[%u].ambient.xyz * att;\n\0" as *const u8
                as *const ::core::ffi::c_char,
            idx,
        );
        if (*settings).normal() == 0 {
            shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            shader_glsl_ffp_vertex_lighting_footer(buffer, settings, idx, legacy_lighting);
            shader_addline(buffer, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
        idx = idx.wrapping_add(1);
    }

    i = 0;
    while i < (*settings).directional_light_count() {
        shader_addline(
            buffer,
            b"ambient += ffp_light[%u].ambient.xyz;\n\0" as *const u8 as *const ::core::ffi::c_char,
            idx,
        );
        if !((*settings).normal() == 0) {
            shader_addline(
                buffer,
                b"att = 1.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            shader_addline(
                buffer,
                b"dir = ffp_normalize(ffp_light[%u].direction.xyz);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
            );
            shader_glsl_ffp_vertex_lighting_footer(buffer, settings, idx, legacy_lighting);
        }
        i = i.wrapping_add(1);
        idx = idx.wrapping_add(1);
    }

    i = 0;
    while i < (*settings).parallel_point_light_count() {
        shader_addline(
            buffer,
            b"ambient += ffp_light[%u].ambient.xyz;\n\0" as *const u8 as *const ::core::ffi::c_char,
            idx,
        );
        if !((*settings).normal() == 0) {
            shader_addline(
                buffer,
                b"att = 1.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            shader_addline(
                buffer,
                b"dir = ffp_normalize(ffp_light[%u].position.xyz);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                idx,
            );
            shader_glsl_ffp_vertex_lighting_footer(buffer, settings, idx, legacy_lighting);
        }
        i = i.wrapping_add(1);
        idx = idx.wrapping_add(1);
    }

    shader_addline(
        buffer,
        b"ffp_varying_diffuse.xyz = %s.xyz * ambient + %s.xyz * diffuse + %s.xyz;\n\0" as *const u8
            as *const ::core::ffi::c_char,
        ambient,
        diffuse,
        emissive,
    );
    shader_addline(
        buffer,
        b"ffp_varying_diffuse.w = %s.w;\n\0" as *const u8 as *const ::core::ffi::c_char,
        diffuse,
    );
    if (*settings).specular_enable() != 0 {
        shader_addline(
            buffer,
            b"ffp_varying_specular = %s * specular;\n\0" as *const u8 as *const ::core::ffi::c_char,
            specular,
        );
    } else {
        shader_addline(
            buffer,
            b"ffp_varying_specular = ffp_attrib_specular;\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn shader_glsl_generate_ffp_vertex_shader(
    priv_: *mut shader_glsl_priv,
    settings: *const wined3d_ffp_vs_settings,
    gl_info: *const wined3d_gl_info,
) -> GLuint {
    fn ffp_bytes<const N: usize>(s: &[u8]) -> [u8; N] {
        let mut out = [0u8; N];
        let mut k = 0;
        while k < s.len() {
            out[k] = s[k];
            k += 1;
        }
        out
    }
    struct AttribInfo {
        ty: [u8; 6],
        name: [u8; 24],
    }
    let attrib_info: [AttribInfo; 7] = [
        AttribInfo { ty: ffp_bytes(b"vec4\0"), name: ffp_bytes(b"ffp_attrib_position\0") },
        AttribInfo { ty: ffp_bytes(b"vec4\0"), name: ffp_bytes(b"ffp_attrib_blendweight\0") },
        AttribInfo { ty: ffp_bytes(b"float\0"), name: ffp_bytes(b"\0") },
        AttribInfo { ty: ffp_bytes(b"vec3\0"), name: ffp_bytes(b"ffp_attrib_normal\0") },
        AttribInfo { ty: ffp_bytes(b"float\0"), name: ffp_bytes(b"ffp_attrib_psize\0") },
        AttribInfo { ty: ffp_bytes(b"vec4\0"), name: ffp_bytes(b"ffp_attrib_diffuse\0") },
        AttribInfo { ty: ffp_bytes(b"vec4\0"), name: ffp_bytes(b"ffp_attrib_specular\0") },
    ];
    let legacy_syntax: BOOL = needs_legacy_glsl_syntax(gl_info);
    let buffer: *mut wined3d_string_buffer = &raw mut (*priv_).shader_buffer;
    let mut output_legacy_fogcoord: BOOL = legacy_syntax;
    let legacy_lighting: BOOL = (*priv_).legacy_lighting;
    let shader_obj: GLuint;
    let mut i: core::ffi::c_uint;

    string_buffer_clear(buffer);

    shader_glsl_add_version_declaration(buffer, gl_info);

    if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
        shader_addline(buffer, b"#extension GL_ARB_explicit_attrib_location : enable\n\0".as_ptr() as *const core::ffi::c_char);
    }

    shader_addline(buffer, b"invariant gl_Position;\n\0".as_ptr() as *const core::ffi::c_char);

    i = 0;
    while i < WINED3D_FFP_ATTRIBS_COUNT {
        let ty: *const core::ffi::c_char = if (i as usize) < ARRAY_SIZE!(attrib_info) as usize {
            attrib_info[i as usize].ty.as_ptr() as *const core::ffi::c_char
        } else {
            b"vec4\0".as_ptr() as *const core::ffi::c_char
        };

        if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
            shader_addline(buffer, b"layout(location = %u) \0".as_ptr() as *const core::ffi::c_char, i);
        }
        shader_addline(
            buffer,
            b"%s %s vs_in%u;\n\0".as_ptr() as *const core::ffi::c_char,
            get_attribute_keyword(gl_info),
            ty,
            i,
        );
        i += 1;
    }
    shader_addline(buffer, b"\n\0".as_ptr() as *const core::ffi::c_char);

    shader_addline(buffer, b"uniform mat4 ffp_modelview_matrix[%u];\n\0".as_ptr() as *const core::ffi::c_char, MAX_VERTEX_BLENDS);
    shader_addline(buffer, b"uniform mat4 ffp_projection_matrix;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"uniform mat4 ffp_normal_matrix;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"uniform mat4 ffp_texture_matrix[%u];\n\0".as_ptr() as *const core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);

    shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 emissive;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 ambient;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 diffuse;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 specular;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float shininess;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"} ffp_material;\n\0".as_ptr() as *const core::ffi::c_char);

    shader_addline(buffer, b"uniform vec3 ffp_light_ambient;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 diffuse;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 specular;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 ambient;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 position;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec3 direction;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float range;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float falloff;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float c_att;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float l_att;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float q_att;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float cos_htheta;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float cos_hphi;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"} ffp_light[%u];\n\0".as_ptr() as *const core::ffi::c_char, WINED3D_MAX_ACTIVE_LIGHTS);

    if (*settings).point_size() != 0 {
        shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float size;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float size_min;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float size_max;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float c_att;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float l_att;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"    float q_att;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"} ffp_point;\n\0".as_ptr() as *const core::ffi::c_char);
    }

    if legacy_syntax != 0 {
        shader_addline(buffer, b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);
        shader_addline(buffer, b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char);
    } else {
        if (*settings).clipping() != 0 {
            shader_addline(buffer, b"uniform vec4 clip_planes[%u];\n\0".as_ptr() as *const core::ffi::c_char, (*gl_info).limits.user_clip_distances);
        }

        declare_out_varying(gl_info, buffer, (*settings).flatshading() as BOOL, b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char);
        declare_out_varying(gl_info, buffer, (*settings).flatshading() as BOOL, b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char);
        declare_out_varying(gl_info, buffer, (FALSE) as BOOL, b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char, WINED3D_MAX_FFP_TEXTURES);
        declare_out_varying(gl_info, buffer, (FALSE) as BOOL, b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char);
    }

    shader_addline(buffer, b"\nvec3 ffp_normalize(vec3 n)\n{\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float lensq = dot(n, n);\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    return lensq == 0.0 ? n : (n * inversesqrt(lensq));\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"}\n\0".as_ptr() as *const core::ffi::c_char);

    shader_addline(buffer, b"\nvoid main()\n{\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"float m;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"vec3 r;\n\0".as_ptr() as *const core::ffi::c_char);

    i = 0;
    while (i as usize) < ARRAY_SIZE!(attrib_info) as usize {
        if attrib_info[i as usize].name[0] != 0 {
            shader_addline(
                buffer,
                b"%s %s = vs_in%u%s;\n\0".as_ptr() as *const core::ffi::c_char,
                attrib_info[i as usize].ty.as_ptr() as *const core::ffi::c_char,
                attrib_info[i as usize].name.as_ptr() as *const core::ffi::c_char,
                i,
                if (*settings).swizzle_map & (1u32 << i) != 0 {
                    b".zyxw\0".as_ptr() as *const core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const core::ffi::c_char
                },
            );
        }
        i += 1;
    }

    i = 0;
    while i < WINED3D_MAX_FFP_TEXTURES {
        let coord_idx: core::ffi::c_uint = (*settings).texgen[i as usize] & 0x0000ffff;
        if (*settings).texgen[i as usize] & 0xffff0000 == WINED3DTSS_TCI_PASSTHRU
            && (*settings).texcoords() & (1 << i) != 0
        {
            shader_addline(
                buffer,
                b"vec4 ffp_attrib_texcoord%u = vs_in%u;\n\0".as_ptr() as *const core::ffi::c_char,
                i,
                coord_idx + WINED3D_FFP_TEXCOORD0,
            );
        }
        i += 1;
    }

    shader_addline(buffer, b"ffp_attrib_blendweight[%u] = 1.0;\n\0".as_ptr() as *const core::ffi::c_char, (*settings).vertexblends());

    if (*settings).transformed() != 0 {
        shader_addline(buffer, b"vec4 ec_pos = vec4(ffp_attrib_position.xyz, 1.0);\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"gl_Position = ffp_projection_matrix * ec_pos;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"if (ffp_attrib_position.w != 0.0) gl_Position /= ffp_attrib_position.w;\n\0".as_ptr() as *const core::ffi::c_char);
    } else {
        i = 0;
        while i < (*settings).vertexblends() {
            shader_addline(
                buffer,
                b"ffp_attrib_blendweight[%u] -= ffp_attrib_blendweight[%u];\n\0".as_ptr() as *const core::ffi::c_char,
                (*settings).vertexblends(),
                i,
            );
            i += 1;
        }

        shader_addline(buffer, b"vec4 ec_pos = vec4(0.0);\n\0".as_ptr() as *const core::ffi::c_char);
        i = 0;
        while i < (*settings).vertexblends() + 1 {
            shader_addline(
                buffer,
                b"ec_pos += ffp_attrib_blendweight[%u] * (ffp_modelview_matrix[%u] * vec4(ffp_attrib_position.xyz, 1.0));\n\0".as_ptr() as *const core::ffi::c_char,
                i,
                i,
            );
            i += 1;
        }

        shader_addline(buffer, b"gl_Position = ffp_projection_matrix * ec_pos;\n\0".as_ptr() as *const core::ffi::c_char);
        if (*settings).clipping() != 0 {
            if legacy_syntax != 0 {
                shader_addline(buffer, b"gl_ClipVertex = ec_pos;\n\0".as_ptr() as *const core::ffi::c_char);
            } else {
                i = 0;
                while i < (*gl_info).limits.user_clip_distances {
                    shader_addline(
                        buffer,
                        b"gl_ClipDistance[%u] = dot(ec_pos, clip_planes[%u]);\n\0".as_ptr() as *const core::ffi::c_char,
                        i,
                        i,
                    );
                    i += 1;
                }
            }
        }
        shader_addline(buffer, b"ec_pos /= ec_pos.w;\n\0".as_ptr() as *const core::ffi::c_char);
    }

    shader_addline(buffer, b"vec3 normal = vec3(0.0);\n\0".as_ptr() as *const core::ffi::c_char);
    if (*settings).normal() != 0 {
        if (*settings).vertexblends() == 0 {
            if (*settings).transformed() != 0 {
                shader_addline(buffer, b"normal = ffp_attrib_normal;\n\0".as_ptr() as *const core::ffi::c_char);
            } else {
                shader_addline(buffer, b"normal = mat3(ffp_normal_matrix) * ffp_attrib_normal;\n\0".as_ptr() as *const core::ffi::c_char);
            }
        } else {
            i = 0;
            while i < (*settings).vertexblends() + 1 {
                if (*settings).transformed() != 0 {
                    shader_addline(buffer, b"normal += ffp_attrib_blendweight[%u] * ffp_attrib_normal;\n\0".as_ptr() as *const core::ffi::c_char, i);
                } else {
                    shader_addline(
                        buffer,
                        b"normal += ffp_attrib_blendweight[%u] * (mat3(ffp_modelview_matrix[%u]) * ffp_attrib_normal);\n\0".as_ptr() as *const core::ffi::c_char,
                        i,
                        i,
                    );
                }
                i += 1;
            }
        }

        if (*settings).normalize() != 0 {
            shader_addline(buffer, b"normal = ffp_normalize(normal);\n\0".as_ptr() as *const core::ffi::c_char);
        }
    }

    shader_glsl_ffp_vertex_lighting(buffer, settings, legacy_lighting);
    if legacy_syntax != 0 {
        shader_addline(buffer, b"gl_FrontColor = ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"gl_FrontSecondaryColor = ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char);
    } else {
        shader_addline(buffer, b"ffp_varying_diffuse = clamp(ffp_varying_diffuse, 0.0, 1.0);\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(buffer, b"ffp_varying_specular = clamp(ffp_varying_specular, 0.0, 1.0);\n\0".as_ptr() as *const core::ffi::c_char);
    }

    i = 0;
    while i < WINED3D_MAX_FFP_TEXTURES {
        let texcoord: *mut wined3d_string_buffer = string_buffer_get(&raw mut (*priv_).string_buffers);
        let mut output_texcoord: bool = true;

        if (*settings).transformed() == 0 {
            shader_addline(texcoord, b"ffp_texture_matrix[%u] * \0".as_ptr() as *const core::ffi::c_char, i);
        }

        match (*settings).texgen[i as usize] & 0xffff0000 {
            WINED3DTSS_TCI_PASSTHRU => {
                if (*settings).texcoords() & (1 << i) != 0 {
                    shader_addline(texcoord, b"ffp_attrib_texcoord%u\0".as_ptr() as *const core::ffi::c_char, i);
                } else if shader_glsl_full_ffp_varyings(gl_info) != 0 {
                    shader_addline(texcoord, b"vec4(0.0)\0".as_ptr() as *const core::ffi::c_char);
                } else {
                    output_texcoord = false;
                }
            }
            WINED3DTSS_TCI_CAMERASPACENORMAL => {
                shader_addline(texcoord, b"vec4(normal, 1.0)\0".as_ptr() as *const core::ffi::c_char);
            }
            WINED3DTSS_TCI_CAMERASPACEPOSITION => {
                shader_addline(texcoord, b"ec_pos\0".as_ptr() as *const core::ffi::c_char);
            }
            WINED3DTSS_TCI_CAMERASPACEREFLECTIONVECTOR => {
                shader_addline(texcoord, b"vec4(reflect(ffp_normalize(ec_pos.xyz), normal), 1.0)\0".as_ptr() as *const core::ffi::c_char);
            }
            WINED3DTSS_TCI_SPHEREMAP => {
                shader_addline(buffer, b"r = reflect(ffp_normalize(ec_pos.xyz), normal);\n\0".as_ptr() as *const core::ffi::c_char);
                shader_addline(buffer, b"m = 2.0 * length(vec3(r.x, r.y, r.z - 1.0));\n\0".as_ptr() as *const core::ffi::c_char);
                shader_addline(texcoord, b"vec4(r.x / m + 0.5, r.y / m + 0.5, 0.0, 1.0)\0".as_ptr() as *const core::ffi::c_char);
            }
            _ => {
                ERR!(b"Unhandled texgen %#x.\n\0".as_ptr() as *const core::ffi::c_char, (*settings).texgen[i as usize]);
            }
        }

        if output_texcoord {
            shader_addline(buffer, b"ffp_varying_texcoord[%u] = %s;\n\0".as_ptr() as *const core::ffi::c_char, i, (*texcoord).buffer);
            if legacy_syntax != 0 {
                shader_addline(buffer, b"gl_TexCoord[%u] = ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char, i, i);
            }
        }
        string_buffer_release(&raw mut (*priv_).string_buffers, texcoord);
        i += 1;
    }

    match ((*settings).fog_mode() as core::ffi::c_int) as u32 {
        WINED3D_FFP_VS_FOG_OFF => {
            output_legacy_fogcoord = (FALSE) as BOOL;
        }
        WINED3D_FFP_VS_FOG_FOGCOORD => {
            shader_addline(buffer, b"ffp_varying_fogcoord = ffp_attrib_specular.w;\n\0".as_ptr() as *const core::ffi::c_char);
        }
        WINED3D_FFP_VS_FOG_RANGE => {
            shader_addline(buffer, b"ffp_varying_fogcoord = length(ec_pos.xyz);\n\0".as_ptr() as *const core::ffi::c_char);
        }
        WINED3D_FFP_VS_FOG_DEPTH => {
            if (*settings).ortho_fog() != 0 {
                if (*gl_info).supported[(ARB_CLIP_CONTROL) as usize] != 0 {
                    shader_addline(buffer, b"ffp_varying_fogcoord = gl_Position.z;\n\0".as_ptr() as *const core::ffi::c_char);
                } else {
                    /* Need to undo the [0.0 - 1.0] -> [-1.0 - 1.0] transformation from D3D to GL coordinates. */
                    shader_addline(buffer, b"ffp_varying_fogcoord = gl_Position.z * 0.5 + 0.5;\n\0".as_ptr() as *const core::ffi::c_char);
                }
            } else if (*settings).transformed() != 0 {
                shader_addline(buffer, b"ffp_varying_fogcoord = ec_pos.z;\n\0".as_ptr() as *const core::ffi::c_char);
            } else {
                shader_addline(buffer, b"ffp_varying_fogcoord = abs(ec_pos.z);\n\0".as_ptr() as *const core::ffi::c_char);
            }
        }
        _ => {
            ERR!(b"Unhandled fog mode %#x.\n\0".as_ptr() as *const core::ffi::c_char, (*settings).fog_mode() as core::ffi::c_int);
        }
    }

    if output_legacy_fogcoord != 0 {
        shader_addline(buffer, b"gl_FogFragCoord = ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char);
    }

    if (*settings).point_size() != 0 {
        shader_addline(
            buffer,
            b"gl_PointSize = %s / sqrt(ffp_point.c_att + ffp_point.l_att * length(ec_pos.xyz) + ffp_point.q_att * dot(ec_pos.xyz, ec_pos.xyz));\n\0".as_ptr() as *const core::ffi::c_char,
            if (*settings).per_vertex_point_size() as core::ffi::c_int != 0 {
                b"ffp_attrib_psize\0".as_ptr() as *const core::ffi::c_char
            } else {
                b"ffp_point.size\0".as_ptr() as *const core::ffi::c_char
            },
        );
        shader_addline(buffer, b"gl_PointSize = clamp(gl_PointSize, ffp_point.size_min, ffp_point.size_max);\n\0".as_ptr() as *const core::ffi::c_char);
    }

    shader_addline(buffer, b"}\n\0".as_ptr() as *const core::ffi::c_char);

    shader_obj = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_VERTEX_SHADER);
    shader_glsl_compile(gl_info, shader_obj, (*buffer).buffer);

    shader_obj
}

unsafe extern "C" fn shader_glsl_get_ffp_fragment_op_arg(
    mut buffer: *mut wined3d_string_buffer,
    mut argnum: ::core::ffi::c_uint,
    mut stage: ::core::ffi::c_uint,
    mut arg: DWORD,
) -> *const ::core::ffi::c_char {
    let mut ret: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if arg == ARG_UNUSED as DWORD {
        return b"<unused arg>\0" as *const u8 as *const ::core::ffi::c_char;
    }
    match arg & WINED3DTA_SELECTMASK as DWORD {
        WINED3DTA_DIFFUSE => {
            ret = b"ffp_varying_diffuse\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3DTA_CURRENT => {
            ret = b"ret\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3DTA_TEXTURE => match stage {
            0 => {
                ret = b"tex0\0" as *const u8 as *const ::core::ffi::c_char;
            }
            1 => {
                ret = b"tex1\0" as *const u8 as *const ::core::ffi::c_char;
            }
            2 => {
                ret = b"tex2\0" as *const u8 as *const ::core::ffi::c_char;
            }
            3 => {
                ret = b"tex3\0" as *const u8 as *const ::core::ffi::c_char;
            }
            4 => {
                ret = b"tex4\0" as *const u8 as *const ::core::ffi::c_char;
            }
            5 => {
                ret = b"tex5\0" as *const u8 as *const ::core::ffi::c_char;
            }
            6 => {
                ret = b"tex6\0" as *const u8 as *const ::core::ffi::c_char;
            }
            7 => {
                ret = b"tex7\0" as *const u8 as *const ::core::ffi::c_char;
            }
            _ => {
                ret = b"<invalid texture>\0" as *const u8 as *const ::core::ffi::c_char;
            }
        },
        WINED3DTA_TFACTOR => {
            ret = b"tex_factor\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3DTA_SPECULAR => {
            ret = b"ffp_varying_specular\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3DTA_TEMP => {
            ret = b"temp_reg\0" as *const u8 as *const ::core::ffi::c_char;
        }
        WINED3DTA_CONSTANT => match stage {
            0 => {
                ret = b"tss_const0\0" as *const u8 as *const ::core::ffi::c_char;
            }
            1 => {
                ret = b"tss_const1\0" as *const u8 as *const ::core::ffi::c_char;
            }
            2 => {
                ret = b"tss_const2\0" as *const u8 as *const ::core::ffi::c_char;
            }
            3 => {
                ret = b"tss_const3\0" as *const u8 as *const ::core::ffi::c_char;
            }
            4 => {
                ret = b"tss_const4\0" as *const u8 as *const ::core::ffi::c_char;
            }
            5 => {
                ret = b"tss_const5\0" as *const u8 as *const ::core::ffi::c_char;
            }
            6 => {
                ret = b"tss_const6\0" as *const u8 as *const ::core::ffi::c_char;
            }
            7 => {
                ret = b"tss_const7\0" as *const u8 as *const ::core::ffi::c_char;
            }
            _ => {
                ret = b"<invalid constant>\0" as *const u8 as *const ::core::ffi::c_char;
            }
        },
        _ => return b"<unhandled arg>\0" as *const u8 as *const ::core::ffi::c_char,
    }
    if (arg & WINED3DTA_COMPLEMENT as DWORD) != 0 {
        shader_addline(
            buffer,
            b"arg%u = vec4(1.0) - %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
            argnum,
            ret,
        );
        if argnum == 0 as ::core::ffi::c_uint {
            ret = b"arg0\0" as *const u8 as *const ::core::ffi::c_char;
        } else if argnum == 1 as ::core::ffi::c_uint {
            ret = b"arg1\0" as *const u8 as *const ::core::ffi::c_char;
        } else if argnum == 2 as ::core::ffi::c_uint {
            ret = b"arg2\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
    if (arg & WINED3DTA_ALPHAREPLICATE as DWORD) != 0 {
        shader_addline(
            buffer,
            b"arg%u = vec4(%s.w);\n\0" as *const u8 as *const ::core::ffi::c_char,
            argnum,
            ret,
        );
        if argnum == 0 as ::core::ffi::c_uint {
            ret = b"arg0\0" as *const u8 as *const ::core::ffi::c_char;
        } else if argnum == 1 as ::core::ffi::c_uint {
            ret = b"arg1\0" as *const u8 as *const ::core::ffi::c_char;
        } else if argnum == 2 as ::core::ffi::c_uint {
            ret = b"arg2\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
    return ret;
}

unsafe extern "C" fn shader_glsl_ffp_fragment_op(
    mut buffer: *mut wined3d_string_buffer,
    mut stage: ::core::ffi::c_uint,
    mut color: BOOL,
    mut alpha: BOOL,
    mut tmp_dst: BOOL,
    mut op: ::core::ffi::c_uint,
    mut dw_arg0: DWORD,
    mut dw_arg1: DWORD,
    mut dw_arg2: DWORD,
) {
    let mut dstmask: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut dstreg: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut arg0: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut arg1: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut arg2: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();

    if color != 0 && alpha != 0 {
        dstmask = b"\0" as *const u8 as *const ::core::ffi::c_char;
    } else if color != 0 {
        dstmask = b".xyz\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        dstmask = b".w\0" as *const u8 as *const ::core::ffi::c_char;
    }

    dstreg = if tmp_dst != 0 {
        b"temp_reg\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"ret\0" as *const u8 as *const ::core::ffi::c_char
    };

    arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, dw_arg0);
    arg1 = shader_glsl_get_ffp_fragment_op_arg(buffer, 1, stage, dw_arg1);
    arg2 = shader_glsl_get_ffp_fragment_op_arg(buffer, 2, stage, dw_arg2);

    match op {
        WINED3D_TOP_DISABLE => {}
        WINED3D_TOP_SELECT_ARG1 => {
            shader_addline(
                buffer,
                b"%s%s = %s%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
            );
        }
        WINED3D_TOP_SELECT_ARG2 => {
            shader_addline(
                buffer,
                b"%s%s = %s%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_MODULATE => {
            shader_addline(
                buffer,
                b"%s%s = %s%s * %s%s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_MODULATE_4X => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * %s%s * 4.0, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_MODULATE_2X => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * %s%s * 2.0, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_ADD => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_ADD_SIGNED => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s + (%s - vec4(0.5))%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_ADD_SIGNED_2X => {
            shader_addline(
                buffer,
                b"%s%s = clamp((%s%s + (%s - vec4(0.5))%s) * 2.0, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_SUBTRACT => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s - %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_ADD_SMOOTH => {
            shader_addline(
                buffer,
                b"%s%s = clamp((vec4(1.0) - %s)%s * %s%s + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
            );
        }
        WINED3D_TOP_BLEND_DIFFUSE_ALPHA => {
            arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, WINED3DTA_DIFFUSE);
            shader_addline(
                buffer,
                b"%s%s = mix(%s%s, %s%s, %s.w);\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
                arg0,
            );
        }
        WINED3D_TOP_BLEND_TEXTURE_ALPHA => {
            arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, WINED3DTA_TEXTURE);
            shader_addline(
                buffer,
                b"%s%s = mix(%s%s, %s%s, %s.w);\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
                arg0,
            );
        }
        WINED3D_TOP_BLEND_FACTOR_ALPHA => {
            arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, WINED3DTA_TFACTOR);
            shader_addline(
                buffer,
                b"%s%s = mix(%s%s, %s%s, %s.w);\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
                arg0,
            );
        }
        WINED3D_TOP_BLEND_TEXTURE_ALPHA_PM => {
            arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, WINED3DTA_TEXTURE);
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * (1.0 - %s.w) + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg0,
                arg1,
                dstmask,
            );
        }
        WINED3D_TOP_BLEND_CURRENT_ALPHA => {
            arg0 = shader_glsl_get_ffp_fragment_op_arg(buffer, 0, stage, WINED3DTA_CURRENT);
            shader_addline(
                buffer,
                b"%s%s = mix(%s%s, %s%s, %s.w);\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
                arg0,
            );
        }
        WINED3D_TOP_MODULATE_ALPHA_ADD_COLOR => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * %s.w + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                arg1,
                dstmask,
            );
        }
        WINED3D_TOP_MODULATE_COLOR_ADD_ALPHA => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * %s%s + %s.w, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
                arg1,
            );
        }
        WINED3D_TOP_MODULATE_INVALPHA_ADD_COLOR => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * (1.0 - %s.w) + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                arg1,
                dstmask,
            );
        }
        WINED3D_TOP_MODULATE_INVCOLOR_ADD_ALPHA => {
            shader_addline(
                buffer,
                b"%s%s = clamp((vec4(1.0) - %s)%s * %s%s + %s.w, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
                arg1,
            );
        }
        WINED3D_TOP_BUMPENVMAP | WINED3D_TOP_BUMPENVMAP_LUMINANCE => {
            /* These are handled in the first pass, nothing to do. */
        }
        WINED3D_TOP_DOTPRODUCT3 => {
            shader_addline(
                buffer,
                b"%s%s = vec4(clamp(dot(%s.xyz - 0.5, %s.xyz - 0.5) * 4.0, 0.0, 1.0))%s;\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                arg2,
                dstmask,
            );
        }
        WINED3D_TOP_MULTIPLY_ADD => {
            shader_addline(
                buffer,
                b"%s%s = clamp(%s%s * %s%s + %s%s, 0.0, 1.0);\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg1,
                dstmask,
                arg2,
                dstmask,
                arg0,
                dstmask,
            );
        }
        WINED3D_TOP_LERP => {
            /* MSDN isn't quite right here. */
            shader_addline(
                buffer,
                b"%s%s = mix(%s%s, %s%s, %s%s);\n\0" as *const u8 as *const ::core::ffi::c_char,
                dstreg,
                dstmask,
                arg2,
                dstmask,
                arg1,
                dstmask,
                arg0,
                dstmask,
            );
        }
        _ => {
            WINE_FIXME!("Unhandled operation %#x.\n", op);
        }
    }
}

unsafe extern "C" fn shader_glsl_generate_ffp_fragment_shader(
    priv_: *mut shader_glsl_priv,
    settings: *const ffp_frag_settings,
    context_gl: *const wined3d_context_gl,
) -> GLuint {
    let tex_reg_name: *mut wined3d_string_buffer =
        string_buffer_get(core::ptr::addr_of_mut!((*priv_).string_buffers));
    let alpha_test_func: wined3d_cmp_func = (((*settings).alpha_test_func() as core::ffi::c_int)
        + 1) as wined3d_cmp_func;
    let buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_).shader_buffer);
    let mut lum_map: BYTE = 0;
    let mut bump_map: BYTE = 0;
    let mut tex_map: BYTE = 0;
    let mut tss_const_map: BYTE = 0;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let legacy_syntax: BOOL = needs_legacy_glsl_syntax(gl_info);
    let mut tempreg_used: BOOL = (FALSE) as BOOL;
    let mut tfactor_used: BOOL = (FALSE) as BOOL;
    let mut shader_id: GLuint;
    let mut arg0: DWORD;
    let mut arg1: DWORD;
    let mut arg2: DWORD;
    let mut stage: core::ffi::c_uint;

    string_buffer_clear(buffer);

    /* Find out which textures are read */
    stage = 0;
    while stage < WINED3D_MAX_FFP_TEXTURES {
        if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_DISABLE {
            break;
        }

        arg0 = (((*settings).op[stage as usize].carg0() as core::ffi::c_int)
            & (WINED3DTA_SELECTMASK as i32)) as DWORD;
        arg1 = (((*settings).op[stage as usize].carg1() as core::ffi::c_int)
            & (WINED3DTA_SELECTMASK as i32)) as DWORD;
        arg2 = (((*settings).op[stage as usize].carg2() as core::ffi::c_int)
            & (WINED3DTA_SELECTMASK as i32)) as DWORD;

        if arg0 == WINED3DTA_TEXTURE
            || arg1 == WINED3DTA_TEXTURE
            || arg2 == WINED3DTA_TEXTURE
            || (stage == 0 && (*settings).color_key_enabled() != 0)
        {
            tex_map = (tex_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
        }
        if arg0 == WINED3DTA_TFACTOR
            || arg1 == WINED3DTA_TFACTOR
            || arg2 == WINED3DTA_TFACTOR
        {
            tfactor_used = (TRUE) as BOOL;
        }
        if arg0 == WINED3DTA_TEMP
            || arg1 == WINED3DTA_TEMP
            || arg2 == WINED3DTA_TEMP
        {
            tempreg_used = (TRUE) as BOOL;
        }
        if (*settings).op[stage as usize].tmp_dst() != 0 {
            tempreg_used = (TRUE) as BOOL;
        }
        if arg0 == WINED3DTA_CONSTANT
            || arg1 == WINED3DTA_CONSTANT
            || arg2 == WINED3DTA_CONSTANT
        {
            tss_const_map = (tss_const_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
        }

        let cop_val: core::ffi::c_int = (*settings).op[stage as usize].cop() as core::ffi::c_int;
        if (cop_val) as u32 == WINED3D_TOP_BUMPENVMAP_LUMINANCE {
            lum_map = (lum_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
            bump_map = (bump_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
            tex_map = (tex_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
        } else if (cop_val) as u32 == WINED3D_TOP_BUMPENVMAP {
            bump_map = (bump_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
            tex_map = (tex_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
        } else if (cop_val) as u32 == WINED3D_TOP_BLEND_TEXTURE_ALPHA || (cop_val) as u32 == WINED3D_TOP_BLEND_TEXTURE_ALPHA_PM {
            tex_map = (tex_map as core::ffi::c_uint
                | ((1 as core::ffi::c_uint) << stage)) as BYTE;
        } else if (cop_val) as u32 == WINED3D_TOP_BLEND_FACTOR_ALPHA {
            tfactor_used = (TRUE) as BOOL;
        }

        'alpha_part: {
            if ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_DISABLE {
                break 'alpha_part;
            }

            arg0 = (((*settings).op[stage as usize].aarg0() as core::ffi::c_int)
                & (WINED3DTA_SELECTMASK as i32)) as DWORD;
            arg1 = (((*settings).op[stage as usize].aarg1() as core::ffi::c_int)
                & (WINED3DTA_SELECTMASK as i32)) as DWORD;
            arg2 = (((*settings).op[stage as usize].aarg2() as core::ffi::c_int)
                & (WINED3DTA_SELECTMASK as i32)) as DWORD;

            if arg0 == WINED3DTA_TEXTURE
                || arg1 == WINED3DTA_TEXTURE
                || arg2 == WINED3DTA_TEXTURE
            {
                tex_map = (tex_map as core::ffi::c_uint
                    | ((1 as core::ffi::c_uint) << stage)) as BYTE;
            }
            if arg0 == WINED3DTA_TFACTOR
                || arg1 == WINED3DTA_TFACTOR
                || arg2 == WINED3DTA_TFACTOR
            {
                tfactor_used = (TRUE) as BOOL;
            }
            if arg0 == WINED3DTA_TEMP
                || arg1 == WINED3DTA_TEMP
                || arg2 == WINED3DTA_TEMP
            {
                tempreg_used = (TRUE) as BOOL;
            }
            if arg0 == WINED3DTA_CONSTANT
                || arg1 == WINED3DTA_CONSTANT
                || arg2 == WINED3DTA_CONSTANT
            {
                tss_const_map = (tss_const_map as core::ffi::c_uint
                    | ((1 as core::ffi::c_uint) << stage)) as BYTE;
            }
        }

        stage = stage.wrapping_add(1);
    }

    shader_glsl_add_version_declaration(buffer, gl_info);

    if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
        shader_addline(
            buffer,
            b"#extension GL_ARB_explicit_attrib_location : enable\n\0".as_ptr()
                as *const core::ffi::c_char,
        );
    }
    if (*gl_info).supported[(ARB_SHADING_LANGUAGE_420PACK) as usize] != 0 {
        shader_addline(
            buffer,
            b"#extension GL_ARB_shading_language_420pack : enable\n\0".as_ptr()
                as *const core::ffi::c_char,
        );
    }

    if use_legacy_fragment_output(gl_info) == 0 {
        shader_addline(buffer, b"vec4 ps_out[1];\n\0".as_ptr() as *const core::ffi::c_char);
        if shader_glsl_use_explicit_attrib_location(gl_info) != 0 {
            shader_addline(
                buffer,
                b"layout(location = 0) \0".as_ptr() as *const core::ffi::c_char,
            );
        }
        shader_addline(
            buffer,
            b"out vec4 color_out0;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    shader_addline(buffer, b"vec4 tmp0, tmp1;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"vec4 ret;\n\0".as_ptr() as *const core::ffi::c_char);
    if tempreg_used != 0 || (*settings).sRGB_write as core::ffi::c_int != 0 {
        shader_addline(
            buffer,
            b"vec4 temp_reg = vec4(0.0);\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    shader_addline(
        buffer,
        b"vec4 arg0, arg1, arg2;\n\0".as_ptr() as *const core::ffi::c_char,
    );

    stage = 0;
    while stage < WINED3D_MAX_FFP_TEXTURES {
        let mut sampler_type: *const core::ffi::c_char = core::ptr::null();

        'tex_decl: {
            if (tss_const_map as core::ffi::c_uint & (1 << stage)) != 0 {
                shader_addline(
                    buffer,
                    b"uniform vec4 tss_const%u;\n\0".as_ptr() as *const core::ffi::c_char,
                    stage,
                );
            }

            if (tex_map as core::ffi::c_uint & (1 << stage)) == 0 {
                break 'tex_decl;
            }

            match ((*settings).op[stage as usize].tex_type() as core::ffi::c_int) as u32 {
                WINED3D_GL_RES_TYPE_TEX_1D => {
                    sampler_type = b"1D\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_2D => {
                    sampler_type = b"2D\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_3D => {
                    sampler_type = b"3D\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_CUBE => {
                    sampler_type = b"Cube\0".as_ptr() as *const core::ffi::c_char;
                }
                _ => {
                    FIXME!(
                        b"Unhandled sampler type %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                        (*settings).op[stage as usize].tex_type() as core::ffi::c_int,
                    );
                    sampler_type = core::ptr::null();
                }
            }
            if !sampler_type.is_null() {
                if shader_glsl_use_layout_binding_qualifier(gl_info) != 0 {
                    shader_glsl_append_sampler_binding_qualifier(
                        buffer,
                        core::ptr::addr_of!((*context_gl).c),
                        core::ptr::null(),
                        stage,
                    );
                }
                shader_addline(
                    buffer,
                    b"uniform sampler%s ps_sampler%u;\n\0".as_ptr() as *const core::ffi::c_char,
                    sampler_type,
                    stage,
                );
            }

            shader_addline(
                buffer,
                b"vec4 tex%u;\n\0".as_ptr() as *const core::ffi::c_char,
                stage,
            );

            if (bump_map as core::ffi::c_uint & (1 << stage)) == 0 {
                break 'tex_decl;
            }
            shader_addline(
                buffer,
                b"uniform mat2 bumpenv_mat%u;\n\0".as_ptr() as *const core::ffi::c_char,
                stage,
            );

            if (lum_map as core::ffi::c_uint & (1 << stage)) == 0 {
                break 'tex_decl;
            }
            shader_addline(
                buffer,
                b"uniform float bumpenv_lum_scale%u;\n\0".as_ptr() as *const core::ffi::c_char,
                stage,
            );
            shader_addline(
                buffer,
                b"uniform float bumpenv_lum_offset%u;\n\0".as_ptr() as *const core::ffi::c_char,
                stage,
            );
        }

        stage = stage.wrapping_add(1);
    }

    if tfactor_used != 0 {
        shader_addline(
            buffer,
            b"uniform vec4 tex_factor;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if (*settings).color_key_enabled() != 0 {
        shader_addline(
            buffer,
            b"uniform vec4 color_key[2];\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    shader_addline(
        buffer,
        b"uniform vec4 specular_enable;\n\0".as_ptr() as *const core::ffi::c_char,
    );

    if (*settings).sRGB_write != 0 {
        shader_addline(
            buffer,
            b"const vec4 srgb_const0 = \0".as_ptr() as *const core::ffi::c_char,
        );
        shader_glsl_append_imm_vec(
            buffer,
            core::ptr::addr_of!(wined3d_srgb_const[0].x),
            4,
            gl_info,
        );
        shader_addline(buffer, b";\n\0".as_ptr() as *const core::ffi::c_char);
        shader_addline(
            buffer,
            b"const vec4 srgb_const1 = \0".as_ptr() as *const core::ffi::c_char,
        );
        shader_glsl_append_imm_vec(
            buffer,
            core::ptr::addr_of!(wined3d_srgb_const[1].x),
            4,
            gl_info,
        );
        shader_addline(buffer, b";\n\0".as_ptr() as *const core::ffi::c_char);
    }

    shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    vec4 color;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float density;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float end;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"    float scale;\n\0".as_ptr() as *const core::ffi::c_char);
    shader_addline(buffer, b"} ffp_fog;\n\0".as_ptr() as *const core::ffi::c_char);

    if alpha_test_func as core::ffi::c_uint != WINED3D_CMP_ALWAYS {
        shader_addline(
            buffer,
            b"uniform float alpha_test_ref;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    if legacy_syntax != 0 {
        shader_addline(
            buffer,
            b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char,
            WINED3D_MAX_FFP_TEXTURES,
        );
        shader_addline(
            buffer,
            b"vec4 ffp_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char,
            WINED3D_MAX_FFP_TEXTURES,
        );
        shader_addline(
            buffer,
            b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    } else {
        declare_in_varying(
            gl_info,
            buffer,
            (*settings).flatshading() as BOOL,
            b"vec4 ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char,
        );
        declare_in_varying(
            gl_info,
            buffer,
            (*settings).flatshading() as BOOL,
            b"vec4 ffp_varying_specular;\n\0".as_ptr() as *const core::ffi::c_char,
        );
        declare_in_varying(
            gl_info,
            buffer,
            (FALSE) as BOOL,
            b"vec4 ffp_varying_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char,
            WINED3D_MAX_FFP_TEXTURES,
        );
        shader_addline(
            buffer,
            b"vec4 ffp_texcoord[%u];\n\0".as_ptr() as *const core::ffi::c_char,
            WINED3D_MAX_FFP_TEXTURES,
        );
        declare_in_varying(
            gl_info,
            buffer,
            (FALSE) as BOOL,
            b"float ffp_varying_fogcoord;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    shader_addline(buffer, b"void main()\n{\n\0".as_ptr() as *const core::ffi::c_char);

    if legacy_syntax != 0 {
        shader_addline(
            buffer,
            b"ffp_varying_diffuse = gl_Color;\n\0".as_ptr() as *const core::ffi::c_char,
        );
        shader_addline(
            buffer,
            b"ffp_varying_specular = gl_SecondaryColor;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    stage = 0;
    while stage < WINED3D_MAX_FFP_TEXTURES {
        if (tex_map as core::ffi::c_uint & (1 << stage)) != 0 {
            if (*settings).pointsprite() != 0 {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u] = vec4(gl_PointCoord.xy, 0.0, 0.0);\n\0".as_ptr()
                        as *const core::ffi::c_char,
                    stage,
                );
            } else if ((*settings).texcoords_initialized as core::ffi::c_uint
                & (1 << stage))
                != 0
            {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u] = %s[%u];\n\0".as_ptr() as *const core::ffi::c_char,
                    stage,
                    if legacy_syntax != 0 {
                        b"gl_TexCoord\0".as_ptr() as *const core::ffi::c_char
                    } else {
                        b"ffp_varying_texcoord\0".as_ptr() as *const core::ffi::c_char
                    },
                    stage,
                );
            } else {
                shader_addline(
                    buffer,
                    b"ffp_texcoord[%u] = vec4(0.0);\n\0".as_ptr() as *const core::ffi::c_char,
                    stage,
                );
            }
        }
        stage = stage.wrapping_add(1);
    }

    if legacy_syntax != 0 && ((*settings).fog as core::ffi::c_int) as u32 != WINED3D_FFP_PS_FOG_OFF {
        shader_addline(
            buffer,
            b"ffp_varying_fogcoord = gl_FogFragCoord;\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    /* Generate texture sampling instructions */
    stage = 0;
    while stage < WINED3D_MAX_FFP_TEXTURES
        && ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 != WINED3D_TOP_DISABLE
    {
        let mut texture_function: *const core::ffi::c_char = core::ptr::null();
        let mut coord_mask: *const core::ffi::c_char = core::ptr::null();
        let mut proj: BOOL = (*settings).op[stage as usize].projected() as BOOL;

        'tex_sample: {
            if (tex_map as core::ffi::c_uint & (1 << stage)) == 0 {
                break 'tex_sample;
            }

            if ((*settings).op[stage as usize].tex_type() as core::ffi::c_int) as u32
                == WINED3D_GL_RES_TYPE_TEX_CUBE
            {
                proj = (FALSE) as BOOL;
            }

            match ((*settings).op[stage as usize].tex_type() as core::ffi::c_int) as u32 {
                WINED3D_GL_RES_TYPE_TEX_1D => {
                    texture_function = b"texture1D\0".as_ptr() as *const core::ffi::c_char;
                    coord_mask = b"x\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_2D => {
                    texture_function = b"texture2D\0".as_ptr() as *const core::ffi::c_char;
                    coord_mask = b"xy\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_3D => {
                    texture_function = b"texture3D\0".as_ptr() as *const core::ffi::c_char;
                    coord_mask = b"xyz\0".as_ptr() as *const core::ffi::c_char;
                }
                WINED3D_GL_RES_TYPE_TEX_CUBE => {
                    texture_function = b"textureCube\0".as_ptr() as *const core::ffi::c_char;
                    coord_mask = b"xyz\0".as_ptr() as *const core::ffi::c_char;
                }
                _ => {
                    FIXME!(
                        b"Unhandled texture type %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                        (*settings).op[stage as usize].tex_type() as core::ffi::c_int,
                    );
                    texture_function = b"\0".as_ptr() as *const core::ffi::c_char;
                    coord_mask = b"xyzw\0".as_ptr() as *const core::ffi::c_char;
                    proj = (FALSE) as BOOL;
                }
            }
            if legacy_syntax == 0 {
                texture_function = b"texture\0".as_ptr() as *const core::ffi::c_char;
            }

            if stage > 0
                && (((*settings).op[stage.wrapping_sub(1) as usize].cop()
                    as core::ffi::c_int) as u32
                    == WINED3D_TOP_BUMPENVMAP
                    || ((*settings).op[stage.wrapping_sub(1) as usize].cop()
                        as core::ffi::c_int) as u32
                        == WINED3D_TOP_BUMPENVMAP_LUMINANCE)
            {
                shader_addline(
                    buffer,
                    b"ret.xy = bumpenv_mat%u * tex%u.xy;\n\0".as_ptr() as *const core::ffi::c_char,
                    stage.wrapping_sub(1),
                    stage.wrapping_sub(1),
                );

                /* With projective textures, texbem only divides the static
                 * texture coordinate, not the displacement, so multiply the
                 * displacement with the dividing parameter before passing it to
                 * TXP. */
                if (*settings).op[stage as usize].projected() != 0 {
                    shader_addline(
                        buffer,
                        b"ret.xy = (ret.xy * ffp_texcoord[%u].w) + ffp_texcoord[%u].xy;\n\0"
                            .as_ptr() as *const core::ffi::c_char,
                        stage,
                        stage,
                    );
                    shader_addline(
                        buffer,
                        b"ret.zw = ffp_texcoord[%u].ww;\n\0".as_ptr() as *const core::ffi::c_char,
                        stage,
                    );
                } else {
                    shader_addline(
                        buffer,
                        b"ret = ffp_texcoord[%u] + ret.xyxy;\n\0".as_ptr()
                            as *const core::ffi::c_char,
                        stage,
                    );
                }

                shader_addline(
                    buffer,
                    b"tex%u = %s%s(ps_sampler%u, ret.%s%s);\n\0".as_ptr()
                        as *const core::ffi::c_char,
                    stage,
                    texture_function,
                    if proj != 0 {
                        b"Proj\0".as_ptr() as *const core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const core::ffi::c_char
                    },
                    stage,
                    coord_mask,
                    if proj != 0 {
                        b"w\0".as_ptr() as *const core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const core::ffi::c_char
                    },
                );

                if ((*settings).op[stage.wrapping_sub(1) as usize].cop()
                    as core::ffi::c_int) as u32
                    == WINED3D_TOP_BUMPENVMAP_LUMINANCE
                {
                    shader_addline(
                        buffer,
                        b"tex%u *= clamp(tex%u.z * bumpenv_lum_scale%u + bumpenv_lum_offset%u, 0.0, 1.0);\n\0"
                            .as_ptr() as *const core::ffi::c_char,
                        stage,
                        stage.wrapping_sub(1),
                        stage.wrapping_sub(1),
                        stage.wrapping_sub(1),
                    );
                }
            } else {
                shader_addline(
                    buffer,
                    b"tex%u = %s%s(ps_sampler%u, ffp_texcoord[%u].%s%s);\n\0".as_ptr()
                        as *const core::ffi::c_char,
                    stage,
                    texture_function,
                    if proj != 0 {
                        b"Proj\0".as_ptr() as *const core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const core::ffi::c_char
                    },
                    stage,
                    stage,
                    coord_mask,
                    if proj != 0 {
                        b"w\0".as_ptr() as *const core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const core::ffi::c_char
                    },
                );
            }

            string_buffer_sprintf(
                tex_reg_name,
                b"tex%u\0".as_ptr() as *const core::ffi::c_char,
                stage,
            );
            shader_glsl_color_correction_ext(
                buffer,
                (*tex_reg_name).buffer,
                WINED3DSP_WRITEMASK_ALL,
                (*settings).op[stage as usize].color_fixup,
            );
        }

        stage = stage.wrapping_add(1);
    }

    if (*settings).color_key_enabled() != 0 {
        shader_glsl_generate_colour_key_test(
            buffer,
            b"tex0\0".as_ptr() as *const core::ffi::c_char,
            b"color_key[0]\0".as_ptr() as *const core::ffi::c_char,
            b"color_key[1]\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    shader_addline(
        buffer,
        b"ret = ffp_varying_diffuse;\n\0".as_ptr() as *const core::ffi::c_char,
    );

    /* Generate the main shader */
    stage = 0;
    while stage < WINED3D_MAX_FFP_TEXTURES {
        let mut op_equal: BOOL;

        if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_DISABLE {
            break;
        }

        if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG1
            && ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG1
        {
            op_equal = ((*settings).op[stage as usize].carg1() as core::ffi::c_int
                == (*settings).op[stage as usize].aarg1() as core::ffi::c_int)
                as core::ffi::c_int as BOOL;
        } else if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG1
            && ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG2
        {
            op_equal = ((*settings).op[stage as usize].carg1() as core::ffi::c_int
                == (*settings).op[stage as usize].aarg2() as core::ffi::c_int)
                as core::ffi::c_int as BOOL;
        } else if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG2
            && ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG1
        {
            op_equal = ((*settings).op[stage as usize].carg2() as core::ffi::c_int
                == (*settings).op[stage as usize].aarg1() as core::ffi::c_int)
                as core::ffi::c_int as BOOL;
        } else if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG2
            && ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_SELECT_ARG2
        {
            op_equal = ((*settings).op[stage as usize].carg2() as core::ffi::c_int
                == (*settings).op[stage as usize].aarg2() as core::ffi::c_int)
                as core::ffi::c_int as BOOL;
        } else {
            op_equal = ((*settings).op[stage as usize].aop() as core::ffi::c_int
                == (*settings).op[stage as usize].cop() as core::ffi::c_int
                && (*settings).op[stage as usize].carg0() as core::ffi::c_int
                    == (*settings).op[stage as usize].aarg0() as core::ffi::c_int
                && (*settings).op[stage as usize].carg1() as core::ffi::c_int
                    == (*settings).op[stage as usize].aarg1() as core::ffi::c_int
                && (*settings).op[stage as usize].carg2() as core::ffi::c_int
                    == (*settings).op[stage as usize].aarg2() as core::ffi::c_int)
                as core::ffi::c_int as BOOL;
        }

        if ((*settings).op[stage as usize].aop() as core::ffi::c_int) as u32 == WINED3D_TOP_DISABLE {
            shader_glsl_ffp_fragment_op(
                buffer,
                stage,
                (TRUE) as BOOL,
                (FALSE) as BOOL,
                (*settings).op[stage as usize].tmp_dst() as BOOL,
                (*settings).op[stage as usize].cop(),
                (*settings).op[stage as usize].carg0() as DWORD,
                (*settings).op[stage as usize].carg1() as DWORD,
                (*settings).op[stage as usize].carg2() as DWORD,
            );
        } else if op_equal != 0 {
            shader_glsl_ffp_fragment_op(
                buffer,
                stage,
                (TRUE) as BOOL,
                (TRUE) as BOOL,
                (*settings).op[stage as usize].tmp_dst() as BOOL,
                (*settings).op[stage as usize].cop(),
                (*settings).op[stage as usize].carg0() as DWORD,
                (*settings).op[stage as usize].carg1() as DWORD,
                (*settings).op[stage as usize].carg2() as DWORD,
            );
        } else if ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 != WINED3D_TOP_BUMPENVMAP
            && ((*settings).op[stage as usize].cop() as core::ffi::c_int) as u32 != WINED3D_TOP_BUMPENVMAP_LUMINANCE
        {
            shader_glsl_ffp_fragment_op(
                buffer,
                stage,
                (TRUE) as BOOL,
                (FALSE) as BOOL,
                (*settings).op[stage as usize].tmp_dst() as BOOL,
                (*settings).op[stage as usize].cop(),
                (*settings).op[stage as usize].carg0() as DWORD,
                (*settings).op[stage as usize].carg1() as DWORD,
                (*settings).op[stage as usize].carg2() as DWORD,
            );
            shader_glsl_ffp_fragment_op(
                buffer,
                stage,
                (FALSE) as BOOL,
                (TRUE) as BOOL,
                (*settings).op[stage as usize].tmp_dst() as BOOL,
                (*settings).op[stage as usize].aop(),
                (*settings).op[stage as usize].aarg0() as DWORD,
                (*settings).op[stage as usize].aarg1() as DWORD,
                (*settings).op[stage as usize].aarg2() as DWORD,
            );
        }

        stage = stage.wrapping_add(1);
    }

    shader_addline(
        buffer,
        b"%s[0] = ffp_varying_specular * specular_enable + ret;\n\0".as_ptr()
            as *const core::ffi::c_char,
        get_fragment_output(gl_info),
    );

    if (*settings).sRGB_write != 0 {
        shader_glsl_generate_srgb_write_correction(buffer, gl_info);
    }

    shader_glsl_generate_fog_code(buffer, gl_info, (*settings).fog as wined3d_ffp_ps_fog_mode);

    shader_glsl_generate_alpha_test(buffer, gl_info, alpha_test_func);
    if use_legacy_fragment_output(gl_info) == 0 {
        shader_addline(
            buffer,
            b"color_out0 = ps_out[0];\n\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    shader_addline(buffer, b"}\n\0".as_ptr() as *const core::ffi::c_char);

    shader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_FRAGMENT_SHADER);
    shader_glsl_compile(gl_info, shader_id, (*buffer).buffer);

    string_buffer_release(core::ptr::addr_of_mut!((*priv_).string_buffers), tex_reg_name);
    return shader_id;
}

unsafe extern "C" fn shader_glsl_find_ffp_vertex_shader(
    priv_: *mut shader_glsl_priv,
    gl_info: *const wined3d_gl_info,
    settings: *const wined3d_ffp_vs_settings,
) -> *mut glsl_ffp_vertex_shader {
    let mut shader: *mut glsl_ffp_vertex_shader = core::ptr::null_mut::<glsl_ffp_vertex_shader>();
    let mut entry: *const rb_entry = core::ptr::null::<rb_entry>();

    entry = wine_rb_get(
        core::ptr::addr_of_mut!((*priv_).ffp_vertex_shaders),
        settings as *const core::ffi::c_void,
    );
    if !entry.is_null() {
        return (entry as *mut u8)
            .sub(core::mem::offset_of!(glsl_ffp_vertex_shader, desc.entry))
            as *mut glsl_ffp_vertex_shader;
    }

    shader = malloc(core::mem::size_of::<glsl_ffp_vertex_shader>() as usize)
        as *mut glsl_ffp_vertex_shader;
    if shader.is_null() {
        return core::ptr::null_mut::<glsl_ffp_vertex_shader>();
    }

    (*shader).desc.settings = *settings;
    (*shader).id = shader_glsl_generate_ffp_vertex_shader(priv_, settings, gl_info);
    list_init(core::ptr::addr_of_mut!((*shader).linked_programs));
    if wine_rb_put(
        core::ptr::addr_of_mut!((*priv_).ffp_vertex_shaders),
        core::ptr::addr_of_mut!((*shader).desc.settings) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*shader).desc.entry),
    ) == -1
    {
        ERR!("Failed to insert ffp vertex shader.\n");
    }

    shader
}

unsafe extern "C" fn shader_glsl_find_ffp_fragment_shader(
    mut priv_0: *mut shader_glsl_priv,
    mut args: *const ffp_frag_settings,
    mut context_gl: *const wined3d_context_gl,
) -> *mut glsl_ffp_fragment_shader {
    let mut glsl_desc: *mut glsl_ffp_fragment_shader =
        ::core::ptr::null_mut::<glsl_ffp_fragment_shader>();
    let mut desc: *const ffp_frag_desc = ::core::ptr::null::<ffp_frag_desc>();
    desc = find_ffp_frag_shader(&raw mut (*priv_0).ffp_fragment_shaders, args);
    if !desc.is_null() {
        return (desc as ULONG_PTR).wrapping_sub(
            core::mem::offset_of!(glsl_ffp_fragment_shader, entry) as ULONG_PTR,
        ) as *mut glsl_ffp_fragment_shader;
    }
    glsl_desc = malloc(::core::mem::size_of::<glsl_ffp_fragment_shader>() as size_t)
        as *mut glsl_ffp_fragment_shader;
    if glsl_desc.is_null() {
        return ::core::ptr::null_mut::<glsl_ffp_fragment_shader>();
    }
    (*glsl_desc).entry.settings = *args;
    (*glsl_desc).id = shader_glsl_generate_ffp_fragment_shader(priv_0, args, context_gl);
    list_init(&raw mut (*glsl_desc).linked_programs);
    add_ffp_frag_shader(
        &raw mut (*priv_0).ffp_fragment_shaders,
        &raw mut (*glsl_desc).entry,
    );
    return glsl_desc;
}

unsafe extern "C" fn shader_glsl_init_vs_uniform_locations(gl_info: *const wined3d_gl_info, priv_0: *mut shader_glsl_priv, program_id: GLuint, vs: *mut glsl_vs_program, vs_c_count: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint;
    let mut name: *mut wined3d_string_buffer = string_buffer_get(core::ptr::addr_of_mut!((*priv_0).string_buffers));

    i = 0 as ::core::ffi::c_uint;
    while i < vs_c_count {
        string_buffer_sprintf(name, b"vs_c[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).uniform_f_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }
    memset(
        (core::ptr::addr_of_mut!((*vs).uniform_f_locations) as *mut GLint).add(vs_c_count as usize) as *mut GLint as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        ((WINED3D_MAX_VS_CONSTS_F as ::core::ffi::c_uint).wrapping_sub(vs_c_count) as usize).wrapping_mul(::core::mem::size_of::<GLuint>()),
    );

    i = 0 as ::core::ffi::c_uint;
    while i < WINED3D_MAX_CONSTS_I as ::core::ffi::c_uint {
        string_buffer_sprintf(name, b"vs_i[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).uniform_i_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < WINED3D_MAX_CONSTS_B as ::core::ffi::c_uint {
        string_buffer_sprintf(name, b"vs_b[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).uniform_b_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }

    (*vs).pos_fixup_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"pos_fixup\0".as_ptr() as *const GLchar);
    (*vs).base_vertex_id_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"base_vertex_id\0".as_ptr() as *const GLchar);

    i = 0 as ::core::ffi::c_uint;
    while i < MAX_VERTEX_BLENDS as ::core::ffi::c_uint {
        string_buffer_sprintf(name, b"ffp_modelview_matrix[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).modelview_matrix_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }
    (*vs).projection_matrix_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_projection_matrix\0".as_ptr() as *const GLchar);
    (*vs).normal_matrix_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_normal_matrix\0".as_ptr() as *const GLchar);
    i = 0 as ::core::ffi::c_uint;
    while i < WINED3D_MAX_FFP_TEXTURES as ::core::ffi::c_uint {
        string_buffer_sprintf(name, b"ffp_texture_matrix[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).texture_matrix_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }
    (*vs).material_ambient_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_material.ambient\0".as_ptr() as *const GLchar);
    (*vs).material_diffuse_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_material.diffuse\0".as_ptr() as *const GLchar);
    (*vs).material_specular_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_material.specular\0".as_ptr() as *const GLchar);
    (*vs).material_emissive_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_material.emissive\0".as_ptr() as *const GLchar);
    (*vs).material_shininess_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_material.shininess\0".as_ptr() as *const GLchar);
    (*vs).light_ambient_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_light_ambient\0".as_ptr() as *const GLchar);
    i = 0 as ::core::ffi::c_uint;
    while i < WINED3D_MAX_ACTIVE_LIGHTS as ::core::ffi::c_uint {
        string_buffer_sprintf(name, b"ffp_light[%u].diffuse\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].diffuse = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].specular\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].specular = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].ambient\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].ambient = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].position\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].position = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].direction\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].direction = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].range\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].range = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].falloff\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].falloff = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].c_att\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].c_att = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].l_att\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].l_att = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].q_att\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].q_att = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].cos_htheta\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].cos_htheta = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"ffp_light[%u].cos_hphi\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*vs).light_location[i as usize].cos_hphi = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }
    (*vs).pointsize_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.size\0".as_ptr() as *const GLchar);
    (*vs).pointsize_min_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.size_min\0".as_ptr() as *const GLchar);
    (*vs).pointsize_max_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.size_max\0".as_ptr() as *const GLchar);
    (*vs).pointsize_c_att_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.c_att\0".as_ptr() as *const GLchar);
    (*vs).pointsize_l_att_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.l_att\0".as_ptr() as *const GLchar);
    (*vs).pointsize_q_att_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_point.q_att\0".as_ptr() as *const GLchar);
    (*vs).clip_planes_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"clip_planes\0".as_ptr() as *const GLchar);

    string_buffer_release(core::ptr::addr_of_mut!((*priv_0).string_buffers), name);
}

unsafe extern "C" fn shader_glsl_init_ds_uniform_locations(gl_info: *const wined3d_gl_info, priv_: *mut shader_glsl_priv, program_id: GLuint, ds: *mut glsl_ds_program) {
    (*ds).pos_fixup_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"pos_fixup\0" as *const u8 as *const GLchar);
}

unsafe extern "C" fn shader_glsl_init_gs_uniform_locations(gl_info: *const wined3d_gl_info, priv_: *mut shader_glsl_priv, program_id: GLuint, gs: *mut glsl_gs_program) {
    (*gs).pos_fixup_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"pos_fixup\0".as_ptr() as *const GLchar);
}

unsafe extern "C" fn shader_glsl_init_ps_uniform_locations(gl_info: *const wined3d_gl_info, priv_0: *mut shader_glsl_priv, program_id: GLuint, ps: *mut glsl_ps_program, ps_c_count: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut name: *mut wined3d_string_buffer = string_buffer_get(&raw mut (*priv_0).string_buffers);

    i = 0;
    while i < ps_c_count {
        string_buffer_sprintf(name, b"ps_c[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).uniform_f_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }
    memset(
        (&raw mut (*ps).uniform_f_locations as *mut GLint).offset(ps_c_count as isize) as *mut GLint as *mut ::core::ffi::c_void,
        0xff,
        ((WINED3D_MAX_PS_CONSTS_F as ::core::ffi::c_uint).wrapping_sub(ps_c_count) as usize).wrapping_mul(::core::mem::size_of::<GLuint>()),
    );

    i = 0;
    while i < WINED3D_MAX_CONSTS_I {
        string_buffer_sprintf(name, b"ps_i[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).uniform_i_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < WINED3D_MAX_CONSTS_B {
        string_buffer_sprintf(name, b"ps_b[%u]\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).uniform_b_locations[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < WINED3D_MAX_FFP_TEXTURES {
        string_buffer_sprintf(name, b"bumpenv_mat%u\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).bumpenv_mat_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"bumpenv_lum_scale%u\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).bumpenv_lum_scale_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"bumpenv_lum_offset%u\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).bumpenv_lum_offset_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        string_buffer_sprintf(name, b"tss_const%u\0".as_ptr() as *const ::core::ffi::c_char, i);
        (*ps).tss_constant_location[i as usize] = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, (*name).buffer);
        i = i.wrapping_add(1);
    }

    (*ps).tex_factor_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"tex_factor\0".as_ptr() as *const GLchar);
    (*ps).specular_enable_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"specular_enable\0".as_ptr() as *const GLchar);

    (*ps).fog_color_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_fog.color\0".as_ptr() as *const GLchar);
    (*ps).fog_density_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_fog.density\0".as_ptr() as *const GLchar);
    (*ps).fog_end_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_fog.end\0".as_ptr() as *const GLchar);
    (*ps).fog_scale_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"ffp_fog.scale\0".as_ptr() as *const GLchar);

    (*ps).alpha_test_ref_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"alpha_test_ref\0".as_ptr() as *const GLchar);

    (*ps).color_key_location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program_id, b"color_key\0".as_ptr() as *const GLchar);

    string_buffer_release(&raw mut (*priv_0).string_buffers, name);
}

unsafe extern "C" fn shader_glsl_compile_compute_shader(
    priv_0: *mut shader_glsl_priv,
    context_gl: *const wined3d_context_gl,
    shader: *mut wined3d_shader,
) -> HRESULT {
    let mut ctx_data: *mut glsl_context_data = (*context_gl).c.shader_backend_data as *mut glsl_context_data;
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut buffer: *mut wined3d_string_buffer = core::ptr::addr_of_mut!((*priv_0).shader_buffer);
    let mut gl_shaders: *mut glsl_cs_compiled_shader = core::ptr::null_mut();
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();
    let mut entry: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let mut shader_id: GLuint = 0;
    let mut program_id: GLuint = 0;

    entry = malloc(core::mem::size_of::<glsl_shader_prog_link>() as size_t) as *mut glsl_shader_prog_link;
    if entry.is_null() {
        ERR!("Out of memory.\n");
        return E_OUTOFMEMORY;
    }

    (*shader).backend_data = calloc(1, (core::mem::size_of::<glsl_shader_private>() as size_t) as _);
    if (*shader).backend_data.is_null() {
        ERR!("Failed to allocate backend data.\n");
        free(entry as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;

    (*shader_data).gl_shaders.cs = malloc(core::mem::size_of::<glsl_cs_compiled_shader>() as size_t) as *mut glsl_cs_compiled_shader;
    if (*shader_data).gl_shaders.cs.is_null() {
        ERR!("Failed to allocate GL shader array.\n");
        free(entry as *mut core::ffi::c_void);
        free((*shader).backend_data);
        (*shader).backend_data = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*shader_data).shader_array_size = 1;
    gl_shaders = (*shader_data).gl_shaders.cs;

    TRACE!("Compiling compute shader %p.\n", shader);

    string_buffer_clear(buffer);
    shader_id = shader_glsl_generate_compute_shader(context_gl, priv_0, shader);
    let fresh16 = (*shader_data).num_gl_shaders;
    (*shader_data).num_gl_shaders = (*shader_data).num_gl_shaders.wrapping_add(1);
    (*gl_shaders.offset(fresh16 as isize)).id = shader_id;

    program_id = ((*gl_info).gl_ops.ext.p_glCreateProgram.unwrap_unchecked())();

    TRACE!("Created new GLSL shader program %u.\n", program_id);

    (*entry).id = program_id;
    (*entry).vs.id = 0;
    (*entry).hs.id = 0;
    (*entry).ds.id = 0;
    (*entry).gs.id = 0;
    (*entry).ps.id = 0;
    (*entry).cs.id = shader_id;
    (*entry).constant_version = 0;
    (*entry).bitfields = ((*entry).bitfields & !(1 as DWORD)) | ((0 as DWORD) & (1 as DWORD));
    add_glsl_program_entry(priv_0, entry);

    TRACE!("Attaching GLSL shader object %u to program %u.\n", shader_id, program_id);
    ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, shader_id);
    checkGLcall!(gl_info, "glAttachShader");

    list_add_head(core::ptr::addr_of_mut!((*shader).linked_programs), core::ptr::addr_of_mut!((*entry).cs.shader_entry));

    TRACE!("Linking GLSL shader program %u.\n", program_id);
    ((*gl_info).gl_ops.ext.p_glLinkProgram.unwrap_unchecked())(program_id);
    shader_glsl_validate_link(gl_info, program_id);

    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(program_id);
    checkGLcall!(gl_info, "glUseProgram");
    shader_glsl_load_program_resources(context_gl, priv_0, program_id, shader);
    shader_glsl_load_images(gl_info, priv_0, program_id, core::ptr::addr_of_mut!((*shader).reg_maps));

    (*entry).constant_update_mask = 0;

    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(if !(*ctx_data).glsl_program.is_null() {
        (*(*ctx_data).glsl_program).id
    } else {
        0
    });
    checkGLcall!(gl_info, "glUseProgram");
    return WINED3D_OK;
}

unsafe extern "C" fn find_glsl_compute_shader(
    context_gl: *const wined3d_context_gl,
    priv_: *mut shader_glsl_priv,
    shader: *mut wined3d_shader,
) -> GLuint {
    let mut shader_data: *mut glsl_shader_private = core::ptr::null_mut();

    if (*shader).backend_data.is_null() {
        WARN!("Failed to find GLSL program for compute shader %p.\n", shader);
        if (shader_glsl_compile_compute_shader(priv_, context_gl, shader) < 0) {
            ERR!("Failed to compile compute shader %p.\n", shader);
            return 0;
        }
    }
    shader_data = (*shader).backend_data as *mut glsl_shader_private;
    return (*(*shader_data).gl_shaders.cs.offset(0 as isize)).id;
}

unsafe extern "C" fn set_glsl_compute_shader_program(
    context_gl: *const wined3d_context_gl,
    state: *const wined3d_state,
    priv_0: *mut shader_glsl_priv,
    ctx_data: *mut glsl_context_data,
) {
    let mut entry: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let mut shader: *mut wined3d_shader = core::ptr::null_mut();
    let mut key: glsl_program_key = glsl_program_key {
        vs_id: 0,
        hs_id: 0,
        ds_id: 0,
        gs_id: 0,
        ps_id: 0,
        cs_id: 0,
    };
    let mut cs_id: GLuint = 0;

    if !((*context_gl).c.shader_update_mask()
        & ((1 as u32) << (WINED3D_SHADER_TYPE_COMPUTE as u32))
        != 0)
    {
        return;
    }

    shader = (*state).shader[WINED3D_SHADER_TYPE_COMPUTE as usize];
    if shader.is_null() {
        WARN!("Compute shader is NULL.\n");
        (*ctx_data).glsl_program = core::ptr::null_mut();
        return;
    }

    cs_id = find_glsl_compute_shader(context_gl, priv_0, shader);
    memset(
        core::ptr::addr_of_mut!(key) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<glsl_program_key>() as usize,
    );
    key.cs_id = cs_id;
    entry = get_glsl_program_entry(priv_0, core::ptr::addr_of_mut!(key));
    if entry.is_null() {
        ERR!(
            "Failed to find GLSL program for compute shader %p.\n",
            shader
        );
    }
    (*ctx_data).glsl_program = entry;
}

unsafe extern "C" fn set_glsl_shader_program(
    context_gl: *const wined3d_context_gl,
    state: *const wined3d_state,
    priv_0: *mut shader_glsl_priv,
    ctx_data: *mut glsl_context_data,
) {
    let d3d_info: *const wined3d_d3d_info = (*context_gl).c.d3d_info;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut pre_rasterization_shader: *const wined3d_shader = core::ptr::null();
    let mut hshader: *mut wined3d_shader = core::ptr::null_mut();
    let mut dshader: *mut wined3d_shader = core::ptr::null_mut();
    let mut gshader: *mut wined3d_shader = core::ptr::null_mut();
    let mut entry: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let mut vshader: *mut wined3d_shader = core::ptr::null_mut();
    let mut pshader: *mut wined3d_shader = core::ptr::null_mut();
    let mut reorder_shader_id: GLuint = 0;
    let mut key: glsl_program_key = core::mem::zeroed();
    let mut attribs_map: uint32_t = 0;
    let mut program_id: GLuint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut vs_id: GLuint = 0;
    let mut hs_id: GLuint = 0;
    let mut ds_id: GLuint = 0;
    let mut gs_id: GLuint = 0;
    let mut ps_id: GLuint = 0;
    let mut ps_list: *mut list = core::ptr::null_mut();
    let mut vs_list: *mut list = core::ptr::null_mut();
    let mut tmp_name: *mut wined3d_string_buffer = core::ptr::null_mut();

    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_VERTEX)) == 0
        && !(*ctx_data).glsl_program.is_null()
    {
        vs_id = (*(*ctx_data).glsl_program).vs.id;
        vs_list = &raw mut (*(*ctx_data).glsl_program).vs.shader_entry;

        if use_vs(state) != 0 || ((*d3d_info).ffp_hlsl() as ::core::ffi::c_int) != 0 {
            vshader = (*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize];
        }
    } else if use_vs(state) != 0 || ((*d3d_info).ffp_hlsl() as ::core::ffi::c_int) != 0 {
        let mut vs_compile_args: vs_compile_args = core::mem::zeroed();

        vshader = (*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize];

        find_vs_compile_args(state, vshader, &raw mut vs_compile_args, &raw const (*context_gl).c);
        vs_id = find_glsl_vertex_shader(context_gl, priv_0, vshader, &raw mut vs_compile_args);
        vs_list = &raw mut (*vshader).linked_programs;
    } else if (*priv_0).vertex_pipe == &raw const glsl_vertex_pipe {
        let mut ffp_shader: *mut glsl_ffp_vertex_shader = core::ptr::null_mut();
        let mut settings: wined3d_ffp_vs_settings = core::mem::zeroed();

        wined3d_ffp_get_vs_settings(state, &raw const (*context_gl).c.stream_info, d3d_info, &raw mut settings);
        ffp_shader = shader_glsl_find_ffp_vertex_shader(priv_0, gl_info, &raw mut settings);
        vs_id = (*ffp_shader).id;
        vs_list = &raw mut (*ffp_shader).linked_programs;
    }

    hshader = (*state).shader[WINED3D_SHADER_TYPE_HULL as usize];
    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_HULL)) == 0
        && !(*ctx_data).glsl_program.is_null()
    {
        hs_id = (*(*ctx_data).glsl_program).hs.id;
    } else if !hshader.is_null() {
        hs_id = find_glsl_hull_shader(context_gl, priv_0, hshader);
    }

    dshader = (*state).shader[WINED3D_SHADER_TYPE_DOMAIN as usize];
    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_DOMAIN)) == 0
        && !(*ctx_data).glsl_program.is_null()
    {
        ds_id = (*(*ctx_data).glsl_program).ds.id;
    } else if !dshader.is_null() {
        let mut args: ds_compile_args = core::mem::zeroed();

        find_ds_compile_args(state, dshader, &raw mut args, &raw const (*context_gl).c);
        ds_id = find_glsl_domain_shader(context_gl, priv_0, dshader, &raw mut args);
    }

    gshader = (*state).shader[WINED3D_SHADER_TYPE_GEOMETRY as usize];
    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_GEOMETRY)) == 0
        && !(*ctx_data).glsl_program.is_null()
    {
        gs_id = (*(*ctx_data).glsl_program).gs.id;
    } else if !gshader.is_null() {
        let mut args_0: gs_compile_args = core::mem::zeroed();

        find_gs_compile_args(state, gshader, &raw mut args_0, &raw const (*context_gl).c);
        gs_id = find_glsl_geometry_shader(context_gl, priv_0, gshader, &raw mut args_0);
    }

    /* A pixel shader is not used when rasterization is disabled. */
    if is_rasterization_disabled(gshader) != 0 {
        ps_id = 0;
        ps_list = core::ptr::null_mut();
    } else if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_PIXEL)) == 0
        && !(*ctx_data).glsl_program.is_null()
    {
        ps_id = (*(*ctx_data).glsl_program).ps.id;
        ps_list = &raw mut (*(*ctx_data).glsl_program).ps.shader_entry;

        if use_ps(state) != 0 {
            pshader = (*state).shader[WINED3D_SHADER_TYPE_PIXEL as usize];
        }
    } else if use_ps(state) != 0 {
        let mut ps_compile_args: ps_compile_args = core::mem::zeroed();

        pshader = (*state).shader[WINED3D_SHADER_TYPE_PIXEL as usize];
        find_ps_compile_args(
            state,
            pshader,
            (*context_gl).c.stream_info.position_transformed() as BOOL,
            &raw mut ps_compile_args,
            &raw const (*context_gl).c,
        );
        ps_id = find_glsl_fragment_shader(context_gl, priv_0, pshader, &raw mut ps_compile_args);
        ps_list = &raw mut (*pshader).linked_programs;
    } else if (*priv_0).fragment_pipe == &raw const glsl_fragment_pipe
        && !(!vshader.is_null()
            && (*vshader).reg_maps.shader_version.major as ::core::ffi::c_int >= 4)
    {
        let mut ffp_shader_0: *mut glsl_ffp_fragment_shader = core::ptr::null_mut();
        let mut settings_0: ffp_frag_settings = core::mem::zeroed();

        wined3d_ffp_get_fs_settings(state, d3d_info, &raw mut settings_0);
        ffp_shader_0 = shader_glsl_find_ffp_fragment_shader(priv_0, &raw mut settings_0, context_gl);
        ps_id = (*ffp_shader_0).id;
        ps_list = &raw mut (*ffp_shader_0).linked_programs;
    }

    key.vs_id = vs_id;
    key.hs_id = hs_id;
    key.ds_id = ds_id;
    key.gs_id = gs_id;
    key.ps_id = ps_id;
    key.cs_id = 0;

    let all_zero = vs_id == 0 && hs_id == 0 && ds_id == 0 && gs_id == 0 && ps_id == 0;
    let reuse = all_zero || {
        entry = get_glsl_program_entry(priv_0, &raw const key);
        !entry.is_null()
    };
    if reuse {
        (*ctx_data).glsl_program = entry;
        return;
    }

    /* If we get to this point, then no matching program exists, so we create one */
    program_id = ((*gl_info).gl_ops.ext.p_glCreateProgram.unwrap_unchecked())();

    /* Create the entry */
    entry = malloc(core::mem::size_of::<glsl_shader_prog_link>() as size_t)
        as *mut glsl_shader_prog_link;
    (*entry).id = program_id;
    (*entry).vs.id = vs_id;
    (*entry).hs.id = hs_id;
    (*entry).ds.id = ds_id;
    (*entry).gs.id = gs_id;
    (*entry).ps.id = ps_id;
    (*entry).cs.id = 0;
    (*entry).constant_version = 0;
    (*entry).set_shader_controlled_clip_distances(0 as DWORD);
    /* Add the hash table entry */
    add_glsl_program_entry(priv_0, entry);

    /* Set the current program */
    (*ctx_data).glsl_program = entry;

    /* Attach GLSL vshader */
    if vs_id != 0 {
        ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, vs_id);
        checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);

        list_add_head(vs_list, &raw mut (*entry).vs.shader_entry);
    }

    if !vshader.is_null() {
        attribs_map = (*vshader).reg_maps.input_registers as uint32_t;
        if ((*vshader).reg_maps.shader_version.major as ::core::ffi::c_int) < 4 {
            reorder_shader_id = shader_glsl_generate_vs3_rasterizer_input_setup(
                priv_0,
                vshader,
                pshader,
                (((*state).primitive_type as ::core::ffi::c_uint == WINED3D_PT_POINTLIST as ::core::ffi::c_uint)
                    && (*vshader).reg_maps.point_size() as ::core::ffi::c_int != 0) as BOOL,
                ((((*d3d_info).emulated_flatshading() as ::core::ffi::c_int) != 0)
                    && ((*state).extra_vs_args.flat_shading as ::core::ffi::c_int != 0)) as BOOL,
                gl_info,
            );

            ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, reorder_shader_id);
            checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);
            /* Flag the reorder function for deletion, it will be freed
             * automatically when the program is destroyed. */
            ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())(reorder_shader_id);
        }
    } else {
        attribs_map = (1 << WINED3D_FFP_ATTRIBS_COUNT) - 1;
    }

    if shader_glsl_use_explicit_attrib_location(gl_info) == 0 {
        /* Bind vertex attributes to a corresponding index number to match
         * the same index numbers as ARB_vertex_programs (makes loading
         * vertex attributes simpler). With this method, we can use the
         * exact same code to load the attributes later for both ARB and
         * GLSL shaders.
         *
         * We have to do this here because we need to know the Program ID
         * in order to make the bindings work, and it has to be done prior
         * to linking the GLSL program. */
        tmp_name = string_buffer_get(&raw mut (*priv_0).string_buffers);
        while attribs_map != 0 {
            i = wined3d_bit_scan(&raw mut attribs_map) as ::core::ffi::c_uint;
            string_buffer_sprintf(tmp_name, b"vs_in%u\0".as_ptr() as PCHAR, i);
            ((*gl_info).gl_ops.ext.p_glBindAttribLocation.unwrap_unchecked())(program_id, i as GLuint, (*tmp_name).buffer);
            if !vshader.is_null() && (*vshader).reg_maps.shader_version.major as ::core::ffi::c_int >= 4 {
                string_buffer_sprintf(tmp_name, b"vs_in_uint%u\0".as_ptr() as PCHAR, i);
                ((*gl_info).gl_ops.ext.p_glBindAttribLocation.unwrap_unchecked())(program_id, i as GLuint, (*tmp_name).buffer);
                string_buffer_sprintf(tmp_name, b"vs_in_int%u\0".as_ptr() as PCHAR, i);
                ((*gl_info).gl_ops.ext.p_glBindAttribLocation.unwrap_unchecked())(program_id, i as GLuint, (*tmp_name).buffer);
            }
        }
        checkGLcall!(gl_info, b"glBindAttribLocation\0".as_ptr() as PCHAR);

        if use_legacy_fragment_output(gl_info) == 0 {
            i = 0 as ::core::ffi::c_uint;
            while i < WINED3D_MAX_RENDER_TARGETS as ::core::ffi::c_uint {
                string_buffer_sprintf(tmp_name, b"color_out%u\0".as_ptr() as PCHAR, i);
                if !(*state).blend_state.is_null() && (*(*state).blend_state).dual_source != 0 {
                    ((*gl_info).gl_ops.ext.p_glBindFragDataLocationIndexed.unwrap_unchecked())(
                        program_id,
                        0 as GLuint,
                        i as GLuint,
                        (*tmp_name).buffer,
                    );
                } else {
                    ((*gl_info).gl_ops.ext.p_glBindFragDataLocation.unwrap_unchecked())(program_id, i as GLuint, (*tmp_name).buffer);
                }
                checkGLcall!(gl_info, b"glBindFragDataLocation\0".as_ptr() as PCHAR);
                i = i.wrapping_add(1);
            }
        }
        string_buffer_release(&raw mut (*priv_0).string_buffers, tmp_name);
    }

    if !hshader.is_null() {
        ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, hs_id);
        checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);

        list_add_head(&raw mut (*hshader).linked_programs, &raw mut (*entry).hs.shader_entry);
    }

    if !dshader.is_null() {
        ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, ds_id);
        checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);

        list_add_head(&raw mut (*dshader).linked_programs, &raw mut (*entry).ds.shader_entry);
    }

    if !gshader.is_null() {
        ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, gs_id);
        checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);

        shader_glsl_init_transform_feedback(context_gl, priv_0, program_id, gshader);

        list_add_head(&raw mut (*gshader).linked_programs, &raw mut (*entry).gs.shader_entry);
    }

    /* Attach GLSL pshader */
    if ps_id != 0 {
        ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program_id, ps_id);
        checkGLcall!(gl_info, b"glAttachShader\0".as_ptr() as PCHAR);

        list_add_head(ps_list, &raw mut (*entry).ps.shader_entry);
    }

    /* Link the program */
    ((*gl_info).gl_ops.ext.p_glLinkProgram.unwrap_unchecked())(program_id);
    shader_glsl_validate_link(gl_info, program_id);

    shader_glsl_init_vs_uniform_locations(
        gl_info,
        priv_0,
        program_id,
        &raw mut (*entry).vs,
        if !vshader.is_null() {
            (*(*vshader).limits).constant_float
        } else {
            0 as ::core::ffi::c_uint
        },
    );
    shader_glsl_init_ds_uniform_locations(gl_info, priv_0, program_id, &raw mut (*entry).ds);
    shader_glsl_init_gs_uniform_locations(gl_info, priv_0, program_id, &raw mut (*entry).gs);
    shader_glsl_init_ps_uniform_locations(
        gl_info,
        priv_0,
        program_id,
        &raw mut (*entry).ps,
        if !pshader.is_null() {
            (*(*pshader).limits).constant_float
        } else {
            0 as ::core::ffi::c_uint
        },
    );
    checkGLcall!(gl_info, b"find glsl program uniform locations\0".as_ptr() as PCHAR);

    pre_rasterization_shader = if !gshader.is_null() {
        gshader as *const wined3d_shader
    } else if !dshader.is_null() {
        dshader as *const wined3d_shader
    } else {
        vshader as *const wined3d_shader
    };
    if !pre_rasterization_shader.is_null()
        && (*pre_rasterization_shader).reg_maps.shader_version.major as ::core::ffi::c_int >= 4
    {
        let clip_distance_count: ::core::ffi::c_uint = wined3d_popcount(
            (*pre_rasterization_shader).reg_maps.clip_distance_mask() as ::core::ffi::c_uint,
        );
        (*entry).set_shader_controlled_clip_distances(1 as DWORD);
        (*entry).set_clip_distance_mask(wined3d_mask_from_size(clip_distance_count) as DWORD);
    }

    if needs_legacy_glsl_syntax(gl_info) != 0 {
        if !pshader.is_null()
            && (*pshader).reg_maps.shader_version.major as ::core::ffi::c_int >= 3
            && (*pshader).u.ps.declared_in_count > vec4_varyings(3 as DWORD, gl_info)
        {
            /* Shader needs vertex color clamping disabled. */
            (*entry).vs.vertex_color_clamp = GL_FALSE as GLenum;
        } else {
            (*entry).vs.vertex_color_clamp = GL_FIXED_ONLY_ARB as GLenum;
        }
    } else {
        /* With core profile we never change vertex_color_clamp from
         * GL_FIXED_ONLY_MODE (which is also the initial value) so we never call
         * glClampColorARB(). */
        (*entry).vs.vertex_color_clamp = GL_FIXED_ONLY_ARB as GLenum;
    }

    /* Set the shader to allow uniform loading on it */
    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(program_id);
    checkGLcall!(gl_info, b"glUseProgram\0".as_ptr() as PCHAR);

    (*entry).constant_update_mask = 0 as DWORD;
    if !vshader.is_null() {
        (*entry).constant_update_mask |= WINED3D_SHADER_CONST_VS_F as DWORD;
        if (*vshader).reg_maps.integer_constants != 0 {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_VS_I as DWORD;
        }
        if (*vshader).reg_maps.boolean_constants != 0 {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_VS_B as DWORD;
        }
        if (*entry).vs.pos_fixup_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_POS_FIXUP as DWORD;
        }
        if (*entry).vs.base_vertex_id_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_BASE_VERTEX_ID as DWORD;
        }

        shader_glsl_load_program_resources(context_gl, priv_0, program_id, vshader);
    } else {
        (*entry).constant_update_mask |= (WINED3D_SHADER_CONST_FFP_MODELVIEW
            | WINED3D_SHADER_CONST_FFP_PROJ
            | WINED3D_SHADER_CONST_FFP_LIGHTS) as DWORD;

        i = 1 as ::core::ffi::c_uint;
        while i < MAX_VERTEX_BLENDS as ::core::ffi::c_uint {
            if (*entry).vs.modelview_matrix_location[i as usize] != -(1 as ::core::ffi::c_int) {
                (*entry).constant_update_mask |= WINED3D_SHADER_CONST_FFP_VERTEXBLEND as DWORD;
                break;
            }
            i = i.wrapping_add(1);
        }

        i = 0 as ::core::ffi::c_uint;
        while i < WINED3D_MAX_FFP_TEXTURES as ::core::ffi::c_uint {
            if (*entry).vs.texture_matrix_location[i as usize] != -(1 as ::core::ffi::c_int) {
                (*entry).constant_update_mask |= WINED3D_SHADER_CONST_FFP_TEXMATRIX as DWORD;
                break;
            }
            i = i.wrapping_add(1);
        }

        if (*entry).vs.material_ambient_location != -(1 as ::core::ffi::c_int)
            || (*entry).vs.material_diffuse_location != -(1 as ::core::ffi::c_int)
            || (*entry).vs.material_specular_location != -(1 as ::core::ffi::c_int)
            || (*entry).vs.material_emissive_location != -(1 as ::core::ffi::c_int)
            || (*entry).vs.material_shininess_location != -(1 as ::core::ffi::c_int)
        {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_FFP_MATERIAL as DWORD;
        }
    }
    if (*entry).vs.clip_planes_location != -(1 as ::core::ffi::c_int) {
        (*entry).constant_update_mask |= WINED3D_SHADER_CONST_VS_CLIP_PLANES as DWORD;
    }
    if (*entry).vs.pointsize_min_location != -(1 as ::core::ffi::c_int) {
        (*entry).constant_update_mask |= WINED3D_SHADER_CONST_VS_POINTSIZE as DWORD;
    }

    if !hshader.is_null() {
        shader_glsl_load_program_resources(context_gl, priv_0, program_id, hshader);
    }

    if !dshader.is_null() {
        if (*entry).ds.pos_fixup_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_POS_FIXUP as DWORD;
        }

        shader_glsl_load_program_resources(context_gl, priv_0, program_id, dshader);
    }

    if !gshader.is_null() {
        if (*entry).gs.pos_fixup_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_POS_FIXUP as DWORD;
        }

        shader_glsl_load_program_resources(context_gl, priv_0, program_id, gshader);
    }

    if ps_id != 0 {
        if !pshader.is_null() {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_F as DWORD;
            if (*pshader).reg_maps.integer_constants != 0 {
                (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_I as DWORD;
            }
            if (*pshader).reg_maps.boolean_constants != 0 {
                (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_B as DWORD;
            }

            shader_glsl_load_program_resources(context_gl, priv_0, program_id, pshader);
            shader_glsl_load_images(gl_info, priv_0, program_id, &raw mut (*pshader).reg_maps);
        } else {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_FFP_PS as DWORD;

            shader_glsl_load_samplers(
                &raw const (*context_gl).c,
                priv_0,
                program_id,
                core::ptr::null(),
            );
        }

        i = 0 as ::core::ffi::c_uint;
        while i < WINED3D_MAX_FFP_TEXTURES as ::core::ffi::c_uint {
            if (*entry).ps.bumpenv_mat_location[i as usize] != -(1 as ::core::ffi::c_int) {
                (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_BUMP_ENV as DWORD;
                break;
            }
            i = i.wrapping_add(1);
        }

        if (*entry).ps.fog_color_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_FOG as DWORD;
        }
        if (*entry).ps.alpha_test_ref_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_PS_ALPHA_TEST as DWORD;
        }
        if (*entry).ps.color_key_location != -(1 as ::core::ffi::c_int) {
            (*entry).constant_update_mask |= WINED3D_SHADER_CONST_FFP_COLOR_KEY as DWORD;
        }
    }
}

unsafe extern "C" fn shader_glsl_precompile(shader_priv: *mut ::core::ffi::c_void, shader: *mut wined3d_shader) {
    let mut device: *mut wined3d_device = (*shader).device;
    let mut context: *mut wined3d_context = ::core::ptr::null_mut::<wined3d_context>();
    if (*shader).reg_maps.shader_version.type_ as ::core::ffi::c_uint
        == WINED3D_SHADER_TYPE_COMPUTE as ::core::ffi::c_uint
    {
        context = context_acquire(
            device,
            ::core::ptr::null_mut::<wined3d_texture>(),
            0 as ::core::ffi::c_uint,
        );
        shader_glsl_compile_compute_shader(
            shader_priv as *mut shader_glsl_priv,
            wined3d_context_gl(context),
            shader,
        );
        context_release(context);
    }
}

unsafe extern "C" fn shader_glsl_update_graphics_program(
    priv_0: *mut shader_glsl_priv,
    context_gl: *mut wined3d_context_gl,
    state: *const wined3d_state,
) {
    let ctx_data: *mut glsl_context_data =
        (*context_gl).c.shader_backend_data as *mut glsl_context_data;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut glsl_program: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let mut current_vertex_color_clamp: GLenum;
    let mut program_id: GLuint;
    let prev_id: GLuint;

    (*(*priv_0).vertex_pipe)
        .vp_apply_draw_state
        .unwrap_unchecked()(&raw mut (*context_gl).c, state);
    (*(*priv_0).fragment_pipe)
        .fp_apply_draw_state
        .unwrap_unchecked()(&raw mut (*context_gl).c, state);

    prev_id = if !(*ctx_data).glsl_program.is_null() {
        (*(*ctx_data).glsl_program).id
    } else {
        0
    };
    set_glsl_shader_program(context_gl, state, priv_0, ctx_data);
    glsl_program = (*ctx_data).glsl_program;

    if !glsl_program.is_null() {
        program_id = (*glsl_program).id;
        current_vertex_color_clamp = (*glsl_program).vs.vertex_color_clamp;
        if (*glsl_program).shader_controlled_clip_distances() != 0 {
            wined3d_context_gl_enable_clip_distances(
                context_gl,
                (*glsl_program).clip_distance_mask() as uint32_t,
            );
        } else if ((*context_gl).c.shader_update_mask()
            & (1 << WINED3D_SHADER_TYPE_VERTEX))
            != 0
        {
            wined3d_context_gl_enable_clip_distances(
                context_gl,
                (*state).extra_vs_args.clip_planes as uint32_t,
            );
        }
    } else {
        program_id = 0;
        current_vertex_color_clamp = GL_FIXED_ONLY_ARB;
    }

    if (*ctx_data).vertex_color_clamp != current_vertex_color_clamp {
        (*ctx_data).vertex_color_clamp = current_vertex_color_clamp;
        if (*gl_info).supported[ARB_COLOR_BUFFER_FLOAT as usize] != 0 {
            ((*gl_info).gl_ops.ext.p_glClampColorARB.unwrap_unchecked())(
                GL_CLAMP_VERTEX_COLOR_ARB,
                current_vertex_color_clamp,
            );
            checkGLcall!(gl_info, b"glClampColorARB\0".as_ptr() as PCHAR);
        } else {
            WINE_FIXME!("Vertex color clamp needs to be changed, but extension not supported.\n");
        }
    }

    WINE_TRACE!("Using GLSL program %u.\n", program_id);

    if prev_id != program_id {
        ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(program_id);
        checkGLcall!(gl_info, b"glUseProgram\0".as_ptr() as PCHAR);

        if !glsl_program.is_null() {
            (*context_gl).c.constant_update_mask |= (*glsl_program).constant_update_mask;
        }
    }

    (*context_gl).c.set_shader_update_mask(((*context_gl).c.shader_update_mask() | ((1 << WINED3D_SHADER_TYPE_COMPUTE) as DWORD)) as _);
}

unsafe extern "C" fn shader_glsl_apply_draw_state(
    shader_priv: *mut core::ffi::c_void,
    context: *mut wined3d_context,
    state: *const wined3d_state,
) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let priv_0: *mut shader_glsl_priv = shader_priv as *mut shader_glsl_priv;

    shader_glsl_update_legacy_states(context_gl, state);

    if (*(*context_gl).gl_info).supported[ARB_FRAMEBUFFER_SRGB as usize] != 0
        && ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_PIXEL)) != 0
    {
        state_srgbwrite(
            core::ptr::addr_of_mut!((*context_gl).c),
            state,
            STATE_RENDER!(WINED3D_RS_SRGBWRITEENABLE),
        );
    }

    if (*context).shader_update_mask() & !(1 << WINED3D_SHADER_TYPE_COMPUTE) != 0 {
        shader_glsl_update_graphics_program(priv_0, context_gl, state);
    }

    if (*context).constant_update_mask != 0 {
        shader_glsl_load_constants(priv_0, context, state);
    }
}

unsafe extern "C" fn shader_glsl_update_compute_program(
    priv_: *mut shader_glsl_priv,
    context_gl: *mut wined3d_context_gl,
    state: *const wined3d_state,
) {
    let ctx_data: *mut glsl_context_data =
        (*context_gl).c.shader_backend_data as *mut glsl_context_data;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut program_id: GLuint = 0;
    let mut prev_id: GLuint = 0;

    prev_id = if !(*ctx_data).glsl_program.is_null() {
        (*(*ctx_data).glsl_program).id
    } else {
        0
    };
    set_glsl_compute_shader_program(context_gl, state, priv_, ctx_data);
    program_id = if !(*ctx_data).glsl_program.is_null() {
        (*(*ctx_data).glsl_program).id
    } else {
        0
    };

    if prev_id != program_id {
        ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(program_id);
        checkGLcall!(gl_info, "glUseProgram");
    }

    (*context_gl).c.set_shader_update_mask(((*context_gl).c.shader_update_mask() | ((1 << WINED3D_SHADER_TYPE_PIXEL)
        | (1 << WINED3D_SHADER_TYPE_VERTEX)
        | (1 << WINED3D_SHADER_TYPE_GEOMETRY)
        | (1 << WINED3D_SHADER_TYPE_HULL)
        | (1 << WINED3D_SHADER_TYPE_DOMAIN))) as _);
}

unsafe extern "C" fn shader_glsl_apply_compute_state(shader_priv: *mut core::ffi::c_void, context: *mut wined3d_context, state: *const wined3d_state) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let priv_: *mut shader_glsl_priv = shader_priv as *mut shader_glsl_priv;

    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_COMPUTE)) != 0 {
        shader_glsl_update_compute_program(priv_, context_gl, state);
    }
}

unsafe extern "C" fn shader_glsl_invalidate_current_program(context: *mut wined3d_context) {
    let ctx_data: *mut glsl_context_data = (*context).shader_backend_data as *mut glsl_context_data;

    (*ctx_data).glsl_program = core::ptr::null_mut();
    (*context).set_shader_update_mask(((1 << WINED3D_SHADER_TYPE_PIXEL)
        | (1 << WINED3D_SHADER_TYPE_VERTEX)
        | (1 << WINED3D_SHADER_TYPE_GEOMETRY)
        | (1 << WINED3D_SHADER_TYPE_HULL)
        | (1 << WINED3D_SHADER_TYPE_DOMAIN)
        | (1 << WINED3D_SHADER_TYPE_COMPUTE)) as _);
}

unsafe extern "C" fn shader_glsl_disable(shader_priv: *mut core::ffi::c_void, context: *mut wined3d_context) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let ctx_data: *mut glsl_context_data = (*context).shader_backend_data as *mut glsl_context_data;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let priv_: *mut shader_glsl_priv = shader_priv as *mut shader_glsl_priv;

    shader_glsl_invalidate_current_program(context);
    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(0 as GLuint);
    checkGLcall!(gl_info, b"glUseProgram\0".as_ptr() as *const i8);

    (*(*priv_).vertex_pipe)
        .vp_disable
        .unwrap_unchecked()(context);
    (*(*priv_).fragment_pipe)
        .fp_disable
        .unwrap_unchecked()(context);

    if needs_legacy_glsl_syntax(gl_info) != 0
        && (*gl_info).supported[ARB_COLOR_BUFFER_FLOAT as usize] != 0
    {
        (*ctx_data).vertex_color_clamp = GL_FIXED_ONLY_ARB as GLenum;
        ((*gl_info).gl_ops.ext.p_glClampColorARB.unwrap_unchecked())(
            GL_CLAMP_VERTEX_COLOR_ARB as GLenum,
            GL_FIXED_ONLY_ARB as GLenum,
        );
        checkGLcall!(gl_info, b"glClampColorARB\0".as_ptr() as *const i8);
    }
}

unsafe extern "C" fn shader_glsl_invalidate_contexts_program(
    device: *mut wined3d_device,
    program: *const glsl_shader_prog_link,
) {
    let mut ctx_data: *const glsl_context_data = core::ptr::null::<glsl_context_data>();
    let mut context: *mut wined3d_context = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;
    while i < (*device).context_count {
        context = *(*device).contexts.offset(i as isize);
        ctx_data = (*context).shader_backend_data as *const glsl_context_data;
        if (*ctx_data).glsl_program == program as *mut glsl_shader_prog_link {
            shader_glsl_invalidate_current_program(context);
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_destroy(shader: *mut wined3d_shader) {
    let mut shader_data: *mut glsl_shader_private = (*shader).backend_data as *mut glsl_shader_private;
    let mut device: *mut wined3d_device = (*shader).device;
    let mut priv_: *mut shader_glsl_priv = (*device).shader_priv as *mut shader_glsl_priv;
    let mut gl_info: *const wined3d_gl_info = core::ptr::null();
    let mut linked_programs: *const list = core::ptr::null();
    let mut context: *mut wined3d_context = core::ptr::null_mut();

    if shader_data.is_null() || (*shader_data).num_gl_shaders == 0 {
        free(shader_data as *mut core::ffi::c_void);
        (*shader).backend_data = core::ptr::null_mut();
        return;
    }

    context = context_acquire(device, core::ptr::null_mut(), 0);
    gl_info = (*wined3d_context_gl(context)).gl_info;

    TRACE!("Deleting linked programs.\n");
    linked_programs = core::ptr::addr_of_mut!((*shader).linked_programs);
    if list_empty(linked_programs) == 0 {
        let mut entry: *mut glsl_shader_prog_link = core::ptr::null_mut();
        let mut entry2: *mut glsl_shader_prog_link = core::ptr::null_mut();
        let mut i: UINT = 0;

        match (*shader).reg_maps.shader_version.type_ as u32 {
            WINED3D_SHADER_TYPE_PIXEL => {
                let gl_shaders: *mut glsl_ps_compiled_shader = (*shader_data).gl_shaders.ps;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting pixel shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.ps as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).ps.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).ps.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).ps.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            WINED3D_SHADER_TYPE_VERTEX => {
                let gl_shaders: *mut glsl_vs_compiled_shader = (*shader_data).gl_shaders.vs;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting vertex shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.vs as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).vs.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).vs.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).vs.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            WINED3D_SHADER_TYPE_HULL => {
                let gl_shaders: *mut glsl_hs_compiled_shader = (*shader_data).gl_shaders.hs;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting hull shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.hs as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, hs.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).hs.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, hs.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).hs.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).hs.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, hs.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            WINED3D_SHADER_TYPE_DOMAIN => {
                let gl_shaders: *mut glsl_ds_compiled_shader = (*shader_data).gl_shaders.ds;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting domain shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.ds as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, ds.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).ds.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, ds.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).ds.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).ds.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, ds.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            WINED3D_SHADER_TYPE_GEOMETRY => {
                let gl_shaders: *mut glsl_gs_compiled_shader = (*shader_data).gl_shaders.gs;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting geometry shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.gs as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, gs.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).gs.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, gs.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).gs.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).gs.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, gs.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            WINED3D_SHADER_TYPE_COMPUTE => {
                let gl_shaders: *mut glsl_cs_compiled_shader = (*shader_data).gl_shaders.cs;

                i = 0;
                while i < (*shader_data).num_gl_shaders {
                    TRACE!("Deleting compute shader %u.\n", (*gl_shaders.add(i as usize)).id);
                    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*gl_shaders.add(i as usize)).id);
                    checkGLcall!(gl_info, "glDeleteShader");
                    i = i.wrapping_add(1);
                }
                free((*shader_data).gl_shaders.cs as *mut core::ffi::c_void);

                entry = ((*linked_programs).next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, cs.shader_entry))
                    as *mut glsl_shader_prog_link;
                entry2 = ((*entry).cs.shader_entry.next as *mut u8)
                    .sub(core::mem::offset_of!(glsl_shader_prog_link, cs.shader_entry))
                    as *mut glsl_shader_prog_link;
                while core::ptr::addr_of_mut!((*entry).cs.shader_entry) as *const list != linked_programs {
                    shader_glsl_invalidate_contexts_program(device, entry);
                    delete_glsl_program_entry(priv_, gl_info, entry);
                    entry = entry2;
                    entry2 = ((*entry).cs.shader_entry.next as *mut u8)
                        .sub(core::mem::offset_of!(glsl_shader_prog_link, cs.shader_entry))
                        as *mut glsl_shader_prog_link;
                }
            }

            _ => {
                ERR!("Unhandled shader type %#x.\n", (*shader).reg_maps.shader_version.type_ as u32);
            }
        }
    }

    free((*shader).backend_data as *mut core::ffi::c_void);
    (*shader).backend_data = core::ptr::null_mut();

    context_release(context);
}

unsafe extern "C" fn glsl_program_key_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let k: *const glsl_program_key = key as *const glsl_program_key;
    let prog: *const glsl_shader_prog_link = WINE_RB_ENTRY_VALUE!(entry, glsl_shader_prog_link, program_lookup_entry);
    let mut ret: core::ffi::c_int;

    ret = wined3d_uint32_compare((*k).vs_id as uint32_t, (*prog).vs.id as uint32_t);
    if ret != 0 {
        return ret;
    }
    ret = wined3d_uint32_compare((*k).ps_id as uint32_t, (*prog).ps.id as uint32_t);
    if ret != 0 {
        return ret;
    }
    ret = wined3d_uint32_compare((*k).gs_id as uint32_t, (*prog).gs.id as uint32_t);
    if ret != 0 {
        return ret;
    }
    ret = wined3d_uint32_compare((*k).hs_id as uint32_t, (*prog).hs.id as uint32_t);
    if ret != 0 {
        return ret;
    }
    ret = wined3d_uint32_compare((*k).ds_id as uint32_t, (*prog).ds.id as uint32_t);
    if ret != 0 {
        return ret;
    }
    ret = wined3d_uint32_compare((*k).cs_id as uint32_t, (*prog).cs.id as uint32_t);
    if ret != 0 {
        return ret;
    }

    return 0;
}

unsafe extern "C" fn constant_heap_init(heap: *mut constant_heap, constant_count: ::core::ffi::c_uint) -> BOOL {
    let mut size: SIZE_T = (constant_count as SIZE_T).wrapping_add(1 as SIZE_T).wrapping_mul(::core::mem::size_of::<constant_entry>() as SIZE_T)
        .wrapping_add((constant_count as SIZE_T).wrapping_mul(::core::mem::size_of::<BOOL>() as SIZE_T))
        .wrapping_add((constant_count as SIZE_T).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as SIZE_T));
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    mem = malloc(size as size_t);
    if mem.is_null() {
        ERR!("Failed to allocate memory\n");
        return FALSE as BOOL;
    }

    (*heap).entries = mem as *mut constant_entry;
    (*(*heap).entries.add(1 as usize)).version = 0 as ::core::ffi::c_uint;
    (*heap).contained = (*heap).entries.add(constant_count as usize).add(1 as usize) as *mut BOOL;
    memset(
        (*heap).contained as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (constant_count as size_t).wrapping_mul(::core::mem::size_of::<BOOL>() as size_t),
    );
    (*heap).positions = (*heap).contained.add(constant_count as usize) as *mut ::core::ffi::c_uint;
    (*heap).size = 1 as ::core::ffi::c_uint;

    return TRUE as BOOL;
}

unsafe extern "C" fn constant_free(heap: *mut constant_heap) {
    free((*heap).entries as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn shader_glsl_alloc(device: *mut wined3d_device, vertex_pipe: *const wined3d_vertex_pipe_ops, fragment_pipe: *const wined3d_fragment_pipe_ops) -> HRESULT {
    let mut stack_size: SIZE_T = (wined3d_log2i(if WINED3D_MAX_VS_CONSTS_F > WINED3D_MAX_PS_CONSTS_F { WINED3D_MAX_VS_CONSTS_F } else { WINED3D_MAX_PS_CONSTS_F }).wrapping_add(1)) as SIZE_T;
    let mut vertex_priv: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut fragment_priv: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut priv_: *mut shader_glsl_priv = ::core::ptr::null_mut::<shader_glsl_priv>();

    priv_ = calloc((1 as size_t) as _, (::core::mem::size_of::<shader_glsl_priv>() as size_t) as _) as *mut shader_glsl_priv;
    if priv_.is_null() {
        return E_OUTOFMEMORY;
    }

    if wined3d_settings.shader_backend as ::core::ffi::c_uint == WINED3D_SHADER_BACKEND_GLSL_VKD3D as ::core::ffi::c_uint
    {
        (*priv_).use_vkd3d = true;
    }

    string_buffer_list_init(::core::ptr::addr_of_mut!((*priv_).string_buffers));

    vertex_priv = (*vertex_pipe).vp_alloc.unwrap_unchecked()(
        ::core::ptr::addr_of!(glsl_shader_backend),
        priv_ as *mut ::core::ffi::c_void,
    );
    if vertex_priv.is_null() {
        ERR!("Failed to initialize vertex pipe.\n");
        free(priv_ as *mut ::core::ffi::c_void);
        return E_FAIL;
    }

    fragment_priv = (*fragment_pipe).alloc_private.unwrap_unchecked()(
        ::core::ptr::addr_of!(glsl_shader_backend),
        priv_ as *mut ::core::ffi::c_void,
    );
    if fragment_priv.is_null() {
        ERR!("Failed to initialize fragment pipe.\n");
        (*vertex_pipe).vp_free.unwrap_unchecked()(
            device,
            ::core::ptr::null_mut::<wined3d_context>(),
        );
        free(priv_ as *mut ::core::ffi::c_void);
        return E_FAIL;
    }

    'fail: {
        if string_buffer_init(::core::ptr::addr_of_mut!((*priv_).shader_buffer)) == 0 {
            ERR!("Failed to initialize shader buffer.\n");
            break 'fail;
        }

        (*priv_).stack = calloc((stack_size as size_t) as _, (::core::mem::size_of::<::core::ffi::c_uchar>() as size_t) as _) as *mut ::core::ffi::c_uchar;
        if (*priv_).stack.is_null() {
            ERR!("Failed to allocate memory.\n");
            break 'fail;
        }

        if constant_heap_init(::core::ptr::addr_of_mut!((*priv_).vconst_heap), WINED3D_MAX_VS_CONSTS_F as ::core::ffi::c_uint) == 0 {
            ERR!("Failed to initialize vertex shader constant heap\n");
            break 'fail;
        }

        if constant_heap_init(::core::ptr::addr_of_mut!((*priv_).pconst_heap), WINED3D_MAX_PS_CONSTS_F as ::core::ffi::c_uint) == 0 {
            ERR!("Failed to initialize pixel shader constant heap\n");
            break 'fail;
        }

        wine_rb_init(
            ::core::ptr::addr_of_mut!((*priv_).program_lookup),
            Some(
                glsl_program_key_compare
                    as unsafe extern "C" fn(*const ::core::ffi::c_void, *const rb_entry) -> ::core::ffi::c_int,
            ),
        );

        (*priv_).next_constant_version = 1 as UINT;
        (*priv_).vertex_pipe = vertex_pipe;
        (*priv_).fragment_pipe = fragment_pipe;
        (*priv_).legacy_lighting = ((*(*device).wined3d).flags & WINED3D_LEGACY_FFP_LIGHTING as ::core::ffi::c_uint) as BOOL;

        (*device).vertex_priv = vertex_priv;
        (*device).fragment_priv = fragment_priv;
        (*device).shader_priv = priv_ as *mut ::core::ffi::c_void;

        return WINED3D_OK;
    }

    constant_free(::core::ptr::addr_of_mut!((*priv_).pconst_heap));
    constant_free(::core::ptr::addr_of_mut!((*priv_).vconst_heap));
    free((*priv_).stack as *mut ::core::ffi::c_void);
    string_buffer_free(::core::ptr::addr_of_mut!((*priv_).shader_buffer));
    (*fragment_pipe).free_private.unwrap_unchecked()(
        device,
        ::core::ptr::null_mut::<wined3d_context>(),
    );
    (*vertex_pipe).vp_free.unwrap_unchecked()(
        device,
        ::core::ptr::null_mut::<wined3d_context>(),
    );
    free(priv_ as *mut ::core::ffi::c_void);
    return E_OUTOFMEMORY;
}

unsafe extern "C" fn shader_glsl_free(device: *mut wined3d_device, context: *mut wined3d_context) {
    let priv_: *mut shader_glsl_priv = (*device).shader_priv as *mut shader_glsl_priv;

    wine_rb_destroy(&raw mut (*priv_).program_lookup, None, core::ptr::null_mut());
    constant_free(&raw mut (*priv_).pconst_heap);
    constant_free(&raw mut (*priv_).vconst_heap);
    free((*priv_).stack as *mut core::ffi::c_void);
    string_buffer_list_cleanup(&raw mut (*priv_).string_buffers);
    string_buffer_free(&raw mut (*priv_).shader_buffer);
    (*(*priv_).fragment_pipe)
        .free_private
        .unwrap_unchecked()(device, context);
    (*(*priv_).vertex_pipe)
        .vp_free
        .unwrap_unchecked()(device, context);

    free((*device).shader_priv as *mut core::ffi::c_void);
    (*device).shader_priv = core::ptr::null_mut();
}

unsafe extern "C" fn shader_glsl_allocate_context_data(context: *mut wined3d_context) -> BOOL {
    let mut ctx_data: *mut glsl_context_data = core::ptr::null_mut::<glsl_context_data>();
    ctx_data = calloc(1, (core::mem::size_of::<glsl_context_data>() as usize) as _) as *mut glsl_context_data;
    if ctx_data.is_null() {
        return (FALSE) as BOOL;
    }
    (*ctx_data).vertex_color_clamp = GL_FIXED_ONLY_ARB as GLenum;
    (*context).shader_backend_data = ctx_data as *mut core::ffi::c_void;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn shader_glsl_free_context_data(context: *mut wined3d_context) {
    free((*context).shader_backend_data);
}

unsafe extern "C" fn shader_glsl_init_context_state(context: *mut wined3d_context) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;

    (*gl_info).gl_ops.gl.p_glEnable.unwrap_unchecked()(GL_PROGRAM_POINT_SIZE as GLenum);
    checkGLcall!(gl_info, b"GL_PROGRAM_POINT_SIZE\0".as_ptr() as *const i8);
}

unsafe extern "C" fn shader_glsl_get_shader_model(gl_info: *const wined3d_gl_info) -> ::core::ffi::c_uint {
    let mut shader_model_4: BOOL = ((*gl_info).glsl_version >= MAKEDWORD_VERSION!(1, 50)
        && (*gl_info).supported[ARB_SHADER_BIT_ENCODING as usize] != 0
        && (*gl_info).supported[ARB_TEXTURE_SWIZZLE as usize] != 0
        && (*gl_info).supported[EXT_SHADER_INTEGER_MIX as usize] != 0) as BOOL;

    if shader_model_4 != 0
        && (*gl_info).supported[ARB_COMPUTE_SHADER as usize] != 0
        && (*gl_info).supported[ARB_CULL_DISTANCE as usize] != 0
        && (*gl_info).supported[ARB_DERIVATIVE_CONTROL as usize] != 0
        && (*gl_info).supported[ARB_GPU_SHADER5 as usize] != 0
        && (*gl_info).supported[ARB_SHADER_ATOMIC_COUNTERS as usize] != 0
        && (*gl_info).supported[ARB_SHADER_IMAGE_LOAD_STORE as usize] != 0
        && (*gl_info).supported[ARB_SHADER_IMAGE_SIZE as usize] != 0
        && (*gl_info).supported[ARB_SHADING_LANGUAGE_PACKING as usize] != 0
        && (*gl_info).supported[ARB_TESSELLATION_SHADER as usize] != 0
        && (*gl_info).supported[ARB_TEXTURE_GATHER as usize] != 0
        && (*gl_info).supported[ARB_TRANSFORM_FEEDBACK3 as usize] != 0
    {
        return 5;
    }

    if shader_model_4 != 0 {
        return 4;
    }

    /* Support for texldd and texldl instructions in pixel shaders is required
     * for SM3. */
    if shader_glsl_has_core_grad(gl_info) != 0 || (*gl_info).supported[ARB_SHADER_TEXTURE_LOD as usize] != 0 {
        return 3;
    }

    return 2;
}

unsafe extern "C" fn shader_glsl_get_caps(adapter: *const wined3d_adapter, caps: *mut shader_caps) {
    let gl_info: *const wined3d_gl_info = &raw const (*wined3d_adapter_gl_const(adapter)).gl_info;
    let shader_model: core::ffi::c_uint = shader_glsl_get_shader_model(gl_info);

    TRACE!("Shader model %u.\n", shader_model);

    memset(
        caps as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<shader_caps>() as size_t,
    );

    (*caps).vs_version = min!(wined3d_settings.max_sm_vs, shader_model);
    (*caps).hs_version = min!(wined3d_settings.max_sm_hs, shader_model);
    (*caps).ds_version = min!(wined3d_settings.max_sm_ds, shader_model);
    (*caps).gs_version = min!(wined3d_settings.max_sm_gs, shader_model);
    (*caps).ps_version = min!(wined3d_settings.max_sm_ps, shader_model);
    (*caps).cs_version = min!(wined3d_settings.max_sm_cs, shader_model);

    (*caps).vs_version = if (*gl_info).supported[ARB_VERTEX_SHADER as usize] != 0 {
        (*caps).vs_version
    } else {
        0
    };
    (*caps).ps_version = if (*gl_info).supported[ARB_FRAGMENT_SHADER as usize] != 0 {
        (*caps).ps_version
    } else {
        0
    };

    (*caps).vs_uniform_count = min!(
        WINED3D_MAX_VS_CONSTS_F,
        (*gl_info).limits.glsl_vs_float_constants,
    );
    (*caps).ps_uniform_count = min!(
        WINED3D_MAX_PS_CONSTS_F,
        (*gl_info).limits.glsl_ps_float_constants,
    );
    (*caps).varying_count = (*gl_info).limits.glsl_varyings;

    /* FIXME: The following line is card dependent. -8.0 to 8.0 is the
     * Direct3D minimum requirement.
     *
     * Both GL_ARB_fragment_program and GLSL require a "maximum representable magnitude"
     * of colors to be 2^10, and 2^32 for other floats. Should we use 1024 here?
     *
     * The problem is that the refrast clamps temporary results in the shader to
     * [-MaxValue;+MaxValue]. If the card's max value is bigger than the one we advertize here,
     * then applications may miss the clamping behavior. On the other hand, if it is smaller,
     * the shader will generate incorrect results too. Unfortunately, GL deliberately doesn't
     * offer a way to query this.
     */
    if shader_model >= 4 {
        (*caps).ps_1x_max_value = FLT_MAX;
    } else {
        (*caps).ps_1x_max_value = 1024.0f32;
    }

    /* Ideally we'd only set caps like sRGB writes here if supported by both
     * the shader backend and the fragment pipe, but we can get called before
     * shader_glsl_alloc(). */
    if needs_interpolation_qualifiers_for_shader_outputs(gl_info) != 0 {
        (*caps).wined3d_caps |= WINED3D_SHADER_CAP_OUTPUT_INTERPOLATION;
    }
    if shader_glsl_full_ffp_varyings(gl_info) != 0 {
        (*caps).wined3d_caps |= WINED3D_SHADER_CAP_FULL_FFP_VARYINGS;
    }
}

unsafe extern "C" fn shader_glsl_color_fixup_supported(fixup: color_fixup_desc) -> BOOL {
    /* We support everything except YUV conversions. */
    return (is_complex_fixup(fixup) == 0) as BOOL;
}

unsafe extern "C" fn shader_glsl_handle_instruction(ins: *const wined3d_shader_instruction) {
    let hw_fct: SHADER_HANDLER = shader_glsl_instruction_handler_table[(*ins).handler_idx as usize];

    /* Unhandled opcode */
    if hw_fct.is_none()
    {
        return;
    }
    (hw_fct.unwrap_unchecked())(ins);

    shader_glsl_add_instruction_modifiers(ins);
}

unsafe extern "C" fn shader_glsl_shader_compile(
    context: *mut wined3d_context,
    shader_desc: *const wined3d_shader_desc,
    shader_type: wined3d_shader_type,
) -> uint64_t {
    ERR!("Not implemented.\n");
    0
}

unsafe extern "C" fn glsl_vertex_pipe_vp_apply_draw_state(
    context: *mut wined3d_context,
    state: *const wined3d_state,
) {}

unsafe extern "C" fn glsl_vertex_pipe_vp_disable(context: *const wined3d_context) {}

unsafe extern "C" fn glsl_vertex_pipe_vp_get_caps(adapter: *const wined3d_adapter, caps: *mut wined3d_vertex_caps) {
    let gl_info: *const wined3d_gl_info = &raw const (*(wined3d_adapter_gl_const(adapter))).gl_info;

    memset(caps as *mut core::ffi::c_void, 0, core::mem::size_of::<wined3d_vertex_caps>());

    (*caps).emulated_flatshading = (needs_legacy_glsl_syntax(gl_info) == 0) as core::ffi::c_int as BOOL;
    (*caps).max_active_lights = WINED3D_MAX_ACTIVE_LIGHTS as DWORD;
    (*caps).max_vertex_blend_matrices = MAX_VERTEX_BLENDS as DWORD;
    (*caps).max_vertex_blend_matrix_index = 0 as DWORD;
    (*caps).vertex_processing_caps = (WINED3DVTXPCAPS_TEXGEN
        | WINED3DVTXPCAPS_MATERIALSOURCE7
        | WINED3DVTXPCAPS_VERTEXFOG
        | WINED3DVTXPCAPS_DIRECTIONALLIGHTS
        | WINED3DVTXPCAPS_POSITIONALLIGHTS
        | WINED3DVTXPCAPS_LOCALVIEWER
        | WINED3DVTXPCAPS_TEXGEN_SPHEREMAP) as DWORD;
    (*caps).fvf_caps = (WINED3DFVFCAPS_PSIZE | 8) as DWORD;
    (*caps).max_user_clip_planes = (*gl_info).limits.user_clip_distances as DWORD;
    (*caps).raster_caps = WINED3DPRASTERCAPS_FOGRANGE as DWORD;
}

unsafe extern "C" fn glsl_vertex_pipe_vp_get_emul_mask(
    adapter: *const wined3d_adapter,
) -> ::core::ffi::c_uint {
    if (*wined3d_adapter_gl_const(adapter)).gl_info.supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
        return GL_EXT_EMUL_ARB_MULTITEXTURE as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}

unsafe extern "C" fn glsl_vertex_pipe_vp_alloc(
    shader_backend: *const wined3d_shader_backend_ops,
    shader_priv: *mut core::ffi::c_void,
) -> *mut core::ffi::c_void {
    let mut priv_: *mut shader_glsl_priv = core::ptr::null_mut();
    if shader_backend == core::ptr::addr_of!(glsl_shader_backend) {
        priv_ = shader_priv as *mut shader_glsl_priv;
        wine_rb_init(
            core::ptr::addr_of_mut!((*priv_).ffp_vertex_shaders),
            Some(
                wined3d_ffp_vertex_program_key_compare
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const rb_entry,
                    ) -> core::ffi::c_int,
            ),
        );
        return priv_ as *mut core::ffi::c_void;
    }
    WINE_FIXME!("GLSL vertex pipe without GLSL shader backend not implemented.\n");
    return core::ptr::null_mut();
}

unsafe extern "C" fn shader_glsl_free_ffp_vertex_shader(entry: *mut wine_rb_entry, param: *mut core::ffi::c_void) {
    let mut shader: *mut glsl_ffp_vertex_shader = (entry as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(glsl_ffp_vertex_shader, desc.entry) as isize))
        as *mut glsl_ffp_vertex_shader;
    let mut program: *mut glsl_shader_prog_link = core::ptr::null_mut::<glsl_shader_prog_link>();
    let mut program2: *mut glsl_shader_prog_link = core::ptr::null_mut::<glsl_shader_prog_link>();
    let mut ctx: *mut glsl_ffp_destroy_ctx = param as *mut glsl_ffp_destroy_ctx;
    let mut gl_info: *const wined3d_gl_info = core::ptr::null::<wined3d_gl_info>();
    gl_info = (*(*ctx).context_gl).gl_info;
    program = ((*shader).linked_programs.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry) as isize),
    ) as *mut glsl_shader_prog_link;
    program2 = ((*program).vs.shader_entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry) as isize),
    ) as *mut glsl_shader_prog_link;
    while core::ptr::addr_of_mut!((*program).vs.shader_entry)
        != core::ptr::addr_of_mut!((*shader).linked_programs)
    {
        delete_glsl_program_entry((*ctx).priv_, gl_info, program);
        program = program2;
        program2 = ((*program).vs.shader_entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(glsl_shader_prog_link, vs.shader_entry) as isize),
        ) as *mut glsl_shader_prog_link;
    }
    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*shader).id);
    free(shader as *mut core::ffi::c_void);
}

unsafe extern "C" fn glsl_vertex_pipe_vp_free(device: *mut wined3d_device, context: *mut wined3d_context) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let priv_: *mut shader_glsl_priv = (*device).vertex_priv as *mut shader_glsl_priv;
    let mut ctx: glsl_ffp_destroy_ctx = glsl_ffp_destroy_ctx {
        priv_: core::ptr::null_mut::<shader_glsl_priv>(),
        context_gl: core::ptr::null::<wined3d_context_gl>(),
    };
    ctx.priv_ = priv_;
    ctx.context_gl = context_gl;
    wine_rb_destroy(
        core::ptr::addr_of_mut!((*priv_).ffp_vertex_shaders),
        Some(shader_glsl_free_ffp_vertex_shader),
        core::ptr::addr_of_mut!(ctx) as *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn glsl_vertex_pipe_nop(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {}


unsafe extern "C" fn glsl_vertex_pipe_vdecl(
    mut context: *mut wined3d_context,
    mut state: *const wined3d_state,
    mut state_id: DWORD,
) {
    let mut transformed: BOOL = (*context).stream_info.position_transformed() as BOOL;
    let mut wasrhw: BOOL = (*context).last_was_rhw() as BOOL;
    (*context).set_last_was_rhw(transformed as DWORD as DWORD);
    if transformed != wasrhw || (*context).stream_info.swizzle_map != (*context).last_swizzle_map {
        (*context).set_shader_update_mask(
            (*context).shader_update_mask()
                | ((1 as ::core::ffi::c_uint)
                    << WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_int) as DWORD,
        );
    }
    (*context).last_swizzle_map = (*context).stream_info.swizzle_map;
    if use_vs(state) == 0 {
        if use_ps(state) != 0
            && (*(*state).shader[WINED3D_SHADER_TYPE_PIXEL as usize])
                .reg_maps
                .shader_version
                .major as ::core::ffi::c_int
                == 1 as ::core::ffi::c_int
            && (*(*state).shader[WINED3D_SHADER_TYPE_PIXEL as usize])
                .reg_maps
                .shader_version
                .minor as ::core::ffi::c_int
                <= 3 as ::core::ffi::c_int
        {
            (*context).set_shader_update_mask(
                (*context).shader_update_mask()
                    | ((1 as ::core::ffi::c_uint)
                        << WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_int) as DWORD,
            );
        }
    }
}

unsafe extern "C" fn glsl_vertex_pipe_vs(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {
    (*context).set_shader_update_mask(((*context).shader_update_mask() | (1 << WINED3D_SHADER_TYPE_VERTEX)) as _);
    /* Different vertex shaders potentially require a different vertex attributes setup. */
    if !isStateDirty(context, (STATE_VDECL as u32)) {
        context_apply_state(context, state, (STATE_VDECL) as DWORD);
    }
}

unsafe extern "C" fn glsl_vertex_pipe_hs(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {
    (*context).set_shader_update_mask(((*context).shader_update_mask() | ((1 as DWORD) << WINED3D_SHADER_TYPE_DOMAIN)) as _);

    if !(*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize].is_null() {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | ((1 as DWORD) << WINED3D_SHADER_TYPE_VERTEX)) as _);
    }
}

unsafe extern "C" fn glsl_vertex_pipe_geometry_shader(
    mut context: *mut wined3d_context,
    mut state: *const wined3d_state,
    mut state_id: DWORD,
) {
    let mut ctx_data: *mut glsl_context_data =
        (*context).shader_backend_data as *mut glsl_context_data;
    let mut rasterization_disabled: BOOL = 0;
    rasterization_disabled = is_rasterization_disabled(
        (*state).shader[WINED3D_SHADER_TYPE_GEOMETRY as usize],
    );
    if (*ctx_data).rasterization_disabled != rasterization_disabled {
        (*context).set_shader_update_mask(
            (*context).shader_update_mask()
                | ((1 as ::core::ffi::c_uint)
                    << WINED3D_SHADER_TYPE_PIXEL as ::core::ffi::c_uint) as DWORD,
        );
    }
    (*ctx_data).rasterization_disabled = rasterization_disabled;
    if !(*state).shader[WINED3D_SHADER_TYPE_DOMAIN as usize].is_null() {
        (*context).set_shader_update_mask(
            (*context).shader_update_mask()
                | ((1 as ::core::ffi::c_uint)
                    << WINED3D_SHADER_TYPE_DOMAIN as ::core::ffi::c_uint) as DWORD,
        );
    } else if !(*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize].is_null()
        && (*(*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize])
            .reg_maps
            .shader_version
            .major as ::core::ffi::c_int
            >= 4 as ::core::ffi::c_int
    {
        (*context).set_shader_update_mask(
            (*context).shader_update_mask()
                | ((1 as ::core::ffi::c_uint)
                    << WINED3D_SHADER_TYPE_VERTEX as ::core::ffi::c_uint) as DWORD,
        );
    }
}

unsafe extern "C" fn glsl_vertex_pipe_pixel_shader(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {
    if !(*state).shader[WINED3D_SHADER_TYPE_GEOMETRY as usize].is_null() {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | ((1 as DWORD) << WINED3D_SHADER_TYPE_GEOMETRY)) as _);
    } else if !(*state).shader[WINED3D_SHADER_TYPE_DOMAIN as usize].is_null() {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | ((1 as DWORD) << WINED3D_SHADER_TYPE_DOMAIN)) as _);
    } else if !(*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize].is_null()
        && (*(*state).shader[WINED3D_SHADER_TYPE_VERTEX as usize])
            .reg_maps
            .shader_version
            .major as ::core::ffi::c_int
            >= 4
    {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | ((1 as DWORD) << WINED3D_SHADER_TYPE_VERTEX)) as _);
    }
}

unsafe extern "C" fn glsl_vertex_pipe_viewport(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {
    (*context).constant_update_mask |= WINED3D_SHADER_CONST_POS_FIXUP | WINED3D_SHADER_CONST_FFP_PROJ;
}




unsafe extern "C" fn glsl_fragment_pipe_apply_draw_state(
    context: *mut wined3d_context,
    state: *const wined3d_state,
) {}

unsafe extern "C" fn glsl_fragment_pipe_disable(context: *const wined3d_context) {}

unsafe extern "C" fn glsl_fragment_pipe_get_caps(adapter: *const wined3d_adapter, caps: *mut fragment_caps) {
    let gl_info: *const wined3d_gl_info = core::ptr::addr_of!((*wined3d_adapter_gl_const(adapter)).gl_info);

    memset(
        caps as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<fragment_caps>() as size_t,
    );
    (*caps).PrimitiveMiscCaps = (WINED3DPMISCCAPS_TSSARGTEMP
        | WINED3DPMISCCAPS_PERSTAGECONSTANT) as ::core::ffi::c_uint;
    (*caps).TextureOpCaps = (WINED3DTEXOPCAPS_DISABLE
        | WINED3DTEXOPCAPS_SELECTARG1
        | WINED3DTEXOPCAPS_SELECTARG2
        | WINED3DTEXOPCAPS_MODULATE4X
        | WINED3DTEXOPCAPS_MODULATE2X
        | WINED3DTEXOPCAPS_MODULATE
        | WINED3DTEXOPCAPS_ADDSIGNED2X
        | WINED3DTEXOPCAPS_ADDSIGNED
        | WINED3DTEXOPCAPS_ADD
        | WINED3DTEXOPCAPS_SUBTRACT
        | WINED3DTEXOPCAPS_ADDSMOOTH
        | WINED3DTEXOPCAPS_BLENDCURRENTALPHA
        | WINED3DTEXOPCAPS_BLENDFACTORALPHA
        | WINED3DTEXOPCAPS_BLENDTEXTUREALPHA
        | WINED3DTEXOPCAPS_BLENDDIFFUSEALPHA
        | WINED3DTEXOPCAPS_BLENDTEXTUREALPHAPM
        | WINED3DTEXOPCAPS_MODULATEALPHA_ADDCOLOR
        | WINED3DTEXOPCAPS_MODULATECOLOR_ADDALPHA
        | WINED3DTEXOPCAPS_MODULATEINVCOLOR_ADDALPHA
        | WINED3DTEXOPCAPS_MODULATEINVALPHA_ADDCOLOR
        | WINED3DTEXOPCAPS_DOTPRODUCT3
        | WINED3DTEXOPCAPS_MULTIPLYADD
        | WINED3DTEXOPCAPS_LERP
        | WINED3DTEXOPCAPS_BUMPENVMAP
        | WINED3DTEXOPCAPS_BUMPENVMAPLUMINANCE) as ::core::ffi::c_uint;
    (*caps).max_blend_stages = WINED3D_MAX_FFP_TEXTURES as ::core::ffi::c_uint;
    (*caps).max_textures = min!(
        (*gl_info).limits.samplers[WINED3D_SHADER_TYPE_PIXEL as usize],
        WINED3D_MAX_FFP_TEXTURES,
    );
}

unsafe extern "C" fn glsl_fragment_pipe_get_emul_mask(
    adapter: *const wined3d_adapter,
) -> core::ffi::c_uint {
    if (*wined3d_adapter_gl_const(adapter)).gl_info.supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
        return GL_EXT_EMUL_ARB_MULTITEXTURE as core::ffi::c_uint;
    }
    return 0 as core::ffi::c_uint;
}

unsafe extern "C" fn glsl_fragment_pipe_alloc(shader_backend: *const wined3d_shader_backend_ops, shader_priv: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut priv_0: *mut shader_glsl_priv = core::ptr::null_mut::<shader_glsl_priv>();
    if shader_backend == core::ptr::addr_of!(glsl_shader_backend) {
        priv_0 = shader_priv as *mut shader_glsl_priv;
        wine_rb_init(
            core::ptr::addr_of_mut!((*priv_0).ffp_fragment_shaders),
            core::prelude::v1::Some(wined3d_ffp_frag_program_key_compare
                as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
        );
        return priv_0 as *mut core::ffi::c_void;
    }
    WINE_FIXME!("GLSL fragment pipe without GLSL shader backend not implemented.\n");
    return core::ptr::null_mut();
}

unsafe extern "C" fn shader_glsl_free_ffp_fragment_shader(entry: *mut wine_rb_entry, param: *mut c_void) {
    let shader: *mut glsl_ffp_fragment_shader = (entry as *mut u8).offset(
        -(core::mem::offset_of!(glsl_ffp_fragment_shader, entry.entry) as isize),
    ) as *mut glsl_ffp_fragment_shader;
    let mut program: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let mut program2: *mut glsl_shader_prog_link = core::ptr::null_mut();
    let ctx: *mut glsl_ffp_destroy_ctx = param as *mut glsl_ffp_destroy_ctx;
    let mut gl_info: *const wined3d_gl_info = core::ptr::null();

    gl_info = (*(*ctx).context_gl).gl_info;
    program = ((*shader).linked_programs.next as *mut u8).offset(
        -(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry) as isize),
    ) as *mut glsl_shader_prog_link;
    program2 = ((*program).ps.shader_entry.next as *mut u8).offset(
        -(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry) as isize),
    ) as *mut glsl_shader_prog_link;
    while core::ptr::addr_of_mut!((*program).ps.shader_entry)
        != core::ptr::addr_of_mut!((*shader).linked_programs)
    {
        delete_glsl_program_entry((*ctx).priv_, gl_info, program);
        program = program2;
        program2 = ((*program).ps.shader_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(glsl_shader_prog_link, ps.shader_entry) as isize),
        ) as *mut glsl_shader_prog_link;
    }
    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())((*shader).id);
    free(shader as *mut c_void);
}

unsafe extern "C" fn glsl_fragment_pipe_free(device: *mut wined3d_device, context: *mut wined3d_context) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let priv_: *mut shader_glsl_priv = (*device).fragment_priv as *mut shader_glsl_priv;
    let mut ctx: glsl_ffp_destroy_ctx = glsl_ffp_destroy_ctx {
        priv_: core::ptr::null_mut::<shader_glsl_priv>(),
        context_gl: core::ptr::null::<wined3d_context_gl>(),
    };
    ctx.priv_ = priv_;
    ctx.context_gl = context_gl;
    wine_rb_destroy(
        core::ptr::addr_of_mut!((*priv_).ffp_fragment_shaders),
        Some(shader_glsl_free_ffp_fragment_shader as unsafe extern "C" fn(*mut rb_entry, *mut core::ffi::c_void)),
        core::ptr::addr_of_mut!(ctx) as *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn glsl_fragment_pipe_shader(
    mut context: *mut wined3d_context,
    mut state: *const wined3d_state,
    mut state_id: DWORD,
) {
    (*context).set_shader_update_mask(((*context).shader_update_mask() | (((1 as DWORD) << (WINED3D_SHADER_TYPE_PIXEL as u32)) as DWORD)) as _);
}



unsafe extern "C" fn glsl_fragment_pipe_vdecl(context: *mut wined3d_context, state: *const wined3d_state, state_id: DWORD) {
    let gl_info: *const wined3d_gl_info = (*wined3d_context_gl(context)).gl_info;

    if shader_glsl_full_ffp_varyings(gl_info) == 0 {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | (1 << WINED3D_SHADER_TYPE_PIXEL)) as _);
    }
}

unsafe extern "C" fn glsl_fragment_pipe_vs(context: *mut wined3d_context, state: *const wined3d_state, state_id: DWORD) {
    let gl_info: *const wined3d_gl_info = (*wined3d_context_gl(context)).gl_info;

    /* Because of settings->texcoords_initialized and args->texcoords_initialized. */
    if shader_glsl_full_ffp_varyings(gl_info) == 0 {
        (*context).set_shader_update_mask(((*context).shader_update_mask() | (1 << WINED3D_SHADER_TYPE_PIXEL)) as _);
    }
}

unsafe extern "C" fn glsl_fragment_pipe_tex_transform(
    context: *mut wined3d_context,
    state: *const wined3d_state,
    state_id: DWORD,
) {
    (*context).set_shader_update_mask(((*context).shader_update_mask() | (1 << WINED3D_SHADER_TYPE_PIXEL)) as _);
}

unsafe extern "C" fn glsl_fragment_pipe_alpha_test_func(context_gl: *mut wined3d_context_gl, state: *const wined3d_state) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut constants: *const wined3d_ffp_ps_constants = core::ptr::null();
    let mut buffer: *mut wined3d_buffer;
    let mut ref_: GLfloat;
    let func: GLint;
    func = wined3d_gl_compare_func((*state).extra_ps_args.alpha_func) as GLint;
    if func != 0 {
        buffer = (*(*context_gl).c.device).push_constants[WINED3D_PUSH_CONSTANTS_PS_FFP as usize];
        if !buffer.is_null() {
            constants = wined3d_buffer_load_sysmem(buffer, core::ptr::addr_of_mut!((*context_gl).c))
                as *const wined3d_ffp_ps_constants;
            ref_ = (*constants).alpha_test_ref as GLfloat;
        } else {
            ref_ = 0.0f32 as GLfloat;
        }
        (*gl_info)
            .gl_ops
            .gl
            .p_glAlphaFunc
            .unwrap_unchecked()(func as GLenum, ref_);
        checkGLcall!(gl_info, b"glAlphaFunc\0".as_ptr() as *const core::ffi::c_char);
    }
}




unsafe extern "C" fn glsl_fragment_pipe_alloc_context_data(
    context: *mut wined3d_context,
) -> BOOL {
    (TRUE as i32)
}

unsafe extern "C" fn glsl_fragment_pipe_free_context_data(context: *mut wined3d_context) {}

unsafe extern "C" fn shader_glsl_update_legacy_states(context_gl: *mut wined3d_context_gl, state: *const wined3d_state) {
    if (*(*context_gl).gl_info).supported[WINED3D_GLSL_130 as usize] == 0
        && ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_PIXEL)) != 0
    {
        state_shademode(&raw mut (*context_gl).c, state, STATE_RENDER!(WINED3D_RS_SHADEMODE));
    }

    if (*(*context_gl).gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] == 0 {
        return;
    }

    if ((*context_gl).c.shader_update_mask() & (1 << WINED3D_SHADER_TYPE_PIXEL)) != 0 {
        glsl_fragment_pipe_alpha_test_func(context_gl, state);
    }

    if ((*context_gl).c.constant_update_mask & WINED3D_SHADER_CONST_PS_ALPHA_TEST) != 0 {
        glsl_fragment_pipe_alpha_test_func(context_gl, state);
    }
}

unsafe extern "C" fn glsl_blitter_args_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let a: *const glsl_blitter_args = key as *const glsl_blitter_args;
    let b: *const glsl_blitter_args = core::ptr::addr_of!((*WINE_RB_ENTRY_VALUE!(entry, glsl_blitter_program, entry)).args);
    return memcmp(
        a as *const core::ffi::c_void,
        b as *const core::ffi::c_void,
        core::mem::size_of::<glsl_blitter_args>(),
    );
}

unsafe extern "C" fn glsl_free_blitter_program(entry: *mut rb_entry, ctx: *mut ::core::ffi::c_void) {
    let program: *mut glsl_blitter_program = WINE_RB_ENTRY_VALUE!(entry, glsl_blitter_program, entry);
    let context_gl: *mut wined3d_context_gl = ctx as *mut wined3d_context_gl;
    let gl_info: *const wined3d_gl_info;

    gl_info = (*context_gl).gl_info;
    ((*gl_info).gl_ops.ext.p_glDeleteProgram.unwrap_unchecked())((*program).id);
    checkGLcall!(gl_info, b"glDeleteProgram()\0" as *const u8 as *const ::core::ffi::c_char);
    free(program as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn glsl_blitter_destroy(
    mut blitter: *mut wined3d_blitter,
    mut context: *mut wined3d_context,
) {
    let mut context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut glsl_blitter: *mut wined3d_glsl_blitter = core::ptr::null_mut::<wined3d_glsl_blitter>();
    let mut next: *mut wined3d_blitter = core::ptr::null_mut::<wined3d_blitter>();

    next = (*blitter).next;
    if !next.is_null() {
        (*(*next).ops)
            .blitter_destroy
            .unwrap_unchecked()(next, context);
    }

    glsl_blitter = CONTAINING_RECORD!(blitter, wined3d_glsl_blitter, blitter);

    if (*glsl_blitter).palette_texture != 0 {
        (*gl_info)
            .gl_ops
            .gl
            .p_glDeleteTextures
            .unwrap_unchecked()(
            1 as GLsizei,
            core::ptr::addr_of_mut!((*glsl_blitter).palette_texture),
        );
    }

    wine_rb_destroy(
        core::ptr::addr_of_mut!((*glsl_blitter).programs),
        Some(
            glsl_free_blitter_program
                as unsafe extern "C" fn(*mut rb_entry, *mut ::core::ffi::c_void) -> (),
        ),
        context_gl as *mut ::core::ffi::c_void,
    );
    string_buffer_list_cleanup(core::ptr::addr_of_mut!((*glsl_blitter).string_buffers));

    free(glsl_blitter as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn glsl_blitter_generate_p8_shader(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
    args: *const glsl_blitter_args,
    output: *const core::ffi::c_char,
    tex_type: *const core::ffi::c_char,
    swizzle: *const core::ffi::c_char,
) {
    shader_addline(
        buffer,
        b"uniform sampler1D sampler_palette;\n\0" as *const u8 as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"\nvoid main()\n{\n\0" as *const u8 as *const core::ffi::c_char,
    );
    /* The alpha-component contains the palette index. */
    shader_addline(
        buffer,
        b"    float index = texture%s(sampler, out_texcoord.%s).%c;\n\0" as *const u8
            as *const core::ffi::c_char,
        if needs_legacy_glsl_syntax(gl_info) != 0 {
            tex_type
        } else {
            b"\0" as *const u8 as *const core::ffi::c_char
        },
        swizzle,
        if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
            'w' as i32
        } else {
            'x' as i32
        },
    );
    /* Scale the index by 255/256 and add a bias of 0.5 in order to sample in
     * the middle. */
    shader_addline(
        buffer,
        b"    index = (index * 255.0 + 0.5) / 256.0;\n\0" as *const u8 as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    %s = texture%s(sampler_palette, index);\n\0" as *const u8
            as *const core::ffi::c_char,
        output,
        if needs_legacy_glsl_syntax(gl_info) != 0 {
            b"1D\0" as *const u8 as *const core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const core::ffi::c_char
        },
    );
    if (*args).use_colour_key != 0 {
        shader_glsl_generate_colour_key_test(
            buffer,
            output,
            b"colour_key.low\0" as *const u8 as *const core::ffi::c_char,
            b"colour_key.high\0" as *const u8 as *const core::ffi::c_char,
        );
    }
    shader_addline(buffer, b"}\n\0" as *const u8 as *const core::ffi::c_char);
}

unsafe extern "C" fn gen_packed_yuv_read(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
    mut args: *const glsl_blitter_args,
    mut tex_type: *const ::core::ffi::c_char,
) {
    let mut complex_fixup: complex_fixup = get_complex_fixup((*args).fixup);
    let mut chroma: ::core::ffi::c_char = 0;
    let mut luminance: ::core::ffi::c_char = 0;
    let mut tex: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if complex_fixup as ::core::ffi::c_uint == COMPLEX_FIXUP_UYVY as ::core::ffi::c_uint {
        chroma = 'x' as i32 as ::core::ffi::c_char;
        luminance = (if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
            'w' as i32
        } else {
            'y' as i32
        }) as ::core::ffi::c_char;
    } else {
        chroma = (if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
            'w' as i32
        } else {
            'y' as i32
        }) as ::core::ffi::c_char;
        luminance = 'x' as i32 as ::core::ffi::c_char;
    }
    tex = if needs_legacy_glsl_syntax(gl_info) != 0 {
        tex_type
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    shader_addline(
        buffer,
        b"    texcoord.xy = out_texcoord.xy;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.x = (floor(texcoord.x * size.x) + 0.5) / size.x;\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = texture%s(sampler, texcoord.xy).%c;\n\0" as *const u8
            as *const ::core::ffi::c_char,
        tex,
        chroma as ::core::ffi::c_int,
    );
    shader_addline(
        buffer,
        b"    bool even = fract(texcoord.x * size.x * 0.5) < 0.5;\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    shader_addline(buffer, b"    if (even)\n\0" as *const u8 as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"        chroma.y = luminance;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(buffer, b"    else\n\0" as *const u8 as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"        chroma.x = luminance;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.x += even ? 1.0 / size.x : -1.0 / size.x;\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = texture%s(sampler, texcoord.xy).%c;\n\0" as *const u8
            as *const ::core::ffi::c_char,
        tex,
        chroma as ::core::ffi::c_int,
    );
    shader_addline(buffer, b"    if (even)\n\0" as *const u8 as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"        chroma.x = luminance;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(buffer, b"    else\n\0" as *const u8 as *const ::core::ffi::c_char);
    shader_addline(
        buffer,
        b"        chroma.y = luminance;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = texture%s(sampler, out_texcoord.xy).%c;\n\0" as *const u8
            as *const ::core::ffi::c_char,
        tex,
        luminance as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn gen_yv12_read(
    mut buffer: *mut wined3d_string_buffer,
    mut gl_info: *const wined3d_gl_info,
    mut tex_type: *const ::core::ffi::c_char,
) {
    let mut component: ::core::ffi::c_char =
        (if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
            'w' as i32
        } else {
            'x' as i32
        }) as ::core::ffi::c_char;
    let mut tex: *const ::core::ffi::c_char = if needs_legacy_glsl_syntax(gl_info) != 0 {
        tex_type
    } else {
        b"\0".as_ptr() as *const ::core::ffi::c_char
    };

    /* First sample the chroma values. */
    shader_addline(
        buffer,
        b"    texcoord.xy = out_texcoord.xy;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    /* The chroma planes have only half the width. */
    shader_addline(
        buffer,
        b"    texcoord.x *= 0.5;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    /* Read odd lines from the right side (add 0.5 to the x coordinate). */
    shader_addline(
        buffer,
        b"    if (fract(texcoord.y * size.y * 0.25) >= 0.5)\n\0".as_ptr()
            as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"        texcoord.x += 0.5;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );

    /* Clamp, keep the half pixel origin in mind. */
    shader_addline(
        buffer,
        b"    texcoord.y = clamp(2.0 / 3.0 + texcoord.y / 6.0, 2.0 / 3.0 + 0.5 / size.y, 5.0 / 6.0 - 0.5 / size.y);\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
    );

    shader_addline(
        buffer,
        b"    chroma.x = texture%s(sampler, texcoord.xy).%c;\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );

    /* The other chroma value is 1/6th of the texture lower. */
    shader_addline(
        buffer,
        b"    texcoord.y += 1.0 / 6.0;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    chroma.y = texture%s(sampler, texcoord.xy).%c;\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );

    /* Sample the luminance value. */
    shader_addline(
        buffer,
        b"    texcoord.xy = out_texcoord.xy;\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    /* Multiply the y coordinate by 2/3 and clamp it. */
    shader_addline(
        buffer,
        b"    texcoord.y = min(texcoord.y * 2.0 / 3.0, 2.0 / 3.0 - 0.5 / size.y);\n\0".as_ptr()
            as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = texture%s(sampler, texcoord.xy).%c;\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn gen_nv12_read(buffer: *mut wined3d_string_buffer, gl_info: *const wined3d_gl_info, tex_type: *const ::core::ffi::c_char) {
    let mut component: ::core::ffi::c_char = (if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0 {
        'w' as i32
    } else {
        'x' as i32
    }) as ::core::ffi::c_char;
    let mut tex: *const ::core::ffi::c_char = if needs_legacy_glsl_syntax(gl_info) != 0 {
        tex_type
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    shader_addline(
        buffer,
        b"    texcoord.xy = out_texcoord.xy;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.x *= 0.5;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.y = (texcoord.y + 2.0) / 3.0;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.x = floor(texcoord.x * size.x);\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.x = (texcoord.x * 2.0 + 0.5) / size.x;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.y = max(texcoord.y, 2.0 / 3.0 + 0.5 / size.y);\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    chroma.y = texture%s(sampler, texcoord.xy).%c;\n\0" as *const u8 as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );
    shader_addline(
        buffer,
        b"    texcoord.x += 1.0 / size.x;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    chroma.x = texture%s(sampler, texcoord.xy).%c;\n\0" as *const u8 as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );
    shader_addline(
        buffer,
        b"    texcoord.xy = out_texcoord.xy;\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    texcoord.y = min(texcoord.y * 2.0 / 3.0, 2.0 / 3.0 - 0.5 / size.y);\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = texture%s(sampler, texcoord.xy).%c;\n\0" as *const u8 as *const ::core::ffi::c_char,
        tex,
        component as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn glsl_blitter_generate_yuv_shader(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
    args: *const glsl_blitter_args,
    output: *const core::ffi::c_char,
    tex_type: *const core::ffi::c_char,
    swizzle: *const core::ffi::c_char,
) {
    let complex_fixup = get_complex_fixup((*args).fixup);

    shader_addline(
        buffer,
        b"const vec4 yuv_coef = vec4(1.596, -0.392, -0.813, 2.017);\n\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"float luminance;\n\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"vec2 texcoord;\n\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"vec2 chroma;\n\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"uniform vec2 size;\n\0".as_ptr() as *const core::ffi::c_char,
    );

    shader_addline(
        buffer,
        b"\nvoid main()\n{\n\0".as_ptr() as *const core::ffi::c_char,
    );

    match complex_fixup as ::core::ffi::c_uint {
        COMPLEX_FIXUP_UYVY | COMPLEX_FIXUP_YUY2 => {
            gen_packed_yuv_read(buffer, gl_info, args, tex_type);
        }
        COMPLEX_FIXUP_YV12 => {
            gen_yv12_read(buffer, gl_info, tex_type);
        }
        COMPLEX_FIXUP_NV12 => {
            gen_nv12_read(buffer, gl_info, tex_type);
        }
        COMPLEX_FIXUP_YUV => {
            shader_addline(
                buffer,
                b"    vec3 yuv = vec3(texture%s(sampler, out_texcoord.xy));\n\0".as_ptr() as *const core::ffi::c_char,
                if needs_legacy_glsl_syntax(gl_info) != 0 {
                    tex_type
                } else {
                    b"\0".as_ptr() as *const core::ffi::c_char
                },
            );
            shader_addline(
                buffer,
                b"    luminance = yuv.y;\n\0".as_ptr() as *const core::ffi::c_char,
            );
            shader_addline(
                buffer,
                b"    chroma = yuv.xz;\n\0".as_ptr() as *const core::ffi::c_char,
            );
        }
        _ => {
            string_buffer_free(buffer);
            return;
        }
    }

    shader_addline(
        buffer,
        b"\n    chroma.xy -= 0.5;\n\0".as_ptr() as *const core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    luminance = (luminance - 0.063) * 1.164;\n\0".as_ptr() as *const core::ffi::c_char,
    );

    shader_addline(
        buffer,
        b"    %s.x = luminance + chroma.x * yuv_coef.x;\n\0".as_ptr() as *const core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"    %s.y = luminance + chroma.y * yuv_coef.y + chroma.x * yuv_coef.z;\n\0".as_ptr() as *const core::ffi::c_char,
        output,
    );
    shader_addline(
        buffer,
        b"    %s.z = luminance + chroma.y * yuv_coef.w;\n\0".as_ptr() as *const core::ffi::c_char,
        output,
    );
    if (*args).use_colour_key != 0 {
        shader_glsl_generate_colour_key_test(
            buffer,
            output,
            b"colour_key.low\0".as_ptr() as *const core::ffi::c_char,
            b"colour_key.high\0".as_ptr() as *const core::ffi::c_char,
        );
    }

    shader_addline(
        buffer,
        b"}\n\0".as_ptr() as *const core::ffi::c_char,
    );
}

unsafe extern "C" fn glsl_blitter_generate_plain_shader(
    buffer: *mut wined3d_string_buffer,
    gl_info: *const wined3d_gl_info,
    args: *const glsl_blitter_args,
    output: *const ::core::ffi::c_char,
    tex_type: *const ::core::ffi::c_char,
    swizzle: *const ::core::ffi::c_char,
) {
    shader_addline(
        buffer,
        b"\nvoid main()\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_addline(
        buffer,
        b"    %s = texture%s(sampler, out_texcoord.%s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        output,
        if needs_legacy_glsl_syntax(gl_info) != 0 {
            tex_type
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        swizzle,
    );
    shader_glsl_color_correction_ext(buffer, output, WINED3DSP_WRITEMASK_ALL, (*args).fixup);
    if (*args).use_colour_key != 0 {
        shader_glsl_generate_colour_key_test(
            buffer,
            output,
            b"colour_key.low\0".as_ptr() as *const ::core::ffi::c_char,
            b"colour_key.high\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
    shader_addline(buffer, b"}\n\0".as_ptr() as *const ::core::ffi::c_char);
}

unsafe extern "C" fn glsl_blitter_generate_program(
    blitter: *mut wined3d_glsl_blitter,
    gl_info: *const wined3d_gl_info,
    args: *const glsl_blitter_args,
) -> GLuint {
    #[repr(C)]
    struct TextureData {
        texture_target: GLenum,
        texture_type: [u8; 7],
        texcoord_swizzle: [u8; 4],
    }
    static texture_data: [TextureData; 2] = [
        TextureData {
            texture_target: GL_TEXTURE_2D as GLenum,
            texture_type: *b"2D\0\0\0\0\0",
            texcoord_swizzle: *b"xy\0\0",
        },
        TextureData {
            texture_target: GL_TEXTURE_CUBE_MAP as GLenum,
            texture_type: *b"Cube\0\0\0",
            texcoord_swizzle: *b"xyz\0",
        },
    ];
    static vshader_main: [u8; 86] = *b"\nvoid main()\n{\n    gl_Position = vec4(pos, 0.0, 1.0);\n    out_texcoord = texcoord;\n}\n\0";
    let mut complex_fixup: complex_fixup = get_complex_fixup((*args).fixup);
    let mut buffer: *mut wined3d_string_buffer = core::ptr::null_mut();
    let mut output: *mut wined3d_string_buffer = core::ptr::null_mut();
    let mut program: GLuint = 0;
    let mut vshader_id: GLuint = 0;
    let mut fshader_id: GLuint = 0;
    let mut tex_type: *const ::core::ffi::c_char = core::ptr::null();
    let mut swizzle: *const ::core::ffi::c_char = core::ptr::null();
    let mut ptr: *const ::core::ffi::c_char = core::ptr::null();
    let mut i: ::core::ffi::c_uint = 0;
    let mut loc: GLint = 0;

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(texture_data) as usize {
        if (*args).texture_type == texture_data[i as usize].texture_target {
            tex_type = core::ptr::addr_of!(texture_data[i as usize].texture_type) as *const ::core::ffi::c_char;
            swizzle = core::ptr::addr_of!(texture_data[i as usize].texcoord_swizzle) as *const ::core::ffi::c_char;
            break;
        }
        i += 1;
    }
    if i as usize == ARRAY_SIZE!(texture_data) as usize {
        return 0;
    }

    program = ((*gl_info).gl_ops.ext.p_glCreateProgram.unwrap_unchecked())();

    vshader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_VERTEX_SHADER as GLenum);

    buffer = string_buffer_get(core::ptr::addr_of_mut!((*blitter).string_buffers));
    shader_glsl_add_version_declaration(buffer, gl_info);
    shader_addline(buffer, b"%s vec2 pos;\n\0".as_ptr() as *const ::core::ffi::c_char, get_attribute_keyword(gl_info));
    shader_addline(buffer, b"%s vec3 texcoord;\n\0".as_ptr() as *const ::core::ffi::c_char, get_attribute_keyword(gl_info));
    declare_out_varying(gl_info, buffer, (FALSE) as BOOL, b"vec3 out_texcoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
    shader_addline(buffer, vshader_main.as_ptr() as *const ::core::ffi::c_char);

    ptr = (*buffer).buffer as *const ::core::ffi::c_char;
    ((*gl_info).gl_ops.ext.p_glShaderSource.unwrap_unchecked())(vshader_id, 1 as GLsizei, core::ptr::addr_of_mut!(ptr) as *const *const GLchar, core::ptr::null::<GLint>());
    ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program, vshader_id);
    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())(vshader_id);

    fshader_id = ((*gl_info).gl_ops.ext.p_glCreateShader.unwrap_unchecked())(GL_FRAGMENT_SHADER as GLenum);

    string_buffer_clear(buffer);
    shader_glsl_add_version_declaration(buffer, gl_info);
    shader_addline(buffer, b"uniform sampler%s sampler;\n\0".as_ptr() as *const ::core::ffi::c_char, tex_type);
    if (*args).use_colour_key != 0 {
        shader_addline(buffer, b"uniform struct\n{\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"    vec4 low, high;\n\0".as_ptr() as *const ::core::ffi::c_char);
        shader_addline(buffer, b"} colour_key;\n\0".as_ptr() as *const ::core::ffi::c_char);
    }
    declare_in_varying(gl_info, buffer, (FALSE) as BOOL, b"vec3 out_texcoord;\n\0".as_ptr() as *const ::core::ffi::c_char);
    /* TODO: Declare the out variable with the correct type (and put it in the
     * blitter args). */
    if use_legacy_fragment_output(gl_info) == 0 {
        shader_addline(buffer, b"out vec4 ps_out[1];\n\0".as_ptr() as *const ::core::ffi::c_char);
    }

    output = string_buffer_get(core::ptr::addr_of_mut!((*blitter).string_buffers));
    string_buffer_sprintf(output, b"%s[0]\0".as_ptr() as *const ::core::ffi::c_char, get_fragment_output(gl_info));

    match complex_fixup as ::core::ffi::c_uint {
        COMPLEX_FIXUP_P8 => {
            glsl_blitter_generate_p8_shader(buffer, gl_info, args, (*output).buffer, tex_type, swizzle);
        }
        COMPLEX_FIXUP_YUY2 | COMPLEX_FIXUP_UYVY | COMPLEX_FIXUP_YV12 | COMPLEX_FIXUP_NV12 | COMPLEX_FIXUP_YUV => {
            glsl_blitter_generate_yuv_shader(buffer, gl_info, args, (*output).buffer, tex_type, swizzle);
        }
        COMPLEX_FIXUP_NONE => {
            glsl_blitter_generate_plain_shader(buffer, gl_info, args, (*output).buffer, tex_type, swizzle);
        }
        _ => {}
    }

    string_buffer_release(core::ptr::addr_of_mut!((*blitter).string_buffers), output);

    ptr = (*buffer).buffer as *const ::core::ffi::c_char;
    ((*gl_info).gl_ops.ext.p_glShaderSource.unwrap_unchecked())(fshader_id, 1 as GLsizei, core::ptr::addr_of_mut!(ptr) as *const *const GLchar, core::ptr::null::<GLint>());
    string_buffer_release(core::ptr::addr_of_mut!((*blitter).string_buffers), buffer);
    ((*gl_info).gl_ops.ext.p_glAttachShader.unwrap_unchecked())(program, fshader_id);
    ((*gl_info).gl_ops.ext.p_glDeleteShader.unwrap_unchecked())(fshader_id);

    ((*gl_info).gl_ops.ext.p_glBindAttribLocation.unwrap_unchecked())(program, 0 as GLuint, b"pos\0".as_ptr() as *const GLchar);
    ((*gl_info).gl_ops.ext.p_glBindAttribLocation.unwrap_unchecked())(program, 1 as GLuint, b"texcoord\0".as_ptr() as *const GLchar);

    if use_legacy_fragment_output(gl_info) == 0 {
        ((*gl_info).gl_ops.ext.p_glBindFragDataLocation.unwrap_unchecked())(program, 0 as GLuint, b"ps_out\0".as_ptr() as *const GLchar);
    }

    ((*gl_info).gl_ops.ext.p_glCompileShader.unwrap_unchecked())(vshader_id);
    print_glsl_info_log(gl_info, vshader_id, (FALSE) as BOOL);
    ((*gl_info).gl_ops.ext.p_glCompileShader.unwrap_unchecked())(fshader_id);
    print_glsl_info_log(gl_info, fshader_id, (FALSE) as BOOL);
    ((*gl_info).gl_ops.ext.p_glLinkProgram.unwrap_unchecked())(program);
    shader_glsl_validate_link(gl_info, program);

    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(program);
    loc = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program, b"sampler\0".as_ptr() as *const GLchar);
    ((*gl_info).gl_ops.ext.p_glUniform1i.unwrap_unchecked())(loc, 0 as GLint);
    if complex_fixup as ::core::ffi::c_uint == COMPLEX_FIXUP_P8 as ::core::ffi::c_uint {
        loc = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(program, b"sampler_palette\0".as_ptr() as *const GLchar);
        ((*gl_info).gl_ops.ext.p_glUniform1i.unwrap_unchecked())(loc, 1 as GLint);
    }

    return program;
}

unsafe extern "C" fn glsl_blitter_upload_palette(
    mut blitter: *mut wined3d_glsl_blitter,
    mut context_gl: *mut wined3d_context_gl,
    mut texture_gl: *const wined3d_texture_gl,
) {
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut palette: *const wined3d_palette = ::core::ptr::null::<wined3d_palette>();
    palette = if !(*texture_gl).t.swapchain.is_null() {
        (*(*texture_gl).t.swapchain).palette
    } else {
        ::core::ptr::null_mut::<wined3d_palette>()
    };
    if (*blitter).palette_texture == 0 {
        (*gl_info)
            .gl_ops
            .gl
            .p_glGenTextures
            .unwrap_unchecked()(
            1 as GLsizei,
            &raw mut (*blitter).palette_texture,
        );
    }
    wined3d_context_gl_active_texture(context_gl, gl_info, 1 as ::core::ffi::c_uint);
    (*gl_info)
        .gl_ops
        .gl
        .p_glBindTexture
        .unwrap_unchecked()(
        GL_TEXTURE_1D as GLenum,
        (*blitter).palette_texture,
    );
    (*gl_info)
        .gl_ops
        .gl
        .p_glTexParameteri
        .unwrap_unchecked()(
        GL_TEXTURE_1D as GLenum,
        GL_TEXTURE_MIN_FILTER as GLenum,
        GL_NEAREST as GLint,
    );
    (*gl_info)
        .gl_ops
        .gl
        .p_glTexParameteri
        .unwrap_unchecked()(
        GL_TEXTURE_1D as GLenum,
        GL_TEXTURE_MAG_FILTER as GLenum,
        GL_NEAREST as GLint,
    );
    (*gl_info)
        .gl_ops
        .gl
        .p_glTexParameteri
        .unwrap_unchecked()(
        GL_TEXTURE_1D as GLenum,
        GL_TEXTURE_WRAP_S as GLenum,
        GL_CLAMP_TO_EDGE as GLint,
    );

    ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
        GL_PIXEL_UNPACK_BUFFER,
        0,
    );
    checkGLcall!(gl_info, "glBindBuffer");

    if !palette.is_null() {
        (*gl_info)
            .gl_ops
            .gl
            .p_glTexImage1D
            .unwrap_unchecked()(
            GL_TEXTURE_1D as GLenum,
            0 as GLint,
            GL_RGB as GLint,
            256 as GLsizei,
            0 as GLint,
            GL_BGRA as GLenum,
            GL_UNSIGNED_INT_8_8_8_8_REV as GLenum,
            &raw const (*palette).colors as *const RGBQUAD as *const ::core::ffi::c_void,
        );
    } else {
        static mut black: DWORD = 0;
        WINE_FIXME!("P8 texture loaded without a palette.\n");
        (*gl_info)
            .gl_ops
            .gl
            .p_glTexImage1D
            .unwrap_unchecked()(
            GL_TEXTURE_1D as GLenum,
            0 as GLint,
            GL_RGB as GLint,
            1 as GLsizei,
            0 as GLint,
            GL_BGRA as GLenum,
            GL_UNSIGNED_INT_8_8_8_8_REV as GLenum,
            &raw const black as *const ::core::ffi::c_void,
        );
    }
    wined3d_context_gl_active_texture(context_gl, gl_info, 0 as ::core::ffi::c_uint);
}

unsafe extern "C" fn glsl_blitter_get_program(
    blitter: *mut wined3d_glsl_blitter,
    context_gl: *mut wined3d_context_gl,
    texture_gl: *const wined3d_texture_gl,
    use_colour_key: BOOL,
) -> *mut glsl_blitter_program {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut program: *mut glsl_blitter_program = core::ptr::null_mut();
    let mut args: glsl_blitter_args = core::mem::zeroed();
    let mut entry: *mut wine_rb_entry;

    memset(
        core::ptr::addr_of_mut!(args) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<glsl_blitter_args>(),
    );
    args.texture_type = (*texture_gl).target;
    args.fixup = (*(*texture_gl).t.resource.format).color_fixup;
    args.use_colour_key = use_colour_key as u16;

    entry = wine_rb_get(
        core::ptr::addr_of_mut!((*blitter).programs),
        core::ptr::addr_of!(args) as *const core::ffi::c_void,
    );
    if !entry.is_null() {
        return (entry as *mut core::ffi::c_char).offset(-(0 as isize))
            as *mut glsl_blitter_program;
    }

    program = malloc(core::mem::size_of::<glsl_blitter_program>())
        as *mut glsl_blitter_program;
    if program.is_null() {
        ERR!("Failed to allocate blitter program memory.\n");
        return core::ptr::null_mut();
    }

    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(args),
        core::ptr::addr_of_mut!((*program).args),
        1,
    );
    (*program).id = glsl_blitter_generate_program(blitter, gl_info, core::ptr::addr_of_mut!(args));
    if (*program).id == 0 {
        WARN!("Failed to generate blitter program.\n");
        free(program as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    if wine_rb_put(
        core::ptr::addr_of_mut!((*blitter).programs),
        core::ptr::addr_of!((*program).args) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*program).entry),
    ) == -1
    {
        ERR!("Failed to store blitter program.\n");
        ((*gl_info).gl_ops.ext.p_glDeleteProgram.unwrap_unchecked())((*program).id);
        free(program as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    return program;
}

unsafe extern "C" fn glsl_blitter_supported(
    mut blit_op: wined3d_blit_op,
    context: *const wined3d_context,
    src_texture: *const wined3d_texture_gl,
    src_location: DWORD,
    dst_texture: *const wined3d_texture_gl,
    dst_location: DWORD,
) -> BOOL {
    let src_resource: *const wined3d_resource = core::ptr::addr_of!((*src_texture).t.resource);
    let dst_resource: *const wined3d_resource = core::ptr::addr_of!((*dst_texture).t.resource);
    let src_format: *const wined3d_format = (*src_resource).format;
    let dst_format: *const wined3d_format = (*dst_resource).format;
    let mut src_ds: bool;
    let mut dst_ds: bool;
    let mut decompress: BOOL;

    if blit_op == WINED3D_BLIT_OP_RAW_BLIT && (*dst_format).id == (*src_format).id {
        src_ds = (*src_format).depth_size != 0 || (*src_format).stencil_size != 0;
        dst_ds = (*dst_format).depth_size != 0 || (*dst_format).stencil_size != 0;
        /* We could in principle support raw depth/stencil <-> colour blits as
         * well in some cases, but note that typeless formats like e.g.
         * R16_TYPELESS may use a normalised GL format for depth/stencil
         * resources, and a floating-point format for colour resources, */
        if src_ds && dst_ds {
            blit_op = WINED3D_BLIT_OP_DEPTH_BLIT;
        } else if !src_ds && !dst_ds {
            blit_op = WINED3D_BLIT_OP_COLOR_BLIT;
        }
    }

    if blit_op != WINED3D_BLIT_OP_COLOR_BLIT
        && blit_op != WINED3D_BLIT_OP_COLOR_BLIT_CKEY
        && blit_op != WINED3D_BLIT_OP_COLOR_BLIT_ALPHATEST
    {
        TRACE!("Unsupported blit_op %#x.\n", blit_op as u32);
        return (FALSE) as BOOL;
    }

    if (*src_resource).type_ != WINED3D_RTYPE_TEXTURE_2D {
        return (FALSE) as BOOL;
    }

    if (*src_texture).target == GL_TEXTURE_2D_MULTISAMPLE
        || (*src_texture).target == GL_TEXTURE_2D_MULTISAMPLE_ARRAY
    {
        TRACE!("Multi-sample source textures not supported.\n");
        return (FALSE) as BOOL;
    }

    if (*dst_resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0 {
        TRACE!("Destination resource does not have GPU access.\n");
        return (FALSE) as BOOL;
    }

    /* We don't necessarily want to blit from resources without
     * WINED3D_RESOURCE_ACCESS_GPU, but that may be the only way to decompress
     * compressed textures. */
    decompress = (((*src_format).attrs & WINED3D_FORMAT_ATTR_COMPRESSED) != 0
        && ((*dst_format).attrs & WINED3D_FORMAT_ATTR_COMPRESSED) == 0) as BOOL;
    if decompress == 0 && (*src_resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0 {
        TRACE!("Source resource does not have GPU access.\n");
        return (FALSE) as BOOL;
    }

    if is_identity_fixup((*dst_format).color_fixup) == 0
        && ((*dst_format).id != (*src_format).id || dst_location != WINED3D_LOCATION_DRAWABLE)
    {
        TRACE!("Destination fixups are not supported.\n");
        return (FALSE) as BOOL;
    }

    if !(((*dst_format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_FBO_ATTACHABLE) != 0
        || ((*dst_resource).bind_flags & WINED3D_BIND_RENDER_TARGET) != 0)
    {
        TRACE!("Destination texture is not FBO attachable.\n");
        return (FALSE) as BOOL;
    }

    TRACE!("Returning supported.\n");
    return (TRUE) as BOOL;
}

unsafe extern "C" fn glsl_blitter_blit(
    blitter: *mut wined3d_blitter,
    op: wined3d_blit_op,
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: ::core::ffi::c_uint,
    src_location: DWORD,
    src_rect: *const RECT,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: ::core::ffi::c_uint,
    dst_location: DWORD,
    dst_rect: *const RECT,
    colour_key: *const wined3d_color_key,
    filter: wined3d_texture_filter_type,
    resolve_format: *const wined3d_format,
) -> DWORD {
    let mut src_texture = src_texture;
    let mut src_sub_resource_idx = src_sub_resource_idx;
    let mut dst_rect = dst_rect;
    let mut colour_key = colour_key;
    let mut src_texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(src_texture);
    let mut dst_texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(dst_texture);
    let mut context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let mut device: *mut wined3d_device = (*dst_texture).resource.device;
    let mut gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut staging_texture: *mut wined3d_texture = core::ptr::null_mut();
    let mut glsl_blitter: *mut wined3d_glsl_blitter = core::ptr::null_mut();
    let mut alpha_test_key: wined3d_color_key = core::mem::zeroed();
    let mut program: *mut glsl_blitter_program = core::ptr::null_mut();
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    let mut src_level: ::core::ffi::c_uint = 0;
    let mut location: GLint = 0;
    let mut d: RECT = core::mem::zeroed();

    TRACE!("blitter %p, op %#x, context %p, src_texture %p, src_sub_resource_idx %u, src_location %s, src_rect %s, dst_texture %p, dst_sub_resource_idx %u, dst_location %s, dst_rect %s, colour_key %p, filter %s, resolve format %p.\n",
        blitter, op, context, src_texture, src_sub_resource_idx,
        wined3d_debug_location(src_location), wine_dbgstr_rect(src_rect),
        dst_texture, dst_sub_resource_idx,
        wined3d_debug_location(dst_location), wine_dbgstr_rect(dst_rect),
        colour_key, debug_d3dtexturefiltertype(filter), resolve_format);

    if glsl_blitter_supported(op, context, src_texture_gl, src_location, dst_texture_gl, dst_location) == 0 {
        next = (*blitter).next;
        if next.is_null() {
            ERR!("No blitter to handle blit op %#x.\n", op);
            return dst_location;
        }
        TRACE!("Forwarding to blitter %p.\n", next);
        return (*(*next).ops).blitter_blit.unwrap_unchecked()(
            next,
            op,
            context,
            src_texture,
            src_sub_resource_idx,
            src_location,
            src_rect,
            dst_texture,
            dst_sub_resource_idx,
            dst_location,
            dst_rect,
            colour_key,
            filter,
            resolve_format,
        );
    }

    glsl_blitter = (blitter as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(wined3d_glsl_blitter, blitter) as ULONG_PTR)
        as *mut wined3d_glsl_blitter;

    if ((*src_texture).resource.access & WINED3D_RESOURCE_ACCESS_GPU) == 0 {
        let mut desc: wined3d_resource_desc = core::mem::zeroed();
        let mut upload_box: wined3d_box = core::mem::zeroed();
        let mut hr: HRESULT = 0;

        TRACE!("Source texture is not GPU accessible, creating a staging texture.\n");

        src_level = src_sub_resource_idx % (*src_texture).level_count;
        desc.resource_type = WINED3D_RTYPE_TEXTURE_2D;
        desc.format = (*(*src_texture).resource.format).id;
        desc.multisample_type = (*src_texture).resource.multisample_type;
        desc.multisample_quality = (*src_texture).resource.multisample_quality as ::core::ffi::c_uint;
        desc.usage = WINED3DUSAGE_CS;
        desc.bind_flags = 0;
        desc.access = WINED3D_RESOURCE_ACCESS_GPU;
        desc.width = wined3d_texture_get_level_width(src_texture, src_level);
        desc.height = wined3d_texture_get_level_height(src_texture, src_level);
        desc.depth = 1;
        desc.size = 0;

        hr = wined3d_texture_create(
            device,
            core::ptr::addr_of_mut!(desc),
            1,
            1,
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::addr_of!(wined3d_null_parent_ops),
            core::ptr::addr_of_mut!(staging_texture),
        );
        if hr < 0 {
            ERR!("Failed to create staging texture, hr %#lx.\n", hr);
            return dst_location;
        }

        wined3d_box_set(
            core::ptr::addr_of_mut!(upload_box),
            0,
            0,
            desc.width,
            desc.height,
            0,
            desc.depth,
        );
        wined3d_texture_upload_from_texture(
            staging_texture,
            0,
            0,
            0,
            0,
            src_texture,
            src_sub_resource_idx,
            core::ptr::addr_of_mut!(upload_box),
        );

        src_texture = staging_texture;
        src_texture_gl = wined3d_texture_gl(src_texture);
        src_sub_resource_idx = 0;
    } else {
        wined3d_texture_load(src_texture, context, (FALSE) as BOOL);
    }

    if wined3d_texture_is_full_rect(
        dst_texture,
        dst_sub_resource_idx % (*dst_texture).level_count,
        dst_rect,
    ) != false
    {
        wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, dst_location);
    } else {
        wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, dst_location);
    }

    context_gl_apply_texture_draw_state(context_gl, dst_texture, dst_sub_resource_idx, dst_location);
    wined3d_context_gl_apply_blit_state(context_gl, device);

    if dst_location == WINED3D_LOCATION_DRAWABLE {
        d = *dst_rect;
        wined3d_texture_translate_drawable_coords(dst_texture, (*context_gl).window, core::ptr::addr_of_mut!(d));
        dst_rect = core::ptr::addr_of!(d);
    }

    if op == WINED3D_BLIT_OP_COLOR_BLIT_ALPHATEST {
        let f: *const wined3d_format = (*src_texture).resource.format;

        alpha_test_key.color_space_low_value = 0;
        alpha_test_key.color_space_high_value =
            !(wined3d_mask_from_size((*f).alpha_size as ::core::ffi::c_uint) << (*f).alpha_offset)
                as ::core::ffi::c_uint;
        colour_key = core::ptr::addr_of!(alpha_test_key);
    } else if op != WINED3D_BLIT_OP_COLOR_BLIT_CKEY {
        colour_key = core::ptr::null();
    }

    program = glsl_blitter_get_program(
        glsl_blitter,
        context_gl,
        src_texture_gl,
        (!colour_key.is_null()) as ::core::ffi::c_int,
    );
    if program.is_null() {
        ERR!("Failed to get blitter program.\n");
        return dst_location;
    }

    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())((*program).id);

    match get_complex_fixup((*program).args.fixup) as ::core::ffi::c_uint {
        COMPLEX_FIXUP_P8 => {
            glsl_blitter_upload_palette(glsl_blitter, context_gl, src_texture_gl);
        }
        COMPLEX_FIXUP_YUY2
        | COMPLEX_FIXUP_UYVY
        | COMPLEX_FIXUP_YV12
        | COMPLEX_FIXUP_NV12
        | COMPLEX_FIXUP_YUV => {
            src_level = src_sub_resource_idx % (*src_texture).level_count;
            location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(
                (*program).id,
                b"size\0".as_ptr() as *const GLchar,
            );
            ((*gl_info).gl_ops.ext.p_glUniform2f.unwrap_unchecked())(
                location,
                wined3d_texture_get_level_width(src_texture, src_level) as GLfloat,
                wined3d_texture_get_level_height(src_texture, src_level) as GLfloat,
            );
        }
        _ => {}
    }

    if !colour_key.is_null() {
        let mut float_key: [wined3d_color; 2] = core::mem::zeroed();

        wined3d_format_get_float_color_key(
            (*src_texture).resource.format,
            colour_key,
            core::ptr::addr_of_mut!(float_key) as *mut wined3d_color,
        );
        location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(
            (*program).id,
            b"colour_key.low\0".as_ptr() as *const GLchar,
        );
        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            location,
            1,
            core::ptr::addr_of_mut!(float_key[0].r),
        );
        location = ((*gl_info).gl_ops.ext.p_glGetUniformLocation.unwrap_unchecked())(
            (*program).id,
            b"colour_key.high\0".as_ptr() as *const GLchar,
        );
        ((*gl_info).gl_ops.ext.p_glUniform4fv.unwrap_unchecked())(
            location,
            1,
            core::ptr::addr_of_mut!(float_key[1].r),
        );
    }

    wined3d_context_gl_draw_shaded_quad(context_gl, src_texture_gl, src_sub_resource_idx, src_rect, dst_rect, filter);
    ((*gl_info).gl_ops.ext.p_glUseProgram.unwrap_unchecked())(0);

    if !(*dst_texture).swapchain.is_null()
        && (*(*dst_texture).swapchain).front_buffer == dst_texture
    {
        (*gl_info).gl_ops.gl.p_glFlush.unwrap_unchecked()();
    }

    if !staging_texture.is_null() {
        wined3d_texture_decref(staging_texture);
    }

    return dst_location;
}

unsafe extern "C" fn glsl_blitter_clear(
    blitter: *mut wined3d_blitter,
    device: *mut wined3d_device,
    rt_count: ::core::ffi::c_uint,
    fb: *const wined3d_fb_state,
    rect_count: ::core::ffi::c_uint,
    clear_rects: *const RECT,
    draw_rect: *const RECT,
    flags: uint32_t,
    color: *const wined3d_color,
    depth: ::core::ffi::c_float,
    stencil: ::core::ffi::c_uint,
) {
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    next = (*blitter).next;
    if !next.is_null() {
        (*(*next).ops)
            .blitter_clear
            .unwrap_unchecked()(
            next,
            device,
            rt_count,
            fb,
            rect_count,
            clear_rects,
            draw_rect,
            flags,
            color,
            depth,
            stencil,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_glsl_blitter_create(
    next: *mut *mut wined3d_blitter,
    device: *const wined3d_device,
) -> *mut wined3d_blitter {
    let gl_info: *const wined3d_gl_info = &raw const (*wined3d_adapter_gl((*device).adapter)).gl_info;
    let mut blitter: *mut wined3d_glsl_blitter = core::ptr::null_mut();

    if (*device).shader_backend != &raw const glsl_shader_backend {
        return core::ptr::null_mut();
    }

    if (*gl_info).supported[ARB_VERTEX_SHADER as usize] == 0
        || (*gl_info).supported[ARB_FRAGMENT_SHADER as usize] == 0
    {
        return core::ptr::null_mut();
    }

    blitter = malloc(core::mem::size_of::<wined3d_glsl_blitter>() as size_t)
        as *mut wined3d_glsl_blitter;
    if blitter.is_null() {
        ERR!("Failed to allocate blitter.\n");
        return core::ptr::null_mut();
    }

    (*blitter).blitter.ops = &raw const glsl_blitter_ops as *const wined3d_blitter_ops;
    (*blitter).blitter.next = *next;
    string_buffer_list_init(&raw mut (*blitter).string_buffers);
    wine_rb_init(
        &raw mut (*blitter).programs,
        Some(
            glsl_blitter_args_compare
                as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int,
        ),
    );
    (*blitter).palette_texture = 0 as GLuint;
    *next = &raw mut (*blitter).blitter;

    return *next;
}

unsafe extern "C" fn ffp_vertex_update_clip_plane_constants(
    gl_info: *const wined3d_gl_info,
    constants: *const wined3d_ffp_vs_constants,
) {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*gl_info).limits.user_clip_distances {
        let mut plane: [GLdouble; 4] = [0.; 4];

        (*gl_info)
            .gl_ops
            .gl
            .p_glMatrixMode
            .unwrap_unchecked()(GL_MODELVIEW as GLenum);
        (*gl_info)
            .gl_ops
            .gl
            .p_glPushMatrix
            .unwrap_unchecked()();
        (*gl_info)
            .gl_ops
            .gl
            .p_glLoadIdentity
            .unwrap_unchecked()();

        plane[0 as usize] = (*constants).clip_planes[i as usize].x as GLdouble;
        plane[1 as usize] = (*constants).clip_planes[i as usize].y as GLdouble;
        plane[2 as usize] = (*constants).clip_planes[i as usize].z as GLdouble;
        plane[3 as usize] = (*constants).clip_planes[i as usize].w as GLdouble;

        (*gl_info)
            .gl_ops
            .gl
            .p_glClipPlane
            .unwrap_unchecked()(
            (GL_CLIP_PLANE0 as GLenum).wrapping_add(i as GLenum),
            plane.as_mut_ptr(),
        );
        checkGLcall!(gl_info, b"glClipPlane\0".as_ptr() as PCHAR);

        (*gl_info)
            .gl_ops
            .gl
            .p_glPopMatrix
            .unwrap_unchecked()();

        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn shader_glsl_add_offset_immdata_param(
    ctx: *const wined3d_shader_context,
    offset: *const wined3d_shader_texel_offset,
    resource_type: wined3d_shader_resource_type,
    glsl_src: *mut glsl_src_param,
) {
    let priv_ = (*ctx).backend_data as *mut shader_glsl_ctx_priv;
    let imm_str = string_buffer_get((*priv_).string_buffers);
    let mut offset_immdata: [core::ffi::c_int; 4] = [
        (*offset).u as core::ffi::c_int,
        (*offset).v as core::ffi::c_int,
        (*offset).w as core::ffi::c_int,
        0, // C's `{u, v, w}` zero-fills the fourth
    ];
    let mut coord_size: core::ffi::c_uint = 0;
    let mut deriv_size: core::ffi::c_uint = 0;

    shader_glsl_get_coord_size(resource_type, &mut coord_size, &mut deriv_size);

    (*glsl_src).param_str[0] = 0 as core::ffi::c_char;

    shader_glsl_append_imm_ivec(imm_str, offset_immdata.as_mut_ptr(), coord_size);
    sprintf(
        (*glsl_src).param_str.as_mut_ptr(),
        b"%s\0".as_ptr() as PCHAR,
        (*imm_str).buffer,
    );

    string_buffer_release((*priv_).string_buffers, imm_str);
}
