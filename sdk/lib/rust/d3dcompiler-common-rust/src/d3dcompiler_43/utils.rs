use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn debug_d3dcompiler_d3d_blob_part(part: D3D_BLOB_PART) -> *const ::core::ffi::c_char {
    match part as u32 {
        D3D_BLOB_INPUT_SIGNATURE_BLOB => {
            return b"D3D_BLOB_INPUT_SIGNATURE_BLOB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_OUTPUT_SIGNATURE_BLOB => {
            return b"D3D_BLOB_OUTPUT_SIGNATURE_BLOB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB => {
            return b"D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB => {
            return b"D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_ALL_SIGNATURE_BLOB => {
            return b"D3D_BLOB_ALL_SIGNATURE_BLOB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_DEBUG_INFO => {
            return b"D3D_BLOB_DEBUG_INFO\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_LEGACY_SHADER => {
            return b"D3D_BLOB_LEGACY_SHADER\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_XNA_PREPASS_SHADER => {
            return b"D3D_BLOB_XNA_PREPASS_SHADER\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_XNA_SHADER => {
            return b"D3D_BLOB_XNA_SHADER\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_PDB => {
            return b"D3D_BLOB_PDB\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_PRIVATE_DATA => {
            return b"D3D_BLOB_PRIVATE_DATA\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_ROOT_SIGNATURE => {
            return b"D3D_BLOB_ROOT_SIGNATURE\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_DEBUG_NAME => {
            return b"D3D_BLOB_DEBUG_NAME\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_TEST_ALTERNATE_SHADER => {
            return b"D3D_BLOB_TEST_ALTERNATE_SHADER\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_TEST_COMPILE_DETAILS => {
            return b"D3D_BLOB_TEST_COMPILE_DETAILS\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_TEST_COMPILE_PERF => {
            return b"D3D_BLOB_TEST_COMPILE_PERF\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D_BLOB_TEST_COMPILE_REPORT => {
            return b"D3D_BLOB_TEST_COMPILE_REPORT\0".as_ptr() as *const core::ffi::c_char;
        }
        _ => {
            FIXME!("Unrecognized D3D_BLOB_PART %#x\n", part);
            return b"unrecognized\0".as_ptr() as *const core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_srcmod(mut mod_0: uint32_t) -> *const ::core::ffi::c_char {
    match mod_0 {
        BWRITERSPSM_NEG => return b"BWRITERSPSM_NEG\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_BIAS => return b"BWRITERSPSM_BIAS\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_BIASNEG => return b"BWRITERSPSM_BIASNEG\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_SIGN => return b"BWRITERSPSM_SIGN\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_SIGNNEG => return b"BWRITERSPSM_SIGNNEG\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_COMP => return b"BWRITERSPSM_COMP\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_X2 => return b"BWRITERSPSM_X2\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_X2NEG => return b"BWRITERSPSM_X2NEG\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_DZ => return b"BWRITERSPSM_DZ\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_DW => return b"BWRITERSPSM_DW\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_ABS => return b"BWRITERSPSM_ABS\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_ABSNEG => return b"BWRITERSPSM_ABSNEG\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSPSM_NOT => return b"BWRITERSPSM_NOT\0" as *const u8 as *const ::core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognized source modifier %#x.\n", mod_0);
            return b"unrecognized_src_mod\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_dstmod(mod_: uint32_t) -> *const ::core::ffi::c_char {
    match mod_ {
        0 => return b"\0".as_ptr() as *const core::ffi::c_char,
        BWRITERSPDM_SATURATE => return b"_sat\0".as_ptr() as *const core::ffi::c_char,
        BWRITERSPDM_PARTIALPRECISION => return b"_pp\0".as_ptr() as *const core::ffi::c_char,
        BWRITERSPDM_MSAMPCENTROID => return b"_centroid\0".as_ptr() as *const core::ffi::c_char,
        x if x == BWRITERSPDM_SATURATE | BWRITERSPDM_PARTIALPRECISION => {
            return b"_sat_pp\0".as_ptr() as *const core::ffi::c_char
        }
        x if x == BWRITERSPDM_SATURATE | BWRITERSPDM_MSAMPCENTROID => {
            return b"_sat_centroid\0".as_ptr() as *const core::ffi::c_char
        }
        x if x == BWRITERSPDM_PARTIALPRECISION | BWRITERSPDM_MSAMPCENTROID => {
            return b"_pp_centroid\0".as_ptr() as *const core::ffi::c_char
        }
        x if x == BWRITERSPDM_SATURATE | BWRITERSPDM_PARTIALPRECISION | BWRITERSPDM_MSAMPCENTROID => {
            return b"_sat_pp_centroid\0".as_ptr() as *const core::ffi::c_char
        }
        _ => return b"Unexpected modifier\n\0".as_ptr() as *const core::ffi::c_char,
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_shift(shift: uint32_t) -> *const ::core::ffi::c_char {
    static mut SHIFTSTRINGS: [*const core::ffi::c_char; 16] = [
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"_x2\0".as_ptr() as *const core::ffi::c_char,
        b"_x4\0".as_ptr() as *const core::ffi::c_char,
        b"_x8\0".as_ptr() as *const core::ffi::c_char,
        b"_x16\0".as_ptr() as *const core::ffi::c_char,
        b"_x32\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"\0".as_ptr() as *const core::ffi::c_char,
        b"_d16\0".as_ptr() as *const core::ffi::c_char,
        b"_d8\0".as_ptr() as *const core::ffi::c_char,
        b"_d4\0".as_ptr() as *const core::ffi::c_char,
        b"_d2\0".as_ptr() as *const core::ffi::c_char,
    ];
    return SHIFTSTRINGS[shift as usize];
}
unsafe extern "C" fn get_regname(reg: *const shader_reg) -> *const ::core::ffi::c_char {
    match (*reg).type_ {
        BWRITERSPR_TEMP => {
            return wine_dbg_sprintf(b"r%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_INPUT => {
            return wine_dbg_sprintf(b"v%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_CONST => {
            return wine_dbg_sprintf(b"c%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_ADDR => {
            return wine_dbg_sprintf(b"a%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_TEXTURE => {
            return wine_dbg_sprintf(b"t%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_RASTOUT => match (*reg).regnum {
            BWRITERSRO_POSITION => return b"oPos\0".as_ptr() as *const ::core::ffi::c_char,
            BWRITERSRO_FOG => return b"oFog\0".as_ptr() as *const ::core::ffi::c_char,
            BWRITERSRO_POINT_SIZE => return b"oPts\0".as_ptr() as *const ::core::ffi::c_char,
            _ => return b"Unexpected RASTOUT\0".as_ptr() as *const ::core::ffi::c_char,
        },
        BWRITERSPR_ATTROUT => {
            return wine_dbg_sprintf(b"oD%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_TEXCRDOUT => {
            return wine_dbg_sprintf(b"oT%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_OUTPUT => {
            return wine_dbg_sprintf(b"o%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_CONSTINT => {
            return wine_dbg_sprintf(b"i%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_COLOROUT => {
            return wine_dbg_sprintf(b"oC%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_DEPTHOUT => return b"oDepth\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERSPR_SAMPLER => {
            return wine_dbg_sprintf(b"s%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_CONSTBOOL => {
            return wine_dbg_sprintf(b"b%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_LOOP => return b"aL\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERSPR_MISCTYPE => match (*reg).regnum {
            0 => return b"vPos\0".as_ptr() as *const ::core::ffi::c_char,
            1 => return b"vFace\0".as_ptr() as *const ::core::ffi::c_char,
            _ => return b"unexpected misctype\0".as_ptr() as *const ::core::ffi::c_char,
        },
        BWRITERSPR_LABEL => {
            return wine_dbg_sprintf(b"l%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        BWRITERSPR_PREDICATE => {
            return wine_dbg_sprintf(b"p%u\0".as_ptr() as *const ::core::ffi::c_char, (*reg).regnum);
        }
        _ => {
            return wine_dbg_sprintf(
                b"unknown regname %#x\0".as_ptr() as *const ::core::ffi::c_char,
                (*reg).type_,
            );
        }
    }
}

unsafe extern "C" fn debug_print_writemask(mut mask: uint32_t) -> *const ::core::ffi::c_char {
    let mut ret: [::core::ffi::c_char; 6] = [0; 6];
    let mut pos: ::core::ffi::c_uchar = 1 as ::core::ffi::c_uchar;

    if mask == BWRITERSP_WRITEMASK_ALL as uint32_t {
        return b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    ret[0 as usize] = '.' as i32 as ::core::ffi::c_char;
    if mask & BWRITERSP_WRITEMASK_0 as uint32_t != 0 {
        let fresh15 = pos;
        pos = pos.wrapping_add(1);
        ret[fresh15 as usize] = 'x' as i32 as ::core::ffi::c_char;
    }
    if mask & BWRITERSP_WRITEMASK_1 as uint32_t != 0 {
        let fresh16 = pos;
        pos = pos.wrapping_add(1);
        ret[fresh16 as usize] = 'y' as i32 as ::core::ffi::c_char;
    }
    if mask & BWRITERSP_WRITEMASK_2 as uint32_t != 0 {
        let fresh17 = pos;
        pos = pos.wrapping_add(1);
        ret[fresh17 as usize] = 'z' as i32 as ::core::ffi::c_char;
    }
    if mask & BWRITERSP_WRITEMASK_3 as uint32_t != 0 {
        let fresh18 = pos;
        pos = pos.wrapping_add(1);
        ret[fresh18 as usize] = 'w' as i32 as ::core::ffi::c_char;
    }
    ret[pos as usize] = 0 as ::core::ffi::c_char;

    return wine_dbg_sprintf(
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ret as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn debug_print_swizzle(arg: uint32_t) -> *const ::core::ffi::c_char {
    let mut ret: [::core::ffi::c_char; 6] = [0; 6];
    let mut i: ::core::ffi::c_uint;
    let mut swizzle: [uint32_t; 4] = [0; 4];

    match arg {
        BWRITERVS_NOSWIZZLE => return b"\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERVS_SWIZZLE_X => return b".x\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERVS_SWIZZLE_Y => return b".y\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERVS_SWIZZLE_Z => return b".z\0".as_ptr() as *const ::core::ffi::c_char,
        BWRITERVS_SWIZZLE_W => return b".w\0".as_ptr() as *const ::core::ffi::c_char,
        _ => {}
    }

    swizzle[0 as usize] = arg & 3;
    swizzle[1 as usize] = (arg >> 2) & 3;
    swizzle[2 as usize] = (arg >> 4) & 3;
    swizzle[3 as usize] = (arg >> 6) & 3;

    ret[0 as usize] = '.' as i32 as ::core::ffi::c_char;
    i = 0;
    while i < 4 {
        match swizzle[i as usize] {
            0 => {
                ret[(1 + i) as usize] = 'x' as i32 as ::core::ffi::c_char;
            }
            1 => {
                ret[(1 + i) as usize] = 'y' as i32 as ::core::ffi::c_char;
            }
            2 => {
                ret[(1 + i) as usize] = 'z' as i32 as ::core::ffi::c_char;
            }
            3 => {
                ret[(1 + i) as usize] = 'w' as i32 as ::core::ffi::c_char;
            }
            _ => {}
        }
        i += 1;
    }
    ret[5 as usize] = '\0' as i32 as ::core::ffi::c_char;

    return wine_dbg_sprintf(
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        ret.as_ptr(),
    );
}

unsafe extern "C" fn debug_print_relarg(reg: *const shader_reg) -> *const ::core::ffi::c_char {
    let mut short_swizzle: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if (*reg).rel_reg.is_null() {
        return b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    short_swizzle = debug_print_swizzle((*(*reg).rel_reg).__bindgen_anon_1.swizzle);
    if (*(*reg).rel_reg).type_ == BWRITERSPR_ADDR {
        return wine_dbg_sprintf(
            b"[a%u%s]\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*reg).rel_reg).regnum,
            short_swizzle,
        );
    } else if (*(*reg).rel_reg).type_ == BWRITERSPR_LOOP
        && (*(*reg).rel_reg).regnum == 0
    {
        return wine_dbg_sprintf(
            b"[aL%s]\0" as *const u8 as *const ::core::ffi::c_char,
            short_swizzle,
        );
    } else {
        return b"Unexpected relative addressing argument\0" as *const u8
            as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_dstreg(reg: *const shader_reg) -> *const ::core::ffi::c_char {
    return wine_dbg_sprintf(
        b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        get_regname(reg),
        debug_print_relarg(reg),
        debug_print_writemask((*reg).__bindgen_anon_1.writemask),
    );
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_srcreg(reg: *const shader_reg) -> *const ::core::ffi::c_char {
    match (*reg).srcmod {
        BWRITERSPSM_NONE => {
            return wine_dbg_sprintf(
                b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_NEG => {
            return wine_dbg_sprintf(
                b"-%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_BIAS => {
            return wine_dbg_sprintf(
                b"%s%s_bias%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_BIASNEG => {
            return wine_dbg_sprintf(
                b"-%s%s_bias%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_SIGN => {
            return wine_dbg_sprintf(
                b"%s%s_bx2%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_SIGNNEG => {
            return wine_dbg_sprintf(
                b"-%s%s_bx2%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_COMP => {
            return wine_dbg_sprintf(
                b"1 - %s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_X2 => {
            return wine_dbg_sprintf(
                b"%s%s_x2%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_X2NEG => {
            return wine_dbg_sprintf(
                b"-%s%s_x2%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_DZ => {
            return wine_dbg_sprintf(
                b"%s%s_dz%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_DW => {
            return wine_dbg_sprintf(
                b"%s%s_dw%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_ABS => {
            return wine_dbg_sprintf(
                b"%s%s_abs%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_ABSNEG => {
            return wine_dbg_sprintf(
                b"-%s%s_abs%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        BWRITERSPSM_NOT => {
            return wine_dbg_sprintf(
                b"!%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                get_regname(reg),
                debug_print_relarg(reg),
                debug_print_swizzle((*reg).__bindgen_anon_1.swizzle),
            );
        }
        _ => {}
    }
    return b"Unknown modifier\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_comp(comp: uint32_t) -> *const ::core::ffi::c_char {
    match comp {
        BWRITER_COMPARISON_NONE => return b"\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_GT => return b"_gt\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_EQ => return b"_eq\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_GE => return b"_ge\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_LT => return b"_lt\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_NE => return b"_ne\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITER_COMPARISON_LE => return b"_le\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"_unknown\0" as *const u8 as *const ::core::ffi::c_char,
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_print_opcode(opcode: uint32_t) -> *const ::core::ffi::c_char {
    match opcode {
        BWRITERSIO_NOP => return b"nop\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MOV => return b"mov\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ADD => return b"add\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SUB => return b"sub\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MAD => return b"mad\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MUL => return b"mul\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_RCP => return b"rcp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_RSQ => return b"rsq\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DP3 => return b"dp3\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DP4 => return b"dp4\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MIN => return b"min\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MAX => return b"max\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SLT => return b"slt\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SGE => return b"sge\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_EXP => return b"exp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LOG => return b"log\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LIT => return b"lit\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DST => return b"dst\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LRP => return b"lrp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_FRC => return b"frc\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_M4x4 => return b"m4x4\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_M4x3 => return b"m4x3\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_M3x4 => return b"m3x4\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_M3x3 => return b"m3x3\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_M3x2 => return b"m3x2\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_CALL => return b"call\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_CALLNZ => return b"callnz\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LOOP => return b"loop\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_RET => return b"ret\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ENDLOOP => return b"endloop\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LABEL => return b"label\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DCL => return b"dcl\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_POW => return b"pow\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_CRS => return b"crs\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SGN => return b"sgn\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ABS => return b"abs\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_NRM => return b"nrm\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SINCOS => return b"sincos\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_REP => return b"rep\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ENDREP => return b"endrep\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_IF => return b"if\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_IFC => return b"ifc\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ELSE => return b"else\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_ENDIF => return b"endif\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_BREAK => return b"break\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_BREAKC => return b"breakc\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_MOVA => return b"mova\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DEFB => return b"defb\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DEFI => return b"defi\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXCOORD => return b"texcoord\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXKILL => return b"texkill\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEX => return b"tex\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXBEM => return b"texbem\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXBEML => return b"texbeml\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXREG2AR => return b"texreg2ar\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXREG2GB => return b"texreg2gb\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x2PAD => return b"texm3x2pad\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x2TEX => return b"texm3x2tex\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x3PAD => return b"texm3x3pad\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x3TEX => return b"texm3x3tex\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x3SPEC => return b"texm3x3vspec\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x3VSPEC => return b"texm3x3vspec\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_EXPP => return b"expp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_LOGP => return b"logp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_CND => return b"cnd\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DEF => return b"def\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXREG2RGB => return b"texreg2rgb\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXDP3TEX => return b"texdp3tex\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x2DEPTH => return b"texm3x2depth\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXDP3 => return b"texdp3\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXM3x3 => return b"texm3x3\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXDEPTH => return b"texdepth\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_CMP => return b"cmp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_BEM => return b"bem\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DP2ADD => return b"dp2add\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DSX => return b"dsx\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_DSY => return b"dsy\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXLDD => return b"texldd\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_SETP => return b"setp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXLDL => return b"texldl\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_BREAKP => return b"breakp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_PHASE => return b"phase\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXLDP => return b"texldp\0" as *const u8 as *const ::core::ffi::c_char,
        BWRITERSIO_TEXLDB => return b"texldb\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
    }
}
#[no_mangle]
pub unsafe extern "C" fn compilation_message(msg: *mut compilation_messages, fmt: *const i8, mut args: va_list) {
    let mut buffer: *mut i8;
    let mut rc: i32;
    let mut size: i32;

    if (*msg).capacity == 0 {
        (*msg).string = calloc(1, MESSAGEBUFFER_INITIAL_SIZE) as *mut i8;
        if (*msg).string.is_null() {
            ERR!("Error allocating memory for parser messages\n");
            return;
        }
        (*msg).capacity = MESSAGEBUFFER_INITIAL_SIZE;
    }

    while true {
        rc = vsnprintf(
            (*msg).string.offset((*msg).size as isize),
            ((*msg).capacity - (*msg).size) as usize,
            fmt,
            args,
        );

        if rc < 0 || (rc) as u32 >= (*msg).capacity - (*msg).size {
            size = ((*msg).capacity * 2) as i32;
            buffer = realloc((*msg).string as *mut core::ffi::c_void, size as usize) as *mut i8;
            if buffer.is_null() {
                ERR!("Error reallocating memory for parser messages\n");
                return;
            }
            (*msg).string = buffer;
            (*msg).capacity = (size) as u32;
        } else {
            (*msg).size += (rc) as u32;
            return;
        }
    }
}
