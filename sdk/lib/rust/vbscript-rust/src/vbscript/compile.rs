use crate::vbscript::interp::clear_ei;
use crate::vbscript::vbscript_main::get_vbscript_error_string;
use crate::vbscript::vbscript_main::get_vbscript_string;
use crate::vbscript::vbscript_main::heap_pool_free;
use crate::vbscript::vbscript_main::heap_pool_init;
use crate::vbscript::vbdisp::map_hres;
use crate::vbscript::vbscript::report_script_error;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub op_str: *const ::core::ffi::c_char,
    pub arg1_type: instr_arg_type_t,
    pub arg2_type: instr_arg_type_t,
}

static mut instr_info: [C2RustUnnamed_16; 57] = [
    C2RustUnnamed_16 {
        op_str: b"add\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"and\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"assign_ident\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"assign_member\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_INT,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"catch\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"case\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"concat\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"const\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"dim\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"div\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"double\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_DOUBLE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"empty\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"enumnext\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_BSTR,
    },
    C2RustUnnamed_16 {
        op_str: b"equal\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"hres\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_UINT,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"errmode\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_INT,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"eqv\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"exp\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"gt\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"gteq\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"icall\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"icallv\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"idiv\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"imp\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"incc\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"int\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_INT,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"is\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"jmp\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"jmp_false\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"jmp_true\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"lt\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"lteq\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"mcall\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"mcallv\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"me\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"mod\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"mul\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"neg\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"nequal\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"new\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_STR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"newenum\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"not\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"nothing\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"or\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"pop\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_UINT,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"ret\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"retval\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"set_ident\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"set_member\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_BSTR,
        arg2_type: ARG_UINT,
    },
    C2RustUnnamed_16 {
        op_str: b"step\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_ADDR,
        arg2_type: ARG_BSTR,
    },
    C2RustUnnamed_16 {
        op_str: b"stop\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"string\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_STR,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"sub\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"val\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
    C2RustUnnamed_16 {
        op_str: b"xor\0" as *const u8 as *const ::core::ffi::c_char,
        arg1_type: ARG_NONE,
        arg2_type: ARG_NONE,
    },
];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct statement_ctx_t {
    pub stack_use: u32,
    pub while_end_label: u32,
    pub for_end_label: u32,
    pub next: *mut statement_ctx_t,
}
pub type Pstatement_ctx_t = *mut statement_ctx_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct compile_ctx_t {
    pub parser: parser_ctx_t,

    pub instr_cnt: u32,
    pub instr_size: u32,
    pub code: *mut vbscode_t,

    pub stat_ctx: *mut statement_ctx_t,

    pub labels: *mut u32,
    pub labels_size: u32,
    pub labels_cnt: u32,

    pub sub_end_label: u32,
    pub func_end_label: u32,
    pub prop_end_label: u32,

    pub dim_decls: *mut dim_decl_t,
    pub dim_decls_tail: *mut dim_decl_t,
    pub global_vars: *mut dynamic_var_t,

    pub const_decls: *mut const_decl_t,
    pub global_consts: *mut const_decl_t,

    pub func: *mut function_t,
    pub funcs: *mut function_t,
    pub func_decls: *mut function_decl_t,

    pub classes: *mut class_desc_t,
}

// instr_info[] table: element type. The table body is generated from the
// OP_LIST X-macro (`X(n,a,b,c) {#n,b,c}`), whose contents are not included in
// this preamble, so the element list cannot be transcribed here. The table must
// be emitted from OP_LIST once that definition is available.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct instr_info_t {
    pub op_str: *const i8,
    pub arg1_type: instr_arg_type_t,
    pub arg2_type: instr_arg_type_t,
}

pub const LABEL_FLAG: u32 = 0x80000000;
unsafe extern "C" fn dump_instr_arg(type_: instr_arg_type_t, arg: *mut instr_arg_t) {
    match type_ as ::core::ffi::c_uint {
        ARG_STR | ARG_BSTR => {
            WINE_TRACE_!(__wine_dbch_vbscript_disas,
                b"\t%s\0".as_ptr() as *const i8,
                debugstr_w((*arg).str_),
            );
        }
        ARG_INT => {
            WINE_TRACE_!(__wine_dbch_vbscript_disas,b"\t%d\0".as_ptr() as *const i8, (*arg).uint);
        }
        ARG_UINT | ARG_ADDR => {
            WINE_TRACE_!(__wine_dbch_vbscript_disas,b"\t%u\0".as_ptr() as *const i8, (*arg).uint);
        }
        ARG_DOUBLE => {
            WINE_TRACE_!(__wine_dbch_vbscript_disas,b"\t%lf\0".as_ptr() as *const i8, *(*arg).dbl);
        }
        ARG_NONE => {}
        _ => {
            DEFAULT_UNREACHABLE;
            unreachable!();
        }
    }
}

unsafe extern "C" fn dump_code(ctx: *mut compile_ctx_t) {
    let mut instr: *mut instr_t;

    instr = (*(*ctx).code).instrs.offset(1 as isize);
    while instr < (*(*ctx).code).instrs.offset((*ctx).instr_cnt as isize) {
        assert!(((*instr).op as u32) < OP_LAST as u32);
        WINE_TRACE_!(__wine_dbch_vbscript_disas,
            "%d:\t%s",
            instr.offset_from((*(*ctx).code).instrs) as i32,
            instr_info[(*instr).op as usize].op_str
        );
        dump_instr_arg(
            instr_info[(*instr).op as usize].arg1_type,
            core::ptr::addr_of_mut!((*instr).arg1),
        );
        dump_instr_arg(
            instr_info[(*instr).op as usize].arg2_type,
            core::ptr::addr_of_mut!((*instr).arg2),
        );
        WINE_TRACE_!(__wine_dbch_vbscript_disas, "\n");
        instr = instr.offset(1);
    }
}

unsafe extern "C" fn compiler_alloc(vbscode: *mut vbscode_t, size: usize) -> *mut core::ffi::c_void {
    return heap_pool_alloc(core::ptr::addr_of_mut!((*vbscode).heap), size);
}

unsafe extern "C" fn compiler_alloc_zero(vbscode: *mut vbscode_t, size: size_t) -> *mut core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void = core::ptr::null_mut();
    ret = heap_pool_alloc(core::ptr::addr_of_mut!((*vbscode).heap), size);
    if !ret.is_null() {
        memset(ret, 0, size);
    }
    return ret;
}

unsafe extern "C" fn compiler_alloc_string(mut vbscode: *mut vbscode_t, mut str: *const WCHAR) -> *mut WCHAR {
    let mut size: usize = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    size = ((lstrlenW(str as LPCWSTR) + 1) as usize)
        .wrapping_mul(core::mem::size_of::<WCHAR>());
    ret = compiler_alloc(vbscode, size) as *mut WCHAR;
    if !ret.is_null() {
        memcpy(
            ret as *mut core::ffi::c_void,
            str as *const core::ffi::c_void,
            size,
        );
    }
    return ret;
}

unsafe extern "C" fn instr_ptr(ctx: *mut compile_ctx_t, id: u32) -> *mut instr_t {
    ASSERT!(id < (*ctx).instr_cnt);
    return (*(*ctx).code).instrs.add(id as usize);
}

unsafe extern "C" fn push_instr(ctx: *mut compile_ctx_t, op: vbsop_t) -> u32 {
    assert!((*ctx).instr_size != 0 && (*ctx).instr_size >= (*ctx).instr_cnt);

    if (*ctx).instr_size == (*ctx).instr_cnt {
        let mut new_instr: *mut instr_t = core::ptr::null_mut::<instr_t>();

        new_instr = heap_realloc(
            (*(*ctx).code).instrs as *mut core::ffi::c_void,
            ((*ctx).instr_size.wrapping_mul(2) as usize)
                .wrapping_mul(core::mem::size_of::<instr_t>()),
        ) as *mut instr_t;
        if new_instr.is_null() {
            return 0;
        }

        (*(*ctx).code).instrs = new_instr;
        (*ctx).instr_size = (*ctx).instr_size.wrapping_mul(2);
    }

    (*(*(*ctx).code).instrs.add((*ctx).instr_cnt as usize)).op = op;
    let fresh20: u32 = (*ctx).instr_cnt;
    (*ctx).instr_cnt = (*ctx).instr_cnt.wrapping_add(1);
    return fresh20;
}

unsafe extern "C" fn push_instr_int(ctx: *mut compile_ctx_t, op: vbsop_t, arg: LONG) -> HRESULT {
    let mut ret: ::core::ffi::c_uint = 0;
    ret = push_instr(ctx, op);
    if ret == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, ret)).arg1.lng = arg;
    return S_OK;
}

unsafe extern "C" fn push_instr_uint(ctx: *mut compile_ctx_t, op: vbsop_t, arg: u32) -> HRESULT {
    let mut ret: u32;
    ret = push_instr(ctx, op);
    if ret == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, ret)).arg1.uint = arg;
    return S_OK;
}

unsafe extern "C" fn push_instr_addr(ctx: *mut compile_ctx_t, op: vbsop_t, arg: u32) -> HRESULT {
    let mut ret: u32;

    ret = push_instr(ctx, op);
    if ret == 0 {
        return E_OUTOFMEMORY;
    }

    (*instr_ptr(ctx, ret)).arg1.uint = arg;
    return S_OK;
}

unsafe extern "C" fn push_instr_str(ctx: *mut compile_ctx_t, op: vbsop_t, arg: *const WCHAR) -> HRESULT {
    let mut instr: ::core::ffi::c_uint = 0;
    let mut str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    str = compiler_alloc_string((*ctx).code, arg);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }
    instr = push_instr(ctx, op);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, instr)).arg1.str_ = str;
    return S_OK;
}

unsafe extern "C" fn push_instr_double(ctx: *mut compile_ctx_t, op: vbsop_t, arg: f64) -> HRESULT {
    let mut instr: u32 = 0;
    let mut d: *mut f64 = core::ptr::null_mut();

    d = compiler_alloc((*ctx).code, core::mem::size_of::<f64>()) as *mut f64;
    if d.is_null() {
        return E_OUTOFMEMORY;
    }

    instr = push_instr(ctx, op);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }

    *d = arg;
    (*instr_ptr(ctx, instr)).arg1.dbl = d;
    return S_OK;
}

unsafe extern "C" fn alloc_bstr_arg(ctx: *mut compile_ctx_t, str: *const WCHAR) -> BSTR {
    if (*(*ctx).code).bstr_pool_size == 0 {
        (*(*ctx).code).bstr_pool = heap_alloc(
            ((8 as SIZE_T).wrapping_mul(core::mem::size_of::<BSTR>() as SIZE_T)) as _,
        ) as *mut BSTR;
        if (*(*ctx).code).bstr_pool.is_null() {
            return core::ptr::null_mut::<OLECHAR>();
        }
        (*(*ctx).code).bstr_pool_size = 8;
    } else if (*(*ctx).code).bstr_pool_size == (*(*ctx).code).bstr_cnt {
        let mut new_pool: *mut BSTR = core::ptr::null_mut::<BSTR>();
        new_pool = heap_realloc(
            (*(*ctx).code).bstr_pool as *mut core::ffi::c_void,
            ((((*(*ctx).code).bstr_pool_size as SIZE_T)
                .wrapping_mul(2 as SIZE_T))
                .wrapping_mul(core::mem::size_of::<BSTR>() as SIZE_T)) as _,
        ) as *mut BSTR;
        if new_pool.is_null() {
            return core::ptr::null_mut::<OLECHAR>();
        }
        (*(*ctx).code).bstr_pool = new_pool;
        (*(*ctx).code).bstr_pool_size = (*(*ctx).code)
            .bstr_pool_size
            .wrapping_mul(2);
    }
    *(*(*ctx).code).bstr_pool.offset((*(*ctx).code).bstr_cnt as isize) =
        SysAllocString(str as *const OLECHAR);
    if (*(*ctx).code).bstr_pool.offset((*(*ctx).code).bstr_cnt as isize).read().is_null() {
        return core::ptr::null_mut::<OLECHAR>();
    }
    let fresh24 = (*(*ctx).code).bstr_cnt;
    (*(*ctx).code).bstr_cnt = (*(*ctx).code).bstr_cnt.wrapping_add(1);
    return *(*(*ctx).code).bstr_pool.offset(fresh24 as isize);
}

unsafe extern "C" fn push_instr_bstr(ctx: *mut compile_ctx_t, op: vbsop_t, arg: *const WCHAR) -> HRESULT {
    let mut instr: u32;
    let mut bstr: BSTR;

    bstr = alloc_bstr_arg(ctx, arg);
    if bstr.is_null() {
        return E_OUTOFMEMORY;
    }

    instr = push_instr(ctx, op);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }

    (*instr_ptr(ctx, instr)).arg1.bstr = bstr;
    return S_OK;
}

unsafe extern "C" fn push_instr_bstr_uint(
    ctx: *mut compile_ctx_t,
    op: vbsop_t,
    arg1: *const WCHAR,
    arg2: ::core::ffi::c_uint,
) -> HRESULT {
    let mut instr: ::core::ffi::c_uint;
    let mut bstr: BSTR;

    bstr = alloc_bstr_arg(ctx, arg1);
    if bstr.is_null() {
        return E_OUTOFMEMORY;
    }

    instr = push_instr(ctx, op);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }

    (*instr_ptr(ctx, instr)).arg1.bstr = bstr;
    (*instr_ptr(ctx, instr)).arg2.uint = arg2;
    return S_OK;
}

unsafe extern "C" fn push_instr_uint_bstr(ctx: *mut compile_ctx_t, op: vbsop_t, arg1: ::core::ffi::c_uint, arg2: *const WCHAR) -> HRESULT {
    let mut instr: ::core::ffi::c_uint = 0;
    let mut bstr: BSTR = core::ptr::null_mut();
    bstr = alloc_bstr_arg(ctx, arg2);
    if bstr.is_null() {
        return E_OUTOFMEMORY;
    }
    instr = push_instr(ctx, op);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, instr)).arg1.uint = arg1;
    (*instr_ptr(ctx, instr)).arg2.bstr = bstr;
    return S_OK;
}

unsafe extern "C" fn alloc_label(ctx: *mut compile_ctx_t) -> ::core::ffi::c_uint {
    if (*ctx).labels_size == 0 {
        (*ctx).labels = heap_alloc(
            ((8 as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as SIZE_T)) as _,
        ) as *mut ::core::ffi::c_uint;
        if (*ctx).labels.is_null() {
            return 0 as ::core::ffi::c_uint;
        }
        (*ctx).labels_size = 8 as ::core::ffi::c_uint;
    } else if (*ctx).labels_size == (*ctx).labels_cnt {
        let mut new_labels: *mut ::core::ffi::c_uint =
            ::core::ptr::null_mut::<::core::ffi::c_uint>();
        new_labels = heap_realloc(
            (*ctx).labels as *mut ::core::ffi::c_void,
            (((2 as ::core::ffi::c_uint).wrapping_mul((*ctx).labels_size)
                as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as SIZE_T)) as _,
        ) as *mut ::core::ffi::c_uint;
        if new_labels.is_null() {
            return 0 as ::core::ffi::c_uint;
        }

        (*ctx).labels = new_labels;
        (*ctx).labels_size = (*ctx).labels_size.wrapping_mul(
            2 as ::core::ffi::c_uint,
        );
    }

    let fresh26 = (*ctx).labels_cnt;
    (*ctx).labels_cnt = (*ctx).labels_cnt.wrapping_add(1);
    return fresh26 | LABEL_FLAG;
}

unsafe extern "C" fn label_set_addr(ctx: *mut compile_ctx_t, label: ::core::ffi::c_uint) {
    assert!(label & (LABEL_FLAG as ::core::ffi::c_uint));
    *(*ctx).labels.offset((label & !(LABEL_FLAG as ::core::ffi::c_uint)) as isize) = (*ctx).instr_cnt;
}

unsafe extern "C" fn stack_offset(ctx: *mut compile_ctx_t) -> ::core::ffi::c_uint {
    let mut iter: *mut statement_ctx_t = core::ptr::null_mut();
    let mut ret: ::core::ffi::c_uint = 0;

    iter = (*ctx).stat_ctx;
    while !iter.is_null() {
        ret = ret.wrapping_add((*iter).stack_use);
        iter = (*iter).next;
    }

    return ret;
}

unsafe extern "C" fn emit_catch_jmp(ctx: *mut compile_ctx_t, stack_off: ::core::ffi::c_uint, code_off: ::core::ffi::c_uint) -> BOOL {
    let mut code: ::core::ffi::c_uint;

    code = push_instr(ctx, OP_catch);
    if code == 0 {
        return (FALSE) as BOOL;
    }

    (*instr_ptr(ctx, code)).arg1.uint = code_off;
    (*instr_ptr(ctx, code)).arg2.uint = stack_off.wrapping_add(stack_offset(ctx));
    return (TRUE) as BOOL;
}

unsafe extern "C" fn emit_catch(ctx: *mut compile_ctx_t, off: u32) -> BOOL {
    return emit_catch_jmp(ctx, off, (*ctx).instr_cnt);
}

unsafe extern "C" fn compile_error(ctx: *mut script_ctx_t, mut error: HRESULT) -> HRESULT {
    if error as ::core::ffi::c_uint == SCRIPT_E_REPORTED {
        return error;
    }

    clear_ei(core::ptr::addr_of_mut!((*ctx).ei));
    error = map_hres(error);
    (*ctx).ei.scode = error as SCODE;
    (*ctx).ei.bstrSource = get_vbscript_string((VBS_COMPILE_ERROR as i32));
    (*ctx).ei.bstrDescription = get_vbscript_error_string(error);
    return report_script_error(ctx);
}

unsafe extern "C" fn lookup_const_decls(
    mut ctx: *mut compile_ctx_t,
    mut name: *const WCHAR,
    mut lookup_global: BOOL,
) -> *mut expression_t {
    let mut decl: *mut const_decl_t = ::core::ptr::null_mut::<const_decl_t>();
    decl = (*ctx).const_decls;
    while !decl.is_null() {
        if wcsicmp((*decl).name as *const WCHAR, name as *const WCHAR) == 0 {
            return (*decl).value_expr;
        }
        decl = (*decl).next as *mut const_decl_t;
    }
    if lookup_global == 0 {
        return ::core::ptr::null_mut::<expression_t>();
    }
    decl = (*ctx).global_consts;
    while !decl.is_null() {
        if wcsicmp((*decl).name as *const WCHAR, name as *const WCHAR) == 0 {
            return (*decl).value_expr;
        }
        decl = (*decl).next as *mut const_decl_t;
    }
    return ::core::ptr::null_mut::<expression_t>();
}

unsafe extern "C" fn compile_args(ctx: *mut compile_ctx_t, args: *mut expression_t, ret: *mut ::core::ffi::c_uint) -> HRESULT {
    let mut arg_cnt: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut hres: HRESULT;
    let mut args = args;
    while !args.is_null() {
        hres = compile_expression(ctx, args);
        if hres < 0 {
            return hres;
        }
        arg_cnt = arg_cnt.wrapping_add(1);
        args = (*args).next as *mut expression_t;
    }
    *ret = arg_cnt;
    return S_OK;
}

unsafe extern "C" fn compile_member_expression(
    ctx: *mut compile_ctx_t,
    expr: *mut member_expression_t,
    ret_val: BOOL,
) -> HRESULT {
    let mut arg_cnt: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT;

    if ret_val != 0 && (*expr).args.is_null() {
        let mut const_expr: *mut expression_t;

        const_expr = lookup_const_decls(ctx, (*expr).identifier, (TRUE) as BOOL);
        if !const_expr.is_null() {
            return compile_expression(ctx, const_expr);
        }
    }

    hres = compile_args(ctx, (*expr).args, &raw mut arg_cnt);
    if hres < 0 {
        return hres;
    }

    if !(*expr).obj_expr.is_null() {
        hres = compile_expression(ctx, (*expr).obj_expr);
        if hres < 0 {
            return hres;
        }

        hres = push_instr_bstr_uint(
            ctx,
            (if ret_val != 0 {
                OP_mcall as ::core::ffi::c_int
            } else {
                OP_mcallv as ::core::ffi::c_int
            }) as vbsop_t,
            (*expr).identifier,
            arg_cnt,
        );
    } else {
        hres = push_instr_bstr_uint(
            ctx,
            (if ret_val != 0 {
                OP_icall as ::core::ffi::c_int
            } else {
                OP_icallv as ::core::ffi::c_int
            }) as vbsop_t,
            (*expr).identifier,
            arg_cnt,
        );
    }

    return hres;
}

unsafe extern "C" fn compile_unary_expression(
    mut ctx: *mut compile_ctx_t,
    mut expr: *mut unary_expression_t,
    mut op: vbsop_t,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    hres = compile_expression(ctx, (*expr).subexpr);
    if hres < 0 {
        return hres;
    }
    return if push_instr(ctx, op) != 0 {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn compile_binary_expression(ctx: *mut compile_ctx_t, expr: *mut binary_expression_t, op: vbsop_t) -> HRESULT {
    let mut hres: HRESULT;

    hres = compile_expression(ctx, (*expr).left);
    if hres < 0 {
        return hres;
    }

    hres = compile_expression(ctx, (*expr).right);
    if hres < 0 {
        return hres;
    }

    return if push_instr(ctx, op) != 0 {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn compile_expression(ctx: *mut compile_ctx_t, expr: *mut expression_t) -> HRESULT {
    match (*expr).type_ {
        EXPR_ADD => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_add);
        }
        EXPR_AND => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_and);
        }
        EXPR_BOOL => {
            return push_instr_int(ctx, OP_bool, (*(expr as *mut bool_expression_t)).value as LONG);
        }
        EXPR_BRACKETS => {
            return compile_expression(ctx, (*(expr as *mut unary_expression_t)).subexpr);
        }
        EXPR_CONCAT => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_concat);
        }
        EXPR_DIV => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_div);
        }
        EXPR_DOUBLE => {
            return push_instr_double(ctx, OP_double, (*(expr as *mut double_expression_t)).value);
        }
        EXPR_EMPTY => {
            return if push_instr(ctx, OP_empty) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };
        }
        EXPR_EQUAL => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_equal);
        }
        EXPR_EQV => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_eqv);
        }
        EXPR_EXP => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_exp);
        }
        EXPR_GT => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_gt);
        }
        EXPR_GTEQ => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_gteq);
        }
        EXPR_IDIV => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_idiv);
        }
        EXPR_IS => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_is);
        }
        EXPR_IMP => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_imp);
        }
        EXPR_LT => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_lt);
        }
        EXPR_LTEQ => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_lteq);
        }
        EXPR_ME => {
            return if push_instr(ctx, OP_me) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };
        }
        EXPR_MEMBER => {
            return compile_member_expression(ctx, expr as *mut member_expression_t, (TRUE) as BOOL);
        }
        EXPR_MOD => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_mod);
        }
        EXPR_MUL => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_mul);
        }
        EXPR_NEG => {
            return compile_unary_expression(ctx, expr as *mut unary_expression_t, OP_neg);
        }
        EXPR_NEQUAL => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_nequal);
        }
        EXPR_NEW => {
            return push_instr_str(ctx, OP_new, (*(expr as *mut string_expression_t)).value);
        }
        EXPR_NOARG => {
            return push_instr_int(ctx, OP_hres, DISP_E_PARAMNOTFOUND);
        }
        EXPR_NOT => {
            return compile_unary_expression(ctx, expr as *mut unary_expression_t, OP_not);
        }
        EXPR_NOTHING => {
            return if push_instr(ctx, OP_nothing) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };
        }
        EXPR_NULL => {
            return if push_instr(ctx, OP_null) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };
        }
        EXPR_OR => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_or);
        }
        EXPR_STRING => {
            return push_instr_str(ctx, OP_string, (*(expr as *mut string_expression_t)).value);
        }
        EXPR_SUB => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_sub);
        }
        EXPR_INT => {
            return push_instr_int(ctx, OP_int, (*(expr as *mut int_expression_t)).value);
        }
        EXPR_XOR => {
            return compile_binary_expression(ctx, expr as *mut binary_expression_t, OP_xor);
        }
        _ => {
            FIXME!("Unimplemented expression type %d\n", (*expr).type_);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn compile_if_statement(ctx: *mut compile_ctx_t, stat: *mut if_statement_t) -> HRESULT {
    let mut cnd_jmp: ::core::ffi::c_uint = 0;
    let mut endif_label: ::core::ffi::c_uint = 0;
    let mut elseif_decl: *mut elseif_decl_t = core::ptr::null_mut::<elseif_decl_t>();
    let mut hres: HRESULT;

    hres = compile_expression(ctx, (*stat).expr);
    if hres < 0 {
        return hres;
    }

    cnd_jmp = push_instr(ctx, OP_jmp_false);
    if cnd_jmp == 0 {
        return E_OUTOFMEMORY;
    }

    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }

    hres = compile_statement(ctx, core::ptr::null_mut::<statement_ctx_t>(), (*stat).if_stat);
    if hres < 0 {
        return hres;
    }

    if !(*stat).else_stat.is_null() || !(*stat).elseifs.is_null() {
        endif_label = alloc_label(ctx);
        if endif_label == 0 {
            return E_OUTOFMEMORY;
        }

        hres = push_instr_addr(ctx, OP_jmp, endif_label);
        if hres < 0 {
            return hres;
        }
    }

    elseif_decl = (*stat).elseifs;
    while !elseif_decl.is_null() {
        (*instr_ptr(ctx, cnd_jmp)).arg1.uint = (*ctx).instr_cnt;

        hres = compile_expression(ctx, (*elseif_decl).expr);
        if hres < 0 {
            return hres;
        }

        cnd_jmp = push_instr(ctx, OP_jmp_false);
        if cnd_jmp == 0 {
            return E_OUTOFMEMORY;
        }

        if emit_catch(ctx, 0) == 0 {
            return E_OUTOFMEMORY;
        }

        hres = compile_statement(ctx, core::ptr::null_mut::<statement_ctx_t>(), (*elseif_decl).stat);
        if hres < 0 {
            return hres;
        }

        hres = push_instr_addr(ctx, OP_jmp, endif_label);
        if hres < 0 {
            return hres;
        }

        elseif_decl = (*elseif_decl).next as *mut elseif_decl_t;
    }

    (*instr_ptr(ctx, cnd_jmp)).arg1.uint = (*ctx).instr_cnt;

    if !(*stat).else_stat.is_null() {
        hres = compile_statement(ctx, core::ptr::null_mut::<statement_ctx_t>(), (*stat).else_stat);
        if hres < 0 {
            return hres;
        }
    }

    if endif_label != 0 {
        label_set_addr(ctx, endif_label);
    }
    return S_OK;
}

unsafe extern "C" fn compile_while_statement(ctx: *mut compile_ctx_t, stat: *mut while_statement_t) -> HRESULT {
    let mut stat_ctx: statement_ctx_t = statement_ctx_t {
        stack_use: 0,
        while_end_label: 0,
        for_end_label: 0,
        next: core::ptr::null_mut(),
    };
    let mut loop_ctx: *mut statement_ctx_t = core::ptr::null_mut();
    let mut start_addr: u32 = 0;
    let mut jmp_end: u32 = 0;
    let mut hres: HRESULT = 0;

    start_addr = (*ctx).instr_cnt;

    hres = compile_expression(ctx, (*stat).expr);
    if hres < 0 {
        return hres;
    }

    jmp_end = push_instr(
        ctx,
        (if (*stat).stat.type_ as u32 == STAT_UNTIL {
            OP_jmp_true
        } else {
            OP_jmp_false
        }) as vbsop_t,
    );
    if jmp_end == 0 {
        return E_OUTOFMEMORY;
    }

    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }

    if (*stat).stat.type_ as u32 == STAT_WHILE {
        loop_ctx = core::ptr::null_mut();
    } else {
        stat_ctx.while_end_label = alloc_label(ctx);
        if stat_ctx.while_end_label == 0 {
            return E_OUTOFMEMORY;
        }
        loop_ctx = core::ptr::addr_of_mut!(stat_ctx);
    }

    hres = compile_statement(ctx, loop_ctx, (*stat).body);
    if hres < 0 {
        return hres;
    }

    hres = push_instr_addr(ctx, OP_jmp, start_addr);
    if hres < 0 {
        return hres;
    }

    (*instr_ptr(ctx, jmp_end)).arg1.uint = (*ctx).instr_cnt;

    if !loop_ctx.is_null() {
        label_set_addr(ctx, stat_ctx.while_end_label);
    }

    return S_OK;
}

unsafe extern "C" fn compile_dowhile_statement(ctx: *mut compile_ctx_t, stat: *mut while_statement_t) -> HRESULT {
    let mut loop_ctx: statement_ctx_t = statement_ctx_t {
        stack_use: 0,
        while_end_label: 0,
        for_end_label: 0,
        next: core::ptr::null_mut(),
    };
    let mut start_addr: u32 = 0;
    let mut jmp_op: vbsop_t = OP_add;
    let mut hres: HRESULT = 0;

    start_addr = (*ctx).instr_cnt;

    loop_ctx.while_end_label = alloc_label(ctx);
    if loop_ctx.while_end_label == 0 {
        return E_OUTOFMEMORY;
    }

    hres = compile_statement(ctx, &mut loop_ctx, (*stat).body);
    if hres < 0 {
        return hres;
    }

    if !(*stat).expr.is_null() {
        hres = compile_expression(ctx, (*stat).expr);
        if hres < 0 {
            return hres;
        }

        jmp_op = (if (*stat).stat.type_ as u32 == STAT_DOUNTIL as u32 {
            OP_jmp_false as i32
        } else {
            OP_jmp_true as i32
        }) as vbsop_t;
    } else {
        jmp_op = OP_jmp;
    }

    hres = push_instr_addr(ctx, jmp_op, start_addr);
    if hres < 0 {
        return hres;
    }

    label_set_addr(ctx, loop_ctx.while_end_label);

    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn compile_foreach_statement(ctx: *mut compile_ctx_t, stat: *mut foreach_statement_t) -> HRESULT {
    let mut loop_ctx: statement_ctx_t = statement_ctx_t {
        stack_use: 1,
        while_end_label: 0,
        for_end_label: 0,
        next: core::ptr::null_mut(),
    };
    let mut loop_start: u32;
    let mut hres: HRESULT;

    /* Preserve a place on the stack in case we throw before having proper enum collection. */
    if push_instr(ctx, OP_empty) == 0 {
        return E_OUTOFMEMORY;
    }

    hres = compile_expression(ctx, (*stat).group_expr);
    if hres < 0 {
        return hres;
    }

    if push_instr(ctx, OP_newenum) == 0 {
        return E_OUTOFMEMORY;
    }

    loop_ctx.for_end_label = alloc_label(ctx);
    if loop_ctx.for_end_label == 0 {
        return E_OUTOFMEMORY;
    }

    hres = push_instr_uint_bstr(ctx, OP_enumnext, loop_ctx.for_end_label, (*stat).identifier);
    if hres < 0 {
        return hres;
    }

    if emit_catch(ctx, 1) == 0 {
        return E_OUTOFMEMORY;
    }

    loop_start = (*ctx).instr_cnt;
    hres = compile_statement(ctx, core::ptr::addr_of_mut!(loop_ctx), (*stat).body);
    if hres < 0 {
        return hres;
    }

    /* We need a separated enumnext here, because we need to jump out of the loop on exception. */
    hres = push_instr_uint_bstr(ctx, OP_enumnext, loop_ctx.for_end_label, (*stat).identifier);
    if hres < 0 {
        return hres;
    }

    hres = push_instr_addr(ctx, OP_jmp, loop_start);
    if hres < 0 {
        return hres;
    }

    label_set_addr(ctx, loop_ctx.for_end_label);
    return S_OK;
}

unsafe extern "C" fn compile_forto_statement(ctx: *mut compile_ctx_t, stat: *mut forto_statement_t) -> HRESULT {
    let mut loop_ctx: statement_ctx_t = statement_ctx_t {
        stack_use: 2,
        while_end_label: 0,
        for_end_label: 0,
        next: core::ptr::null_mut(),
    };
    let mut step_instr: u32;
    let mut instr: u32;
    let mut identifier: BSTR;
    let mut hres: HRESULT;

    identifier = alloc_bstr_arg(ctx, (*stat).identifier);
    if identifier.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = compile_expression(ctx, (*stat).from_expr);
    if hres < 0 {
        return hres;
    }

    /* FIXME: Assign should happen after both expressions evaluation. */
    instr = push_instr(ctx, OP_assign_ident);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, instr)).arg1.bstr = identifier;
    (*instr_ptr(ctx, instr)).arg2.uint = 0;

    hres = compile_expression(ctx, (*stat).to_expr);
    if hres < 0 {
        return hres;
    }

    if push_instr(ctx, OP_val) == 0 {
        return E_OUTOFMEMORY;
    }

    if !(*stat).step_expr.is_null() {
        hres = compile_expression(ctx, (*stat).step_expr);
        if hres < 0 {
            return hres;
        }

        if push_instr(ctx, OP_val) == 0 {
            return E_OUTOFMEMORY;
        }
    } else {
        hres = push_instr_int(ctx, OP_int, 1);
        if hres < 0 {
            return hres;
        }
    }

    loop_ctx.for_end_label = alloc_label(ctx);
    if loop_ctx.for_end_label == 0 {
        return E_OUTOFMEMORY;
    }

    step_instr = push_instr(ctx, OP_step);
    if step_instr == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, step_instr)).arg2.bstr = identifier;
    (*instr_ptr(ctx, step_instr)).arg1.uint = loop_ctx.for_end_label;

    if emit_catch(ctx, 2) == 0 {
        return E_OUTOFMEMORY;
    }

    hres = compile_statement(ctx, core::ptr::addr_of_mut!(loop_ctx), (*stat).body);
    if hres < 0 {
        return hres;
    }

    /* FIXME: Error handling can't be done compatible with native using OP_incc here. */
    instr = push_instr(ctx, OP_incc);
    if instr == 0 {
        return E_OUTOFMEMORY;
    }
    (*instr_ptr(ctx, instr)).arg1.bstr = identifier;

    hres = push_instr_addr(ctx, OP_jmp, step_instr);
    if hres < 0 {
        return hres;
    }

    hres = push_instr_uint(ctx, OP_pop, 2);
    if hres < 0 {
        return hres;
    }

    label_set_addr(ctx, loop_ctx.for_end_label);

    /* FIXME: reconsider after OP_incc fixup. */
    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn compile_select_statement(ctx: *mut compile_ctx_t, stat: *mut select_statement_t) -> HRESULT {
    let mut end_label: ::core::ffi::c_uint = 0;
    let mut case_cnt: ::core::ffi::c_uint = 0;
    let mut case_labels: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut case_iter: *mut case_clausule_t = ::core::ptr::null_mut::<case_clausule_t>();
    let mut expr_iter: *mut expression_t = ::core::ptr::null_mut::<expression_t>();
    let mut hres: HRESULT = 0;

    hres = compile_expression(ctx, (*stat).expr);
    if hres < 0 {
        return hres;
    }

    if push_instr(ctx, OP_val) == 0 {
        return E_OUTOFMEMORY;
    }

    end_label = alloc_label(ctx);
    if end_label == 0 {
        return E_OUTOFMEMORY;
    }

    if emit_catch_jmp(ctx, 0, end_label) == 0 {
        return E_OUTOFMEMORY;
    }

    case_iter = (*stat).case_clausules;
    while !case_iter.is_null() {
        case_cnt = case_cnt.wrapping_add(1);
        case_iter = (*case_iter).next as *mut case_clausule_t;
    }

    if case_cnt != 0 {
        case_labels = heap_alloc(
            ((case_cnt as SIZE_T).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as SIZE_T)) as _,
        ) as *mut ::core::ffi::c_uint;
        if case_labels.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    case_iter = (*stat).case_clausules;
    i = 0;
    while !case_iter.is_null() {
        *case_labels.offset(i as isize) = alloc_label(ctx);
        if *case_labels.offset(i as isize) == 0 {
            hres = E_OUTOFMEMORY;
            break;
        } else {
            if (*case_iter).expr.is_null() {
                break;
            }

            expr_iter = (*case_iter).expr;
            while !expr_iter.is_null() {
                hres = compile_expression(ctx, expr_iter);
                if hres < 0 {
                    break;
                }

                hres = push_instr_addr(ctx, OP_case, *case_labels.offset(i as isize));
                if hres < 0 {
                    break;
                }

                if emit_catch_jmp(ctx, 0, *case_labels.offset(i as isize)) == 0 {
                    hres = E_OUTOFMEMORY;
                    break;
                } else {
                    expr_iter = (*expr_iter).next as *mut expression_t;
                }
            }

            case_iter = (*case_iter).next as *mut case_clausule_t;
            i = i.wrapping_add(1);
        }
    }

    if hres < 0 {
        heap_free(case_labels as *mut ::core::ffi::c_void);
        return hres;
    }

    hres = push_instr_uint(ctx, OP_pop, 1);
    if hres < 0 {
        heap_free(case_labels as *mut ::core::ffi::c_void);
        return hres;
    }

    hres = push_instr_addr(
        ctx,
        OP_jmp,
        if !case_iter.is_null() {
            *case_labels.offset(i as isize)
        } else {
            end_label
        },
    );
    if hres < 0 {
        heap_free(case_labels as *mut ::core::ffi::c_void);
        return hres;
    }

    case_iter = (*stat).case_clausules;
    i = 0;
    while !case_iter.is_null() {
        label_set_addr(ctx, *case_labels.offset(i as isize));
        hres = compile_statement(ctx, ::core::ptr::null_mut::<statement_ctx_t>(), (*case_iter).stat);
        if hres < 0 {
            break;
        }

        if (*case_iter).next.is_null() {
            break;
        }

        hres = push_instr_addr(ctx, OP_jmp, end_label);
        if hres < 0 {
            break;
        }

        case_iter = (*case_iter).next as *mut case_clausule_t;
        i = i.wrapping_add(1);
    }

    heap_free(case_labels as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    label_set_addr(ctx, end_label);
    return S_OK;
}

unsafe extern "C" fn compile_assignment(ctx: *mut compile_ctx_t, member_expr: *mut member_expression_t, value_expr: *mut expression_t, is_set: BOOL) -> HRESULT {
    let mut args_cnt: ::core::ffi::c_uint = 0;
    let mut op: vbsop_t = OP_add;
    let mut hres: HRESULT = 0;
    if !(*member_expr).obj_expr.is_null() {
        hres = compile_expression(ctx, (*member_expr).obj_expr);
        if hres < 0 {
            return hres;
        }
        op = (if is_set != 0 {
            OP_set_member as ::core::ffi::c_int
        } else {
            OP_assign_member as ::core::ffi::c_int
        }) as vbsop_t;
    } else {
        op = (if is_set != 0 {
            OP_set_ident as ::core::ffi::c_int
        } else {
            OP_assign_ident as ::core::ffi::c_int
        }) as vbsop_t;
    }
    hres = compile_expression(ctx, value_expr);
    if hres < 0 {
        return hres;
    }
    hres = compile_args(ctx, (*member_expr).args, core::ptr::addr_of_mut!(args_cnt));
    if hres < 0 {
        return hres;
    }
    hres = push_instr_bstr_uint(ctx, op, (*member_expr).identifier, args_cnt);
    if hres < 0 {
        return hres;
    }
    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "C" fn compile_assign_statement(ctx: *mut compile_ctx_t, stat: *mut assign_statement_t, is_set: BOOL) -> HRESULT {
    return compile_assignment(ctx, (*stat).member_expr, (*stat).value_expr, is_set);
}

unsafe extern "C" fn compile_call_statement(ctx: *mut compile_ctx_t, stat: *mut call_statement_t) -> HRESULT {
    let mut hres: HRESULT;

    /* It's challenging for parser to distinguish parameterized assignment with one argument from call
     * with equality expression argument, so we do it in compiler. */
    if (*stat).is_strict == 0
        && !(*(*stat).expr).args.is_null()
        && (*(*(*stat).expr).args).next.is_null()
        && (*(*(*stat).expr).args).type_ as ::core::ffi::c_uint == EXPR_EQUAL as ::core::ffi::c_uint
    {
        let eqexpr: *mut binary_expression_t = (*(*stat).expr).args as *mut binary_expression_t;

        if (*(*eqexpr).left).type_ as ::core::ffi::c_uint == EXPR_BRACKETS as ::core::ffi::c_uint {
            let mut new_member: member_expression_t = *(*stat).expr;

            WARN!("converting call expr to assign expr\n");

            new_member.args = (*((*eqexpr).left as *mut unary_expression_t)).subexpr;
            return compile_assignment(
                ctx,
                core::ptr::addr_of_mut!(new_member),
                (*eqexpr).right,
                (FALSE) as BOOL,
            );
        }
    }

    hres = compile_member_expression(ctx, (*stat).expr, (FALSE) as BOOL);
    if hres < 0 {
        return hres;
    }

    if emit_catch(ctx, 0) == 0 {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn lookup_dim_decls(ctx: *mut compile_ctx_t, name: *const WCHAR) -> BOOL {
    let mut dim_decl: *mut dim_decl_t = core::ptr::null_mut::<dim_decl_t>();
    dim_decl = (*ctx).dim_decls;
    while !dim_decl.is_null() {
        if wcsicmp((*dim_decl).name as *const WCHAR, name) == 0 {
            return (TRUE) as BOOL;
        }
        dim_decl = (*dim_decl).next as *mut dim_decl_t;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn lookup_args_name(ctx: *mut compile_ctx_t, name: *const WCHAR) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*(*ctx).func).arg_cnt {
        if wcsicmp((*(*(*ctx).func).args.add(i as usize)).name as *const WCHAR, name) == 0 {
            return (TRUE) as BOOL;
        }
        i += 1;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn compile_dim_statement(ctx: *mut compile_ctx_t, stat: *mut dim_statement_t) -> HRESULT {
    let mut dim_decl: *mut dim_decl_t = (*stat).dim_decls;

    while 1 != 0 {
        if lookup_dim_decls(ctx, (*dim_decl).name) != 0
            || lookup_args_name(ctx, (*dim_decl).name) != 0
            || !lookup_const_decls(ctx, (*dim_decl).name, (FALSE) as BOOL).is_null()
        {
            WARN!("dim %s name redefined\n", debugstr_w((*dim_decl).name));
            return E_FAIL;
        }

        (*(*ctx).func).var_cnt = (*(*ctx).func).var_cnt.wrapping_add(1);

        if (*dim_decl).is_array != 0 {
            let fresh31 = (*(*ctx).func).array_cnt;
            (*(*ctx).func).array_cnt = (*(*ctx).func).array_cnt.wrapping_add(1);
            let hres: HRESULT = push_instr_bstr_uint(ctx, OP_dim, (*dim_decl).name, fresh31);
            if hres < 0 {
                return hres;
            }
            if emit_catch(ctx, 0) == 0 {
                return E_OUTOFMEMORY;
            }
        }

        if (*dim_decl).next.is_null() {
            break;
        }
        dim_decl = (*dim_decl).next;
    }

    if !(*ctx).dim_decls_tail.is_null() {
        (*(*ctx).dim_decls_tail).next = (*stat).dim_decls;
    } else {
        (*ctx).dim_decls = (*stat).dim_decls;
    }
    (*ctx).dim_decls_tail = dim_decl;
    return S_OK;
}

unsafe extern "C" fn compile_const_statement(ctx: *mut compile_ctx_t, stat: *mut const_statement_t) -> HRESULT {
    let mut decl: *mut const_decl_t = core::ptr::null_mut::<const_decl_t>();
    let mut next_decl: *mut const_decl_t = (*stat).decls;
    loop {
        decl = next_decl;
        if !lookup_const_decls(ctx, (*decl).name, (FALSE) as BOOL).is_null()
            || lookup_args_name(ctx, (*decl).name) != 0
            || lookup_dim_decls(ctx, (*decl).name) != 0
        {
            WARN!("%s redefined\n", debugstr_w((*decl).name));
            return E_FAIL;
        }
        if (*(*ctx).func).type_ as core::ffi::c_uint == FUNC_GLOBAL as core::ffi::c_uint {
            let mut hres: HRESULT = 0;

            hres = compile_expression(ctx, (*decl).value_expr);
            if hres < 0 {
                return hres;
            }

            hres = push_instr_bstr(ctx, OP_const, (*decl).name);
            if hres < 0 {
                return hres;
            }

            if emit_catch(ctx, 0) == 0 {
                return E_OUTOFMEMORY;
            }
        }

        next_decl = (*decl).next;
        (*decl).next = (*ctx).const_decls;
        (*ctx).const_decls = decl;

        if next_decl.is_null() {
            break;
        }
    }

    return S_OK;
}

unsafe extern "C" fn compile_function_statement(
    ctx: *mut compile_ctx_t,
    stat: *mut function_statement_t,
) -> HRESULT {
    if (*ctx).func != core::ptr::addr_of_mut!((*(*ctx).code).main_code) {
        WINE_FIXME!("Function is not in the global code\n");
        return E_FAIL;
    }
    (*(*stat).func_decl).next = (*ctx).func_decls;
    (*ctx).func_decls = (*stat).func_decl;
    return S_OK;
}

unsafe extern "C" fn compile_exitdo_statement(mut ctx: *mut compile_ctx_t) -> HRESULT {
    let mut iter: *mut statement_ctx_t = core::ptr::null_mut::<statement_ctx_t>();
    let mut pop_cnt: core::ffi::c_uint = 0 as core::ffi::c_uint;
    iter = (*ctx).stat_ctx;
    while !iter.is_null() {
        pop_cnt = pop_cnt.wrapping_add((*iter).stack_use);
        if (*iter).while_end_label != 0 {
            break;
        }
        iter = (*iter).next as *mut statement_ctx_t;
    }
    if iter.is_null() {
        return E_FAIL;
    }
    if pop_cnt != 0 {
        let mut hres: HRESULT = 0;
        hres = push_instr_uint(ctx, OP_pop, pop_cnt);
        if hres < 0 {
            return hres;
        }
    }
    return push_instr_addr(ctx, OP_jmp, (*iter).while_end_label);
}

unsafe extern "C" fn compile_exitfor_statement(ctx: *mut compile_ctx_t) -> HRESULT {
    let mut iter: *mut statement_ctx_t = core::ptr::null_mut::<statement_ctx_t>();
    let mut pop_cnt: u32 = 0 as u32;
    iter = (*ctx).stat_ctx;
    while !iter.is_null() {
        pop_cnt = pop_cnt.wrapping_add((*iter).stack_use);
        if (*iter).for_end_label != 0 {
            break;
        }
        iter = (*iter).next as *mut statement_ctx_t;
    }
    if iter.is_null() {
        WINE_FIXME!("Exit For outside For loop\n");
        return E_FAIL;
    }
    if pop_cnt != 0 {
        let mut hres: HRESULT = 0;
        hres = push_instr_uint(ctx, OP_pop, pop_cnt);
        if hres < 0 {
            return hres;
        }
    }
    return push_instr_addr(ctx, OP_jmp, (*iter).for_end_label);
}

unsafe extern "C" fn exit_label(ctx: *mut compile_ctx_t, jmp_label: ::core::ffi::c_uint) -> HRESULT {
    let pop_cnt: ::core::ffi::c_uint = stack_offset(ctx);

    if pop_cnt != 0 {
        let mut hres: HRESULT = 0;

        hres = push_instr_uint(ctx, OP_pop, pop_cnt);
        if hres < 0 {
            return hres;
        }
    }

    return push_instr_addr(ctx, OP_jmp, jmp_label);
}

unsafe extern "C" fn compile_exitsub_statement(ctx: *mut compile_ctx_t) -> HRESULT {
    if (*ctx).sub_end_label == 0 {
        return E_FAIL;
    }

    return exit_label(ctx, (*ctx).sub_end_label);
}

unsafe extern "C" fn compile_exitfunc_statement(ctx: *mut compile_ctx_t) -> HRESULT {
    if (*ctx).func_end_label == 0 {
        return E_FAIL;
    }

    return exit_label(ctx, (*ctx).func_end_label);
}

unsafe extern "C" fn compile_exitprop_statement(ctx: *mut compile_ctx_t) -> HRESULT {
    if (*ctx).prop_end_label == 0 {
        return E_FAIL;
    }

    return exit_label(ctx, (*ctx).prop_end_label);
}

unsafe extern "C" fn compile_onerror_statement(ctx: *mut compile_ctx_t, stat: *mut onerror_statement_t) -> HRESULT {
    return push_instr_int(ctx, OP_errmode, (*stat).resume_next as LONG);
}

unsafe extern "C" fn compile_retval_statement(ctx: *mut compile_ctx_t, stat: *mut retval_statement_t) -> HRESULT {
    let mut hres: HRESULT;

    hres = compile_expression(ctx, (*stat).expr);
    if hres < 0 {
        return hres;
    }

    hres = push_instr(ctx, OP_retval) as HRESULT;
    if hres < 0 {
        return hres;
    }

    return S_OK;
}

unsafe extern "C" fn compile_statement(
    ctx: *mut compile_ctx_t,
    stat_ctx: *mut statement_ctx_t,
    mut stat: *mut statement_t,
) -> HRESULT {
    let mut hres: HRESULT;

    if !stat_ctx.is_null() {
        (*stat_ctx).next = (*ctx).stat_ctx;
        (*ctx).stat_ctx = stat_ctx;
    }

    while !stat.is_null() {
        match (*stat).type_ as ::core::ffi::c_uint {
            STAT_ASSIGN => {
                hres = compile_assign_statement(ctx, stat as *mut assign_statement_t, (FALSE) as BOOL);
            }
            STAT_CALL => {
                hres = compile_call_statement(ctx, stat as *mut call_statement_t);
            }
            STAT_CONST => {
                hres = compile_const_statement(ctx, stat as *mut const_statement_t);
            }
            STAT_DIM => {
                hres = compile_dim_statement(ctx, stat as *mut dim_statement_t);
            }
            STAT_DOWHILE | STAT_DOUNTIL => {
                hres = compile_dowhile_statement(ctx, stat as *mut while_statement_t);
            }
            STAT_EXITDO => {
                hres = compile_exitdo_statement(ctx);
            }
            STAT_EXITFOR => {
                hres = compile_exitfor_statement(ctx);
            }
            STAT_EXITFUNC => {
                hres = compile_exitfunc_statement(ctx);
            }
            STAT_EXITPROP => {
                hres = compile_exitprop_statement(ctx);
            }
            STAT_EXITSUB => {
                hres = compile_exitsub_statement(ctx);
            }
            STAT_FOREACH => {
                hres = compile_foreach_statement(ctx, stat as *mut foreach_statement_t);
            }
            STAT_FORTO => {
                hres = compile_forto_statement(ctx, stat as *mut forto_statement_t);
            }
            STAT_FUNC => {
                hres = compile_function_statement(ctx, stat as *mut function_statement_t);
            }
            STAT_IF => {
                hres = compile_if_statement(ctx, stat as *mut if_statement_t);
            }
            STAT_ONERROR => {
                hres = compile_onerror_statement(ctx, stat as *mut onerror_statement_t);
            }
            STAT_SELECT => {
                hres = compile_select_statement(ctx, stat as *mut select_statement_t);
            }
            STAT_SET => {
                hres = compile_assign_statement(ctx, stat as *mut assign_statement_t, (TRUE) as BOOL);
            }
            STAT_STOP => {
                hres = if push_instr(ctx, OP_stop) != 0 {
                    S_OK
                } else {
                    E_OUTOFMEMORY
                };
            }
            STAT_UNTIL | STAT_WHILE | STAT_WHILELOOP => {
                hres = compile_while_statement(ctx, stat as *mut while_statement_t);
            }
            STAT_RETVAL => {
                hres = compile_retval_statement(ctx, stat as *mut retval_statement_t);
            }
            _ => {
                FIXME!("Unimplemented statement type %d\n", (*stat).type_);
                hres = E_NOTIMPL;
            }
        }

        if hres < 0 {
            return hres;
        }
        stat = (*stat).next;
    }

    if !stat_ctx.is_null() {
        assert!((*ctx).stat_ctx == stat_ctx);
        (*ctx).stat_ctx = (*stat_ctx).next;
    }

    return S_OK;
}

unsafe extern "C" fn resolve_labels(ctx: *mut compile_ctx_t, off: ::core::ffi::c_uint) {
    let mut instr: *mut instr_t = (*(*ctx).code).instrs.add(off as usize);
    while instr < (*(*ctx).code).instrs.add((*ctx).instr_cnt as usize) {
        if instr_info[(*instr).op as usize].arg1_type == ARG_ADDR
            && ((*instr).arg1.uint & LABEL_FLAG) != 0
        {
            assert!(((*instr).arg1.uint & !LABEL_FLAG) < (*ctx).labels_cnt);
            (*instr).arg1.uint = *(*ctx)
                .labels
                .add(((*instr).arg1.uint & !LABEL_FLAG) as usize);
        }
        assert!(instr_info[(*instr).op as usize].arg2_type != ARG_ADDR);
        instr = instr.add(1);
    }
    (*ctx).labels_cnt = 0;
}

unsafe extern "C" fn fill_array_desc(
    ctx: *mut compile_ctx_t,
    dim_decl: *mut dim_decl_t,
    array_desc: *mut array_desc_t,
) -> HRESULT {
    let mut dim_cnt: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint;
    let mut iter: *mut dim_list_t = ::core::ptr::null_mut::<dim_list_t>();

    iter = (*dim_decl).dims;
    while !iter.is_null() {
        dim_cnt = dim_cnt.wrapping_add(1);
        iter = (*iter).next as *mut dim_list_t;
    }

    (*array_desc).bounds = compiler_alloc(
        (*ctx).code,
        (dim_cnt as size_t).wrapping_mul(::core::mem::size_of::<SAFEARRAYBOUND>() as size_t),
    ) as *mut SAFEARRAYBOUND;
    if (*array_desc).bounds.is_null() {
        return E_OUTOFMEMORY;
    }

    (*array_desc).dim_cnt = dim_cnt;

    iter = (*dim_decl).dims;
    i = 0;
    while !iter.is_null() {
        (*(*array_desc).bounds.offset(i as isize)).cElements =
            (*iter).val.wrapping_add(1) as ULONG;
        (*(*array_desc).bounds.offset(i as isize)).lLbound = 0 as LONG;
        iter = (*iter).next as *mut dim_list_t;
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn compile_func(mut ctx: *mut compile_ctx_t, mut stat: *mut statement_t, mut func: *mut function_t) -> HRESULT {
    let mut hres: HRESULT;

    (*func).code_off = (*ctx).instr_cnt;

    (*ctx).sub_end_label = 0;
    (*ctx).func_end_label = 0;
    (*ctx).prop_end_label = 0;

    match (*func).type_ {
        FUNC_FUNCTION => {
            (*ctx).func_end_label = alloc_label(ctx);
            if (*ctx).func_end_label == 0 {
                return E_OUTOFMEMORY;
            }
        }
        FUNC_SUB => {
            (*ctx).sub_end_label = alloc_label(ctx);
            if (*ctx).sub_end_label == 0 {
                return E_OUTOFMEMORY;
            }
        }
        FUNC_PROPGET | FUNC_PROPLET | FUNC_PROPSET | FUNC_DEFGET => {
            (*ctx).prop_end_label = alloc_label(ctx);
            if (*ctx).prop_end_label == 0 {
                return E_OUTOFMEMORY;
            }
        }
        FUNC_GLOBAL => {}
        _ => {}
    }

    (*ctx).func = func;
    (*ctx).dim_decls_tail = core::ptr::null_mut::<dim_decl_t>();
    (*ctx).dim_decls = (*ctx).dim_decls_tail;
    (*ctx).const_decls = core::ptr::null_mut::<const_decl_t>();
    hres = compile_statement(ctx, core::ptr::null_mut::<statement_ctx_t>(), stat);
    (*ctx).func = core::ptr::null_mut::<function_t>();
    if hres < 0 {
        return hres;
    }

    if (*ctx).sub_end_label != 0 {
        label_set_addr(ctx, (*ctx).sub_end_label);
    }
    if (*ctx).func_end_label != 0 {
        label_set_addr(ctx, (*ctx).func_end_label);
    }
    if (*ctx).prop_end_label != 0 {
        label_set_addr(ctx, (*ctx).prop_end_label);
    }

    if push_instr(ctx, OP_ret) == 0 {
        return E_OUTOFMEMORY;
    }

    resolve_labels(ctx, (*func).code_off);

    if (*func).var_cnt != 0 {
        let mut dim_decl: *mut dim_decl_t = core::ptr::null_mut::<dim_decl_t>();
        if (*func).type_ == FUNC_GLOBAL {
            let mut new_var: *mut dynamic_var_t = core::ptr::null_mut::<dynamic_var_t>();

            (*func).var_cnt = 0;

            dim_decl = (*ctx).dim_decls;
            while !dim_decl.is_null() {
                new_var = compiler_alloc(
                    (*ctx).code,
                    core::mem::size_of::<dynamic_var_t>() as size_t,
                ) as *mut dynamic_var_t;
                if new_var.is_null() {
                    return E_OUTOFMEMORY;
                }

                (*new_var).name = compiler_alloc_string((*ctx).code, (*dim_decl).name);
                if (*new_var).name.is_null() {
                    return E_OUTOFMEMORY;
                }

                (*new_var).v.n1.n2.vt = VT_EMPTY as VARTYPE;
                (*new_var).is_const = FALSE as BOOL;

                (*new_var).next = (*ctx).global_vars;
                (*ctx).global_vars = new_var;

                dim_decl = (*dim_decl).next;
            }
        } else {
            let mut i: ::core::ffi::c_uint;

            (*func).vars = compiler_alloc(
                (*ctx).code,
                ((*func).var_cnt as size_t).wrapping_mul(core::mem::size_of::<var_desc_t>() as size_t),
            ) as *mut var_desc_t;
            if (*func).vars.is_null() {
                return E_OUTOFMEMORY;
            }

            dim_decl = (*ctx).dim_decls;
            i = 0;
            while !dim_decl.is_null() {
                (*(*func).vars.offset(i as isize)).name =
                    compiler_alloc_string((*ctx).code, (*dim_decl).name);
                if (*(*func).vars.offset(i as isize)).name.is_null() {
                    return E_OUTOFMEMORY;
                }
                dim_decl = (*dim_decl).next;
                i = i.wrapping_add(1);
            }

            assert!(i == (*func).var_cnt);
        }
    }

    if (*func).array_cnt != 0 {
        let mut array_id: ::core::ffi::c_uint = 0;
        let mut dim_decl: *mut dim_decl_t = core::ptr::null_mut::<dim_decl_t>();

        (*func).array_descs = compiler_alloc(
            (*ctx).code,
            ((*func).array_cnt as size_t).wrapping_mul(core::mem::size_of::<array_desc_t>() as size_t),
        ) as *mut array_desc_t;
        if (*func).array_descs.is_null() {
            return E_OUTOFMEMORY;
        }

        dim_decl = (*ctx).dim_decls;
        while !dim_decl.is_null() {
            if (*dim_decl).is_array != 0 {
                let fresh = array_id;
                array_id = array_id.wrapping_add(1);
                hres = fill_array_desc(ctx, dim_decl, (*func).array_descs.offset(fresh as isize));
                if hres < 0 {
                    return hres;
                }
            }
            dim_decl = (*dim_decl).next;
        }

        assert!(array_id == (*func).array_cnt);
    }

    return S_OK;
}

unsafe extern "C" fn lookup_funcs_name(mut ctx: *mut compile_ctx_t, name: *const WCHAR) -> BOOL {
    let mut iter: *mut function_t;
    iter = (*ctx).funcs;
    while !iter.is_null() {
        if wcsicmp((*iter).name, name) == 0 {
            return (TRUE) as BOOL;
        }
        iter = (*iter).next;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn create_function(
    mut ctx: *mut compile_ctx_t,
    mut decl: *mut function_decl_t,
    mut ret: *mut *mut function_t,
) -> HRESULT {
    let mut func: *mut function_t = core::ptr::null_mut::<function_t>();
    let mut hres: HRESULT = 0;
    if lookup_dim_decls(ctx, (*decl).name) != 0
        || lookup_funcs_name(ctx, (*decl).name) != 0
        || !lookup_const_decls(ctx, (*decl).name, (FALSE) as BOOL).is_null()
    {
        WINE_FIXME!("%s: redefinition\n", debugstr_w((*decl).name));
        return E_FAIL;
    }
    func = compiler_alloc((*ctx).code, core::mem::size_of::<function_t>() as usize)
        as *mut function_t;
    if func.is_null() {
        return E_OUTOFMEMORY;
    }
    (*func).name = compiler_alloc_string((*ctx).code, (*decl).name);
    if (*func).name.is_null() {
        return E_OUTOFMEMORY;
    }
    (*func).vars = core::ptr::null_mut::<var_desc_t>();
    (*func).var_cnt = 0 as ::core::ffi::c_uint;
    (*func).array_cnt = 0 as ::core::ffi::c_uint;
    (*func).code_ctx = (*ctx).code;
    (*func).type_ = (*decl).type_;
    (*func).is_public = (*decl).is_public;
    (*func).arg_cnt = 0 as ::core::ffi::c_uint;
    if !(*decl).args.is_null() {
        let mut arg: *mut arg_decl_t = core::ptr::null_mut::<arg_decl_t>();
        let mut i: ::core::ffi::c_uint = 0;
        arg = (*decl).args;
        while !arg.is_null() {
            (*func).arg_cnt = (*func).arg_cnt.wrapping_add(1);
            arg = (*arg).next as *mut arg_decl_t;
        }
        (*func).args = compiler_alloc(
            (*ctx).code,
            ((*func).arg_cnt as usize).wrapping_mul(core::mem::size_of::<arg_desc_t>() as usize),
        ) as *mut arg_desc_t;
        if (*func).args.is_null() {
            return E_OUTOFMEMORY;
        }
        i = 0 as ::core::ffi::c_uint;
        arg = (*decl).args;
        while !arg.is_null() {
            let fresh17 = &mut (*(*func).args.offset(i as isize)).name;
            *fresh17 = compiler_alloc_string((*ctx).code, (*arg).name);
            if (*(*func).args.offset(i as isize)).name.is_null() {
                return E_OUTOFMEMORY;
            }
            (*(*func).args.offset(i as isize)).by_ref = (*arg).by_ref;
            arg = (*arg).next as *mut arg_decl_t;
            i = i.wrapping_add(1);
        }
    } else {
        (*func).args = core::ptr::null_mut::<arg_desc_t>();
    }
    hres = compile_func(ctx, (*decl).body, func);
    if hres < 0 {
        return hres;
    }
    *ret = func;
    return S_OK;
}

unsafe extern "C" fn lookup_class_name(ctx: *mut compile_ctx_t, name: *const WCHAR) -> BOOL {
    let mut iter: *mut class_desc_t;
    iter = (*ctx).classes;
    while !iter.is_null() {
        if wcsicmp((*iter).name as *const WCHAR, name) == 0 {
            return (TRUE) as BOOL;
        }
        iter = (*iter).next;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn create_class_funcprop(ctx: *mut compile_ctx_t, func_decl: *mut function_decl_t, desc: *mut vbdisp_funcprop_desc_t) -> HRESULT {
    let mut invoke_type: vbdisp_invoke_type_t = VBDISP_CALLGET;
    let mut funcprop_decl: *mut function_decl_t = core::ptr::null_mut::<function_decl_t>();
    let mut hres: HRESULT = 0;

    (*desc).name = compiler_alloc_string((*ctx).code, (*func_decl).name);
    if (*desc).name.is_null() {
        return E_OUTOFMEMORY;
    }

    funcprop_decl = func_decl;
    while !funcprop_decl.is_null() {
        match (*funcprop_decl).type_ as core::ffi::c_uint {
            FUNC_FUNCTION | FUNC_SUB | FUNC_PROPGET | FUNC_DEFGET => {
                invoke_type = VBDISP_CALLGET;
            }
            FUNC_PROPLET => {
                invoke_type = VBDISP_LET;
            }
            FUNC_PROPSET => {
                invoke_type = VBDISP_SET;
            }
            _ => {
                DEFAULT_UNREACHABLE;
            }
        }

        ASSERT!(!(*desc).entries[invoke_type as usize].is_null());

        if (*funcprop_decl).is_public != 0 {
            (*desc).is_public = TRUE as BOOL;
        }

        hres = create_function(
            ctx,
            funcprop_decl,
            (&raw mut (*desc).entries as *mut *mut function_t).offset(invoke_type as core::ffi::c_uint as isize),
        );
        if hres < 0 {
            return hres;
        }

        funcprop_decl = (*funcprop_decl).next_prop_func as *mut function_decl_t;
    }

    return S_OK;
}

unsafe extern "C" fn lookup_class_funcs(class_desc: *mut class_desc_t, name: *const WCHAR) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*class_desc).func_cnt {
        if !(*(*class_desc).funcs.offset(i as isize)).name.is_null()
            && wcsicmp(
                (*(*class_desc).funcs.offset(i as isize)).name as *const WCHAR,
                name,
            ) == 0
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn compile_class(ctx: *mut compile_ctx_t, class_decl: *mut class_decl_t) -> HRESULT {
    let mut func_decl: *mut function_decl_t = core::ptr::null_mut();
    let mut func_prop_decl: *mut function_decl_t = core::ptr::null_mut();
    let mut class_desc: *mut class_desc_t = core::ptr::null_mut();
    let mut prop_decl: *mut dim_decl_t = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;
    let mut hres: HRESULT;

    static mut class_initializeW: [u16; 17] = [
    0x0063u16, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0069, 0x006E, 0x0069, 0x0074,
    0x0069, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x0000,
];
    static mut class_terminateW: [u16; 16] = [
    0x0063u16, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0074, 0x0065, 0x0072, 0x006D,
    0x0069, 0x006E, 0x0061, 0x0074, 0x0065, 0x0000,
];

    if lookup_dim_decls(ctx, (*class_decl).name) != 0
        || lookup_funcs_name(ctx, (*class_decl).name) != 0
        || !lookup_const_decls(ctx, (*class_decl).name, (FALSE) as BOOL).is_null()
        || lookup_class_name(ctx, (*class_decl).name) != 0
    {
        WARN!("%s: redefinition\n", (*class_decl).name);
        return E_FAIL;
    }

    class_desc = compiler_alloc_zero((*ctx).code, core::mem::size_of::<class_desc_t>() as size_t)
        as *mut class_desc_t;
    if class_desc.is_null() {
        return E_OUTOFMEMORY;
    }

    (*class_desc).name = compiler_alloc_string((*ctx).code, (*class_decl).name);
    if (*class_desc).name.is_null() {
        return E_OUTOFMEMORY;
    }

    (*class_desc).func_cnt = 1; /* always allocate slot for default getter */

    func_decl = (*class_decl).funcs;
    while !func_decl.is_null() {
        func_prop_decl = func_decl;
        while !func_prop_decl.is_null() {
            if (*func_prop_decl).type_ as core::ffi::c_uint == FUNC_DEFGET {
                break;
            }
            func_prop_decl = (*func_prop_decl).next_prop_func as *mut function_decl_t;
        }
        if func_prop_decl.is_null() {
            (*class_desc).func_cnt = (*class_desc).func_cnt.wrapping_add(1);
        }
        func_decl = (*func_decl).next as *mut function_decl_t;
    }

    (*class_desc).funcs = compiler_alloc(
        (*ctx).code,
        ((*class_desc).func_cnt as size_t)
            .wrapping_mul(core::mem::size_of::<vbdisp_funcprop_desc_t>() as size_t),
    ) as *mut vbdisp_funcprop_desc_t;
    if (*class_desc).funcs.is_null() {
        return E_OUTOFMEMORY;
    }
    memset(
        (*class_desc).funcs as *mut core::ffi::c_void,
        0,
        ((*class_desc).func_cnt as size_t)
            .wrapping_mul(core::mem::size_of::<vbdisp_funcprop_desc_t>() as size_t),
    );

    func_decl = (*class_decl).funcs;
    i = 1;
    while !func_decl.is_null() {
        func_prop_decl = func_decl;
        while !func_prop_decl.is_null() {
            if (*func_prop_decl).type_ as core::ffi::c_uint == FUNC_DEFGET {
                i = i.wrapping_sub(1);
                break;
            } else {
                func_prop_decl = (*func_prop_decl).next_prop_func as *mut function_decl_t;
            }
        }

        if wcsicmp(
            &raw const class_initializeW as *const wchar_t,
            (*func_decl).name as *const wchar_t,
        ) == 0
        {
            if (*func_decl).type_ as core::ffi::c_uint != FUNC_SUB {
                WARN!("class initializer is not sub\n");
                return E_FAIL;
            }
            (*class_desc).class_initialize_id = i;
        } else if wcsicmp(
            &raw const class_terminateW as *const wchar_t,
            (*func_decl).name as *const wchar_t,
        ) == 0
        {
            if (*func_decl).type_ as core::ffi::c_uint != FUNC_SUB {
                WARN!("class terminator is not sub\n");
                return E_FAIL;
            }
            (*class_desc).class_terminate_id = i;
        }

        hres = create_class_funcprop(
            ctx,
            func_decl,
            (*class_desc).funcs.offset(
                (if !func_prop_decl.is_null() {
                    0
                } else {
                    i
                }) as isize,
            ),
        );
        if hres < 0 {
            return hres;
        }

        func_decl = (*func_decl).next as *mut function_decl_t;
        i = i.wrapping_add(1);
    }

    prop_decl = (*class_decl).props;
    while !prop_decl.is_null() {
        (*class_desc).prop_cnt = (*class_desc).prop_cnt.wrapping_add(1);
        prop_decl = (*prop_decl).next as *mut dim_decl_t;
    }

    (*class_desc).props = compiler_alloc(
        (*ctx).code,
        ((*class_desc).prop_cnt as size_t)
            .wrapping_mul(core::mem::size_of::<vbdisp_prop_desc_t>() as size_t),
    ) as *mut vbdisp_prop_desc_t;
    if (*class_desc).props.is_null() {
        return E_OUTOFMEMORY;
    }

    prop_decl = (*class_decl).props;
    i = 0;
    while !prop_decl.is_null() {
        if lookup_class_funcs(class_desc, (*prop_decl).name) != 0 {
            WARN!("Property %s redefined\n", (*prop_decl).name);
            return E_FAIL;
        }

        let fresh15 = &mut (*(*class_desc).props.offset(i as isize)).name;
        *fresh15 = compiler_alloc_string((*ctx).code, (*prop_decl).name);
        if (*(*class_desc).props.offset(i as isize)).name.is_null() {
            return E_OUTOFMEMORY;
        }

        (*(*class_desc).props.offset(i as isize)).is_public = (*prop_decl).is_public;
        (*(*class_desc).props.offset(i as isize)).is_array = (*prop_decl).is_array;

        if (*prop_decl).is_array != 0 {
            (*class_desc).array_cnt = (*class_desc).array_cnt.wrapping_add(1);
        }

        prop_decl = (*prop_decl).next as *mut dim_decl_t;
        i = i.wrapping_add(1);
    }

    if (*class_desc).array_cnt != 0 {
        (*class_desc).array_descs = compiler_alloc(
            (*ctx).code,
            ((*class_desc).array_cnt as size_t)
                .wrapping_mul(core::mem::size_of::<array_desc_t>() as size_t),
        ) as *mut array_desc_t;
        if (*class_desc).array_descs.is_null() {
            return E_OUTOFMEMORY;
        }

        prop_decl = (*class_decl).props;
        i = 0;
        while !prop_decl.is_null() {
            if (*prop_decl).is_array != 0 {
                let fresh16 = i;
                i = i.wrapping_add(1);
                hres = fill_array_desc(
                    ctx,
                    prop_decl,
                    (*class_desc).array_descs.offset(fresh16 as isize),
                );
                if hres < 0 {
                    return hres;
                }
            }
            prop_decl = (*prop_decl).next as *mut dim_decl_t;
        }
    }

    (*class_desc).next = (*ctx).classes as *mut _class_desc_t;
    (*ctx).classes = class_desc;
    return S_OK;
}

unsafe extern "C" fn lookup_script_identifier(script: *mut script_ctx_t, identifier: *const WCHAR) -> BOOL {
    let mut class: *mut class_desc_t;
    let mut var: *mut dynamic_var_t;
    let mut func: *mut function_t;

    var = (*script).global_vars;
    while !var.is_null() {
        if wcsicmp((*var).name, identifier) == 0 {
            return (TRUE) as BOOL;
        }
        var = (*var).next;
    }

    func = (*script).global_funcs;
    while !func.is_null() {
        if wcsicmp((*func).name, identifier) == 0 {
            return (TRUE) as BOOL;
        }
        func = (*func).next;
    }

    class = (*script).classes;
    while !class.is_null() {
        if wcsicmp((*class).name, identifier) == 0 {
            return (TRUE) as BOOL;
        }
        class = (*class).next;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn check_script_collisions(ctx: *mut compile_ctx_t, script: *mut script_ctx_t) -> HRESULT {
    let mut class: *mut class_desc_t = core::ptr::null_mut();
    let mut var: *mut dynamic_var_t = core::ptr::null_mut();
    let mut func: *mut function_t = core::ptr::null_mut();

    var = (*ctx).global_vars;
    while !var.is_null() {
        if lookup_script_identifier(script, (*var).name) != 0 {
            FIXME!("%s: redefined\n", debugstr_w((*var).name));
            return E_FAIL;
        }
        var = (*var).next;
    }

    func = (*ctx).funcs;
    while !func.is_null() {
        if lookup_script_identifier(script, (*func).name) != 0 {
            FIXME!("%s: redefined\n", debugstr_w((*func).name));
            return E_FAIL;
        }
        func = (*func).next;
    }

    class = (*ctx).classes;
    while !class.is_null() {
        if lookup_script_identifier(script, (*class).name) != 0 {
            FIXME!("%s: redefined\n", debugstr_w((*class).name));
            return E_FAIL;
        }
        class = (*class).next;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn release_vbscode(code: *mut vbscode_t) {
    let mut i: ::core::ffi::c_uint = 0;

    list_remove(core::ptr::addr_of_mut!((*code).entry));

    while i < (*code).bstr_cnt {
        SysFreeString(*(*code).bstr_pool.offset(i as isize));
        i = i.wrapping_add(1);
    }

    if !(*code).context.is_null() {
        IDispatch_Release((*code).context);
    }
    heap_pool_free(core::ptr::addr_of_mut!((*code).heap));

    heap_free((*code).bstr_pool as *mut ::core::ffi::c_void);
    heap_free((*code).source as *mut ::core::ffi::c_void);
    heap_free((*code).instrs as *mut ::core::ffi::c_void);
    heap_free(code as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn alloc_vbscode(
    mut ctx: *mut compile_ctx_t,
    mut source: *const WCHAR,
) -> *mut vbscode_t {
    let mut ret: *mut vbscode_t = core::ptr::null_mut();

    ret = heap_alloc_zero((core::mem::size_of::<vbscode_t>() as SIZE_T) as _) as *mut vbscode_t;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).source = heap_strdupW(source as LPCWSTR) as *mut WCHAR;
    if (*ret).source.is_null() {
        heap_free(ret as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }

    (*ret).instrs = heap_alloc(
        ((32 as SIZE_T).wrapping_mul(core::mem::size_of::<instr_t>() as SIZE_T)) as _,
    ) as *mut instr_t;
    if (*ret).instrs.is_null() {
        release_vbscode(ret);
        return core::ptr::null_mut();
    }

    (*ctx).instr_cnt = 1 as ::core::ffi::c_uint;
    (*ctx).instr_size = 32 as ::core::ffi::c_uint;
    heap_pool_init(core::ptr::addr_of_mut!((*ret).heap));

    (*ret).option_explicit = (*ctx).parser.option_explicit;

    (*ret).main_code.type_ = FUNC_GLOBAL;
    (*ret).main_code.code_ctx = ret;

    list_init(core::ptr::addr_of_mut!((*ret).entry));
    return ret;
}

unsafe extern "C" fn release_compiler(ctx: *mut compile_ctx_t) {
    parser_release(core::ptr::addr_of_mut!((*ctx).parser));
    heap_free((*ctx).labels as *mut core::ffi::c_void);
    if !(*ctx).code.is_null() {
        release_vbscode((*ctx).code);
    }
}
#[no_mangle]
pub unsafe extern "C" fn compile_script(mut script: *mut script_ctx_t, mut src: *const WCHAR, mut delimiter: *const WCHAR, mut flags: DWORD, mut ret: *mut *mut vbscode_t) -> HRESULT {
    let mut new_func: *mut function_t = core::ptr::null_mut::<function_t>();
    let mut func_decl: *mut function_decl_t = core::ptr::null_mut::<function_decl_t>();
    let mut class_decl: *mut class_decl_t = core::ptr::null_mut::<class_decl_t>();
    let mut ctx: compile_ctx_t = core::mem::zeroed::<compile_ctx_t>();
    let mut code: *mut vbscode_t = core::ptr::null_mut::<vbscode_t>();
    let mut hres: HRESULT = 0;

    if src.is_null() {
        src = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    hres = parse_script(core::ptr::addr_of_mut!(ctx.parser), src, delimiter, flags);
    if hres < 0 {
        return compile_error(script, hres);
    }

    ctx.code = alloc_vbscode(core::ptr::addr_of_mut!(ctx), src);
    code = ctx.code;
    if ctx.code.is_null() {
        return compile_error(script, E_OUTOFMEMORY);
    }

    ctx.funcs = core::ptr::null_mut::<function_t>();
    ctx.func_decls = core::ptr::null_mut::<function_decl_t>();
    ctx.global_vars = core::ptr::null_mut::<dynamic_var_t>();
    ctx.classes = core::ptr::null_mut::<class_desc_t>();
    ctx.labels = core::ptr::null_mut::<core::ffi::c_uint>();
    ctx.global_consts = core::ptr::null_mut::<const_decl_t>();
    ctx.stat_ctx = core::ptr::null_mut::<statement_ctx_t>();
    ctx.labels_size = 0;
    ctx.labels_cnt = ctx.labels_size;

    hres = compile_func(
        core::ptr::addr_of_mut!(ctx),
        ctx.parser.stats,
        core::ptr::addr_of_mut!((*ctx.code).main_code),
    );
    if hres < 0 {
        release_compiler(core::ptr::addr_of_mut!(ctx));
        return compile_error(script, hres);
    }

    ctx.global_consts = ctx.const_decls;

    func_decl = ctx.func_decls;
    while !func_decl.is_null() {
        hres = create_function(core::ptr::addr_of_mut!(ctx), func_decl, core::ptr::addr_of_mut!(new_func));
        if hres < 0 {
            release_compiler(core::ptr::addr_of_mut!(ctx));
            return compile_error(script, hres);
        }

        (*new_func).next = ctx.funcs;
        ctx.funcs = new_func;
        func_decl = (*func_decl).next as *mut function_decl_t;
    }

    class_decl = ctx.parser.class_decls;
    while !class_decl.is_null() {
        hres = compile_class(core::ptr::addr_of_mut!(ctx), class_decl);
        if hres < 0 {
            release_compiler(core::ptr::addr_of_mut!(ctx));
            return compile_error(script, hres);
        }
        class_decl = (*class_decl).next as *mut class_decl_t;
    }

    hres = check_script_collisions(core::ptr::addr_of_mut!(ctx), script);
    if hres < 0 {
        release_compiler(core::ptr::addr_of_mut!(ctx));
        return compile_error(script, hres);
    }

    if !ctx.global_vars.is_null() {
        let mut var: *mut dynamic_var_t = core::ptr::null_mut::<dynamic_var_t>();
        var = ctx.global_vars;
        while !(*var).next.is_null() {
            var = (*var).next as *mut dynamic_var_t;
        }

        (*var).next = (*script).global_vars;
        (*script).global_vars = ctx.global_vars;
    }

    if !ctx.funcs.is_null() {
        new_func = ctx.funcs;
        while !(*new_func).next.is_null() {
            new_func = (*new_func).next;
        }

        (*new_func).next = (*script).global_funcs;
        (*script).global_funcs = ctx.funcs;
    }

    if !ctx.classes.is_null() {
        let mut class: *mut class_desc_t = ctx.classes;
        while 1 != 0 {
            (*class).ctx = script;
            if (*class).next.is_null() {
                break;
            }
            class = (*class).next as *mut class_desc_t;
        }

        (*class).next = (*script).classes;
        (*script).classes = ctx.classes;
    }

    if ((TRACE_ON!(__wine_dbch_vbscript_disas)) != 0) {
        dump_code(core::ptr::addr_of_mut!(ctx));
    }

    ctx.code = core::ptr::null_mut::<vbscode_t>();
    release_compiler(core::ptr::addr_of_mut!(ctx));

    list_add_tail(core::ptr::addr_of_mut!((*script).code_list), core::ptr::addr_of_mut!((*code).entry));
    *ret = code;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn compile_procedure(script: *mut script_ctx_t, src: *const WCHAR, delimiter: *const WCHAR, flags: DWORD, ret: *mut *mut class_desc_t) -> HRESULT {
    let mut desc: *mut class_desc_t = core::ptr::null_mut();
    let mut code: *mut vbscode_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = compile_script(script, src, delimiter, flags, core::ptr::addr_of_mut!(code));
    if hres < 0 {
        return hres;
    }

    desc = compiler_alloc_zero(code, core::mem::size_of::<class_desc_t>() as usize) as *mut class_desc_t;
    if desc.is_null() {
        return E_OUTOFMEMORY;
    }
    (*desc).funcs = compiler_alloc_zero(code, core::mem::size_of::<vbdisp_funcprop_desc_t>() as usize) as *mut vbdisp_funcprop_desc_t;
    if (*desc).funcs.is_null() {
        return E_OUTOFMEMORY;
    }

    (*desc).ctx = script;
    (*desc).func_cnt = 1;
    (*(*desc).funcs).entries[VBDISP_CALLGET as usize] = core::ptr::addr_of_mut!((*code).main_code);

    (*desc).next = (*script).procs;
    (*script).procs = desc;

    *ret = desc;
    return S_OK;
}
