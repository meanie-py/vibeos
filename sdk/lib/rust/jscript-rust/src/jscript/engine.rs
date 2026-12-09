// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::create_array;
use crate::jscript::compile::get_location_line;
use crate::jscript::compile::release_bytecode;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_054A6CBBAB17: [u16; 8] = [0x0075u16, 0x006E, 0x006B, 0x006E, 0x006F, 0x0077, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_193CE087A66F: [u16; 5] = [0x0065u16, 0x0076, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_26DA3317A710: [u16; 8] = [0x006Du16, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_3241CBAC990D: [u16; 9] = [0x0066u16, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_5E5EAD504B3B: [u16; 10] = [0x0070u16, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6CAF09C29887: [u16; 7] = [0x006Fu16, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_8DBCCC6AC7CC: [u16; 12] = [
    0x0064u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_A88A50CB5DF7: [u16; 8] = [0x0062u16, 0x006F, 0x006F, 0x006C, 0x0065, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_D7F7B1C3D883: [u16; 10] = [0x0075u16, 0x006E, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F1BB1BF3F07D: [u16; 7] = [0x0073u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_FBFC33346A1E: [u16; 10] = [0x0061u16, 0x0072, 0x0067, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_FFEB1A284CBA: [u16; 7] = [0x006Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut stack_size: size_t = 0x40000 as size_t;

static mut scope_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_NONE,
        call: None,
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
        destructor: Some(scope_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: Some(
            scope_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: None,
        prop_get: Some(
            scope_prop_get
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        prop_put: Some(
            scope_prop_put
                as unsafe extern "C" fn(*mut jsdisp_t, ::core::ffi::c_uint, jsval_t) -> HRESULT,
        ),
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: Some(
            scope_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut op_funcs: [op_func_t; 82] = unsafe {
    [
        Some(interp_add as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_and as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_array as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_assign as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_assign_call as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_bool as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_bneg as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_call as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_call_eval as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_call_member as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_carray as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_carray_set as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_case as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_cnd_nz as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_cnd_z as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_delete as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_delete_ident as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_div as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_double as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_end_finally as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_enter_catch as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_eq as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_eq2 as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_forin as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_func as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_gt as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_gteq as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_ident as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_identid as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_in as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_instanceof as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_int as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_jmp as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_jmp_z as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_local as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_local_ref as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_lshift as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_lt as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_lteq as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_member as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_memberid as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_minus as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_mod as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_mul as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_neg as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_neq as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_neq2 as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_new as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_new_obj as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_null as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_obj_prop as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_or as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_pop as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_pop_except as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_pop_scope as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_postinc as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_preinc as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_push_acc as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_push_except as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_push_block_scope as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_push_with_scope as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_regexp as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_rshift as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_rshift2 as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_str as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_this as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_throw as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_throw_ref as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_throw_type as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_tonum as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_typeof as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_typeofid as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_typeofident as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_refval as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_ret as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_set_member as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_setret as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_sub as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_to_string as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_undefined as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_void as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
        Some(interp_xor as unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT),
    ]
};

static mut op_move: [::core::ffi::c_uint; 82] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1 as ::core::ffi::c_int as ::core::ffi::c_uint,
];


pub const EXPRVAL_JSVAL: u32 = 0;
pub const EXPRVAL_IDREF: u32 = 1;
pub const EXPRVAL_STACK_REF: u32 = 2;
pub const EXPRVAL_INVALID: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _exprval_idref_t {
    pub disp: *mut IDispatch,
    pub id: DISPID,
}

#[repr(C)]
pub union _exprval_u {
    pub val: jsval_t,
    pub idref: _exprval_idref_t,
    pub off: u32,
    pub hres: HRESULT,
}

#[repr(C)]
pub struct exprval_t {
    pub type_: u32,
    pub u: _exprval_u,
}

pub type op_func_t = Option<unsafe extern "C" fn(*mut script_ctx_t) -> HRESULT>;
unsafe extern "C" fn stack_push(ctx: *mut script_ctx_t, v: jsval_t) -> HRESULT {
    if (*ctx).stack_top as size_t == stack_size {
        return JS_E_STACK_OVERFLOW;
    }

    let fresh = (*ctx).stack_top;
    (*ctx).stack_top = (*ctx).stack_top.wrapping_add(1);
    *(*ctx).stack.add(fresh as usize) = v;
    return S_OK;
}
unsafe extern "C" fn stack_push_string(ctx: *mut script_ctx_t, str: *const WCHAR) -> HRESULT {
    let mut v: *mut jsstr_t;

    v = jsstr_alloc(str);
    if v.is_null() {
        return E_OUTOFMEMORY;
    }

    return stack_push(ctx, jsval_string(v));
}
unsafe extern "C" fn stack_top(ctx: *mut script_ctx_t) -> jsval_t {
    assert!((*ctx).stack_top > (*(*ctx).call_ctx).stack_base);
    return *(*ctx).stack.offset((*ctx).stack_top.wrapping_sub(1) as isize);
}
unsafe extern "C" fn stack_top_ref(ctx: *mut script_ctx_t, n: ::core::ffi::c_uint) -> *mut jsval_t {
    assert!((*ctx).stack_top > (*(*ctx).call_ctx).stack_base.wrapping_add(n));
    return (*ctx).stack.offset((*ctx).stack_top as isize - 1 as isize - n as isize);
}
unsafe extern "C" fn stack_topn(ctx: *mut script_ctx_t, n: ::core::ffi::c_uint) -> jsval_t {
    return *stack_top_ref(ctx, n);
}
unsafe extern "C" fn stack_args(ctx: *mut script_ctx_t, n: ::core::ffi::c_uint) -> *mut jsval_t {
    if n == 0 {
        return core::ptr::null_mut();
    }
    assert!(
        (*ctx).stack_top
            > (*(*ctx).call_ctx)
                .stack_base
                .wrapping_add(n)
                .wrapping_sub(1),
    );
    (*ctx).stack.offset((*ctx).stack_top as isize - n as isize)
}
unsafe extern "C" fn stack_pop(ctx: *mut script_ctx_t) -> jsval_t {
    assert!((*ctx).stack_top > (*(*ctx).call_ctx).stack_base);
    (*ctx).stack_top = (*ctx).stack_top.wrapping_sub(1);
    *(*ctx).stack.offset((*ctx).stack_top as isize)
}
unsafe extern "C" fn stack_popn(ctx: *mut script_ctx_t, mut n: ::core::ffi::c_uint) {
    while n != 0 {
        n = n.wrapping_sub(1);
        jsval_release(stack_pop(ctx));
    }
}
unsafe extern "C" fn stack_pop_number(ctx: *mut script_ctx_t, r: *mut f64) -> HRESULT {
    let v: jsval_t = stack_pop(ctx);
    let hres: HRESULT = to_number(ctx, v, r);
    jsval_release(v);
    hres
}
unsafe extern "C" fn stack_pop_object(ctx: *mut script_ctx_t, r: *mut *mut IDispatch) -> HRESULT {
    let v: jsval_t = stack_pop(ctx);
    if is_object_instance(v) != 0 {
        *r = get_object(v);
        return S_OK;
    }
    let hres: HRESULT = to_object(ctx, v, r);
    jsval_release(v);
    return hres;
}
unsafe extern "C" fn stack_pop_int(ctx: *mut script_ctx_t, r: *mut INT) -> HRESULT {
    to_int32(ctx, stack_pop(ctx), r)
}
unsafe extern "C" fn stack_pop_uint(ctx: *mut script_ctx_t, r: *mut UINT32) -> HRESULT {
    return to_uint32(ctx, stack_pop(ctx), r);
}
unsafe extern "C" fn local_off(frame: *mut call_frame_t, ref_: ::core::ffi::c_int) -> ::core::ffi::c_uint {
    if ref_ < 0 {
        (*frame)
            .arguments_off
            .wrapping_sub(ref_ as ::core::ffi::c_uint)
            .wrapping_sub(1 as ::core::ffi::c_uint)
    } else {
        (*frame)
            .variables_off
            .wrapping_add(ref_ as ::core::ffi::c_uint)
    }
}
unsafe extern "C" fn local_name(frame: *mut call_frame_t, ref_: ::core::ffi::c_int) -> BSTR {
    if ref_ < 0 {
        *(*(*frame).function).params.offset((-ref_ - 1) as isize)
    } else {
        (*(*(*frame).function).variables.offset(ref_ as isize)).name
    }
}
unsafe extern "C" fn get_detached_var_ref(scope: *mut scope_chain_t, name: *const WCHAR) -> *mut jsval_t {
    let detached_vars: *mut vars_buffer = (*scope).detached_vars;
    let mut ref_: *mut local_ref_t = core::ptr::null_mut::<local_ref_t>();
    if detached_vars.is_null() {
        return core::ptr::null_mut::<jsval_t>();
    }
    ref_ = lookup_local((*detached_vars).func_code, name, (*scope).scope_index);
    return if !ref_.is_null() && (*ref_).ref_ < 0 {
        (core::ptr::addr_of_mut!((*detached_vars).var) as *mut jsval_t)
            .offset((-(*ref_).ref_ - 1) as isize)
    } else {
        core::ptr::null_mut::<jsval_t>()
    };
}
unsafe extern "C" fn get_detached_var_dispid(scope: *mut scope_chain_t, name: *const WCHAR, id: *mut DISPID) -> HRESULT {
    let var_ref: *mut jsval_t = get_detached_var_ref(scope, name);
    if !var_ref.is_null() {
        jsdisp_get_idx_id(
            &raw mut (*scope).dispex,
            var_ref.offset_from(&raw mut (*(*scope).detached_vars).var as *mut jsval_t) as DWORD,
            id,
        )
    } else {
        DISP_E_UNKNOWNNAME
    }
}
unsafe extern "C" fn stack_push_exprval(ctx: *mut script_ctx_t, val: *mut exprval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let ty = (*val).type_ as u32;
    if ty == EXPRVAL_JSVAL {
        hres = stack_push(ctx, jsval_null());
        if hres >= 0 {
            hres = stack_push(ctx, (*val).u.val);
        }
        return hres;
    }
    if ty == EXPRVAL_IDREF {
        hres = stack_push(ctx, jsval_disp((*val).u.idref.disp));
        if hres >= 0 {
            hres = stack_push(ctx, jsval_number((*val).u.idref.id as f64));
        } else {
            IDispatch_Release((*val).u.idref.disp);
        }
        return hres;
    }
    if ty == EXPRVAL_STACK_REF {
        hres = stack_push(ctx, jsval_number((*val).u.off as f64));
        if hres >= 0 {
            hres = stack_push(ctx, jsval_undefined());
        }
        return hres;
    }
    if ty == EXPRVAL_INVALID {
        hres = stack_push(ctx, jsval_undefined());
        if hres >= 0 {
            hres = stack_push(ctx, jsval_number((*val).u.hres as f64));
        }
        return hres;
    }

    assert!(false);
    return E_FAIL;
}
unsafe extern "C" fn stack_topn_exprval(ctx: *mut script_ctx_t, n: ::core::ffi::c_uint, r: *mut exprval_t) -> BOOL {
    let mut v: jsval_t = stack_topn(ctx, n.wrapping_add(1));

    match jsval_type(v) as ::core::ffi::c_uint {
        JSV_NUMBER => {
            let mut frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
            let mut scope: *mut scope_chain_t = core::ptr::null_mut::<scope_chain_t>();
            let mut off: ::core::ffi::c_uint = get_number(v) as ::core::ffi::c_uint;

            if (*(*frame).base_scope).frame.is_null() && off >= (*frame).arguments_off {
                let mut jsobj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
                let mut id: DISPID = 0;
                let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();
                let mut hres: HRESULT = E_FAIL;

                assert!(off < (*frame).variables_off.wrapping_add((*(*frame).function).var_cnt));
                if off >= (*frame).variables_off {
                    name = (*(*(*frame).function)
                        .variables
                        .offset(off.wrapping_sub((*frame).variables_off) as isize))
                    .name;
                    scope = (*frame).scope;
                } else {
                    name = *(*(*frame).function)
                        .params
                        .offset(off.wrapping_sub((*frame).arguments_off) as isize);
                    scope = (*frame).base_scope;
                }

                while 1 != 0 {
                    hres = get_detached_var_dispid(scope, name as *const WCHAR, &raw mut id);
                    if hres != DISP_E_UNKNOWNNAME {
                        if hres < 0 {
                            (*r).type_ = EXPRVAL_INVALID;
                            (*r).u.hres = hres;
                            return (FALSE) as BOOL;
                        }
                        jsobj = &raw mut (*scope).dispex;
                        break;
                    }
                    jsobj = to_jsdisp((*scope).obj);
                    if !jsobj.is_null() && {
                        hres = jsdisp_get_id(
                            jsobj,
                            name as *const WCHAR,
                            0,
                            &raw mut id,
                        );
                        hres >= 0
                    } {
                        break;
                    }
                    if scope == (*frame).base_scope {
                        (*r).type_ = EXPRVAL_INVALID;
                        (*r).u.hres = hres;
                        return (FALSE) as BOOL;
                    }
                    scope = (*scope).next as *mut scope_chain_t;
                }

                *stack_top_ref(ctx, n.wrapping_add(1)) =
                    jsval_obj(jsdisp_addref(jsobj));
                *stack_top_ref(ctx, n) = jsval_number(id as ::core::ffi::c_double);
                (*r).type_ = EXPRVAL_IDREF;
                (*r).u.idref.disp = to_disp(jsobj);
                (*r).u.idref.id = id;
                return (TRUE) as BOOL;
            }

            (*r).type_ = EXPRVAL_STACK_REF;
            (*r).u.off = off;
            return (TRUE) as BOOL;
        }
        JSV_OBJECT => {
            (*r).type_ = EXPRVAL_IDREF;
            (*r).u.idref.disp = get_object(v);
            assert!(is_number(stack_topn(ctx, n)) != 0);
            (*r).u.idref.id = get_number(stack_topn(ctx, n)) as DISPID;
            return (TRUE) as BOOL;
        }
        JSV_UNDEFINED => {
            (*r).type_ = EXPRVAL_INVALID;
            assert!(is_number(stack_topn(ctx, n)) != 0);
            (*r).u.hres = get_number(stack_topn(ctx, n)) as HRESULT;
            return (FALSE) as BOOL;
        }
        JSV_NULL => {
            (*r).type_ = EXPRVAL_JSVAL;
            (*r).u.val = stack_topn(ctx, n);
            return (TRUE) as BOOL;
        }
        _ => {
            assert!(0 != 0);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn stack_pop_exprval(ctx: *mut script_ctx_t, r: *mut exprval_t) -> BOOL {
    let ret: BOOL = stack_topn_exprval(ctx, 0 as ::core::ffi::c_uint, r);
    (*ctx).stack_top = (*ctx).stack_top.wrapping_sub(2 as ::core::ffi::c_uint);
    ret
}
unsafe extern "C" fn exprval_propput(ctx: *mut script_ctx_t, ref_: *mut exprval_t, v: jsval_t) -> HRESULT {
    match (*ref_).type_ {
        EXPRVAL_STACK_REF => {
            let r: *mut jsval_t = (*ctx).stack.offset((*ref_).u.off as isize);
            jsval_release(*r);
            return jsval_copy(v, r);
        }
        EXPRVAL_IDREF => {
            return disp_propput(ctx, (*ref_).u.idref.disp, (*ref_).u.idref.id, v);
        }
        EXPRVAL_JSVAL => {
            WARN!(b"ignoring an attempt to set value reference\n\0".as_ptr() as PCHAR);
            return S_OK;
        }
        _ => {
            assert!(false);
            return E_FAIL;
        }
    }
}
unsafe extern "C" fn exprval_propget(ctx: *mut script_ctx_t, ref_: *mut exprval_t, r: *mut jsval_t) -> HRESULT {
    match (*ref_).type_ as ::core::ffi::c_uint {
        EXPRVAL_STACK_REF => return jsval_copy(*(*ctx).stack.offset((*ref_).u.off as isize), r),
        EXPRVAL_IDREF => return disp_propget(ctx, (*ref_).u.idref.disp, (*ref_).u.idref.id, r),
        EXPRVAL_JSVAL => return jsval_copy((*ref_).u.val, r),
        _ => {
            assert!(false);
            return E_FAIL;
        }
    }
}
unsafe extern "C" fn exprval_call(ctx: *mut script_ctx_t, ref_: *mut exprval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = ::core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT = 0;
    let mut v: jsval_t = core::mem::zeroed();

    match (*ref_).type_ as ::core::ffi::c_uint {
        EXPRVAL_STACK_REF => {
            v = *(*ctx).stack.offset((*ref_).u.off as isize);

            if is_object_instance(v) == 0 {
                WINE_FIXME!("invoke %s\n", debugstr_jsval(v));
                return E_FAIL;
            }

            return disp_call_value(ctx, get_object(v), jsval_undefined(), flags, argc, argv, r);
        }
        EXPRVAL_IDREF => {
            jsdisp = to_jsdisp((*ref_).u.idref.disp);
            if !jsdisp.is_null() && (*(*jsdisp).builtin_info).class as ::core::ffi::c_uint == JSCLASS_NONE as ::core::ffi::c_uint {
                hres = disp_propget(ctx, (*ref_).u.idref.disp, (*ref_).u.idref.id, core::ptr::addr_of_mut!(v));
                if hres < 0 {
                    return hres;
                }
                if is_object_instance(v) == 0 {
                    WINE_FIXME!("invoke %s\n", debugstr_jsval(v));
                    hres = E_FAIL;
                } else {
                    hres = disp_call_value(ctx, get_object(v), jsval_undefined(), flags, argc, argv, r);
                }
                jsval_release(v);
                return hres;
            }
            return disp_call(ctx, (*ref_).u.idref.disp, (*ref_).u.idref.id, flags, argc, argv, r);
        }
        EXPRVAL_JSVAL => {
            let mut obj: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();

            hres = to_object(ctx, (*ref_).u.val, core::ptr::addr_of_mut!(obj));
            if hres >= 0 {
                hres = disp_call_value(ctx, obj, jsval_undefined(), flags, argc, argv, r);
                IDispatch_Release(obj);
            }
            return hres;
        }
        _ => {
            assert!(false);
            return E_FAIL;
        }
    }
}
unsafe extern "C" fn exprval_to_value(ctx: *mut script_ctx_t, ref_: *mut exprval_t, r: *mut jsval_t) -> HRESULT {
    let hres: HRESULT;
    if (*ref_).type_ as ::core::ffi::c_uint == EXPRVAL_JSVAL as ::core::ffi::c_uint {
        *r = (*ref_).u.val;
        return S_OK;
    }
    hres = exprval_propget(ctx, ref_, r);
    if (*ref_).type_ as ::core::ffi::c_uint == EXPRVAL_IDREF as ::core::ffi::c_uint {
        IDispatch_Release((*ref_).u.idref.disp);
    }
    return hres;
}
unsafe extern "C" fn exprval_release(val: *mut exprval_t) {
    match (*val).type_ {
        EXPRVAL_JSVAL => {
            jsval_release((*val).u.val);
            return;
        }
        EXPRVAL_IDREF => {
            if !(*val).u.idref.disp.is_null() {
                IDispatch_Release((*val).u.idref.disp);
            }
            return;
        }
        EXPRVAL_STACK_REF | EXPRVAL_INVALID => return,
        _ => {}
    }
}
unsafe extern "C" fn exprval_set_exception(val: *mut exprval_t, hres: HRESULT) {
    (*val).type_ = EXPRVAL_INVALID;
    (*val).u.hres = hres;
}
unsafe extern "C" fn exprval_set_disp_ref(ref_0: *mut exprval_t, obj: *mut IDispatch, id: DISPID) {
    (*ref_0).type_ = EXPRVAL_IDREF;
    (*ref_0).u.idref.disp = obj;
    IDispatch_AddRef(obj);
    if false {
        (*ref_0).u.idref.disp = obj;
        IDispatch_AddRef((*ref_0).u.idref.disp);
    }
    (*ref_0).u.idref.id = id;
}
unsafe extern "C" fn steal_ret(frame: *mut call_frame_t) -> jsval_t {
    let r: jsval_t = (*frame).ret;
    (*frame).ret = jsval_undefined();
    r
}
unsafe extern "C" fn clear_acc(ctx: *mut script_ctx_t) {
    jsval_release((*ctx).acc);
    (*ctx).acc = jsval_undefined();
}
unsafe extern "C" fn scope_from_dispex(dispex: *mut jsdisp_t) -> *mut scope_chain_t {
    (dispex as *mut u8).sub(core::mem::offset_of!(scope_chain_t, dispex)) as *mut scope_chain_t
}
unsafe extern "C" fn scope_destructor(dispex: *mut jsdisp_t) {
    let scope: *mut scope_chain_t = scope_from_dispex(dispex);

    if !(*scope).detached_vars.is_null() {
        let vars: *mut vars_buffer = (*scope).detached_vars;
        let cnt: ::core::ffi::c_uint = (*vars).argc;
        let mut i: ::core::ffi::c_uint = 0;

        release_bytecode((*(*vars).func_code).bytecode);
        while i < cnt {
            jsval_release(*(core::ptr::addr_of_mut!((*vars).var) as *mut jsval_t).add(i as usize));
            i = i.wrapping_add(1);
        }
        free(vars as *mut ::core::ffi::c_void);
    }

    if !(*scope).next.is_null() {
        scope_release((*scope).next as *mut scope_chain_t);
    }

    if !(*scope).obj.is_null() {
        IDispatch_Release((*scope).obj);
    }
}
unsafe extern "C" fn scope_lookup_prop(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: u32, desc: *mut property_info) -> HRESULT {
    let scope: *mut scope_chain_t = scope_from_dispex(jsdisp);

    return jsdisp_index_lookup(core::ptr::addr_of_mut!((*scope).dispex), name, (*(*scope).detached_vars).argc, desc);
}
unsafe extern "C" fn scope_prop_get(dispex: *mut jsdisp_t, idx: u32, r: *mut jsval_t) -> HRESULT {
    let scope: *mut scope_chain_t = scope_from_dispex(dispex);

    return jsval_copy(
        *(*(*scope).detached_vars).var.as_ptr().add(idx as usize),
        r,
    );
}
unsafe extern "C" fn scope_prop_put(dispex: *mut jsdisp_t, idx: u32, val: jsval_t) -> HRESULT {
    let scope: *mut scope_chain_t = scope_from_dispex(dispex);
    let mut copy: jsval_t = core::mem::zeroed();
    let ref_: *mut jsval_t;
    let mut hres: HRESULT;

    hres = jsval_copy(val, &mut copy);
    if hres < 0 {
        return hres;
    }

    ref_ = (core::ptr::addr_of_mut!((*(*scope).detached_vars).var) as *mut jsval_t).add(idx as usize);
    jsval_release(*ref_);
    *ref_ = copy;
    return S_OK;
}
unsafe extern "C" fn scope_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    let mut scope: *mut scope_chain_t = scope_from_dispex(dispex);
    let mut jsobj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT;

    if !(*scope).detached_vars.is_null() {
        let vars: *mut vars_buffer = (*scope).detached_vars;
        let mut i: ::core::ffi::c_uint;
        let cnt: ::core::ffi::c_uint = (*vars).argc;

        i = 0;
        while i < cnt {
            hres = gc_process_linked_val(
                gc_ctx,
                op,
                dispex,
                (&raw mut (*vars).var as *mut jsval_t).offset(i as isize) as *mut jsval_t,
            );
            if hres < 0 {
                return hres;
            }
            i = i.wrapping_add(1);
        }
    }

    if !(*scope).next.is_null() {
        hres = gc_process_linked_obj(
            gc_ctx,
            op,
            dispex,
            &raw mut (*(*scope).next).dispex,
            &raw mut (*scope).next as *mut *mut ::core::ffi::c_void,
        );
        if hres < 0 {
            return hres;
        }
    }

    if op as ::core::ffi::c_uint == GC_TRAVERSE_UNLINK as ::core::ffi::c_uint {
        let obj: *mut IDispatch = (*scope).obj;
        if !obj.is_null() {
            (*scope).obj = core::ptr::null_mut::<IDispatch>();
            IDispatch_Release(obj);
        }
        return S_OK;
    }

    return if !(*scope).obj.is_null() && {
        jsobj = to_jsdisp((*scope).obj);
        !jsobj.is_null()
    } {
        gc_process_linked_obj(
            gc_ctx,
            op,
            dispex,
            jsobj,
            &raw mut (*scope).obj as *mut *mut ::core::ffi::c_void,
        )
    } else {
        S_OK
    };
}
unsafe extern "C" fn scope_push(ctx: *mut script_ctx_t, scope: *mut scope_chain_t, obj: *mut IDispatch, ret: *mut *mut scope_chain_t) -> HRESULT {
    let mut new_scope: *mut scope_chain_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    new_scope = calloc((1 as size_t) as _, (core::mem::size_of::<scope_chain_t>() as size_t) as _) as *mut scope_chain_t;
    if new_scope.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    hres = init_dispex(core::ptr::addr_of_mut!((*new_scope).dispex), ctx, core::ptr::addr_of!(scope_info), core::ptr::null_mut());
    if hres < (0 as HRESULT) {
        free(new_scope as *mut core::ffi::c_void);
        return hres;
    }

    if !obj.is_null() {
        IDispatch_AddRef(obj);
    }
    (*new_scope).obj = obj;
    (*new_scope).frame = core::ptr::null_mut();
    (*new_scope).next = if !scope.is_null() {
        scope_addref(scope)
    } else {
        core::ptr::null_mut()
    };
    (*new_scope).scope_index = 0 as core::ffi::c_uint;

    *ret = new_scope;
    return S_OK as HRESULT;
}
unsafe extern "C" fn scope_pop(scope: *mut *mut scope_chain_t) {
    let tmp: *mut scope_chain_t;

    tmp = *scope;
    *scope = (*tmp).next;
    scope_release(tmp);
}
unsafe extern "C" fn disp_get_id(
    ctx: *mut script_ctx_t,
    disp: *mut IDispatch,
    name: *const WCHAR,
    name_bstr: BSTR,
    flags: DWORD,
    id: *mut DISPID,
) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut::<IDispatchEx>();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut bstr: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    jsdisp = to_jsdisp(disp);
    if !jsdisp.is_null() {
        return jsdisp_get_id(jsdisp, name, flags, id);
    }

    if !name_bstr.is_null() {
        bstr = name_bstr;
    } else {
        bstr = SysAllocString(name as *const OLECHAR);
        if bstr.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    *id = 0;
    hres = IDispatch_QueryInterface(
        disp,
        &raw const IID_IDispatchEx,
        &raw mut dispex as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IDispatchEx_GetDispID(
            dispex,
            bstr,
            make_grfdex(ctx, flags | fdexNameCaseSensitive as DWORD),
            id,
        );
        IDispatchEx_Release(dispex);
    } else {
        WINE_TRACE!("using IDispatch\n");
        hres = IDispatch_GetIDsOfNames(
            disp,
            &raw const IID_NULL,
            &raw mut bstr,
            1,
            0,
            id,
        );
    }

    if name_bstr != bstr {
        SysFreeString(bstr);
    }
    return hres;
}
unsafe extern "C" fn disp_cmp(disp1: *mut IDispatch, disp2: *mut IDispatch, ret: *mut BOOL) -> HRESULT {
    let mut identity: *mut IObjectIdentity = core::ptr::null_mut();
    let mut unk1: *mut IUnknown = core::ptr::null_mut();
    let mut unk2: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    if disp1 == disp2 {
        *ret = (TRUE as i32);
        return S_OK;
    }

    if disp1.is_null() || disp2.is_null() {
        *ret = (FALSE as i32);
        return S_OK;
    }

    unk1 = get_host_dispatch(disp1) as *mut IUnknown;
    if unk1.is_null() {
        hres = IDispatch_QueryInterface(
            disp1,
            &raw const IID_IUnknown,
            &raw mut unk1 as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            return hres;
        }
    }

    unk2 = get_host_dispatch(disp2) as *mut IUnknown;
    if unk2.is_null() {
        hres = IDispatch_QueryInterface(
            disp2,
            &raw const IID_IUnknown,
            &raw mut unk2 as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            IUnknown_Release(unk1);
            return hres;
        }
    }

    if unk1 == unk2 {
        *ret = (TRUE as i32);
    } else {
        hres = IUnknown_QueryInterface(
            unk1,
            &raw const IID_IObjectIdentity,
            &raw mut identity as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IObjectIdentity_IsEqualObject(identity, unk2);
            IObjectIdentity_Release(identity);
            *ret = (hres == S_OK) as BOOL;
        } else {
            *ret = (FALSE as i32);
        }
    }

    IUnknown_Release(unk1);
    IUnknown_Release(unk2);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn jsval_strict_equal(lval: jsval_t, rval: jsval_t, ret: *mut BOOL) -> HRESULT {
    let type_0: jsval_type_t = jsval_type(lval);

    if type_0 != jsval_type(rval) {
        *ret = (FALSE as i32);
        return S_OK;
    }

    if type_0 == JSV_UNDEFINED || type_0 == JSV_NULL {
        *ret = (TRUE as i32);
    } else if type_0 == JSV_OBJECT {
        return disp_cmp(get_object(lval), get_object(rval), ret);
    } else if type_0 == JSV_STRING {
        *ret = jsstr_eq(get_string(lval), get_string(rval));
    } else if type_0 == JSV_NUMBER {
        *ret = (get_number(lval) == get_number(rval)) as BOOL;
    } else if type_0 == JSV_BOOL {
        *ret = ((get_bool(lval) == 0) == (get_bool(rval) == 0)) as BOOL;
    } else if type_0 == JSV_VARIANT {
        WARN!(b"VARIANT type, returning false\n\0".as_ptr() as PCHAR);
        *ret = (FALSE as i32);
        return S_OK;
    }

    S_OK
}
unsafe extern "C" fn alloc_detached_vars(
    ctx: *mut script_ctx_t,
    frame: *mut call_frame_t,
    scope: *mut scope_chain_t,
) -> HRESULT {
    let func: *mut function_code_t = (*frame).function;
    let mut i: core::ffi::c_uint;
    let argc: core::ffi::c_uint;

    argc = if scope == (*frame).base_scope {
        max!((*frame).argc, (*func).param_cnt)
    } else {
        0
    };
    if argc == 0 {
        return S_OK;
    }

    (*scope).detached_vars = malloc(
        (core::mem::offset_of!(vars_buffer, var) + (argc as usize) * core::mem::size_of::<jsval_t>()) as usize,
    ) as *mut vars_buffer;
    if (*scope).detached_vars.is_null() {
        return E_OUTOFMEMORY;
    }
    (*(*scope).detached_vars).argc = argc;
    (*(*scope).detached_vars).func_code = func;
    bytecode_addref((*func).bytecode);

    i = 0;
    while i < argc {
        let var_ptr = (&raw mut (*(*scope).detached_vars).var) as *mut jsval_t;
        *var_ptr.add(i as usize) =
            *(*ctx).stack.add((*frame).arguments_off.wrapping_add(i) as usize);
        *(*ctx).stack.add((*frame).arguments_off.wrapping_add(i) as usize) =
            jsval_undefined();
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "C" fn detach_scope(ctx: *mut script_ctx_t, frame: *mut call_frame_t, scope: *mut scope_chain_t) -> HRESULT {
    let func: *mut function_code_t = (*frame).function;
    let mut i: ::core::ffi::c_uint;
    let mut index: ::core::ffi::c_uint;
    let mut jsobj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*scope).frame.is_null() {
        return S_OK;
    }

    assert!((*scope).frame == frame);
    (*scope).frame = core::ptr::null_mut();

    hres = alloc_detached_vars(ctx, frame, scope);
    if hres < 0 {
        return hres;
    }

    if (*scope).obj.is_null() {
        hres = create_dispex(ctx, core::ptr::null(), core::ptr::null_mut(), &mut jsobj);
        if hres < 0 {
            return hres;
        }
        (*scope).obj = to_disp(jsobj);
    } else {
        jsobj = as_jsdisp((*scope).obj);
    }

    if scope == (*frame).base_scope
        && !(*func).name.is_null()
        && (*func).local_ref == (INVALID_LOCAL_REF as i32)
        && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5
    {
        jsdisp_propput_name(jsobj, (*func).name, jsval_obj((*frame).function_instance));
    }

    index = (*scope).scope_index;
    i = 0;
    while i < (*(*(*frame).function).local_scopes.offset(index as isize)).locals_cnt {
        let name: *mut WCHAR = (*(*(*(*frame).function).local_scopes.offset(index as isize))
            .locals
            .offset(i as isize))
        .name;
        let ref_0: ::core::ffi::c_int = (*(*(*(*frame).function).local_scopes.offset(index as isize))
            .locals
            .offset(i as isize))
        .ref_;

        if ref_0 < 0 {
            i = i.wrapping_add(1);
            continue;
        }

        hres = jsdisp_propput_name(
            jsobj,
            name,
            *(*ctx).stack.offset(local_off(frame, ref_0) as isize),
        );
        if hres < 0 {
            return hres;
        }

        if scope != (*frame).base_scope
            && (*(*(*frame).function).variables.offset(ref_0 as isize)).func_id
                != -1
        {
            hres = jsdisp_propput_name(
                (*frame).variable_obj,
                name,
                *(*ctx).stack.offset(local_off(frame, ref_0) as isize),
            );
            if hres < 0 {
                return hres;
            }
        }

        i = i.wrapping_add(1);
    }
    S_OK
}
unsafe extern "C" fn detach_scope_chain(ctx: *mut script_ctx_t, frame: *mut call_frame_t, scope: *mut scope_chain_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    if scope != (*frame).base_scope && {
        hres = detach_scope_chain(ctx, frame, (*scope).next);
        hres < 0
    } {
        return hres;
    }
    return detach_scope(ctx, frame, scope);
}
unsafe extern "C" fn detach_variable_object(ctx: *mut script_ctx_t, frame: *mut call_frame_t, from_release: BOOL) -> HRESULT {
    let mut hres: HRESULT;

    if (*frame).base_scope.is_null() || (*(*frame).base_scope).frame.is_null() {
        return S_OK;
    }

    assert!(frame == (*(*frame).base_scope).frame);
    assert!(to_disp((*frame).variable_obj) == (*(*frame).base_scope).obj);

    if from_release == 0 && (*frame).arguments_obj.is_null() {
        hres = setup_arguments_object(ctx, frame);
        if hres < 0 {
            return hres;
        }
    }

    detach_scope_chain(ctx, frame, (*(*ctx).call_ctx).scope)
}
unsafe extern "C" fn lookup_global_members(ctx: *mut script_ctx_t, identifier: BSTR, ret: *mut exprval_t) -> BOOL {
    let mut item: *mut named_item_t;
    let mut id: DISPID = 0;
    let mut hres: HRESULT;
    let head = core::ptr::addr_of_mut!((*ctx).named_items);
    let mut entry = (*head).next;
    while entry != head {
        item = CONTAINING_RECORD!(entry, named_item_t, entry);
        entry = (*entry).next;
        if (*item).flags & SCRIPTITEM_GLOBALMEMBERS != 0 {
            hres = disp_get_id(ctx, (*item).disp, identifier as *const WCHAR, identifier, 0, &raw mut id);
            if hres >= 0 {
                if !ret.is_null() {
                    exprval_set_disp_ref(ret, (*item).disp, id);
                }
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn lookup_global_host(ctx: *mut script_ctx_t) -> *mut IDispatch {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let head = core::ptr::addr_of_mut!((*ctx).named_items);
    let mut entry = (*head).next;
    while entry != head {
        let item = (entry as *mut u8).sub(core::mem::offset_of!(named_item_t, entry)) as *mut named_item_t;
        if ((*item).flags & SCRIPTITEM_GLOBALMEMBERS) == 0 {
            entry = (*entry).next;
            continue;
        }
        disp = (*item).disp;
        break;
    }
    if disp.is_null() {
        disp = to_disp((*ctx).__bindgen_anon_1.__bindgen_anon_1.global);
    }
    disp
}
unsafe extern "C" fn local_ref_cmp(key: *const core::ffi::c_void, ref_: *const core::ffi::c_void) -> core::ffi::c_int {
    wcscmp(key as *const WCHAR, (*(ref_ as *const local_ref_t)).name as *const WCHAR)
}
#[no_mangle]
pub unsafe extern "C" fn lookup_local(function: *const function_code_t, identifier: *const WCHAR, scope: ::core::ffi::c_uint) -> *mut local_ref_t {
    return bsearch(
        identifier as *const ::core::ffi::c_void,
        (*(*function).local_scopes.offset(scope as isize)).locals as *const ::core::ffi::c_void,
        (*(*function).local_scopes.offset(scope as isize)).locals_cnt as size_t,
        ::core::mem::size_of::<local_ref_t>() as size_t,
        Some(
            local_ref_cmp
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *mut local_ref_t;
}
unsafe extern "C" fn identifier_eval(ctx: *mut script_ctx_t, identifier: BSTR, ret: *mut exprval_t) -> HRESULT {
    let mut scope: *mut scope_chain_t = core::ptr::null_mut::<scope_chain_t>();
    let mut item: *mut named_item_t = core::ptr::null_mut::<named_item_t>();
    let mut id: DISPID = 0 as DISPID;
    let mut hres: HRESULT;

    if !(*ctx).call_ctx.is_null() {
        scope = (*(*ctx).call_ctx).scope;
        while !scope.is_null() {
            if !(*scope).frame.is_null() {
                let func: *mut function_code_t = (*(*scope).frame).function;
                let ref_0: *mut local_ref_t =
                    lookup_local(func, identifier as *const WCHAR, (*scope).scope_index);
                if !ref_0.is_null() {
                    (*ret).type_ = EXPRVAL_STACK_REF;
                    (*ret).u.off = local_off((*scope).frame as *mut call_frame_t, (*ref_0).ref_);
                    return S_OK;
                }
                if wcscmp(identifier as *const u16, RUSTCONV_WSTR_FBFC33346A1E.as_ptr()) == 0 {
                    hres = detach_variable_object(ctx, (*scope).frame as *mut call_frame_t, (FALSE) as BOOL);
                    if hres < 0 {
                        return hres;
                    }
                }
                if !(*func).name.is_null()
                    && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
                    && (*func).local_ref == (INVALID_LOCAL_REF as i32)
                    && wcscmp(identifier as *const u16, (*func).name as *const u16) == 0
                {
                    (*ret).type_ = EXPRVAL_JSVAL;
                    (*ret).u.val = jsval_obj(jsdisp_addref((*(*scope).frame).function_instance));
                    return S_OK;
                }
            } else {
                hres = get_detached_var_dispid(scope, identifier as *const WCHAR, &raw mut id);
                if hres != DISP_E_UNKNOWNNAME {
                    if hres >= 0 {
                        exprval_set_disp_ref(ret, to_disp(&raw mut (*scope).dispex), id);
                    }
                    return hres;
                }
            }
            if !(*scope).obj.is_null() {
                hres = disp_get_id(
                    ctx,
                    (*scope).obj,
                    identifier as *const WCHAR,
                    identifier,
                    fdexNameImplicit as DWORD,
                    &raw mut id,
                );
                if hres >= 0 {
                    exprval_set_disp_ref(ret, (*scope).obj, id);
                    return S_OK;
                }
            }
            scope = (*scope).next as *mut scope_chain_t;
        }

        item = (*(*(*ctx).call_ctx).bytecode).named_item;
        if !item.is_null() {
            hres = jsdisp_get_id(
                (*item).script_obj,
                identifier as *const WCHAR,
                0 as DWORD,
                &raw mut id,
            );
            if hres >= 0 {
                exprval_set_disp_ref(ret, to_disp((*item).script_obj), id);
                return S_OK;
            }
            if (*item).flags & SCRIPTITEM_CODEONLY as DWORD == 0 {
                hres = disp_get_id(
                    ctx,
                    (*item).disp,
                    identifier as *const WCHAR,
                    identifier,
                    0 as DWORD,
                    &raw mut id,
                );
                if hres >= 0 {
                    exprval_set_disp_ref(ret, (*item).disp, id);
                    return S_OK;
                }
            }
        }
    }

    hres = jsdisp_get_id(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        identifier as *const WCHAR,
        0 as DWORD,
        &raw mut id,
    );
    if hres >= 0 {
        exprval_set_disp_ref(
            ret,
            to_disp((*ctx).__bindgen_anon_1.__bindgen_anon_1.global),
            id,
        );
        return S_OK;
    }

    item = lookup_named_item(ctx, identifier as *const WCHAR, SCRIPTITEM_ISVISIBLE as core::ffi::c_uint);
    if !item.is_null() {
        IDispatch_AddRef((*item).disp);
        (*ret).type_ = EXPRVAL_JSVAL;
        (*ret).u.val = jsval_disp((*item).disp);
        return S_OK;
    }

    if lookup_global_members(ctx, identifier, ret) != 0 {
        return S_OK;
    }

    exprval_set_exception(ret, JS_E_UNDEFINED_VARIABLE);
    return S_OK;
}
unsafe extern "C" fn get_op_bstr(ctx: *mut script_ctx_t, i: core::ffi::c_int) -> BSTR {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).u.arg[i as usize].bstr
}
unsafe extern "C" fn get_op_uint(ctx: *mut script_ctx_t, i: core::ffi::c_int) -> core::ffi::c_uint {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).u.arg[i as usize].uint
}
unsafe extern "C" fn get_op_int(ctx: *mut script_ctx_t, i: core::ffi::c_int) -> core::ffi::c_uint {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize))
        .u
        .arg[i as usize]
        .lng as core::ffi::c_uint
}
unsafe extern "C" fn get_op_str(ctx: *mut script_ctx_t, i: core::ffi::c_int) -> *mut jsstr_t {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize))
        .u
        .arg[i as usize]
        .str_
}
unsafe extern "C" fn get_op_double(ctx: *mut script_ctx_t) -> f64 {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).u.dbl
}
unsafe extern "C" fn jmp_next(ctx: *mut script_ctx_t) {
    (*(*ctx).call_ctx).ip = (*(*ctx).call_ctx).ip.wrapping_add(1);
}
unsafe extern "C" fn jmp_abs(ctx: *mut script_ctx_t, dst: ::core::ffi::c_uint) {
    (*(*ctx).call_ctx).ip = dst;
}
unsafe extern "C" fn interp_forin(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: HRESULT = get_op_uint(ctx, 0) as HRESULT;
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut prop_ref: exprval_t = core::mem::zeroed();
    let mut id: DISPID = 0;
    let mut name: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    assert!(is_number(stack_top(ctx)) != 0);
    id = get_number(stack_top(ctx)) as DISPID;

    if stack_topn_exprval(ctx, 1 as ::core::ffi::c_uint, &raw mut prop_ref) == 0 {
        WINE_FIXME!("invalid ref: %08lx\n", prop_ref.u.hres as u32);
        return E_FAIL;
    }

    if is_object_instance(stack_topn(ctx, 3 as ::core::ffi::c_uint)) != 0 {
        obj = get_object(stack_topn(ctx, 3 as ::core::ffi::c_uint));
    }

    if !obj.is_null() {
        hres = IDispatch_QueryInterface(
            obj,
            &raw const IID_IDispatchEx,
            core::ptr::addr_of_mut!(dispex) as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 as HRESULT {
            hres = IDispatchEx_GetNextDispID(dispex, fdexEnumDefault as DWORD, id, &raw mut id);
            if hres == S_OK as HRESULT {
                hres = IDispatchEx_GetMemberName(dispex, id, &raw mut name);
            }
            IDispatchEx_Release(dispex);
            if hres < 0 as HRESULT {
                return hres;
            }
        }
    }

    if !name.is_null() {
        let mut str: *mut jsstr_t = core::ptr::null_mut();

        str = jsstr_alloc_len(
            name as *const WCHAR,
            SysStringLen(name) as ::core::ffi::c_uint,
        );
        SysFreeString(name);
        if str.is_null() {
            return E_OUTOFMEMORY;
        }

        stack_pop(ctx);
        stack_push(ctx, jsval_number(id as ::core::ffi::c_double));

        hres = exprval_propput(ctx, &raw mut prop_ref, jsval_string(str));
        jsstr_release(str);
        if hres < 0 as HRESULT {
            return hres;
        }

        jmp_next(ctx);
    } else {
        stack_popn(ctx, 4 as ::core::ffi::c_uint);
        jmp_abs(ctx, arg as ::core::ffi::c_uint);
    }
    return S_OK;
}
unsafe extern "C" fn scope_init_locals(ctx: *mut script_ctx_t) -> HRESULT {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut i: ::core::ffi::c_uint;
    let mut off: ::core::ffi::c_uint;
    let index: ::core::ffi::c_uint;
    let scope: *mut scope_chain_t;
    let detached_vars: BOOL;
    let mut jsobj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    scope = (*frame).scope;
    index = (*scope).scope_index;
    let has_base = !(*frame).base_scope.is_null() && !(*(*frame).base_scope).frame.is_null();
    detached_vars = (!has_base) as BOOL;

    if detached_vars == 0 {
        assert!((*(*frame).base_scope).frame == frame);
        (*(*frame).scope).frame = (*ctx).call_ctx as *mut call_frame_t;
    } else if (*scope).obj.is_null() {
        hres = create_dispex(
            ctx,
            core::ptr::null(),
            core::ptr::null_mut(),
            &raw mut jsobj,
        );
        if hres < 0 {
            return hres;
        }
        (*scope).obj = to_disp(jsobj);
    } else {
        jsobj = as_jsdisp((*scope).obj);
    }

    i = 0;
    while i < (*(*(*frame).function).local_scopes.offset(index as isize)).locals_cnt {
        let loc = (*(*(*frame).function).local_scopes.offset(index as isize))
            .locals
            .offset(i as isize);
        let name: *mut WCHAR = (*loc).name as *mut WCHAR;
        let ref_0: ::core::ffi::c_int = (*loc).ref_;
        let mut func_obj: *mut jsdisp_t = core::ptr::null_mut();
        let mut val: jsval_t = core::mem::zeroed();

        if (*(*(*frame).function).variables.offset(ref_0 as isize)).func_id != -1 {
            hres = create_source_function(
                ctx,
                (*frame).bytecode,
                (*(*frame).function).funcs.offset(
                    (*(*(*frame).function).variables.offset(ref_0 as isize)).func_id as isize,
                ),
                (*(*ctx).call_ctx).scope,
                &raw mut func_obj,
            );
            if hres < 0 {
                return hres;
            }
            val = jsval_obj(func_obj);
            if detached_vars != 0 {
                hres = jsdisp_propput_name(
                    (*frame).variable_obj,
                    name,
                    jsval_obj(func_obj),
                );
                if hres < 0 {
                    jsdisp_release(func_obj);
                    return hres;
                }
            }
        } else {
            val = jsval_undefined();
        }

        if detached_vars != 0 {
            hres = jsdisp_propput_name(jsobj, name, val);
            jsval_release(val);
            if hres < 0 {
                return hres;
            }
        } else {
            off = local_off(frame, ref_0);
            jsval_release(*(*ctx).stack.offset(off as isize));
            *(*ctx).stack.offset(off as isize) = val;
        }
        i = i.wrapping_add(1);
    }
    return S_OK;
}
unsafe extern "C" fn interp_push_with_scope(ctx: *mut script_ctx_t) -> HRESULT {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut v: jsval_t;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = to_object(ctx, v, &raw mut disp);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    hres = scope_push(ctx, (*(*ctx).call_ctx).scope, disp, &raw mut (*(*ctx).call_ctx).scope);
    IDispatch_Release(disp);
    return hres;
}
unsafe extern "C" fn interp_push_block_scope(ctx: *mut script_ctx_t) -> HRESULT {
    let scope_index: core::ffi::c_uint = get_op_uint(ctx, 0);
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut hres: HRESULT;

    hres = scope_push(
        ctx,
        (*(*ctx).call_ctx).scope,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*frame).scope),
    );

    if hres < 0 || scope_index == 0 {
        return hres;
    }

    (*(*frame).scope).scope_index = scope_index;

    return scope_init_locals(ctx);
}
unsafe extern "C" fn interp_pop_scope(ctx: *mut script_ctx_t) -> HRESULT {
    if (*(*(*ctx).call_ctx).scope).dispex.ref_ > 1 {
        let hres: HRESULT = detach_variable_object(ctx, (*ctx).call_ctx as *mut call_frame_t, (FALSE) as BOOL);
        if hres < 0 {
            ERR!(b"Failed to detach variable object: %08lx\n\0".as_ptr() as PCHAR, hres);
        }
    }

    scope_pop(core::ptr::addr_of_mut!((*(*ctx).call_ctx).scope));
    return S_OK;
}
unsafe extern "C" fn interp_case(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0);
    let mut v: jsval_t;
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = jsval_strict_equal(stack_top(ctx), v, &raw mut b);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    if b != 0 {
        stack_popn(ctx, 1);
        jmp_abs(ctx, arg);
    } else {
        jmp_next(ctx);
    }
    return S_OK;
}
unsafe extern "C" fn set_error_value(ctx: *mut script_ctx_t, value: jsval_t) {
    let ei: *mut jsexcept_t = (*ctx).ei;
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();

    reset_ei(ei);
    (*ei).error = JS_E_EXCEPTION_THROWN;
    (*ei).valid_value = (TRUE as i32);
    (*ei).value = value;

    if is_object_instance(value) != 0 && {
        obj = to_jsdisp(get_object(value));
        !obj.is_null()
    } {
        let mut number: UINT32 = 0;
        let mut str: *mut jsstr_t = core::ptr::null_mut();
        let mut v: jsval_t = core::mem::zeroed();
        let mut hres: HRESULT;

        hres = jsdisp_propget_name(obj, RUSTCONV_WSTR_FFEB1A284CBA.as_ptr(), &mut v);
        if hres >= 0 {
            hres = to_uint32(ctx, v, &mut number);
            if hres >= 0 {
                // engine.c: `FAILED(number) ? number : E_FAIL`. FAILED() casts to HRESULT;
                // `number < 0` on the UINT32 was always false, so a thrown object's own
                // `number` (run.c error tests [24]/[25]/[27]) was reported as E_FAIL.
                (*ei).error = if (number as HRESULT) < 0 {
                    number as HRESULT
                } else {
                    E_FAIL
                };
            }
            jsval_release(v);
        }

        hres = jsdisp_propget_name(obj, RUSTCONV_WSTR_8DBCCC6AC7CC.as_ptr(), &mut v);
        if hres >= 0 {
            hres = to_string(ctx, v, &mut str);
            if hres >= 0 {
                (*ei).message = str;
            }
            jsval_release(v);
        }
    }
}
unsafe extern "C" fn interp_throw(ctx: *mut script_ctx_t) -> HRESULT {
    set_error_value(ctx, stack_pop(ctx));
    return DISP_E_EXCEPTION;
}
unsafe extern "C" fn interp_throw_ref(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: HRESULT = get_op_uint(ctx, 0) as HRESULT;

    return arg;
}
unsafe extern "C" fn interp_throw_type(ctx: *mut script_ctx_t) -> HRESULT {
    let hres: HRESULT = get_op_uint(ctx, 0) as HRESULT;
    let str: *mut jsstr_t = get_op_str(ctx, 1);
    let ptr: *const WCHAR = jsstr_flatten(str);
    if !ptr.is_null() {
        throw_error(ctx, hres, ptr)
    } else {
        E_OUTOFMEMORY
    }
}
unsafe extern "C" fn interp_push_except(ctx: *mut script_ctx_t) -> HRESULT {
    let catch_off: core::ffi::c_uint = get_op_uint(ctx, 0);
    let finally_off: core::ffi::c_uint = get_op_uint(ctx, 1);
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut except: *mut except_frame_t;

    except = malloc(core::mem::size_of::<except_frame_t>() as size_t) as *mut except_frame_t;
    if except.is_null() {
        return E_OUTOFMEMORY;
    }

    (*except).stack_top = (*ctx).stack_top;
    (*except).scope = (*frame).scope;
    (*except).catch_off = catch_off;
    (*except).finally_off = finally_off;
    (*except).next = (*frame).except_frame;
    (*frame).except_frame = except;
    return S_OK;
}
unsafe extern "C" fn interp_pop_except(ctx: *mut script_ctx_t) -> HRESULT {
    let ret_off: core::ffi::c_uint = get_op_uint(ctx, 0);
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut except: *mut except_frame_t;
    let finally_off: core::ffi::c_uint;

    except = (*frame).except_frame;
    assert!(!except.is_null());

    finally_off = (*except).finally_off;
    (*frame).except_frame = (*except).next;
    free(except as *mut core::ffi::c_void);

    if finally_off != 0 {
        let mut hres: HRESULT;

        hres = stack_push(ctx, jsval_number(ret_off as core::ffi::c_double));
        if hres < 0 {
            return hres;
        }
        hres = stack_push(ctx, jsval_bool(TRUE));
        if hres < 0 {
            return hres;
        }
        (*frame).ip = finally_off;
    } else {
        (*frame).ip = ret_off;
    }

    return S_OK;
}
unsafe extern "C" fn interp_end_finally(ctx: *mut script_ctx_t) -> HRESULT {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut v: jsval_t;

    v = stack_pop(ctx);
    assert!((is_bool(v) != 0));

    if (get_bool(v) == 0) {
        set_error_value(ctx, stack_pop(ctx));
        return DISP_E_EXCEPTION;
    }

    v = stack_pop(ctx);
    assert!((is_number(v) != 0));
    (*frame).ip = get_number(v) as core::ffi::c_uint;
    return S_OK;
}
unsafe extern "C" fn interp_enter_catch(ctx: *mut script_ctx_t) -> HRESULT {
    let ident: BSTR = get_op_bstr(ctx, 0);
    let mut scope_obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = create_dispex(ctx, core::ptr::null(), core::ptr::null_mut(), &raw mut scope_obj);
    if hres < 0 {
        return hres;
    }

    v = stack_pop(ctx);
    hres = jsdisp_propput_name(scope_obj, ident as *const WCHAR, v);
    jsval_release(v);
    if hres >= 0 {
        hres = scope_push(
            ctx,
            (*(*ctx).call_ctx).scope,
            to_disp(scope_obj),
            &raw mut (*(*ctx).call_ctx).scope,
        );
    }
    jsdisp_release(scope_obj);
    return hres;
}
unsafe extern "C" fn interp_func(ctx: *mut script_ctx_t) -> HRESULT {
    let func_idx: core::ffi::c_uint = get_op_uint(ctx, 0);
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut dispex: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_source_function(
        ctx,
        (*frame).bytecode,
        (*(*frame).function).funcs.offset(func_idx as isize),
        (*frame).scope,
        core::ptr::addr_of_mut!(dispex),
    );
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_obj(dispex));
}
unsafe extern "C" fn interp_array(ctx: *mut script_ctx_t) -> HRESULT {
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut name: *const WCHAR = core::ptr::null();
    let mut v: jsval_t = core::mem::zeroed();
    let mut namev: jsval_t = core::mem::zeroed();
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;

    namev = stack_pop(ctx);

    hres = stack_pop_object(ctx, &raw mut obj);
    if hres < 0 {
        jsval_release(namev);
        return hres;
    }

    hres = to_flat_string(ctx, namev, &raw mut name_str, &raw mut name);
    jsval_release(namev);
    if hres < 0 {
        IDispatch_Release(obj);
        return hres;
    }

    hres = disp_get_id(
        ctx,
        obj,
        name,
        core::ptr::null_mut(),
        0,
        &raw mut id,
    );
    jsstr_release(name_str);
    if hres >= 0 {
        hres = disp_propget(ctx, obj, id, &raw mut v);
    } else if hres == DISP_E_UNKNOWNNAME {
        v = jsval_undefined();
        hres = S_OK;
    }
    IDispatch_Release(obj);
    if hres < 0 {
        return hres;
    }

    stack_push(ctx, v)
}
unsafe extern "C" fn interp_member(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: BSTR = get_op_bstr(ctx, 0);
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut v: jsval_t = core::mem::zeroed();
    let mut id: DISPID = 0;
    let mut hres: HRESULT;

    hres = stack_pop_object(ctx, &mut obj);
    if hres < 0 {
        return hres;
    }

    hres = disp_get_id(ctx, obj, arg as *const WCHAR, arg, 0, &mut id);
    if hres >= 0 {
        hres = disp_propget(ctx, obj, id, &mut v);
    } else if hres == DISP_E_UNKNOWNNAME {
        v = jsval_undefined();
        hres = S_OK;
    }
    IDispatch_Release(obj);
    if hres < 0 {
        return hres;
    }

    stack_push(ctx, v)
}
unsafe extern "C" fn interp_memberid(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0);
    let mut objv: jsval_t = core::mem::zeroed();
    let mut namev: jsval_t = core::mem::zeroed();
    let mut name: *const WCHAR = core::ptr::null();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut ref_0: exprval_t = core::mem::zeroed();
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;

    namev = stack_pop(ctx);
    objv = stack_pop(ctx);

    hres = to_object(ctx, objv, &raw mut obj);
    jsval_release(objv);
    if hres >= 0 {
        hres = to_flat_string(ctx, namev, &raw mut name_str, &raw mut name);
        if hres < 0 {
            IDispatch_Release(obj);
        }
    }
    jsval_release(namev);
    if hres < 0 {
        return hres;
    }

    hres = disp_get_id(
        ctx,
        obj,
        name,
        core::ptr::null_mut(),
        arg as DWORD,
        &raw mut id,
    );
    jsstr_release(name_str);
    if hres >= 0 {
        ref_0.type_ = EXPRVAL_IDREF;
        ref_0.u.idref.disp = obj;
        ref_0.u.idref.id = id;
    } else {
        IDispatch_Release(obj);
        if hres == DISP_E_UNKNOWNNAME && (arg & fdexNameEnsure) == 0 {
            exprval_set_exception(&raw mut ref_0, JS_E_INVALID_PROPERTY);
            hres = S_OK;
        } else {
            ERR!("failed %08lx\n", hres);
            return hres;
        }
    }

    return stack_push_exprval(ctx, &raw mut ref_0);
}
unsafe extern "C" fn interp_refval(ctx: *mut script_ctx_t) -> HRESULT {
    let mut ref_0: exprval_t = exprval_t {
        type_: EXPRVAL_JSVAL,
        u: _exprval_u {
            val: core::mem::zeroed(), // C: `{0}` -- layout differs on i386 (jsval.h)
        },
    };
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");
    if stack_topn_exprval(ctx, 0 as ::core::ffi::c_uint, &raw mut ref_0) == 0 {
        return JS_E_ILLEGAL_ASSIGN;
    }
    hres = exprval_propget(ctx, &raw mut ref_0, &raw mut v);
    if hres < 0 as HRESULT {
        return hres;
    }
    return stack_push(ctx, v);
}
unsafe extern "C" fn interp_new(ctx: *mut script_ctx_t) -> HRESULT {
    let argc: core::ffi::c_uint = get_op_uint(ctx, 0) as core::ffi::c_uint;
    let constr: jsval_t = stack_topn(ctx, argc);

    if is_null(constr) != 0 {
        return if is_null_disp(constr) != 0 {
            JS_E_INVALID_PROPERTY
        } else {
            JS_E_OBJECT_EXPECTED
        };
    }
    if is_object_instance(constr) == 0 {
        return JS_E_INVALID_ACTION;
    }

    clear_acc(ctx);
    return disp_call_value(
        ctx,
        get_object(constr),
        jsval_undefined(),
        (DISPATCH_CONSTRUCT | DISPATCH_JSCRIPT_CALLEREXECSSOURCE) as WORD,
        argc,
        stack_args(ctx, argc),
        core::ptr::addr_of_mut!((*ctx).acc),
    );
}
unsafe extern "C" fn interp_call(ctx: *mut script_ctx_t) -> HRESULT {
    let argn: core::ffi::c_uint = get_op_uint(ctx, 0);
    let do_ret: core::ffi::c_int = get_op_int(ctx, 1) as core::ffi::c_int;
    let mut obj: jsval_t;

    obj = stack_topn(ctx, argn);
    if is_object_instance(obj) == 0 {
        return JS_E_INVALID_PROPERTY;
    }

    clear_acc(ctx);
    return disp_call_value(
        ctx,
        get_object(obj),
        jsval_undefined(),
        (DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE) as WORD,
        argn,
        stack_args(ctx, argn),
        if do_ret != 0 {
            &raw mut (*ctx).acc
        } else {
            core::ptr::null_mut::<jsval_t>()
        },
    );
}
unsafe extern "C" fn interp_call_member(ctx: *mut script_ctx_t) -> HRESULT {
    let argn: ::core::ffi::c_uint = get_op_uint(ctx, 0) as ::core::ffi::c_uint;
    let do_ret: ::core::ffi::c_int = get_op_int(ctx, 1) as ::core::ffi::c_int;
    let mut ref_: exprval_t = core::mem::zeroed();
    WINE_TRACE!("%d %d\n", argn, do_ret);
    if stack_topn_exprval(ctx, argn, &raw mut ref_) == 0 {
        return ref_.u.hres;
    }
    clear_acc(ctx);
    return exprval_call(
        ctx,
        &raw mut ref_,
        (DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE) as WORD,
        argn,
        stack_args(ctx, argn),
        if do_ret != 0 {
            &raw mut (*ctx).acc
        } else {
            core::ptr::null_mut::<jsval_t>()
        },
    );
}
unsafe extern "C" fn interp_call_eval(ctx: *mut script_ctx_t) -> HRESULT {
    let argn: ::core::ffi::c_uint = get_op_uint(ctx, 0) as ::core::ffi::c_uint;
    let do_ret: ::core::ffi::c_int = get_op_int(ctx, 1) as ::core::ffi::c_int;
    let mut hres: HRESULT = S_OK;
    let mut exprval: exprval_t = core::mem::zeroed();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut identifier: BSTR = core::ptr::null_mut();
    let mut v: jsval_t = core::mem::zeroed();

    identifier = SysAllocString(RUSTCONV_WSTR_193CE087A66F.as_ptr());
    hres = identifier_eval(ctx, identifier, &raw mut exprval);
    SysFreeString(identifier);
    if hres < 0 {
        return hres;
    }

    clear_acc(ctx);
    hres = exprval_propget(ctx, &raw mut exprval, &raw mut v);
    if hres >= 0 {
        if is_object_instance(v) != 0
            && {
                jsdisp = to_jsdisp(get_object(v));
                !jsdisp.is_null()
            }
            && (*jsdisp).ctx == ctx
            && is_builtin_eval_func(jsdisp) != 0
        {
            hres = builtin_eval(
                ctx,
                (*ctx).call_ctx as *mut _call_frame_t,
                (DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE) as WORD,
                argn,
                stack_args(ctx, argn),
                if do_ret != 0 {
                    &raw mut (*ctx).acc
                } else {
                    core::ptr::null_mut::<jsval_t>()
                },
            );
        } else {
            hres = exprval_call(
                ctx,
                &raw mut exprval,
                (DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE) as WORD,
                argn,
                stack_args(ctx, argn),
                if do_ret != 0 {
                    &raw mut (*ctx).acc
                } else {
                    core::ptr::null_mut::<jsval_t>()
                },
            );
        }
        jsval_release(v);
    }
    exprval_release(&raw mut exprval);
    return hres;
}
unsafe extern "C" fn interp_this(ctx: *mut script_ctx_t) -> HRESULT {
    let mut this_obj: *mut IDispatch = (*(*ctx).call_ctx).this_obj;
    if this_obj.is_null() {
        let item: *mut named_item_t = (*(*(*ctx).call_ctx).bytecode).named_item;
        if !item.is_null() {
            this_obj = if (*item).flags & SCRIPTITEM_CODEONLY != 0 {
                to_disp((*item).script_obj)
            } else {
                (*item).disp
            };
        } else {
            this_obj = lookup_global_host(ctx);
        }
    }
    IDispatch_AddRef(this_obj);
    return stack_push(ctx, jsval_disp(this_obj));
}
unsafe extern "C" fn interp_identifier_ref(ctx: *mut script_ctx_t, identifier: BSTR, flags: ::core::ffi::c_uint) -> HRESULT {
    let mut exprval: exprval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    hres = identifier_eval(ctx, identifier, &raw mut exprval);
    if hres < 0 as HRESULT {
        return hres;
    }
    if (exprval.type_ as ::core::ffi::c_uint) == (EXPRVAL_INVALID as ::core::ffi::c_uint)
        && ((flags as ::core::ffi::c_ulong) & (fdexNameEnsure as ::core::ffi::c_ulong)) != 0
    {
        let mut script_obj: *mut jsdisp_t = (*ctx).__bindgen_anon_1.__bindgen_anon_1.global;
        let mut id: DISPID = 0;
        if !(*(*(*ctx).call_ctx).bytecode).named_item.is_null() {
            script_obj = (*(*(*(*ctx).call_ctx).bytecode).named_item).script_obj;
        }
        hres = jsdisp_get_id(
            script_obj,
            identifier as *const WCHAR,
            fdexNameEnsure as DWORD,
            &raw mut id,
        );
        if hres < 0 as HRESULT {
            return hres;
        }
        exprval_set_disp_ref(&raw mut exprval, to_disp(script_obj), id);
    }
    if (exprval.type_ as ::core::ffi::c_uint) == (EXPRVAL_INVALID as ::core::ffi::c_uint)
        || ((exprval.type_ as ::core::ffi::c_uint) == (EXPRVAL_JSVAL as ::core::ffi::c_uint)
            && (*ctx).version < (SCRIPTLANGUAGEVERSION_ES5 as DWORD))
    {
        WARN!("invalid ref\n");
        exprval_release(&raw mut exprval);
        exprval_set_exception(&raw mut exprval, JS_E_OBJECT_EXPECTED);
    }
    return stack_push_exprval(ctx, &raw mut exprval);
}
unsafe extern "C" fn identifier_value(ctx: *mut script_ctx_t, identifier: BSTR) -> HRESULT {
    let mut exprval: exprval_t = core::mem::zeroed::<exprval_t>();
    let mut v: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut hres: HRESULT;

    hres = identifier_eval(ctx, identifier, core::ptr::addr_of_mut!(exprval));
    if hres < 0 {
        return hres;
    }

    if exprval.type_ as ::core::ffi::c_uint == EXPRVAL_INVALID as ::core::ffi::c_uint {
        return throw_error(ctx, exprval.u.hres, identifier as *const WCHAR);
    }

    hres = exprval_to_value(ctx, core::ptr::addr_of_mut!(exprval), core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    stack_push(ctx, v)
}
unsafe extern "C" fn interp_local_ref(ctx: *mut script_ctx_t) -> HRESULT {
    let arg = get_op_int(ctx, 0) as core::ffi::c_int;
    let flags = get_op_uint(ctx, 1) as core::ffi::c_uint;
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    let mut ref_0: exprval_t = core::mem::zeroed();

    if (*frame).base_scope.is_null() || (*(*frame).base_scope).frame.is_null() {
        return interp_identifier_ref(ctx, local_name(frame, arg), flags);
    }

    ref_0.type_ = EXPRVAL_STACK_REF;
    ref_0.u.off = local_off(frame, arg);
    return stack_push_exprval(ctx, &mut ref_0 as *mut exprval_t);
}
unsafe extern "C" fn interp_local(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_int = get_op_int(ctx, 0) as core::ffi::c_int;
    let frame: *mut call_frame_t = (*ctx).call_ctx;
    let mut copy: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*frame).base_scope.is_null() || (*(*frame).base_scope).frame.is_null() {
        return identifier_value(ctx, local_name(frame, arg));
    }

    hres = jsval_copy(
        *(*ctx).stack.offset(local_off(frame, arg) as isize),
        &raw mut copy,
    );
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, copy);
}
unsafe extern "C" fn interp_ident(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: BSTR = get_op_bstr(ctx, 0);
    return identifier_value(ctx, arg);
}
unsafe extern "C" fn interp_identid(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: BSTR = get_op_bstr(ctx, 0);
    let flags: core::ffi::c_uint = get_op_uint(ctx, 1);
    return interp_identifier_ref(ctx, arg, flags);
}
unsafe extern "C" fn interp_null(ctx: *mut script_ctx_t) -> HRESULT {
    return stack_push(ctx, jsval_null());
}
unsafe extern "C" fn interp_bool(ctx: *mut script_ctx_t) -> HRESULT {
    let arg = get_op_int(ctx, 0) as core::ffi::c_int;
    return stack_push(ctx, jsval_bool(arg as BOOL));
}
unsafe extern "C" fn interp_int(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_int = get_op_int(ctx, 0 as core::ffi::c_int) as core::ffi::c_int;
    return stack_push(ctx, jsval_number(arg as core::ffi::c_double));
}
unsafe extern "C" fn interp_double(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: f64 = get_op_double(ctx);

    return stack_push(ctx, jsval_number(arg));
}
unsafe extern "C" fn interp_str(ctx: *mut script_ctx_t) -> HRESULT {
    let str: *mut jsstr_t = get_op_str(ctx, 0);
    WINE_TRACE!("%s\n", debugstr_jsstr(str));
    return stack_push(ctx, jsval_string(jsstr_addref(str)));
}
unsafe extern "C" fn interp_regexp(ctx: *mut script_ctx_t) -> HRESULT {
    let source: *mut jsstr_t = get_op_str(ctx, 0);
    let flags: core::ffi::c_uint = get_op_uint(ctx, 1);
    let mut regexp: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_regexp(ctx, source, flags, &raw mut regexp);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_obj(regexp));
}
unsafe extern "C" fn interp_carray(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0);
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_array(ctx, arg as DWORD, &raw mut array);
    if hres < 0 {
        return hres;
    }

    stack_push(ctx, jsval_obj(array))
}
unsafe extern "C" fn interp_carray_set(ctx: *mut script_ctx_t) -> HRESULT {
    let index = get_op_uint(ctx, 0);
    let value: jsval_t = stack_pop(ctx);
    let array: jsval_t = stack_top(ctx);
    assert!(is_object_instance(array) != 0);
    let hres: HRESULT = jsdisp_propput_idx(
        to_jsdisp(get_object(array)),
        index as DWORD,
        value,
    );
    jsval_release(value);
    hres
}
unsafe extern "C" fn interp_new_obj(ctx: *mut script_ctx_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = create_object(ctx, core::ptr::null_mut(), &raw mut obj);
    if hres < 0 {
        return hres;
    }
    return stack_push(ctx, jsval_obj(obj));
}
unsafe extern "C" fn interp_obj_prop(ctx: *mut script_ctx_t) -> HRESULT {
    let name_arg: *mut jsstr_t = get_op_str(ctx, 0);
    let type_: core::ffi::c_uint = get_op_uint(ctx, 1);
    let name: *const WCHAR;
    let obj: *mut jsdisp_t;
    let val: jsval_t;
    let mut hres: HRESULT = 0;

    val = stack_pop(ctx);

    name = jsstr_flatten(name_arg);

    assert!(is_object_instance(stack_top(ctx)) != 0);
    obj = as_jsdisp(get_object(stack_top(ctx)));

    if type_ == PROPERTY_DEFINITION_VALUE {
        hres = jsdisp_propput_name(obj, name, val);
    } else {
        let mut desc: property_desc_t = core::mem::zeroed();
        desc.flags = PROPF_ENUMERABLE | PROPF_CONFIGURABLE;
        let func: *mut jsdisp_t;

        assert!(is_object_instance(val) != 0);
        func = to_jsdisp(get_object(val));

        desc.mask = desc.flags;
        if type_ == PROPERTY_DEFINITION_GETTER {
            desc.explicit_getter = (TRUE as i32);
            desc.getter = func;
        } else {
            desc.explicit_setter = (TRUE as i32);
            desc.setter = func;
        }

        hres = jsdisp_define_property(obj, name, &mut desc);
    }

    jsval_release(val);
    return hres;
}
unsafe extern "C" fn interp_cnd_nz(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0 as core::ffi::c_int);
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    hres = to_boolean(stack_top(ctx), core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return hres;
    }

    if b != 0 {
        jmp_abs(ctx, arg);
    } else {
        stack_popn(ctx, 1 as core::ffi::c_uint);
        jmp_next(ctx);
    }
    return S_OK;
}
unsafe extern "C" fn interp_cnd_z(ctx: *mut script_ctx_t) -> HRESULT {
    let arg = get_op_uint(ctx, 0);
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    hres = to_boolean(stack_top(ctx), core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return hres;
    }

    if b != 0 {
        stack_popn(ctx, 1);
        jmp_next(ctx);
    } else {
        jmp_abs(ctx, arg);
    }
    return S_OK;
}
unsafe extern "C" fn interp_or(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: INT = 0;
    let mut r: INT = 0;
    let mut hres: HRESULT;

    hres = stack_pop_int(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_int(ctx, &raw mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number((l | r) as core::ffi::c_double));
}
unsafe extern "C" fn interp_xor(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: INT = 0;
    let mut r: INT = 0;
    let mut hres: HRESULT;

    hres = stack_pop_int(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_int(ctx, core::ptr::addr_of_mut!(l));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number((l ^ r) as f64));
}
unsafe extern "C" fn interp_and(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: INT = 0;
    let mut r: INT = 0;
    let mut hres: HRESULT;

    hres = stack_pop_int(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_int(ctx, &raw mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number((l & r) as core::ffi::c_double));
}

unsafe extern "C" fn interp_instanceof(ctx: *mut script_ctx_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut iter: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut tmp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut prot: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut v: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    if is_object_instance(v) == 0 {
        jsval_release(v);
        return JS_E_FUNCTION_EXPECTED;
    }

    obj = iface_to_jsdisp(get_object(v));
    IDispatch_Release(get_object(v));
    if obj.is_null() {
        WINE_FIXME!("non-jsdisp objects not supported\n");
        return E_FAIL;
    }

    if (*obj).is_constructor != 0 {
        hres = jsdisp_propget_name(obj, RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(), &raw mut prot);
    } else {
        hres = JS_E_FUNCTION_EXPECTED;
    }
    jsdisp_release(obj);
    if hres < 0 as HRESULT {
        return hres;
    }

    v = stack_pop(ctx);

    if is_null_disp(v) != 0 {
        hres = JS_E_OBJECT_EXPECTED;
    } else if is_object_instance(prot) != 0 {
        if is_object_instance(v) != 0 {
            tmp = to_jsdisp(get_object(v));
        }
        iter = tmp;
        while ret == 0 && !iter.is_null() {
            hres = disp_cmp(
                get_object(prot),
                to_disp(iter),
                &raw mut ret,
            );
            if hres < 0 as HRESULT {
                break;
            }
            iter = (*iter).prototype;
        }
    } else {
        WINE_FIXME!("prototype is not an object\n");
        hres = E_FAIL;
    }

    jsval_release(prot);
    jsval_release(v);
    if hres < 0 as HRESULT {
        return hres;
    }

    return stack_push(ctx, jsval_bool(ret));
}
unsafe extern "C" fn interp_in(ctx: *mut script_ctx_t) -> HRESULT {
    let mut str: *const WCHAR = core::ptr::null();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut obj: jsval_t;
    let mut v: jsval_t;
    let mut id: DISPID = 0;
    let mut ret: BOOL;
    let mut hres: HRESULT;

    obj = stack_pop(ctx);
    if is_object_instance(obj) == 0 {
        jsval_release(obj);
        return JS_E_OBJECT_EXPECTED;
    }

    v = stack_pop(ctx);
    hres = to_flat_string(ctx, v, &raw mut jsstr, &raw mut str);
    jsval_release(v);
    if hres < 0 {
        IDispatch_Release(get_object(obj));
        return hres;
    }

    hres = disp_get_id(
        ctx,
        get_object(obj),
        str,
        core::ptr::null_mut(),
        0,
        &raw mut id,
    );
    IDispatch_Release(get_object(obj));
    jsstr_release(jsstr);
    if hres >= 0 {
        ret = (TRUE) as BOOL;
    } else if hres == DISP_E_UNKNOWNNAME {
        ret = (FALSE) as BOOL;
    } else {
        return hres;
    }

    return stack_push(ctx, jsval_bool(ret));
}
unsafe extern "C" fn interp_add(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t = core::mem::zeroed();
    let mut r: jsval_t = core::mem::zeroed();
    let mut lval: jsval_t = core::mem::zeroed();
    let mut rval: jsval_t = core::mem::zeroed();
    let mut ret: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    rval = stack_pop(ctx);
    lval = stack_pop(ctx);

    hres = to_primitive(ctx, lval, &raw mut l, NO_HINT);
    if hres >= 0 {
        hres = to_primitive(ctx, rval, &raw mut r, NO_HINT);
        if hres < 0 {
            jsval_release(l);
        }
    }
    jsval_release(lval);
    jsval_release(rval);
    if hres < 0 {
        return hres;
    }

    if is_string(l) != 0 || is_string(r) != 0 {
        let mut lstr: *mut jsstr_t = core::ptr::null_mut();
        let mut rstr: *mut jsstr_t = core::ptr::null_mut();

        hres = to_string(ctx, l, &raw mut lstr);
        if hres >= 0 {
            hres = to_string(ctx, r, &raw mut rstr);
        }

        if hres >= 0 {
            let mut ret_str: *mut jsstr_t = core::ptr::null_mut();

            ret_str = jsstr_concat(lstr, rstr);
            if !ret_str.is_null() {
                ret = jsval_string(ret_str);
            } else {
                hres = E_OUTOFMEMORY;
            }
        }

        jsstr_release(lstr);
        if !rstr.is_null() {
            jsstr_release(rstr);
        }
    } else {
        let mut nl: f64 = 0.0;
        let mut nr: f64 = 0.0;

        hres = to_number(ctx, l, &raw mut nl);
        if hres >= 0 {
            hres = to_number(ctx, r, &raw mut nr);
            if hres >= 0 {
                ret = jsval_number(nl + nr);
            }
        }
    }

    jsval_release(r);
    jsval_release(l);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, ret);
}
unsafe extern "C" fn interp_sub(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: f64 = 0.0;
    let mut r: f64 = 0.0;
    let mut hres: HRESULT;

    hres = stack_pop_number(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_number(ctx, core::ptr::addr_of_mut!(l));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(l - r));
}
unsafe extern "C" fn interp_mul(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: f64 = 0.0;
    let mut r: f64 = 0.0;
    let mut hres: HRESULT;

    hres = stack_pop_number(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_number(ctx, core::ptr::addr_of_mut!(l));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(l * r));
}
unsafe extern "C" fn interp_div(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: f64 = 0.0;
    let mut r: f64 = 0.0;
    let mut hres: HRESULT;

    hres = stack_pop_number(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_number(ctx, &raw mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(l / r));
}
unsafe extern "C" fn interp_mod(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: f64 = 0.0;
    let mut r: f64 = 0.0;
    let mut hres: HRESULT;

    hres = stack_pop_number(ctx, &mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_number(ctx, &mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(fmod(l, r)));
}
unsafe extern "C" fn interp_delete(ctx: *mut script_ctx_t) -> HRESULT {
    let mut objv: jsval_t = core::mem::zeroed();
    let mut namev: jsval_t = core::mem::zeroed();
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut name: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    let mut hres: HRESULT;

    namev = stack_pop(ctx);
    objv = stack_pop(ctx);

    hres = to_object(ctx, objv, core::ptr::addr_of_mut!(obj));
    jsval_release(objv);
    if hres < 0 {
        jsval_release(namev);
        return hres;
    }

    hres = to_string(ctx, namev, core::ptr::addr_of_mut!(name));
    jsval_release(namev);
    if hres < 0 {
        IDispatch_Release(obj);
        return hres;
    }

    hres = disp_delete_name(ctx, obj, name, core::ptr::addr_of_mut!(ret));
    IDispatch_Release(obj);
    jsstr_release(name);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool(ret));
}
unsafe extern "C" fn interp_delete_ident(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: BSTR = get_op_bstr(ctx, 0) as BSTR;
    let mut exprval: exprval_t = core::mem::zeroed();
    let mut ret: BOOL = 0;
    let mut hres: HRESULT = 0;

    hres = identifier_eval(ctx, arg, &raw mut exprval);
    if hres < 0 {
        return hres;
    }

    match exprval.type_ as core::ffi::c_uint {
        EXPRVAL_STACK_REF => {
            ret = (FALSE) as BOOL;
        }
        EXPRVAL_IDREF => {
            hres = disp_delete(exprval.u.idref.disp, exprval.u.idref.id, &raw mut ret);
            IDispatch_Release(exprval.u.idref.disp);
            if hres < 0 {
                return hres;
            }
        }
        EXPRVAL_INVALID => {
            ret = (TRUE) as BOOL;
        }
        _ => {
            WINE_FIXME!("Unsupported exprval\n");
            exprval_release(&raw mut exprval);
            return E_NOTIMPL;
        }
    }

    return stack_push(ctx, jsval_bool(ret));
}
unsafe extern "C" fn interp_void(ctx: *mut script_ctx_t) -> HRESULT {
    stack_popn(ctx, 1);
    return stack_push(ctx, jsval_undefined());
}
unsafe extern "C" fn typeof_string(v: jsval_t, ret: *mut *const WCHAR) -> HRESULT {
    match jsval_type(v) {
        JSV_UNDEFINED => {
            *ret = RUSTCONV_WSTR_D7F7B1C3D883.as_ptr();
        }
        JSV_NULL => {
            *ret = RUSTCONV_WSTR_6CAF09C29887.as_ptr();
        }
        JSV_OBJECT => {
            let mut dispex: *mut jsdisp_t = core::ptr::null_mut();
            dispex = to_jsdisp(get_object(v));
            if !dispex.is_null() {
                *ret = if is_class(dispex, JSCLASS_FUNCTION) != 0 {
                    RUSTCONV_WSTR_3241CBAC990D.as_ptr()
                } else {
                    RUSTCONV_WSTR_6CAF09C29887.as_ptr()
                };
            } else {
                *ret = RUSTCONV_WSTR_6CAF09C29887.as_ptr();
            }
        }
        JSV_STRING => {
            *ret = RUSTCONV_WSTR_F1BB1BF3F07D.as_ptr();
        }
        JSV_NUMBER => {
            *ret = RUSTCONV_WSTR_FFEB1A284CBA.as_ptr();
        }
        JSV_BOOL => {
            *ret = RUSTCONV_WSTR_A88A50CB5DF7.as_ptr();
        }
        JSV_VARIANT => {
            FIXME!(
                b"unhandled variant %s\n\0".as_ptr() as PCHAR,
                debugstr_variant(get_variant(v)),
            );
            return E_NOTIMPL;
        }
        _ => {}
    }

    S_OK
}
unsafe extern "C" fn interp_typeofid(ctx: *mut script_ctx_t) -> HRESULT {
    let mut ret: *const WCHAR = core::ptr::null();
    let mut ref_: exprval_t = core::mem::zeroed();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    if stack_pop_exprval(ctx, core::ptr::addr_of_mut!(ref_)) == 0 {
        return stack_push(ctx, jsval_string(jsstr_undefined()));
    }

    hres = exprval_propget(ctx, core::ptr::addr_of_mut!(ref_), core::ptr::addr_of_mut!(v));
    exprval_release(core::ptr::addr_of_mut!(ref_));
    if hres < 0 {
        return stack_push_string(ctx, RUSTCONV_WSTR_054A6CBBAB17.as_ptr());
    }

    hres = typeof_string(v, core::ptr::addr_of_mut!(ret));
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    return stack_push_string(ctx, ret);
}
unsafe extern "C" fn interp_typeofident(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: BSTR = get_op_bstr(ctx, 0);
    let mut exprval: exprval_t = core::mem::zeroed();
    let mut ret: *const WCHAR = core::ptr::null();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;
    WINE_TRACE!("%s\n", debugstr_w(arg as *const WCHAR));

    hres = identifier_eval(ctx, arg, &mut exprval);
    if hres < 0 {
        return hres;
    }

    if exprval.type_ == EXPRVAL_INVALID {
        return stack_push(ctx, jsval_string(jsstr_undefined()));
    }

    hres = exprval_to_value(ctx, &mut exprval, &mut v);
    if hres < 0 {
        return hres;
    }

    hres = typeof_string(v, &mut ret);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    return stack_push_string(ctx, ret);
}
unsafe extern "C" fn interp_typeof(ctx: *mut script_ctx_t) -> HRESULT {
    let mut ret: *const WCHAR = core::ptr::null();
    let mut v: jsval_t;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = typeof_string(v, &raw mut ret);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    stack_push_string(ctx, ret)
}
unsafe extern "C" fn interp_minus(ctx: *mut script_ctx_t) -> HRESULT {
    let mut n: f64 = 0.0;
    let mut hres: HRESULT;

    hres = stack_pop_number(ctx, &mut n);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(-n));
}
unsafe extern "C" fn interp_tonum(ctx: *mut script_ctx_t) -> HRESULT {
    let mut v: jsval_t;
    let mut n: f64 = 0.0;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = to_number(ctx, v, &mut n as *mut f64);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(n));
}
unsafe extern "C" fn interp_postinc(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_int = get_op_int(ctx, 0) as core::ffi::c_int;
    let mut ref_: exprval_t = core::mem::zeroed();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    if stack_pop_exprval(ctx, &mut ref_ as *mut exprval_t) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }

    hres = exprval_propget(ctx, &mut ref_ as *mut exprval_t, &mut v as *mut jsval_t);
    if hres >= 0 {
        let mut n: core::ffi::c_double = 0.0;

        hres = to_number(ctx, v, &mut n as *mut core::ffi::c_double);
        if hres >= 0 {
            hres = exprval_propput(
                ctx,
                &mut ref_ as *mut exprval_t,
                jsval_number(n + (arg as core::ffi::c_double)),
            );
        }
        if hres < 0 {
            jsval_release(v);
        }
    }
    exprval_release(&mut ref_ as *mut exprval_t);
    if hres < 0 {
        return hres;
    }

    stack_push(ctx, v)
}
unsafe extern "C" fn interp_preinc(ctx: *mut script_ctx_t) -> HRESULT {
    let arg = get_op_int(ctx, 0) as core::ffi::c_int;
    let mut ref_: exprval_t = core::mem::zeroed();
    let mut ret: f64 = 0.0;
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if stack_pop_exprval(ctx, core::ptr::addr_of_mut!(ref_)) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }

    hres = exprval_propget(ctx, core::ptr::addr_of_mut!(ref_), core::ptr::addr_of_mut!(v));
    if hres >= 0 {
        let mut n: f64 = 0.0;

        hres = to_number(ctx, v, core::ptr::addr_of_mut!(n));
        jsval_release(v);
        if hres >= 0 {
            ret = n + arg as f64;
            hres = exprval_propput(ctx, core::ptr::addr_of_mut!(ref_), jsval_number(ret));
        }
    }
    exprval_release(core::ptr::addr_of_mut!(ref_));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number(ret));
}
unsafe extern "C" fn equal_values(ctx: *mut script_ctx_t, lval: jsval_t, rval: jsval_t, ret: *mut BOOL) -> HRESULT {
    if jsval_type(lval) as ::core::ffi::c_uint == jsval_type(rval) as ::core::ffi::c_uint
        || (is_number(lval) != 0 && is_number(rval) != 0)
    {
        return jsval_strict_equal(lval, rval, ret);
    }

    if (is_null(lval) != 0 && is_undefined(rval) != 0)
        || (is_undefined(lval) != 0 && is_null(rval) != 0)
    {
        *ret = (TRUE as i32);
        return S_OK;
    }

    if is_string(lval) != 0 && is_number(rval) != 0 {
        let mut n: f64 = 0.0;
        let mut hres: HRESULT = 0;

        hres = to_number(ctx, lval, &raw mut n);
        if hres < 0 {
            return hres;
        }

        return equal_values(ctx, jsval_number(n), rval, ret);
    }

    if is_string(rval) != 0 && is_number(lval) != 0 {
        let mut n: f64 = 0.0;
        let mut hres: HRESULT = 0;

        hres = to_number(ctx, rval, &raw mut n);
        if hres < 0 {
            return hres;
        }

        return equal_values(ctx, lval, jsval_number(n), ret);
    }

    if is_bool(rval) != 0 {
        return equal_values(
            ctx,
            lval,
            jsval_number(
                (if get_bool(rval) != 0 {
                    1
                } else {
                    0
                }) as f64,
            ),
            ret,
        );
    }

    if is_bool(lval) != 0 {
        return equal_values(
            ctx,
            jsval_number(
                (if get_bool(lval) != 0 {
                    1
                } else {
                    0
                }) as f64,
            ),
            rval,
            ret,
        );
    }

    if is_object_instance(rval) != 0 && (is_string(lval) != 0 || is_number(lval) != 0) {
        let mut prim: jsval_t = core::mem::zeroed();
        let mut hres: HRESULT = 0;

        hres = to_primitive(ctx, rval, &raw mut prim, NO_HINT);
        if hres < 0 {
            return hres;
        }

        hres = equal_values(ctx, lval, prim, ret);
        jsval_release(prim);
        return hres;
    }

    if is_object_instance(lval) != 0 && (is_string(rval) != 0 || is_number(rval) != 0) {
        let mut prim: jsval_t = core::mem::zeroed();
        let mut hres: HRESULT = 0;

        hres = to_primitive(ctx, lval, &raw mut prim, NO_HINT);
        if hres < 0 {
            return hres;
        }

        hres = equal_values(ctx, prim, rval, ret);
        jsval_release(prim);
        return hres;
    }

    *ret = (FALSE as i32);
    return S_OK;
}
unsafe extern "C" fn interp_eq(ctx: *mut script_ctx_t) -> HRESULT {
    let r: jsval_t = stack_pop(ctx);
    let l: jsval_t = stack_pop(ctx);

    let mut b: BOOL = 0;
    let hres: HRESULT = equal_values(ctx, l, r, &mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool(b));
}
unsafe extern "C" fn interp_neq(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t;
    let mut r: jsval_t;
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;

    r = stack_pop(ctx);
    l = stack_pop(ctx);

    hres = equal_values(ctx, l, r, &mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool((b == 0) as ::core::ffi::c_int));
}
unsafe extern "C" fn interp_eq2(ctx: *mut script_ctx_t) -> HRESULT {
    let r: jsval_t = stack_pop(ctx);
    let l: jsval_t = stack_pop(ctx);
    let mut b: BOOL = 0;
    let hres: HRESULT = jsval_strict_equal(r, l, &mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }
    return stack_push(ctx, jsval_bool(b));
}
unsafe extern "C" fn interp_neq2(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t = core::mem::zeroed();
    let mut r: jsval_t = core::mem::zeroed();
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    r = stack_pop(ctx);
    l = stack_pop(ctx);

    hres = jsval_strict_equal(r, l, &raw mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool((b == 0) as BOOL));
}
unsafe extern "C" fn less_eval(ctx: *mut script_ctx_t, lval: jsval_t, rval: jsval_t, greater: BOOL, ret: *mut BOOL) -> HRESULT {
    let mut ln: ::core::ffi::c_double = 0.0;
    let mut rn: ::core::ffi::c_double = 0.0;
    let mut l: jsval_t = core::mem::zeroed();
    let mut r: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = to_primitive(ctx, lval, &mut l, NO_HINT);
    if hres < 0 {
        return hres;
    }

    hres = to_primitive(ctx, rval, &mut r, NO_HINT);
    if hres < 0 {
        jsval_release(l);
        return hres;
    }

    if is_string(l) != 0 && is_string(r) != 0 {
        *ret = (((jsstr_cmp(get_string(l), get_string(r)) < 0) as BOOL) ^ greater);
        jsstr_release(get_string(l));
        jsstr_release(get_string(r));
        return S_OK;
    }

    hres = to_number(ctx, l, &mut ln);
    jsval_release(l);
    if hres >= 0 {
        hres = to_number(ctx, r, &mut rn);
    }
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    *ret = ((isnan!(ln) == 0) && (isnan!(rn) == 0) && ((((ln < rn) as BOOL) ^ greater) != 0)) as BOOL;
    return S_OK;
}
unsafe extern "C" fn interp_lt(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t = core::mem::zeroed();
    let mut r: jsval_t = core::mem::zeroed();
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;

    r = stack_pop(ctx);
    l = stack_pop(ctx);

    hres = less_eval(ctx, l, r, (FALSE) as BOOL, &mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool(b));
}
unsafe extern "C" fn interp_lteq(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t = core::mem::zeroed();
    let mut r: jsval_t = core::mem::zeroed();
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;

    r = stack_pop(ctx);
    l = stack_pop(ctx);

    hres = less_eval(ctx, r, l, (TRUE) as BOOL, &mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool(b));
}
unsafe extern "C" fn interp_gt(ctx: *mut script_ctx_t) -> HRESULT {
    let r: jsval_t = stack_pop(ctx);
    let l: jsval_t = stack_pop(ctx);
    let mut b: BOOL = 0;
    let hres: HRESULT = less_eval(ctx, r, l, (FALSE) as BOOL, &raw mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }
    stack_push(ctx, jsval_bool(b))
}
unsafe extern "C" fn interp_gteq(ctx: *mut script_ctx_t) -> HRESULT {
    let mut l: jsval_t;
    let mut r: jsval_t;
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    r = stack_pop(ctx);
    l = stack_pop(ctx);

    hres = less_eval(ctx, l, r, (TRUE) as BOOL, &raw mut b);
    jsval_release(l);
    jsval_release(r);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool(b));
}
unsafe extern "C" fn interp_bneg(ctx: *mut script_ctx_t) -> HRESULT {
    let mut v: jsval_t = core::mem::zeroed();
    let mut i: INT = 0;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = to_int32(ctx, v, &mut i);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_number((!i) as f64));
}
unsafe extern "C" fn interp_neg(ctx: *mut script_ctx_t) -> HRESULT {
    let mut v: jsval_t;
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = to_boolean(v, &raw mut b);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, jsval_bool((b == 0) as BOOL));
}
unsafe extern "C" fn interp_lshift(ctx: *mut script_ctx_t) -> HRESULT {
    let mut r: UINT32 = 0;
    let mut l: INT = 0;
    let mut hres: HRESULT;

    hres = stack_pop_uint(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_int(ctx, &raw mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(
        ctx,
        jsval_number((l << (r & 0x1f)) as core::ffi::c_double),
    );
}
unsafe extern "C" fn interp_rshift(ctx: *mut script_ctx_t) -> HRESULT {
    let mut r: UINT32 = 0;
    let mut l: INT = 0;
    let mut hres: HRESULT;

    hres = stack_pop_uint(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_int(ctx, &raw mut l);
    if hres < 0 {
        return hres;
    }

    return stack_push(
        ctx,
        jsval_number((l >> (r & 0x1f)) as ::core::ffi::c_double),
    );
}
unsafe extern "C" fn interp_rshift2(ctx: *mut script_ctx_t) -> HRESULT {
    let mut r: UINT32 = 0;
    let mut l: UINT32 = 0;
    let mut hres: HRESULT;

    hres = stack_pop_uint(ctx, &mut r as *mut UINT32);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_uint(ctx, &mut l as *mut UINT32);
    if hres < 0 {
        return hres;
    }

    return stack_push(
        ctx,
        jsval_number((l >> (r & 0x1f as UINT32)) as ::core::ffi::c_double),
    );
}
unsafe extern "C" fn interp_to_string(ctx: *mut script_ctx_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut v: jsval_t = stack_pop(ctx);
    let mut hres: HRESULT = to_string(ctx, v, &mut str);
    jsval_release(v);
    if hres < 0 {
        WARN!(b"failed %08lx\n\0" as *const u8 as *const ::core::ffi::c_char, hres);
        return hres;
    }

    stack_push(ctx, jsval_string(str))
}
unsafe extern "C" fn interp_assign(ctx: *mut script_ctx_t) -> HRESULT {
    let mut ref_: exprval_t = core::mem::zeroed();
    let mut v: jsval_t;
    let mut hres: HRESULT;

    v = stack_pop(ctx);

    if stack_pop_exprval(ctx, &raw mut ref_) == 0 {
        jsval_release(v);
        return JS_E_ILLEGAL_ASSIGN;
    }

    hres = exprval_propput(ctx, &raw mut ref_, v);
    exprval_release(&raw mut ref_);
    if hres < 0 {
        jsval_release(v);
        return hres;
    }

    return stack_push(ctx, v);
}
unsafe extern "C" fn interp_set_member(ctx: *mut script_ctx_t) -> HRESULT {
    let mut objv: jsval_t = core::mem::zeroed();
    let mut namev: jsval_t = core::mem::zeroed();
    let mut value: jsval_t = core::mem::zeroed();
    let mut name: *const WCHAR = core::ptr::null();
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    value = stack_pop(ctx);
    namev = stack_pop(ctx);
    assert!(is_string(namev) != 0);
    objv = stack_pop(ctx);

    hres = to_object(ctx, objv, &mut obj);
    jsval_release(objv);
    if hres >= 0 && {
        name = jsstr_flatten(get_string(namev));
        name.is_null()
    } {
        IDispatch_Release(obj);
        hres = E_OUTOFMEMORY;
    }
    if hres >= 0 {
        hres = disp_propput_name(ctx, obj, name, value);
        IDispatch_Release(obj);
        jsstr_release(get_string(namev));
    }
    if hres < 0 {
        WARN!(b"failed %08lx\n\0".as_ptr() as *const core::ffi::c_char, hres);
        jsval_release(value);
        return hres;
    }

    return stack_push(ctx, value);
}
unsafe extern "C" fn interp_assign_call(ctx: *mut script_ctx_t) -> HRESULT {
    let argc: ::core::ffi::c_uint = get_op_uint(ctx, 0 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let mut ref_: exprval_t = core::mem::zeroed();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("%u\n", argc);

    if stack_topn_exprval(ctx, argc.wrapping_add(1 as ::core::ffi::c_uint), &raw mut ref_) == 0 {
        return JS_E_ILLEGAL_ASSIGN;
    }

    hres = exprval_call(
        ctx,
        &raw mut ref_,
        DISPATCH_PROPERTYPUT as WORD,
        argc.wrapping_add(1 as ::core::ffi::c_uint),
        stack_args(ctx, argc.wrapping_add(1 as ::core::ffi::c_uint)),
        core::ptr::null_mut(),
    );
    if hres < 0 {
        return hres;
    }

    v = stack_pop(ctx);
    stack_popn(ctx, argc.wrapping_add(2 as ::core::ffi::c_uint));
    return stack_push(ctx, v);
}
unsafe extern "C" fn interp_undefined(ctx: *mut script_ctx_t) -> HRESULT {
    return stack_push(ctx, jsval_undefined());
}
unsafe extern "C" fn interp_jmp(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0);
    jmp_abs(ctx, arg);
    return S_OK;
}
unsafe extern "C" fn interp_jmp_z(ctx: *mut script_ctx_t) -> HRESULT {
    let arg = get_op_uint(ctx, 0);
    let mut b: BOOL = 0;
    let mut v: jsval_t;
    let mut hres: HRESULT;

    v = stack_pop(ctx);
    hres = to_boolean(v, &raw mut b);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    if b != 0 {
        jmp_next(ctx);
    } else {
        jmp_abs(ctx, arg);
    }
    return S_OK;
}
unsafe extern "C" fn interp_pop(ctx: *mut script_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = get_op_uint(ctx, 0);
    stack_popn(ctx, arg);
    return S_OK;
}
unsafe extern "C" fn interp_ret(ctx: *mut script_ctx_t) -> HRESULT {
    let clear_ret: core::ffi::c_uint = get_op_uint(ctx, 0) as core::ffi::c_uint;
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;

    if clear_ret != 0 {
        jsval_release(steal_ret(frame));
    }

    if ((*frame).flags & EXEC_CONSTRUCTOR) != 0 && is_object_instance((*frame).ret) == 0 {
        jsval_release((*frame).ret);
        IDispatch_AddRef((*frame).this_obj);
        (*frame).ret = jsval_disp((*frame).this_obj);
    }

    jmp_abs(ctx, -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint);
    return S_OK;
}
unsafe extern "C" fn interp_setret(ctx: *mut script_ctx_t) -> HRESULT {
    let frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    jsval_release((*frame).ret);
    (*frame).ret = stack_pop(ctx);
    S_OK
}
unsafe extern "C" fn interp_push_acc(ctx: *mut script_ctx_t) -> HRESULT {
    let mut hres: HRESULT;

    hres = stack_push(ctx, (*ctx).acc);
    if hres >= 0 {
        (*ctx).acc = jsval_undefined();
    }
    hres
}
unsafe extern "C" fn pop_call_frame(ctx: *mut script_ctx_t) {
    let mut frame: *mut call_frame_t = (*ctx).call_ctx as *mut call_frame_t;
    (*frame).stack_base = (*frame)
        .stack_base
        .wrapping_sub((*frame).pop_locals.wrapping_add((*frame).pop_variables));

    assert!((*frame).scope == (*frame).base_scope);

    if !(*frame).scope.is_null() && (*(*frame).scope).dispex.ref_ > 1 {
        let mut hres: HRESULT = detach_variable_object(ctx, frame, (TRUE) as BOOL);
        if hres < 0 {
            ERR!(b"Failed to detach variable object: %08lx\n\0".as_ptr() as PCHAR, hres);
        }
    }

    if !(*frame).arguments_obj.is_null() {
        detach_arguments_object(frame);
    }
    if !(*frame).scope.is_null() {
        scope_release((*frame).scope);
    }

    if (*frame).pop_variables != 0 {
        stack_popn(ctx, (*frame).pop_variables);
    }
    stack_popn(ctx, (*frame).pop_locals);

    (*ctx).call_ctx = (*frame).prev_frame as *mut _;

    if !(*frame).function_instance.is_null() {
        jsdisp_release((*frame).function_instance);
    }
    if !(*frame).variable_obj.is_null() {
        jsdisp_release((*frame).variable_obj);
    }
    if !(*frame).this_obj.is_null() {
        IDispatch_Release((*frame).this_obj);
    }
    jsval_release((*frame).ret);
    release_bytecode((*frame).bytecode);
    free(frame as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn print_backtrace(ctx: *mut script_ctx_t) {
    let mut depth: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut line: ::core::ffi::c_uint = 0;
    let mut char_pos: ::core::ffi::c_uint = 0;
    let mut frame: *mut call_frame_t = ::core::ptr::null_mut::<call_frame_t>();
    frame = (*ctx).call_ctx as *mut call_frame_t;
    while !frame.is_null() {
        WARN!(b"%u\t\0".as_ptr() as *const ::core::ffi::c_char, depth);
        depth = depth.wrapping_add(1);

        if !(*frame).this_obj.is_null() {
            WARN!(b"%p->\0".as_ptr() as *const ::core::ffi::c_char, (*frame).this_obj);
        }
        WARN!(
            b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
            if !(*(*frame).function).name.is_null() {
                debugstr_w((*(*frame).function).name as *const WCHAR)
            } else {
                b"[unnamed]\0".as_ptr() as *const ::core::ffi::c_char
            },
        );
        if !(*frame).base_scope.is_null() && !(*(*frame).base_scope).frame.is_null() {
            i = 0;
            while i < (*frame).argc {
                if i < (*(*frame).function).param_cnt {
                    WARN!(
                        b"%s%s=%s\0".as_ptr() as *const ::core::ffi::c_char,
                        if i != 0 {
                            b", \0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"\0".as_ptr() as *const ::core::ffi::c_char
                        },
                        debugstr_w(*(*(*frame).function).params.offset(i as isize) as *const WCHAR),
                        debugstr_jsval(
                            *(*ctx).stack.offset(
                                local_off(
                                    frame,
                                    -(i as ::core::ffi::c_int) - 1,
                                ) as isize,
                            ),
                        ),
                    );
                } else {
                    WARN!(
                        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                        if i != 0 {
                            b", \0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"\0".as_ptr() as *const ::core::ffi::c_char
                        },
                        debugstr_jsval(
                            *(*ctx).stack.offset(
                                local_off(
                                    frame,
                                    -(i as ::core::ffi::c_int) - 1,
                                ) as isize,
                            ),
                        ),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            WARN!(b"[detached frame]\0".as_ptr() as *const ::core::ffi::c_char);
        }
        line = get_location_line(
            (*frame).bytecode,
            (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).loc,
            &raw mut char_pos,
        );
        WARN!(
            b") context %s line %u char %u\n\0".as_ptr() as *const ::core::ffi::c_char,
            wine_dbgstr_longlong((*(*frame).bytecode).source_context as ULONGLONG),
            line,
            char_pos,
        );

        if ((*frame).flags & EXEC_RETURN_TO_INTERP as DWORD) == 0 {
            WARN!(b"%u\t[native code]\n\0".as_ptr() as *const ::core::ffi::c_char, depth);
            depth = depth.wrapping_add(1);
        }
        frame = (*frame).prev_frame as *mut call_frame_t;
    }
}
unsafe extern "C" fn unwind_exception(ctx: *mut script_ctx_t, exception_hres: HRESULT) -> HRESULT {
    let mut except_frame: *mut except_frame_t = core::ptr::null_mut::<except_frame_t>();
    let ei: *mut jsexcept_t = (*ctx).ei;
    let mut frame: *mut call_frame_t = core::ptr::null_mut::<call_frame_t>();
    let mut except_val: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut catch_off: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    if ((WARN_ON!(__wine_dbch_jscript)) != 0) {
        let mut error_obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
        let mut msg: jsval_t = core::mem::zeroed::<jsval_t>();

        WARN!(
            b"Exception %08lx %s\0".as_ptr() as PCHAR,
            exception_hres,
            debugstr_jsval(if (*ei).valid_value != 0 {
                (*ei).value
            } else {
                jsval_undefined()
            }),
        );
        if (*ei).valid_value != 0
            && jsval_type((*ei).value) as ::core::ffi::c_uint
                == JSV_OBJECT as ::core::ffi::c_uint
        {
            error_obj = to_jsdisp(get_object((*ei).value));
            if !error_obj.is_null() {
                hres = jsdisp_propget_name(error_obj, RUSTCONV_WSTR_26DA3317A710.as_ptr(), &raw mut msg);
                if hres >= 0 {
                    WARN!(
                        b" (message %s)\0".as_ptr() as PCHAR,
                        debugstr_jsval(msg),
                    );
                    jsval_release(msg);
                }
            }
        }
        WARN!(b" in:\n\0".as_ptr() as PCHAR);

        print_backtrace(ctx);
    }

    frame = (*ctx).call_ctx as *mut call_frame_t;
    if exception_hres != DISP_E_EXCEPTION {
        throw_error(ctx, exception_hres, core::ptr::null());
    }
    set_error_location(
        ei,
        (*frame).bytecode,
        (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).loc,
        IDS_RUNTIME_ERROR,
        core::ptr::null_mut(),
    );

    while (*frame).except_frame.is_null() {
        let mut flags: DWORD = 0;

        while (*frame).scope != (*frame).base_scope {
            scope_pop(&raw mut (*frame).scope);
        }

        stack_popn(ctx, (*ctx).stack_top.wrapping_sub((*frame).stack_base));

        flags = (*frame).flags;
        pop_call_frame(ctx);
        if (flags & EXEC_RETURN_TO_INTERP) == 0 {
            return DISP_E_EXCEPTION;
        }
        frame = (*ctx).call_ctx as *mut call_frame_t;
    }

    except_frame = (*frame).except_frame;
    catch_off = (*except_frame).catch_off;

    assert!((*except_frame).stack_top <= (*ctx).stack_top);
    stack_popn(ctx, (*ctx).stack_top.wrapping_sub((*except_frame).stack_top));

    while (*except_frame).scope != (*frame).scope {
        scope_pop(&raw mut (*frame).scope);
    }

    (*frame).ip = if catch_off != 0 {
        catch_off
    } else {
        (*except_frame).finally_off
    };
    assert!(
        catch_off == 0
            || (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).op
                == OP_enter_catch,
    );

    if (*ei).valid_value != 0 {
        except_val = (*(*ctx).ei).value;
        (*ei).valid_value = (FALSE as i32);
    } else {
        let mut err: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
        err = create_builtin_error(ctx);
        if err.is_null() {
            return E_OUTOFMEMORY;
        }
        except_val = jsval_obj(err);
    }

    /* keep current except_frame if we're entering catch block with finally block associated */
    if catch_off != 0 && (*except_frame).finally_off != 0 {
        (*except_frame).catch_off = 0;
    } else {
        (*frame).except_frame = (*except_frame).next;
        free(except_frame as *mut ::core::ffi::c_void);
    }

    hres = stack_push(ctx, except_val);
    if hres < 0 {
        return hres;
    }

    if catch_off == 0 {
        hres = stack_push(ctx, jsval_bool(FALSE));
    }
    return hres;
}
unsafe extern "C" fn enter_bytecode(ctx: *mut script_ctx_t, r: *mut jsval_t) -> HRESULT {
    let mut frame: *mut call_frame_t = core::ptr::null_mut();
    let mut op: jsop_t = OP_add;
    let mut hres: HRESULT = S_OK;

    while (1) != 0 {
        frame = (*ctx).call_ctx as *mut call_frame_t;
        op = (*(*(*frame).bytecode).instrs.offset((*frame).ip as isize)).op;
        hres = op_funcs[op as usize].unwrap_unchecked()(ctx);
        if hres < 0 {
            hres = unwind_exception(ctx, hres);
            if hres < 0 {
                return hres;
            }
        } else if (*frame).ip == (-(1 as i32)) as u32 {
            let return_to_interp: DWORD = (*frame).flags & EXEC_RETURN_TO_INTERP;

            assert!((*ctx).stack_top == (*frame).stack_base);
            assert!((*frame).scope == (*frame).base_scope);

            if return_to_interp != 0 {
                jsval_release((*ctx).acc);
                (*ctx).acc = steal_ret(frame);
            } else if !r.is_null() {
                *r = steal_ret(frame);
            }
            pop_call_frame(ctx);
            if return_to_interp == 0 {
                break;
            }
        } else {
            (*frame).ip = (*frame).ip.wrapping_add(op_move[op as usize]);
        }
    }

    return S_OK;
}
unsafe extern "C" fn bind_event_target(ctx: *mut script_ctx_t, func: *mut function_code_t, func_obj: *mut jsdisp_t) -> HRESULT {
    let mut target: *mut IBindEventHandler = core::ptr::null_mut();
    let mut exprval: exprval_t = core::mem::zeroed();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = identifier_eval(ctx, (*func).event_target, &mut exprval);
    if hres < (0 as HRESULT) {
        return hres;
    }

    hres = exprval_to_value(ctx, &mut exprval, &mut v);
    if hres < (0 as HRESULT) {
        return hres;
    }

    if is_object_instance(v) == 0 {
        WINE_FIXME!("Can't bind to %s\n", debugstr_jsval(v));
        jsval_release(v);
    }

    disp = get_object(v);
    hres = IDispatch_QueryInterface(disp, &IID_IBindEventHandler, &mut target as *mut _ as *mut *mut core::ffi::c_void);
    if hres >= (0 as HRESULT) {
        hres = IBindEventHandler_BindHandler(target, (*func).name as LPCOLESTR, to_disp(func_obj));
        IBindEventHandler_Release(target);
        if hres < (0 as HRESULT) {
            WARN!(b"BindEvent failed: %08lx\n\0".as_ptr() as PCHAR, hres);
        }
    } else {
        WINE_FIXME!("No IBindEventHandler, not yet supported binding\n");
    }

    IDispatch_Release(disp);
    return hres;
}
unsafe extern "C" fn setup_scope(ctx: *mut script_ctx_t, frame: *mut call_frame_t, scope_chain: *mut scope_chain_t, variable_object: *mut jsdisp_t, argc: ::core::ffi::c_uint, argv: *mut jsval_t) -> HRESULT {
    let orig_stack: ::core::ffi::c_uint = (*ctx).stack_top;
    let mut scope: *mut scope_chain_t = core::ptr::null_mut::<scope_chain_t>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    if argv.offset(argc as isize) == (*ctx).stack.offset((*ctx).stack_top as isize) {
        (*frame).arguments_off =
            argv.offset_from((*ctx).stack) as ::core::ffi::c_longlong as ::core::ffi::c_uint;
        i = argc;
    } else {
        (*frame).arguments_off = (*ctx).stack_top;
        i = 0;
        while i < argc {
            hres = jsval_copy(*argv.offset(i as isize), &raw mut v);
            if hres >= 0 {
                hres = stack_push(ctx, v);
            }
            if hres < 0 {
                stack_popn(ctx, i);
                return hres;
            }
            i = i.wrapping_add(1);
        }
    }
    while i < (*(*frame).function).param_cnt {
        hres = stack_push(ctx, jsval_undefined());
        if hres < 0 {
            stack_popn(ctx, (*ctx).stack_top.wrapping_sub(orig_stack));
            return hres;
        }
        i = i.wrapping_add(1);
    }
    (*frame).pop_locals = (*ctx).stack_top.wrapping_sub(orig_stack);
    (*frame).variables_off = (*ctx).stack_top;
    i = 0;
    while i < (*(*frame).function).var_cnt {
        hres = stack_push(ctx, jsval_undefined());
        if hres < 0 {
            stack_popn(ctx, (*ctx).stack_top.wrapping_sub(orig_stack));
            return hres;
        }
        i = i.wrapping_add(1);
    }
    (*frame).pop_variables = i;
    hres = scope_push(ctx, scope_chain, to_disp(variable_object), &raw mut scope);
    if hres < 0 {
        stack_popn(ctx, (*ctx).stack_top.wrapping_sub(orig_stack));
        return hres;
    }
    i = 0;
    while i < (*(*frame).function).func_cnt {
        if (*(*(*frame).function).funcs.offset(i as isize)).local_ref != (INVALID_LOCAL_REF as i32)
            && (*(*(*frame).function).funcs.offset(i as isize)).scope_index == 0
        {
            let mut func_obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
            let mut off: ::core::ffi::c_uint = 0;
            hres = create_source_function(
                ctx,
                (*frame).bytecode,
                (*(*frame).function).funcs.offset(i as isize),
                scope,
                &raw mut func_obj,
            );
            if hres < 0 {
                stack_popn(ctx, (*ctx).stack_top.wrapping_sub(orig_stack));
                scope_release(scope);
                return hres;
            }
            off = local_off(
                frame,
                (*(*(*frame).function).funcs.offset(i as isize)).local_ref,
            );
            jsval_release(*(*ctx).stack.offset(off as isize));
            *(*ctx).stack.offset(off as isize) = jsval_obj(func_obj);
        }
        i = i.wrapping_add(1);
    }
    (*scope).frame = frame as *mut _call_frame_t;
    (*frame).scope = scope;
    (*frame).base_scope = (*frame).scope;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn exec_source(ctx: *mut script_ctx_t, flags: DWORD, bytecode: *mut bytecode_t, function: *mut function_code_t, scope: *mut scope_chain_t, mut this_obj: *mut IDispatch, function_instance: *mut jsdisp_t, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut variable_obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut frame: *mut call_frame_t = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    if (*ctx).stack.is_null() {
        (*ctx).stack = malloc(
            stack_size.wrapping_mul(core::mem::size_of::<jsval_t>() as size_t),
        ) as *mut jsval_t;
        if (*ctx).stack.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !(*bytecode).named_item.is_null() {
        if (*(*bytecode).named_item).script_obj.is_null() {
            hres = create_named_item_script_obj(ctx, (*bytecode).named_item);
            if hres < 0 {
                return hres;
            }
        }
    }

    if (*(*ctx).ei).enter_notified == 0 {
        (*(*ctx).ei).enter_notified = TRUE as BOOL;
        IActiveScriptSite_OnEnterScript((*ctx).site);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*function).func_cnt {
        let mut func_obj: *mut jsdisp_t = core::ptr::null_mut();
        if !(*(*function).funcs.offset(i as isize)).event_target.is_null() {
            if (*(*function).funcs.offset(i as isize)).scope_index != 0 {
                WINE_FIXME!("Event target with scope index are not properly handled.\n");
            }
            hres = create_source_function(
                ctx,
                bytecode,
                (*function).funcs.offset(i as isize),
                scope,
                &raw mut func_obj,
            );
            if hres < 0 {
                return hres;
            }
            hres = bind_event_target(ctx, (*function).funcs.offset(i as isize), func_obj);
            jsdisp_release(func_obj);
            if hres < 0 {
                return hres;
            }
        }
        i = i.wrapping_add(1);
    }

    if (flags & EXEC_EVAL) != 0 && !scope.is_null() {
        variable_obj = jsdisp_addref((*((*ctx).call_ctx as *mut call_frame_t)).variable_obj);
    } else if (flags & (EXEC_GLOBAL | EXEC_EVAL)) == 0 {
        hres = create_dispex(
            ctx,
            core::ptr::null(),
            core::ptr::null_mut(),
            &raw mut variable_obj,
        );
        if hres < 0 {
            return hres;
        }
    } else if !(*bytecode).named_item.is_null() {
        variable_obj = jsdisp_addref((*(*bytecode).named_item).script_obj);
    } else {
        variable_obj = jsdisp_addref((*ctx).__bindgen_anon_1.__bindgen_anon_1.global);
    }

    'fail: {
        if (flags & (EXEC_GLOBAL | EXEC_EVAL)) != 0 {
            let item: *mut named_item_t = (*bytecode).named_item;
            let mut id: DISPID = 0;
            i = 0 as ::core::ffi::c_uint;
            while i < (*function).var_cnt {
                if (*(*function).variables.offset(i as isize)).func_id
                    != -(1 as ::core::ffi::c_int)
                {
                    let mut func_obj_0: *mut jsdisp_t = core::ptr::null_mut();
                    if (*(*function).funcs.offset(
                        (*(*function).variables.offset(i as isize)).func_id as isize,
                    ))
                    .scope_index
                        != 0
                        && (flags & EXEC_EVAL as DWORD) != 0
                    {
                        WINE_FIXME!("Functions with scope index inside eval() are not properly handled.\n");
                    }
                    hres = create_source_function(
                        ctx,
                        bytecode,
                        (*function)
                            .funcs
                            .offset((*(*function).variables.offset(i as isize)).func_id as isize),
                        scope,
                        &raw mut func_obj_0,
                    );
                    if hres < 0 {
                        break 'fail;
                    }
                    hres = jsdisp_propput_name(
                        variable_obj,
                        (*(*function).variables.offset(i as isize)).name as *const WCHAR,
                        jsval_obj(func_obj_0),
                    );
                    jsdisp_release(func_obj_0);
                } else if !(!item.is_null()
                    && ((*item).flags & SCRIPTITEM_CODEONLY as DWORD) == 0
                    && disp_get_id(
                        ctx,
                        (*item).disp,
                        (*(*function).variables.offset(i as isize)).name as *const WCHAR,
                        (*(*function).variables.offset(i as isize)).name,
                        0 as DWORD,
                        &raw mut id,
                    ) >= 0)
                {
                    if !(item.is_null()
                        && (flags & EXEC_GLOBAL as DWORD) != 0
                        && lookup_global_members(
                            ctx,
                            (*(*function).variables.offset(i as isize)).name,
                            core::ptr::null_mut(),
                        ) != 0)
                    {
                        hres = jsdisp_get_id(
                            variable_obj,
                            (*(*function).variables.offset(i as isize)).name as *const WCHAR,
                            fdexNameEnsure as DWORD,
                            &raw mut id,
                        );
                        if hres < 0 {
                            break 'fail;
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }

        if !this_obj.is_null() {
            let jsthis: *mut jsdisp_t = to_jsdisp(this_obj);
            if !jsthis.is_null()
                && (*(*jsthis).builtin_info).class as ::core::ffi::c_uint
                    == JSCLASS_GLOBAL as ::core::ffi::c_uint
            {
                this_obj = core::ptr::null_mut();
            }
        }

        if !scope.is_null() && (flags & EXEC_EVAL as DWORD) != 0 {
            hres = detach_variable_object(
                ctx,
                (*ctx).call_ctx as *mut call_frame_t,
                FALSE as BOOL,
            );
            if hres < 0 {
                break 'fail;
            }
        }

        frame = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<call_frame_t>() as size_t) as _,
        ) as *mut call_frame_t;
        if frame.is_null() {
            hres = E_OUTOFMEMORY;
            break 'fail;
        }

        (*frame).function = function;
        (*frame).ret = jsval_undefined();
        (*frame).argc = argc;
        (*frame).bytecode = bytecode_addref(bytecode);

        if (flags & (EXEC_GLOBAL | EXEC_EVAL) as DWORD) == 0 {
            hres = setup_scope(ctx, frame, scope, variable_obj, argc, argv);
            if hres < 0 {
                release_bytecode((*frame).bytecode);
                free(frame as *mut ::core::ffi::c_void);
                break 'fail;
            }
        } else if !scope.is_null() {
            (*frame).scope = scope_addref(scope);
            (*frame).base_scope = (*frame).scope;
        }

        (*frame).ip = (*function).instr_off;
        (*frame).stack_base = (*ctx).stack_top;
        if !this_obj.is_null() {
            (*frame).this_obj = this_obj;
            IDispatch_AddRef((*frame).this_obj);
        }
        if !function_instance.is_null() {
            (*frame).function_instance = jsdisp_addref(function_instance);
        }
        (*frame).flags = flags;
        (*frame).variable_obj = variable_obj;
        (*frame).prev_frame = (*ctx).call_ctx as *mut _call_frame_t;
        (*ctx).call_ctx = frame as *mut _call_frame_t;

        if (flags & EXEC_RETURN_TO_INTERP as DWORD) != 0 {
            if !r.is_null() {
                *r = jsval_undefined();
            }
            return S_OK;
        }

        return enter_bytecode(ctx, r);
    }

    jsdisp_release(variable_obj);
    return hres;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008,2011 Jacek Caban for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #ifdef __REACTOS__
// #include <wine/config.h>
// #include <wine/port.h>
// #endif
//
// #include <math.h>
// #include <assert.h>
//
// #include "jscript.h"
// #include "engine.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// struct _except_frame_t {
//     unsigned stack_top;
//     scope_chain_t *scope;
//     unsigned catch_off;
//     unsigned finally_off;
//
//     except_frame_t *next;
// };
//
// typedef struct {
//     enum {
//         EXPRVAL_JSVAL,
//         EXPRVAL_IDREF,
//         EXPRVAL_STACK_REF,
//         EXPRVAL_INVALID
//     } type;
//     union {
//         jsval_t val;
//         struct {
//             IDispatch *disp;
//             DISPID id;
//         } idref;
//         unsigned off;
//         HRESULT hres;
//     } u;
// } exprval_t;
//
// static const size_t stack_size = 0x40000;
//
// static HRESULT stack_push(script_ctx_t *ctx, jsval_t v)
// {
//     if(ctx->stack_top == stack_size)
//         return JS_E_STACK_OVERFLOW;
//
//     ctx->stack[ctx->stack_top++] = v;
//     return S_OK;
// }
//
// static inline HRESULT stack_push_string(script_ctx_t *ctx, const WCHAR *str)
// {
//     jsstr_t *v;
//
//     v = jsstr_alloc(str);
//     if(!v)
//         return E_OUTOFMEMORY;
//
//     return stack_push(ctx, jsval_string(v));
// }
//
// static inline jsval_t stack_top(script_ctx_t *ctx)
// {
//     assert(ctx->stack_top > ctx->call_ctx->stack_base);
//     return ctx->stack[ctx->stack_top-1];
// }
//
// static inline jsval_t *stack_top_ref(script_ctx_t *ctx, unsigned n)
// {
//     assert(ctx->stack_top > ctx->call_ctx->stack_base+n);
//     return ctx->stack+ctx->stack_top-1-n;
// }
//
// static inline jsval_t stack_topn(script_ctx_t *ctx, unsigned n)
// {
//     return *stack_top_ref(ctx, n);
// }
//
// static inline jsval_t *stack_args(script_ctx_t *ctx, unsigned n)
// {
//     if(!n)
//         return NULL;
//     assert(ctx->stack_top > ctx->call_ctx->stack_base+n-1);
//     return ctx->stack + ctx->stack_top-n;
// }
//
// static inline jsval_t stack_pop(script_ctx_t *ctx)
// {
//     assert(ctx->stack_top > ctx->call_ctx->stack_base);
//     return ctx->stack[--ctx->stack_top];
// }
//
// static void stack_popn(script_ctx_t *ctx, unsigned n)
// {
//     while(n--)
//         jsval_release(stack_pop(ctx));
// }
//
// static HRESULT stack_pop_number(script_ctx_t *ctx, double *r)
// {
//     jsval_t v;
//     HRESULT hres;
//
//     v = stack_pop(ctx);
//     hres = to_number(ctx, v, r);
//     jsval_release(v);
//     return hres;
// }
//
// static HRESULT stack_pop_object(script_ctx_t *ctx, IDispatch **r)
// {
//     jsval_t v;
//     HRESULT hres;
//
//     v = stack_pop(ctx);
//     if(is_object_instance(v)) {
//         *r = get_object(v);
//         return S_OK;
//     }
//
//     hres = to_object(ctx, v, r);
//     jsval_release(v);
//     return hres;
// }
//
// static inline HRESULT stack_pop_int(script_ctx_t *ctx, INT *r)
// {
//     return to_int32(ctx, stack_pop(ctx), r);
// }
//
// static inline HRESULT stack_pop_uint(script_ctx_t *ctx, UINT32 *r)
// {
//     return to_uint32(ctx, stack_pop(ctx), r);
// }
//
// static inline unsigned local_off(call_frame_t *frame, int ref)
// {
//     return ref < 0
//         ? frame->arguments_off - ref-1
//         : frame->variables_off + ref;
// }
//
// static inline BSTR local_name(call_frame_t *frame, int ref)
// {
//     return ref < 0 ? frame->function->params[-ref-1] : frame->function->variables[ref].name;
// }
//
// static jsval_t *get_detached_var_ref(scope_chain_t *scope, const WCHAR *name)
// {
//     struct vars_buffer *detached_vars = scope->detached_vars;
//     local_ref_t *ref;
//
//     if(!detached_vars)
//         return NULL;
//     ref = lookup_local(detached_vars->func_code, name, scope->scope_index);
//     return ref && ref->ref < 0 ? &detached_vars->var[-ref->ref - 1] : NULL;
// }
//
// static HRESULT get_detached_var_dispid(scope_chain_t *scope, const WCHAR *name, DISPID *id)
// {
//     jsval_t *var_ref = get_detached_var_ref(scope, name);
//     return var_ref ? jsdisp_get_idx_id(&scope->dispex, var_ref - scope->detached_vars->var, id) : DISP_E_UNKNOWNNAME;
// }
//
// /* Steals input reference even on failure. */
// static HRESULT stack_push_exprval(script_ctx_t *ctx, exprval_t *val)
// {
//     HRESULT hres;
//
//     switch(val->type) {
//     case EXPRVAL_JSVAL:
//         hres = stack_push(ctx, jsval_null());
//         if(SUCCEEDED(hres))
//             hres = stack_push(ctx, val->u.val);
//         return hres;
//     case EXPRVAL_IDREF:
//         hres = stack_push(ctx, jsval_disp(val->u.idref.disp));
//         if(SUCCEEDED(hres))
//             hres = stack_push(ctx, jsval_number(val->u.idref.id));
//         else
//             IDispatch_Release(val->u.idref.disp);
//         return hres;
//     case EXPRVAL_STACK_REF:
//         hres = stack_push(ctx, jsval_number(val->u.off));
//         if(SUCCEEDED(hres))
//             hres = stack_push(ctx, jsval_undefined());
//         return hres;
//     case EXPRVAL_INVALID:
//         hres = stack_push(ctx, jsval_undefined());
//         if(SUCCEEDED(hres))
//             hres = stack_push(ctx, jsval_number(val->u.hres));
//         return hres;
//     }
//
//     assert(0);
//     return E_FAIL;
// }
//
// static BOOL stack_topn_exprval(script_ctx_t *ctx, unsigned n, exprval_t *r)
// {
//     jsval_t v = stack_topn(ctx, n+1);
//
//     switch(jsval_type(v)) {
//     case JSV_NUMBER: {
//         call_frame_t *frame = ctx->call_ctx;
//         scope_chain_t *scope;
//         unsigned off = get_number(v);
//
//         if(!frame->base_scope->frame && off >= frame->arguments_off) {
//             jsdisp_t *jsobj;
//             DISPID id;
//             BSTR name;
//             HRESULT hres = E_FAIL;
//
//             /* Got stack reference in deoptimized code. Need to convert it back to variable object reference. */
//
//             assert(off < frame->variables_off + frame->function->var_cnt);
//             if (off >= frame->variables_off)
//             {
//                 name = frame->function->variables[off - frame->variables_off].name;
//                 scope = frame->scope;
//             }
//             else
//             {
//                 name = frame->function->params[off - frame->arguments_off];
//                 scope = frame->base_scope;
//             }
//
//             while (1)
//             {
//                 hres = get_detached_var_dispid(scope, name, &id);
//                 if (hres != DISP_E_UNKNOWNNAME)
//                 {
//                     if (FAILED(hres))
//                     {
//                         r->type = EXPRVAL_INVALID;
//                         r->u.hres = hres;
//                         return FALSE;
//                     }
//                     jsobj = &scope->dispex;
//                     break;
//                 }
//                 if ((jsobj = to_jsdisp(scope->obj)) && SUCCEEDED(hres = jsdisp_get_id(jsobj, name, 0, &id)))
//                     break;
//                 if (scope == frame->base_scope)
//                 {
//                     r->type = EXPRVAL_INVALID;
//                     r->u.hres = hres;
//                     return FALSE;
//                 }
//                 scope = scope->next;
//             }
//
//             *stack_top_ref(ctx, n+1) = jsval_obj(jsdisp_addref(jsobj));
//             *stack_top_ref(ctx, n) = jsval_number(id);
//             r->type = EXPRVAL_IDREF;
//             r->u.idref.disp = to_disp(jsobj);
//             r->u.idref.id = id;
//             return TRUE;
//         }
//
//         r->type = EXPRVAL_STACK_REF;
//         r->u.off = off;
//         return TRUE;
//     }
//     case JSV_OBJECT:
//         r->type = EXPRVAL_IDREF;
//         r->u.idref.disp = get_object(v);
//         assert(is_number(stack_topn(ctx, n)));
//         r->u.idref.id = get_number(stack_topn(ctx, n));
//         return TRUE;
//     case JSV_UNDEFINED:
//         r->type = EXPRVAL_INVALID;
//         assert(is_number(stack_topn(ctx, n)));
//         r->u.hres = get_number(stack_topn(ctx, n));
//         return FALSE;
//     case JSV_NULL:
//         r->type = EXPRVAL_JSVAL;
//         r->u.val = stack_topn(ctx, n);
//         return TRUE;
//     default:
//         assert(0);
//         return FALSE;
//     }
// }
//
// static inline BOOL stack_pop_exprval(script_ctx_t *ctx, exprval_t *r)
// {
//     BOOL ret = stack_topn_exprval(ctx, 0, r);
//     ctx->stack_top -= 2;
//     return ret;
// }
//
// static HRESULT exprval_propput(script_ctx_t *ctx, exprval_t *ref, jsval_t v)
// {
//     switch(ref->type) {
//     case EXPRVAL_STACK_REF: {
//         jsval_t *r = ctx->stack + ref->u.off;
//         jsval_release(*r);
//         return jsval_copy(v, r);
//     }
//     case EXPRVAL_IDREF:
//         return disp_propput(ctx, ref->u.idref.disp, ref->u.idref.id, v);
//     case EXPRVAL_JSVAL:
//         WARN("ignoring an attempt to set value reference\n");
//         return S_OK;
//     default:
//         assert(0);
//         return E_FAIL;
//     }
// }
//
// static HRESULT exprval_propget(script_ctx_t *ctx, exprval_t *ref, jsval_t *r)
// {
//     switch(ref->type) {
//     case EXPRVAL_STACK_REF:
//         return jsval_copy(ctx->stack[ref->u.off], r);
//     case EXPRVAL_IDREF:
//         return disp_propget(ctx, ref->u.idref.disp, ref->u.idref.id, r);
//     case EXPRVAL_JSVAL:
//         return jsval_copy(ref->u.val, r);
//     default:
//         assert(0);
//         return E_FAIL;
//     }
// }
//
// static HRESULT exprval_call(script_ctx_t *ctx, exprval_t *ref, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *jsdisp;
//     HRESULT hres;
//     jsval_t v;
//
//     switch(ref->type) {
//     case EXPRVAL_STACK_REF: {
//         v = ctx->stack[ref->u.off];
//
//         if(!is_object_instance(v)) {
//             FIXME("invoke %s\n", debugstr_jsval(v));
//             return E_FAIL;
//         }
//
//         return disp_call_value(ctx, get_object(v), jsval_undefined(), flags, argc, argv, r);
//     }
//     case EXPRVAL_IDREF:
//         /* ECMA-262 3rd Edition 11.2.3.7 / ECMA-262 5.1 Edition 11.2.3.6 *
//          * Don't treat scope object props as PropertyReferences.         */
//         if((jsdisp = to_jsdisp(ref->u.idref.disp)) && jsdisp->builtin_info->class == JSCLASS_NONE) {
//             hres = disp_propget(ctx, ref->u.idref.disp, ref->u.idref.id, &v);
//             if(FAILED(hres))
//                 return hres;
//             if(!is_object_instance(v)) {
//                 FIXME("invoke %s\n", debugstr_jsval(v));
//                 hres = E_FAIL;
//             }else {
//                 hres = disp_call_value(ctx, get_object(v), jsval_undefined(), flags, argc, argv, r);
//             }
//             jsval_release(v);
//             return hres;
//         }
//         return disp_call(ctx, ref->u.idref.disp, ref->u.idref.id, flags, argc, argv, r);
//     case EXPRVAL_JSVAL: {
//         IDispatch *obj;
//
//         hres = to_object(ctx, ref->u.val, &obj);
//         if(SUCCEEDED(hres)) {
//             hres = disp_call_value(ctx, obj, jsval_undefined(), flags, argc, argv, r);
//             IDispatch_Release(obj);
//         }
//         return hres;
//     }
//     default:
//         assert(0);
//         return E_FAIL;
//     }
// }
//
// /* ECMA-262 3rd Edition    8.7.1 */
// /* Steals input reference. */
// static HRESULT exprval_to_value(script_ctx_t *ctx, exprval_t *ref, jsval_t *r)
// {
//     HRESULT hres;
//
//     if(ref->type == EXPRVAL_JSVAL) {
//         *r = ref->u.val;
//         return S_OK;
//     }
//
//     hres = exprval_propget(ctx, ref, r);
//
//     if(ref->type == EXPRVAL_IDREF)
//         IDispatch_Release(ref->u.idref.disp);
//     return hres;
// }
//
// static void exprval_release(exprval_t *val)
// {
//     switch(val->type) {
//     case EXPRVAL_JSVAL:
//         jsval_release(val->u.val);
//         return;
//     case EXPRVAL_IDREF:
//         if(val->u.idref.disp)
//             IDispatch_Release(val->u.idref.disp);
//         return;
//     case EXPRVAL_STACK_REF:
//     case EXPRVAL_INVALID:
//         return;
//     }
// }
//
// static inline void exprval_set_exception(exprval_t *val, HRESULT hres)
// {
//     val->type = EXPRVAL_INVALID;
//     val->u.hres = hres;
// }
//
// static inline void exprval_set_disp_ref(exprval_t *ref, IDispatch *obj, DISPID id)
// {
//     ref->type = EXPRVAL_IDREF;
// #ifdef __REACTOS__
//     ref->u.idref.disp = obj;
//     IDispatch_AddRef(obj);
// #else
//     IDispatch_AddRef(ref->u.idref.disp = obj);
// #endif
//     ref->u.idref.id = id;
// }
//
// static inline jsval_t steal_ret(call_frame_t *frame)
// {
//     jsval_t r = frame->ret;
//     frame->ret = jsval_undefined();
//     return r;
// }
//
// static inline void clear_acc(script_ctx_t *ctx)
// {
//     jsval_release(ctx->acc);
//     ctx->acc = jsval_undefined();
// }
//
// static inline scope_chain_t *scope_from_dispex(jsdisp_t *dispex)
// {
//     return CONTAINING_RECORD(dispex, scope_chain_t, dispex);
// }
//
// static void scope_destructor(jsdisp_t *dispex)
// {
//     scope_chain_t *scope = scope_from_dispex(dispex);
//
//     if(scope->detached_vars) {
//         struct vars_buffer *vars = scope->detached_vars;
//         unsigned i, cnt = vars->argc;
//
//         release_bytecode(vars->func_code->bytecode);
//         for(i = 0; i < cnt; i++)
//             jsval_release(vars->var[i]);
//         free(vars);
//     }
//
//     if(scope->next)
//         scope_release(scope->next);
//
//     if(scope->obj)
//         IDispatch_Release(scope->obj);
// }
//
// static HRESULT scope_lookup_prop(jsdisp_t *jsdisp, const WCHAR *name, unsigned flags, struct property_info *desc)
// {
//     scope_chain_t *scope = scope_from_dispex(jsdisp);
//
//     return jsdisp_index_lookup(&scope->dispex, name, scope->detached_vars->argc, desc);
// }
//
// static HRESULT scope_prop_get(jsdisp_t *dispex, unsigned idx, jsval_t *r)
// {
//     scope_chain_t *scope = scope_from_dispex(dispex);
//
//     return jsval_copy(scope->detached_vars->var[idx], r);
// }
//
// static HRESULT scope_prop_put(jsdisp_t *dispex, unsigned idx, jsval_t val)
// {
//     scope_chain_t *scope = scope_from_dispex(dispex);
//     jsval_t copy, *ref;
//     HRESULT hres;
//
//     hres = jsval_copy(val, &copy);
//     if(FAILED(hres))
//         return hres;
//
//     ref = &scope->detached_vars->var[idx];
//     jsval_release(*ref);
//     *ref = copy;
//     return S_OK;
// }
//
// static HRESULT scope_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     scope_chain_t *scope = scope_from_dispex(dispex);
//     jsdisp_t *jsobj;
//     HRESULT hres;
//
//     if(scope->detached_vars) {
//         struct vars_buffer *vars = scope->detached_vars;
//         unsigned i, cnt = vars->argc;
//
//         for(i = 0; i < cnt; i++) {
//             hres = gc_process_linked_val(gc_ctx, op, dispex, &vars->var[i]);
//             if(FAILED(hres))
//                 return hres;
//         }
//     }
//
//     if(scope->next) {
//         hres = gc_process_linked_obj(gc_ctx, op, dispex, &scope->next->dispex, (void**)&scope->next);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if(op == GC_TRAVERSE_UNLINK) {
//         IDispatch *obj = scope->obj;
//         if(obj) {
//             scope->obj = NULL;
//             IDispatch_Release(obj);
//         }
//         return S_OK;
//     }
//
//     return scope->obj && (jsobj = to_jsdisp(scope->obj)) ? gc_process_linked_obj(gc_ctx, op, dispex, jsobj, (void**)&scope->obj) : S_OK;
// }
//
// static const builtin_info_t scope_info = {
//     JSCLASS_NONE,
//     .destructor  = scope_destructor,
//     .lookup_prop = scope_lookup_prop,
//     .prop_get    = scope_prop_get,
//     .prop_put    = scope_prop_put,
//     .gc_traverse = scope_gc_traverse
// };
//
// static HRESULT scope_push(script_ctx_t *ctx, scope_chain_t *scope, IDispatch *obj, scope_chain_t **ret)
// {
//     scope_chain_t *new_scope;
//     HRESULT hres;
//
//     new_scope = calloc(1, sizeof(scope_chain_t));
//     if(!new_scope)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex(&new_scope->dispex, ctx, &scope_info, NULL);
//     if(FAILED(hres)) {
//         free(new_scope);
//         return hres;
//     }
//
//     if (obj)
//         IDispatch_AddRef(obj);
//     new_scope->obj = obj;
//     new_scope->frame = NULL;
//     new_scope->next = scope ? scope_addref(scope) : NULL;
//     new_scope->scope_index = 0;
//
//     *ret = new_scope;
//     return S_OK;
// }
//
// static void scope_pop(scope_chain_t **scope)
// {
//     scope_chain_t *tmp;
//
//     tmp = *scope;
//     *scope = tmp->next;
//     scope_release(tmp);
// }
//
// static HRESULT disp_get_id(script_ctx_t *ctx, IDispatch *disp, const WCHAR *name, BSTR name_bstr, DWORD flags, DISPID *id)
// {
//     IDispatchEx *dispex;
//     jsdisp_t *jsdisp;
//     BSTR bstr;
//     HRESULT hres;
//
//     jsdisp = to_jsdisp(disp);
//     if(jsdisp)
//         return jsdisp_get_id(jsdisp, name, flags, id);
//
//     if(name_bstr) {
//         bstr = name_bstr;
//     }else {
//         bstr = SysAllocString(name);
//         if(!bstr)
//             return E_OUTOFMEMORY;
//     }
//
//     *id = 0;
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(SUCCEEDED(hres)) {
//         hres = IDispatchEx_GetDispID(dispex, bstr, make_grfdex(ctx, flags|fdexNameCaseSensitive), id);
//         IDispatchEx_Release(dispex);
//     }else {
//         TRACE("using IDispatch\n");
//         hres = IDispatch_GetIDsOfNames(disp, &IID_NULL, &bstr, 1, 0, id);
//     }
//
//     if(name_bstr != bstr)
//         SysFreeString(bstr);
//     return hres;
// }
//
// static HRESULT disp_cmp(IDispatch *disp1, IDispatch *disp2, BOOL *ret)
// {
//     IObjectIdentity *identity;
//     IUnknown *unk1, *unk2;
//     HRESULT hres;
//
//     if(disp1 == disp2) {
//         *ret = TRUE;
//         return S_OK;
//     }
//
//     if(!disp1 || !disp2) {
//         *ret = FALSE;
//         return S_OK;
//     }
//
//     unk1 = (IUnknown *)get_host_dispatch(disp1);
//     if(!unk1) {
//         hres = IDispatch_QueryInterface(disp1, &IID_IUnknown, (void**)&unk1);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     unk2 = (IUnknown *)get_host_dispatch(disp2);
//     if(!unk2) {
//         hres = IDispatch_QueryInterface(disp2, &IID_IUnknown, (void**)&unk2);
//         if(FAILED(hres)) {
//             IUnknown_Release(unk1);
//             return hres;
//         }
//     }
//
//     if(unk1 == unk2) {
//         *ret = TRUE;
//     }else {
//         hres = IUnknown_QueryInterface(unk1, &IID_IObjectIdentity, (void**)&identity);
//         if(SUCCEEDED(hres)) {
//             hres = IObjectIdentity_IsEqualObject(identity, unk2);
//             IObjectIdentity_Release(identity);
//             *ret = hres == S_OK;
//         }else {
//             *ret = FALSE;
//         }
//     }
//
//     IUnknown_Release(unk1);
//     IUnknown_Release(unk2);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.9.6 */
// HRESULT jsval_strict_equal(jsval_t lval, jsval_t rval, BOOL *ret)
// {
//     jsval_type_t type = jsval_type(lval);
//
//     TRACE("\n");
//
//     if(type != jsval_type(rval)) {
//         *ret = FALSE;
//         return S_OK;
//     }
//
//     switch(type) {
//     case JSV_UNDEFINED:
//     case JSV_NULL:
//         *ret = TRUE;
//         break;
//     case JSV_OBJECT:
//         return disp_cmp(get_object(lval), get_object(rval), ret);
//     case JSV_STRING:
//         *ret = jsstr_eq(get_string(lval), get_string(rval));
//         break;
//     case JSV_NUMBER:
//         *ret = get_number(lval) == get_number(rval);
//         break;
//     case JSV_BOOL:
//         *ret = !get_bool(lval) == !get_bool(rval);
//         break;
//     case JSV_VARIANT:
//         WARN("VARIANT type, returning false\n");
//         *ret = FALSE;
//         return S_OK;
//     }
//
//     return S_OK;
// }
//
// static HRESULT alloc_detached_vars(script_ctx_t *ctx, call_frame_t *frame, scope_chain_t *scope)
// {
//     function_code_t *func = frame->function;
//     unsigned i, argc;
//
//     argc = (scope == frame->base_scope) ? max(frame->argc, func->param_cnt) : 0;
//     if(!argc)
//         return S_OK;
//
//     if(!(scope->detached_vars = malloc(FIELD_OFFSET(struct vars_buffer, var[argc]))))
//         return E_OUTOFMEMORY;
//     scope->detached_vars->argc = argc;
//     scope->detached_vars->func_code = func;
//     bytecode_addref(func->bytecode);
//
//     for(i = 0; i < argc; i++) {
//         scope->detached_vars->var[i] = ctx->stack[frame->arguments_off + i];
//         ctx->stack[frame->arguments_off + i] = jsval_undefined();
//     }
//
//     return S_OK;
// }
//
// static HRESULT detach_scope(script_ctx_t *ctx, call_frame_t *frame, scope_chain_t *scope)
// {
//     function_code_t *func = frame->function;
//     unsigned int i, index;
//     jsdisp_t *jsobj;
//     HRESULT hres;
//
//     if (!scope->frame)
//         return S_OK;
//
//     assert(scope->frame == frame);
//     scope->frame = NULL;
//
//     hres = alloc_detached_vars(ctx, frame, scope);
//     if (FAILED(hres))
//         return hres;
//
//     if (!scope->obj)
//     {
//         if (FAILED(hres = create_dispex(ctx, NULL, NULL, &jsobj)))
//             return hres;
//         scope->obj = to_disp(jsobj);
//     }
//     else
//         jsobj = as_jsdisp(scope->obj);
//
//     if (scope == frame->base_scope && func->name && func->local_ref == INVALID_LOCAL_REF &&
//         ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//         jsdisp_propput_name(jsobj, func->name, jsval_obj(frame->function_instance));
//
//     index = scope->scope_index;
//     for(i = 0; i < frame->function->local_scopes[index].locals_cnt; i++)
//     {
//         WCHAR *name = frame->function->local_scopes[index].locals[i].name;
//         int ref = frame->function->local_scopes[index].locals[i].ref;
//
//         if (ref < 0)
//             continue;
//         if (FAILED(hres = jsdisp_propput_name(jsobj, name, ctx->stack[local_off(frame, ref)])))
//             return hres;
//         if (scope != frame->base_scope && frame->function->variables[ref].func_id != -1
//                 && FAILED(hres = jsdisp_propput_name(frame->variable_obj, name, ctx->stack[local_off(frame, ref)])))
//             return hres;
//     }
//     return S_OK;
// }
//
// static HRESULT detach_scope_chain(script_ctx_t *ctx, call_frame_t *frame, scope_chain_t *scope)
// {
//     HRESULT hres;
//
//     if (scope != frame->base_scope && FAILED(hres = detach_scope_chain(ctx, frame, scope->next)))
//         return hres;
//     return detach_scope(ctx, frame, scope);
// }
//
// /*
//  * Transfers local variables from stack to variable object.
//  * It's slow, so we want to avoid it as much as possible.
//  */
// static HRESULT detach_variable_object(script_ctx_t *ctx, call_frame_t *frame, BOOL from_release)
// {
//     HRESULT hres;
//
//     if(!frame->base_scope || !frame->base_scope->frame)
//         return S_OK;
//
//     TRACE("detaching %p\n", frame);
//
//     assert(frame == frame->base_scope->frame);
//     assert(to_disp(frame->variable_obj) == frame->base_scope->obj);
//
//     if(!from_release && !frame->arguments_obj) {
//         hres = setup_arguments_object(ctx, frame);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     TRACE("detaching scope chain %p, frame %p.\n", ctx->call_ctx->scope, frame);
//     return detach_scope_chain(ctx, frame, ctx->call_ctx->scope);
// }
//
// static BOOL lookup_global_members(script_ctx_t *ctx, BSTR identifier, exprval_t *ret)
// {
//     named_item_t *item;
//     DISPID id;
//     HRESULT hres;
//
//     LIST_FOR_EACH_ENTRY(item, &ctx->named_items, named_item_t, entry) {
//         if(item->flags & SCRIPTITEM_GLOBALMEMBERS) {
//             hres = disp_get_id(ctx, item->disp, identifier, identifier, 0, &id);
//             if(SUCCEEDED(hres)) {
//                 if(ret)
//                     exprval_set_disp_ref(ret, item->disp, id);
//                 return TRUE;
//             }
//         }
//     }
//
//     return FALSE;
// }
//
// IDispatch *lookup_global_host(script_ctx_t *ctx)
// {
//     IDispatch *disp = NULL;
//     named_item_t *item;
//
//     LIST_FOR_EACH_ENTRY(item, &ctx->named_items, named_item_t, entry) {
//         if(!(item->flags & SCRIPTITEM_GLOBALMEMBERS)) continue;
//         disp = item->disp;
//         break;
//     }
//     if(!disp) disp = to_disp(ctx->global);
//
//     return disp;
// }
//
// static int __cdecl local_ref_cmp(const void *key, const void *ref)
// {
//     return wcscmp((const WCHAR*)key, ((const local_ref_t*)ref)->name);
// }
//
// local_ref_t *lookup_local(const function_code_t *function, const WCHAR *identifier, unsigned int scope)
// {
//     return bsearch(identifier, function->local_scopes[scope].locals, function->local_scopes[scope].locals_cnt,
//             sizeof(*function->local_scopes[scope].locals), local_ref_cmp);
// }
//
// /* ECMA-262 3rd Edition    10.1.4 */
// static HRESULT identifier_eval(script_ctx_t *ctx, BSTR identifier, exprval_t *ret)
// {
//     scope_chain_t *scope;
//     named_item_t *item;
//     DISPID id = 0;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_w(identifier));
//
//     if(ctx->call_ctx) {
//         for(scope = ctx->call_ctx->scope; scope; scope = scope->next) {
//             if(scope->frame) {
//                 function_code_t *func = scope->frame->function;
//                 local_ref_t *ref = lookup_local(func, identifier, scope->scope_index);
//
//                 if(ref) {
//                     ret->type = EXPRVAL_STACK_REF;
//                     ret->u.off = local_off(scope->frame, ref->ref);
//                     TRACE("returning ref %d for %d\n", ret->u.off, ref->ref);
//                     return S_OK;
//                 }
//
//                 if(!wcscmp(identifier, L"arguments")) {
//                     hres = detach_variable_object(ctx, scope->frame, FALSE);
//                     if(FAILED(hres))
//                         return hres;
//                 }
//
//                 /* ECMA-262 5.1 Edition    13 */
//                 if(func->name && ctx->version >= SCRIPTLANGUAGEVERSION_ES5 &&
//                    func->local_ref == INVALID_LOCAL_REF && !wcscmp(identifier, func->name)) {
//                     TRACE("returning a function from scope chain\n");
//                     ret->type = EXPRVAL_JSVAL;
//                     ret->u.val = jsval_obj(jsdisp_addref(scope->frame->function_instance));
//                     return S_OK;
//                 }
//             }else if((hres = get_detached_var_dispid(scope, identifier, &id)) != DISP_E_UNKNOWNNAME) {
//                 if(SUCCEEDED(hres))
//                     exprval_set_disp_ref(ret, to_disp(&scope->dispex), id);
//                 return hres;
//             }
//
//             if (!scope->obj)
//                 continue;
//
//             hres = disp_get_id(ctx, scope->obj, identifier, identifier, fdexNameImplicit, &id);
//             if(SUCCEEDED(hres)) {
//                 exprval_set_disp_ref(ret, scope->obj, id);
//                 return S_OK;
//             }
//         }
//
//         item = ctx->call_ctx->bytecode->named_item;
//         if(item) {
//             hres = jsdisp_get_id(item->script_obj, identifier, 0, &id);
//             if(SUCCEEDED(hres)) {
//                 exprval_set_disp_ref(ret, to_disp(item->script_obj), id);
//                 return S_OK;
//             }
//             if(!(item->flags & SCRIPTITEM_CODEONLY)) {
//                 hres = disp_get_id(ctx, item->disp, identifier, identifier, 0, &id);
//                 if(SUCCEEDED(hres)) {
//                     exprval_set_disp_ref(ret, item->disp, id);
//                     return S_OK;
//                 }
//             }
//         }
//     }
//
//     hres = jsdisp_get_id(ctx->global, identifier, 0, &id);
//     if(SUCCEEDED(hres)) {
//         exprval_set_disp_ref(ret, to_disp(ctx->global), id);
//         return S_OK;
//     }
//
//     item = lookup_named_item(ctx, identifier, SCRIPTITEM_ISVISIBLE);
//     if(item) {
//         IDispatch_AddRef(item->disp);
//         ret->type = EXPRVAL_JSVAL;
//         ret->u.val = jsval_disp(item->disp);
//         return S_OK;
//     }
//
//     if(lookup_global_members(ctx, identifier, ret))
//         return S_OK;
//
//     exprval_set_exception(ret, JS_E_UNDEFINED_VARIABLE);
//     return S_OK;
// }
//
// static inline BSTR get_op_bstr(script_ctx_t *ctx, int i)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     return frame->bytecode->instrs[frame->ip].u.arg[i].bstr;
// }
//
// static inline unsigned get_op_uint(script_ctx_t *ctx, int i)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     return frame->bytecode->instrs[frame->ip].u.arg[i].uint;
// }
//
// static inline unsigned get_op_int(script_ctx_t *ctx, int i)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     return frame->bytecode->instrs[frame->ip].u.arg[i].lng;
// }
//
// static inline jsstr_t *get_op_str(script_ctx_t *ctx, int i)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     return frame->bytecode->instrs[frame->ip].u.arg[i].str;
// }
//
// static inline double get_op_double(script_ctx_t *ctx)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     return frame->bytecode->instrs[frame->ip].u.dbl;
// }
//
// static inline void jmp_next(script_ctx_t *ctx)
// {
//     ctx->call_ctx->ip++;
// }
//
// static inline void jmp_abs(script_ctx_t *ctx, unsigned dst)
// {
//     ctx->call_ctx->ip = dst;
// }
//
// /* ECMA-262 3rd Edition    12.6.4 */
// static HRESULT interp_forin(script_ctx_t *ctx)
// {
//     const HRESULT arg = get_op_uint(ctx, 0);
//     IDispatch *obj = NULL;
//     IDispatchEx *dispex;
//     exprval_t prop_ref;
//     DISPID id;
//     BSTR name = NULL;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     assert(is_number(stack_top(ctx)));
//     id = get_number(stack_top(ctx));
//
//     if(!stack_topn_exprval(ctx, 1, &prop_ref)) {
//         FIXME("invalid ref: %08lx\n", prop_ref.u.hres);
//         return E_FAIL;
//     }
//
//     if(is_object_instance(stack_topn(ctx, 3)))
//         obj = get_object(stack_topn(ctx, 3));
//
//     if(obj) {
//         hres = IDispatch_QueryInterface(obj, &IID_IDispatchEx, (void**)&dispex);
//         if(SUCCEEDED(hres)) {
//             hres = IDispatchEx_GetNextDispID(dispex, fdexEnumDefault, id, &id);
//             if(hres == S_OK)
//                 hres = IDispatchEx_GetMemberName(dispex, id, &name);
//             IDispatchEx_Release(dispex);
//             if(FAILED(hres))
//                 return hres;
//         }else {
//             TRACE("No IDispatchEx\n");
//         }
//     }
//
//     if(name) {
//         jsstr_t *str;
//
//         str = jsstr_alloc_len(name, SysStringLen(name));
//         SysFreeString(name);
//         if(!str)
//             return E_OUTOFMEMORY;
//
//         stack_pop(ctx);
//         stack_push(ctx, jsval_number(id)); /* safe, just after pop() */
//
//         hres = exprval_propput(ctx, &prop_ref, jsval_string(str));
//         jsstr_release(str);
//         if(FAILED(hres))
//             return hres;
//
//         jmp_next(ctx);
//     }else {
//         stack_popn(ctx, 4);
//         jmp_abs(ctx, arg);
//     }
//     return S_OK;
// }
//
// static HRESULT scope_init_locals(script_ctx_t *ctx)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     unsigned int i, off, index;
//     scope_chain_t *scope;
//     BOOL detached_vars;
//     jsdisp_t *jsobj;
//     HRESULT hres;
//
//     scope = frame->scope;
//     index = scope->scope_index;
//     detached_vars = !(frame->base_scope && frame->base_scope->frame);
//
//     if (!detached_vars)
//     {
//         assert(frame->base_scope->frame == frame);
//         frame->scope->frame = ctx->call_ctx;
//     }
//     else if (!scope->obj)
//     {
//         if (FAILED(hres = create_dispex(ctx, NULL, NULL, &jsobj)))
//             return hres;
//         scope->obj = to_disp(jsobj);
//     }
//     else
//         jsobj = as_jsdisp(scope->obj);
//
//     for(i = 0; i < frame->function->local_scopes[index].locals_cnt; i++)
//     {
//         WCHAR *name = frame->function->local_scopes[index].locals[i].name;
//         int ref = frame->function->local_scopes[index].locals[i].ref;
//         jsdisp_t *func_obj;
//         jsval_t val;
//
//         if (frame->function->variables[ref].func_id != -1)
//         {
//             TRACE("function %s %d\n", debugstr_w(name), i);
//
//             if (FAILED(hres = create_source_function(ctx, frame->bytecode, frame->function->funcs
//                     + frame->function->variables[ref].func_id, ctx->call_ctx->scope, &func_obj)))
//                 return hres;
//             val = jsval_obj(func_obj);
//             if (detached_vars && FAILED(hres = jsdisp_propput_name(frame->variable_obj, name, jsval_obj(func_obj))))
//             {
//                 jsdisp_release(func_obj);
//                 return hres;
//             }
//         }
//         else
//         {
//             val = jsval_undefined();
//         }
//
//         if (detached_vars)
//         {
//             hres = jsdisp_propput_name(jsobj, name, val);
//             jsval_release(val);
//             if (FAILED(hres))
//                 return hres;
//         }
//         else
//         {
//             off = local_off(frame, ref);
//             jsval_release(ctx->stack[off]);
//             ctx->stack[off] = val;
//         }
//     }
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    12.10 */
// static HRESULT interp_push_with_scope(script_ctx_t *ctx)
// {
//     IDispatch *disp;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = to_object(ctx, v, &disp);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     hres = scope_push(ctx, ctx->call_ctx->scope, disp, &ctx->call_ctx->scope);
//     IDispatch_Release(disp);
//     return hres;
// }
//
// /* ECMA-262 10th Edition   13.3.1 */
// static HRESULT interp_push_block_scope(script_ctx_t *ctx)
// {
//     unsigned int scope_index = get_op_uint(ctx, 0);
//     call_frame_t *frame = ctx->call_ctx;
//     HRESULT hres;
//
//     TRACE("scope_index %u.\n", scope_index);
//
//     hres = scope_push(ctx, ctx->call_ctx->scope, NULL, &frame->scope);
//
//     if (FAILED(hres) || !scope_index)
//         return hres;
//
//     frame->scope->scope_index = scope_index;
//
//     return scope_init_locals(ctx);
// }
//
// /* ECMA-262 3rd Edition    12.10 */
// static HRESULT interp_pop_scope(script_ctx_t *ctx)
// {
//     TRACE("\n");
//
//     if(ctx->call_ctx->scope->dispex.ref > 1) {
//         HRESULT hres = detach_variable_object(ctx, ctx->call_ctx, FALSE);
//         if(FAILED(hres))
//             ERR("Failed to detach variable object: %08lx\n", hres);
//     }
//
//     scope_pop(&ctx->call_ctx->scope);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    12.13 */
// static HRESULT interp_case(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     jsval_t v;
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = jsval_strict_equal(stack_top(ctx), v, &b);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     if(b) {
//         stack_popn(ctx, 1);
//         jmp_abs(ctx, arg);
//     }else {
//         jmp_next(ctx);
//     }
//     return S_OK;
// }
//
// static void set_error_value(script_ctx_t *ctx, jsval_t value)
// {
//     jsexcept_t *ei = ctx->ei;
//     jsdisp_t *obj;
//
//     reset_ei(ei);
//     ei->error = JS_E_EXCEPTION_THROWN;
//     ei->valid_value = TRUE;
//     ei->value = value;
//
//     if(is_object_instance(value) && (obj = to_jsdisp(get_object(value)))) {
//         UINT32 number;
//         jsstr_t *str;
//         jsval_t v;
//         HRESULT hres;
//
//         /* FIXME: We should check if object is an error instance */
//
//         hres = jsdisp_propget_name(obj, L"number", &v);
//         if(SUCCEEDED(hres)) {
//             hres = to_uint32(ctx, v, &number);
//             if(SUCCEEDED(hres))
//                 ei->error = FAILED(number) ? number : E_FAIL;
//             jsval_release(v);
//         }
//
//         hres = jsdisp_propget_name(obj, L"description", &v);
//         if(SUCCEEDED(hres)) {
//             hres = to_string(ctx, v, &str);
//             if(SUCCEEDED(hres))
//                 ei->message = str;
//             jsval_release(v);
//         }
//     }
// }
//
// /* ECMA-262 3rd Edition    12.13 */
// static HRESULT interp_throw(script_ctx_t *ctx)
// {
//     TRACE("\n");
//
//     set_error_value(ctx, stack_pop(ctx));
//     return DISP_E_EXCEPTION;
// }
//
// static HRESULT interp_throw_ref(script_ctx_t *ctx)
// {
//     const HRESULT arg = get_op_uint(ctx, 0);
//
//     TRACE("%08lx\n", arg);
//
//     return arg;
// }
//
// static HRESULT interp_throw_type(script_ctx_t *ctx)
// {
//     const HRESULT hres = get_op_uint(ctx, 0);
//     jsstr_t *str = get_op_str(ctx, 1);
//     const WCHAR *ptr;
//
//     TRACE("%08lx %s\n", hres, debugstr_jsstr(str));
//
//     ptr = jsstr_flatten(str);
//     return ptr ? throw_error(ctx, hres, ptr) : E_OUTOFMEMORY;
// }
//
// /* ECMA-262 3rd Edition    12.14 */
// static HRESULT interp_push_except(script_ctx_t *ctx)
// {
//     const unsigned catch_off = get_op_uint(ctx, 0);
//     const unsigned finally_off = get_op_uint(ctx, 1);
//     call_frame_t *frame = ctx->call_ctx;
//     except_frame_t *except;
//
//     TRACE("\n");
//
//     except = malloc(sizeof(*except));
//     if(!except)
//         return E_OUTOFMEMORY;
//
//     except->stack_top = ctx->stack_top;
//     except->scope = frame->scope;
//     except->catch_off = catch_off;
//     except->finally_off = finally_off;
//     except->next = frame->except_frame;
//     frame->except_frame = except;
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    12.14 */
// static HRESULT interp_pop_except(script_ctx_t *ctx)
// {
//     const unsigned ret_off = get_op_uint(ctx, 0);
//     call_frame_t *frame = ctx->call_ctx;
//     except_frame_t *except;
//     unsigned finally_off;
//
//     TRACE("%u\n", ret_off);
//
//     except = frame->except_frame;
//     assert(except != NULL);
//
//     finally_off = except->finally_off;
//     frame->except_frame = except->next;
//     free(except);
//
//     if(finally_off) {
//         HRESULT hres;
//
//         hres = stack_push(ctx, jsval_number(ret_off));
//         if(FAILED(hres))
//             return hres;
//         hres = stack_push(ctx, jsval_bool(TRUE));
//         if(FAILED(hres))
//             return hres;
//         frame->ip = finally_off;
//     }else {
//         frame->ip = ret_off;
//     }
//
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    12.14 */
// static HRESULT interp_end_finally(script_ctx_t *ctx)
// {
//     call_frame_t *frame = ctx->call_ctx;
//     jsval_t v;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     assert(is_bool(v));
//
//     if(!get_bool(v)) {
//         TRACE("passing exception\n");
//
//         set_error_value(ctx, stack_pop(ctx));
//         return DISP_E_EXCEPTION;
//     }
//
//     v = stack_pop(ctx);
//     assert(is_number(v));
//     frame->ip = get_number(v);
//     return S_OK;
// }
//
// static HRESULT interp_enter_catch(script_ctx_t *ctx)
// {
//     const BSTR ident = get_op_bstr(ctx, 0);
//     jsdisp_t *scope_obj;
//     jsval_t v;
//     HRESULT hres;
//
//     hres = create_dispex(ctx, NULL, NULL, &scope_obj);
//     if(FAILED(hres))
//         return hres;
//
//     v = stack_pop(ctx);
//     hres = jsdisp_propput_name(scope_obj, ident, v);
//     jsval_release(v);
//     if(SUCCEEDED(hres))
//         hres = scope_push(ctx, ctx->call_ctx->scope, to_disp(scope_obj), &ctx->call_ctx->scope);
//     jsdisp_release(scope_obj);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    13 */
// static HRESULT interp_func(script_ctx_t *ctx)
// {
//     unsigned func_idx = get_op_uint(ctx, 0);
//     call_frame_t *frame = ctx->call_ctx;
//     jsdisp_t *dispex;
//     HRESULT hres;
//
//     TRACE("%d\n", func_idx);
//
//     hres = create_source_function(ctx, frame->bytecode, frame->function->funcs+func_idx,
//             frame->scope, &dispex);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_obj(dispex));
// }
//
// /* ECMA-262 3rd Edition    11.2.1 */
// static HRESULT interp_array(script_ctx_t *ctx)
// {
//     jsstr_t *name_str;
//     const WCHAR *name;
//     jsval_t v, namev;
//     IDispatch *obj;
//     DISPID id;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     namev = stack_pop(ctx);
//
//     hres = stack_pop_object(ctx, &obj);
//     if(FAILED(hres)) {
//         jsval_release(namev);
//         return hres;
//     }
//
//     hres = to_flat_string(ctx, namev, &name_str, &name);
//     jsval_release(namev);
//     if(FAILED(hres)) {
//         IDispatch_Release(obj);
//         return hres;
//     }
//
//     hres = disp_get_id(ctx, obj, name, NULL, 0, &id);
//     jsstr_release(name_str);
//     if(SUCCEEDED(hres)) {
//         hres = disp_propget(ctx, obj, id, &v);
//     }else if(hres == DISP_E_UNKNOWNNAME) {
//         v = jsval_undefined();
//         hres = S_OK;
//     }
//     IDispatch_Release(obj);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, v);
// }
//
// /* ECMA-262 3rd Edition    11.2.1 */
// static HRESULT interp_member(script_ctx_t *ctx)
// {
//     const BSTR arg = get_op_bstr(ctx, 0);
//     IDispatch *obj;
//     jsval_t v;
//     DISPID id;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_object(ctx, &obj);
//     if(FAILED(hres))
//         return hres;
//
//     hres = disp_get_id(ctx, obj, arg, arg, 0, &id);
//     if(SUCCEEDED(hres)) {
//         hres = disp_propget(ctx, obj, id, &v);
//     }else if(hres == DISP_E_UNKNOWNNAME) {
//         v = jsval_undefined();
//         hres = S_OK;
//     }
//     IDispatch_Release(obj);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, v);
// }
//
// /* ECMA-262 3rd Edition    11.2.1 */
// static HRESULT interp_memberid(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     jsval_t objv, namev;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     IDispatch *obj;
//     exprval_t ref;
//     DISPID id;
//     HRESULT hres;
//
//     TRACE("%x\n", arg);
//
//     namev = stack_pop(ctx);
//     objv = stack_pop(ctx);
//
//     hres = to_object(ctx, objv, &obj);
//     jsval_release(objv);
//     if(SUCCEEDED(hres)) {
//         hres = to_flat_string(ctx, namev, &name_str, &name);
//         if(FAILED(hres))
//             IDispatch_Release(obj);
//     }
//     jsval_release(namev);
//     if(FAILED(hres))
//         return hres;
//
//     hres = disp_get_id(ctx, obj, name, NULL, arg, &id);
//     jsstr_release(name_str);
//     if(SUCCEEDED(hres)) {
//         ref.type = EXPRVAL_IDREF;
//         ref.u.idref.disp = obj;
//         ref.u.idref.id = id;
//     }else {
//         IDispatch_Release(obj);
//         if(hres == DISP_E_UNKNOWNNAME && !(arg & fdexNameEnsure)) {
//             exprval_set_exception(&ref, JS_E_INVALID_PROPERTY);
//             hres = S_OK;
//         }else {
//             ERR("failed %08lx\n", hres);
//             return hres;
//         }
//     }
//
//     return stack_push_exprval(ctx, &ref);
// }
//
// /* ECMA-262 3rd Edition    11.2.1 */
// static HRESULT interp_refval(script_ctx_t *ctx)
// {
//     exprval_t ref;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!stack_topn_exprval(ctx, 0, &ref))
//         return JS_E_ILLEGAL_ASSIGN;
//
//     hres = exprval_propget(ctx, &ref, &v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, v);
// }
//
// /* ECMA-262 3rd Edition    11.2.2 */
// static HRESULT interp_new(script_ctx_t *ctx)
// {
//     const unsigned argc = get_op_uint(ctx, 0);
//     jsval_t constr;
//
//     TRACE("%d\n", argc);
//
//     constr = stack_topn(ctx, argc);
//
//     /* NOTE: Should use to_object here */
//
//     if(is_null(constr))
//         return is_null_disp(constr) ? JS_E_INVALID_PROPERTY : JS_E_OBJECT_EXPECTED;
//     if(!is_object_instance(constr))
//         return JS_E_INVALID_ACTION;
//
//     clear_acc(ctx);
//     return disp_call_value(ctx, get_object(constr), jsval_undefined(), DISPATCH_CONSTRUCT | DISPATCH_JSCRIPT_CALLEREXECSSOURCE,
//                            argc, stack_args(ctx, argc), &ctx->acc);
// }
//
// /* ECMA-262 3rd Edition    11.2.3 */
// static HRESULT interp_call(script_ctx_t *ctx)
// {
//     const unsigned argn = get_op_uint(ctx, 0);
//     const int do_ret = get_op_int(ctx, 1);
//     jsval_t obj;
//
//     TRACE("%d %d\n", argn, do_ret);
//
//     obj = stack_topn(ctx, argn);
//     if(!is_object_instance(obj))
//         return JS_E_INVALID_PROPERTY;
//
//     clear_acc(ctx);
//     return disp_call_value(ctx, get_object(obj), jsval_undefined(), DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE,
//                            argn, stack_args(ctx, argn), do_ret ? &ctx->acc : NULL);
// }
//
// /* ECMA-262 3rd Edition    11.2.3 */
// static HRESULT interp_call_member(script_ctx_t *ctx)
// {
//     const unsigned argn = get_op_uint(ctx, 0);
//     const int do_ret = get_op_int(ctx, 1);
//     exprval_t ref;
//
//     TRACE("%d %d\n", argn, do_ret);
//
//     if(!stack_topn_exprval(ctx, argn, &ref))
//         return ref.u.hres;
//
//     clear_acc(ctx);
//     return exprval_call(ctx, &ref, DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE,
//             argn, stack_args(ctx, argn), do_ret ? &ctx->acc : NULL);
// }
//
// /* ECMA-262 5th Edition 15.1.2.1.1 */
// static HRESULT interp_call_eval(script_ctx_t *ctx)
// {
//     const unsigned argn = get_op_uint(ctx, 0);
//     const int do_ret = get_op_int(ctx, 1);
//     HRESULT hres = S_OK;
//     exprval_t exprval;
//     jsdisp_t *jsdisp;
//     BSTR identifier;
//     jsval_t v;
//
//     TRACE("%d %d\n", argn, do_ret);
//
//     identifier = SysAllocString(L"eval");
//     hres = identifier_eval(ctx, identifier, &exprval);
//     SysFreeString(identifier);
//     if(FAILED(hres))
//         return hres;
//
//     clear_acc(ctx);
//     hres = exprval_propget(ctx, &exprval, &v);
//     if(SUCCEEDED(hres)) {
//         if(is_object_instance(v) && (jsdisp = to_jsdisp(get_object(v))) && jsdisp->ctx == ctx && is_builtin_eval_func(jsdisp))
//             hres = builtin_eval(ctx, ctx->call_ctx, DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE,
//                                 argn, stack_args(ctx, argn), do_ret ? &ctx->acc : NULL);
//         else
//             hres = exprval_call(ctx, &exprval, DISPATCH_METHOD | DISPATCH_JSCRIPT_CALLEREXECSSOURCE,
//                                 argn, stack_args(ctx, argn), do_ret ? &ctx->acc : NULL);
//         jsval_release(v);
//     }
//     exprval_release(&exprval);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    11.1.1 */
// static HRESULT interp_this(script_ctx_t *ctx)
// {
//     IDispatch *this_obj = ctx->call_ctx->this_obj;
//
//     TRACE("\n");
//
//     if(!this_obj) {
//         named_item_t *item = ctx->call_ctx->bytecode->named_item;
//
//         if(item)
//             this_obj = (item->flags & SCRIPTITEM_CODEONLY) ? to_disp(item->script_obj) : item->disp;
//         else
//             this_obj = lookup_global_host(ctx);
//     }
//
//     IDispatch_AddRef(this_obj);
//     return stack_push(ctx, jsval_disp(this_obj));
// }
//
// static HRESULT interp_identifier_ref(script_ctx_t *ctx, BSTR identifier, unsigned flags)
// {
//     exprval_t exprval;
//     HRESULT hres;
//
//     hres = identifier_eval(ctx, identifier, &exprval);
//     if(FAILED(hres))
//         return hres;
//
//     if(exprval.type == EXPRVAL_INVALID && (flags & fdexNameEnsure)) {
//         jsdisp_t *script_obj = ctx->global;
//         DISPID id;
//
//         if(ctx->call_ctx->bytecode->named_item)
//             script_obj = ctx->call_ctx->bytecode->named_item->script_obj;
//
//         hres = jsdisp_get_id(script_obj, identifier, fdexNameEnsure, &id);
//         if(FAILED(hres))
//             return hres;
//
//         exprval_set_disp_ref(&exprval, to_disp(script_obj), id);
//     }
//
//     if(exprval.type == EXPRVAL_INVALID ||
//        (exprval.type == EXPRVAL_JSVAL && ctx->version < SCRIPTLANGUAGEVERSION_ES5)) {
//         WARN("invalid ref\n");
//         exprval_release(&exprval);
//         exprval_set_exception(&exprval, JS_E_OBJECT_EXPECTED);
//     }
//
//     return stack_push_exprval(ctx, &exprval);
// }
//
// static HRESULT identifier_value(script_ctx_t *ctx, BSTR identifier)
// {
//     exprval_t exprval;
//     jsval_t v;
//     HRESULT hres;
//
//     hres = identifier_eval(ctx, identifier, &exprval);
//     if(FAILED(hres))
//         return hres;
//
//     if(exprval.type == EXPRVAL_INVALID)
//         return throw_error(ctx, exprval.u.hres, identifier);
//
//     hres = exprval_to_value(ctx, &exprval, &v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, v);
// }
//
// static HRESULT interp_local_ref(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//     const unsigned flags = get_op_uint(ctx, 1);
//     call_frame_t *frame = ctx->call_ctx;
//     exprval_t ref;
//
//     TRACE("%s\n", debugstr_w(local_name(frame, arg)));
//
//     if(!frame->base_scope || !frame->base_scope->frame)
//         return interp_identifier_ref(ctx, local_name(frame, arg), flags);
//
//     ref.type = EXPRVAL_STACK_REF;
//     ref.u.off = local_off(frame, arg);
//     return stack_push_exprval(ctx, &ref);
// }
//
// static HRESULT interp_local(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//     call_frame_t *frame = ctx->call_ctx;
//     jsval_t copy;
//     HRESULT hres;
//
//     if(!frame->base_scope || !frame->base_scope->frame) {
//         TRACE("%s\n", debugstr_w(local_name(frame, arg)));
//         return identifier_value(ctx, local_name(frame, arg));
//     }
//
//     hres = jsval_copy(ctx->stack[local_off(frame, arg)], &copy);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%s: %s\n", debugstr_w(local_name(frame, arg)), debugstr_jsval(copy));
//     return stack_push(ctx, copy);
// }
//
// /* ECMA-262 3rd Edition    10.1.4 */
// static HRESULT interp_ident(script_ctx_t *ctx)
// {
//     const BSTR arg = get_op_bstr(ctx, 0);
//
//     TRACE("%s\n", debugstr_w(arg));
//
//     return identifier_value(ctx, arg);
// }
//
// /* ECMA-262 3rd Edition    10.1.4 */
// static HRESULT interp_identid(script_ctx_t *ctx)
// {
//     const BSTR arg = get_op_bstr(ctx, 0);
//     const unsigned flags = get_op_uint(ctx, 1);
//
//     TRACE("%s %x\n", debugstr_w(arg), flags);
//
//     return interp_identifier_ref(ctx, arg, flags);
// }
//
// /* ECMA-262 3rd Edition    7.8.1 */
// static HRESULT interp_null(script_ctx_t *ctx)
// {
//     TRACE("\n");
//
//     return stack_push(ctx, jsval_null());
// }
//
// /* ECMA-262 3rd Edition    7.8.2 */
// static HRESULT interp_bool(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//
//     TRACE("%s\n", arg ? "true" : "false");
//
//     return stack_push(ctx, jsval_bool(arg));
// }
//
// /* ECMA-262 3rd Edition    7.8.3 */
// static HRESULT interp_int(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//
//     TRACE("%d\n", arg);
//
//     return stack_push(ctx, jsval_number(arg));
// }
//
// /* ECMA-262 3rd Edition    7.8.3 */
// static HRESULT interp_double(script_ctx_t *ctx)
// {
//     const double arg = get_op_double(ctx);
//
//     TRACE("%lf\n", arg);
//
//     return stack_push(ctx, jsval_number(arg));
// }
//
// /* ECMA-262 3rd Edition    7.8.4 */
// static HRESULT interp_str(script_ctx_t *ctx)
// {
//     jsstr_t *str = get_op_str(ctx, 0);
//
//     TRACE("%s\n", debugstr_jsstr(str));
//
//     return stack_push(ctx, jsval_string(jsstr_addref(str)));
// }
//
// /* ECMA-262 3rd Edition    7.8 */
// static HRESULT interp_regexp(script_ctx_t *ctx)
// {
//     jsstr_t *source = get_op_str(ctx, 0);
//     const unsigned flags = get_op_uint(ctx, 1);
//     jsdisp_t *regexp;
//     HRESULT hres;
//
//     TRACE("%s %x\n", debugstr_jsstr(source), flags);
//
//     hres = create_regexp(ctx, source, flags, &regexp);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_obj(regexp));
// }
//
// /* ECMA-262 3rd Edition    11.1.4 */
// static HRESULT interp_carray(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     jsdisp_t *array;
//     HRESULT hres;
//
//     TRACE("%u\n", arg);
//
//     hres = create_array(ctx, arg, &array);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_obj(array));
// }
//
// static HRESULT interp_carray_set(script_ctx_t *ctx)
// {
//     const unsigned index = get_op_uint(ctx, 0);
//     jsval_t value, array;
//     HRESULT hres;
//
//     value = stack_pop(ctx);
//
//     TRACE("[%u] = %s\n", index, debugstr_jsval(value));
//
//     array = stack_top(ctx);
//     assert(is_object_instance(array));
//
//     hres = jsdisp_propput_idx(to_jsdisp(get_object(array)), index, value);
//     jsval_release(value);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    11.1.5 */
// static HRESULT interp_new_obj(script_ctx_t *ctx)
// {
//     jsdisp_t *obj;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = create_object(ctx, NULL, &obj);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_obj(obj));
// }
//
// /* ECMA-262 3rd Edition    11.1.5 */
// static HRESULT interp_obj_prop(script_ctx_t *ctx)
// {
//     jsstr_t *name_arg = get_op_str(ctx, 0);
//     unsigned type = get_op_uint(ctx, 1);
//     const WCHAR *name;
//     jsdisp_t *obj;
//     jsval_t val;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_jsstr(name_arg));
//
//     val = stack_pop(ctx);
//
//     /* FIXME: we should pass it as jsstr_t */
//     name = jsstr_flatten(name_arg);
//
//     assert(is_object_instance(stack_top(ctx)));
//     obj = as_jsdisp(get_object(stack_top(ctx)));
//
//     if(type == PROPERTY_DEFINITION_VALUE) {
//         hres = jsdisp_propput_name(obj, name, val);
//     }else {
//         property_desc_t desc = {PROPF_ENUMERABLE | PROPF_CONFIGURABLE};
//         jsdisp_t *func;
//
//         assert(is_object_instance(val));
//         func = to_jsdisp(get_object(val));
//
//         desc.mask = desc.flags;
//         if(type == PROPERTY_DEFINITION_GETTER) {
//             desc.explicit_getter = TRUE;
//             desc.getter = func;
//         }else {
//             desc.explicit_setter = TRUE;
//             desc.setter = func;
//         }
//
//         hres = jsdisp_define_property(obj, name, &desc);
//     }
//
//     jsval_release(val);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    11.11 */
// static HRESULT interp_cnd_nz(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_boolean(stack_top(ctx), &b);
//     if(FAILED(hres))
//         return hres;
//
//     if(b) {
//         jmp_abs(ctx, arg);
//     }else {
//         stack_popn(ctx, 1);
//         jmp_next(ctx);
//     }
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.11 */
// static HRESULT interp_cnd_z(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_boolean(stack_top(ctx), &b);
//     if(FAILED(hres))
//         return hres;
//
//     if(b) {
//         stack_popn(ctx, 1);
//         jmp_next(ctx);
//     }else {
//         jmp_abs(ctx, arg);
//     }
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.10 */
// static HRESULT interp_or(script_ctx_t *ctx)
// {
//     INT l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_int(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_int(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l|r));
// }
//
// /* ECMA-262 3rd Edition    11.10 */
// static HRESULT interp_xor(script_ctx_t *ctx)
// {
//     INT l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_int(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_int(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l^r));
// }
//
// /* ECMA-262 3rd Edition    11.10 */
// static HRESULT interp_and(script_ctx_t *ctx)
// {
//     INT l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_int(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_int(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l&r));
// }
//
// /* ECMA-262 3rd Edition    11.8.6 */
// static HRESULT interp_instanceof(script_ctx_t *ctx)
// {
//     jsdisp_t *obj, *iter, *tmp = NULL;
//     jsval_t prot, v;
//     BOOL ret = FALSE;
//     HRESULT hres;
//
//     v = stack_pop(ctx);
//     if(!is_object_instance(v)) {
//         jsval_release(v);
//         return JS_E_FUNCTION_EXPECTED;
//     }
//
//     obj = iface_to_jsdisp(get_object(v));
//     IDispatch_Release(get_object(v));
//     if(!obj) {
//         FIXME("non-jsdisp objects not supported\n");
//         return E_FAIL;
//     }
//
//     if(obj->is_constructor) {
//         hres = jsdisp_propget_name(obj, L"prototype", &prot);
//     }else {
//         hres = JS_E_FUNCTION_EXPECTED;
//     }
//     jsdisp_release(obj);
//     if(FAILED(hres))
//         return hres;
//
//     v = stack_pop(ctx);
//
//     if(is_null_disp(v))
//         hres = JS_E_OBJECT_EXPECTED;
//     else if(is_object_instance(prot)) {
//         if(is_object_instance(v))
//             tmp = to_jsdisp(get_object(v));
//         for(iter = tmp; !ret && iter; iter = iter->prototype) {
//             hres = disp_cmp(get_object(prot), to_disp(iter), &ret);
//             if(FAILED(hres))
//                 break;
//         }
//     }else {
//         FIXME("prototype is not an object\n");
//         hres = E_FAIL;
//     }
//
//     jsval_release(prot);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(ret));
// }
//
// /* ECMA-262 3rd Edition    11.8.7 */
// static HRESULT interp_in(script_ctx_t *ctx)
// {
//     const WCHAR *str;
//     jsstr_t *jsstr;
//     jsval_t obj, v;
//     DISPID id = 0;
//     BOOL ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     obj = stack_pop(ctx);
//     if(!is_object_instance(obj)) {
//         jsval_release(obj);
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     v = stack_pop(ctx);
//     hres = to_flat_string(ctx, v, &jsstr, &str);
//     jsval_release(v);
//     if(FAILED(hres)) {
//         IDispatch_Release(get_object(obj));
//         return hres;
//     }
//
//     hres = disp_get_id(ctx, get_object(obj), str, NULL, 0, &id);
//     IDispatch_Release(get_object(obj));
//     jsstr_release(jsstr);
//     if(SUCCEEDED(hres))
//         ret = TRUE;
//     else if(hres == DISP_E_UNKNOWNNAME)
//         ret = FALSE;
//     else
//         return hres;
//
//     return stack_push(ctx, jsval_bool(ret));
// }
//
// /* ECMA-262 3rd Edition    11.6.1 */
// static HRESULT interp_add(script_ctx_t *ctx)
// {
//     jsval_t l, r, lval, rval, ret;
//     HRESULT hres;
//
//     rval = stack_pop(ctx);
//     lval = stack_pop(ctx);
//
//     TRACE("%s + %s\n", debugstr_jsval(lval), debugstr_jsval(rval));
//
//     hres = to_primitive(ctx, lval, &l, NO_HINT);
//     if(SUCCEEDED(hres)) {
//         hres = to_primitive(ctx, rval, &r, NO_HINT);
//         if(FAILED(hres))
//             jsval_release(l);
//     }
//     jsval_release(lval);
//     jsval_release(rval);
//     if(FAILED(hres))
//         return hres;
//
//     if(is_string(l) || is_string(r)) {
//         jsstr_t *lstr, *rstr = NULL;
//
//         hres = to_string(ctx, l, &lstr);
//         if(SUCCEEDED(hres))
//             hres = to_string(ctx, r, &rstr);
//
//         if(SUCCEEDED(hres)) {
//             jsstr_t *ret_str;
//
//             ret_str = jsstr_concat(lstr, rstr);
//             if(ret_str)
//                 ret = jsval_string(ret_str);
//             else
//                 hres = E_OUTOFMEMORY;
//         }
//
//         jsstr_release(lstr);
//         if(rstr)
//             jsstr_release(rstr);
//     }else {
//         double nl, nr;
//
//         hres = to_number(ctx, l, &nl);
//         if(SUCCEEDED(hres)) {
//             hres = to_number(ctx, r, &nr);
//             if(SUCCEEDED(hres))
//                 ret = jsval_number(nl+nr);
//         }
//     }
//
//     jsval_release(r);
//     jsval_release(l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, ret);
// }
//
// /* ECMA-262 3rd Edition    11.6.2 */
// static HRESULT interp_sub(script_ctx_t *ctx)
// {
//     double l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_number(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_number(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l-r));
// }
//
// /* ECMA-262 3rd Edition    11.5.1 */
// static HRESULT interp_mul(script_ctx_t *ctx)
// {
//     double l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_number(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_number(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l*r));
// }
//
// /* ECMA-262 3rd Edition    11.5.2 */
// static HRESULT interp_div(script_ctx_t *ctx)
// {
//     double l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_number(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_number(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l/r));
// }
//
// /* ECMA-262 3rd Edition    11.5.3 */
// static HRESULT interp_mod(script_ctx_t *ctx)
// {
//     double l, r;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_number(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_number(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(fmod(l, r)));
// }
//
// /* ECMA-262 3rd Edition    11.4.2 */
// static HRESULT interp_delete(script_ctx_t *ctx)
// {
//     jsval_t objv, namev;
//     IDispatch *obj;
//     jsstr_t *name;
//     BOOL ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     namev = stack_pop(ctx);
//     objv = stack_pop(ctx);
//
//     hres = to_object(ctx, objv, &obj);
//     jsval_release(objv);
//     if(FAILED(hres)) {
//         jsval_release(namev);
//         return hres;
//     }
//
//     hres = to_string(ctx, namev, &name);
//     jsval_release(namev);
//     if(FAILED(hres)) {
//         IDispatch_Release(obj);
//         return hres;
//     }
//
//     hres = disp_delete_name(ctx, obj, name, &ret);
//     IDispatch_Release(obj);
//     jsstr_release(name);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(ret));
// }
//
// /* ECMA-262 3rd Edition    11.4.2 */
// static HRESULT interp_delete_ident(script_ctx_t *ctx)
// {
//     const BSTR arg = get_op_bstr(ctx, 0);
//     exprval_t exprval;
//     BOOL ret;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_w(arg));
//
//     hres = identifier_eval(ctx, arg, &exprval);
//     if(FAILED(hres))
//         return hres;
//
//     switch(exprval.type) {
//     case EXPRVAL_STACK_REF:
//         ret = FALSE;
//         break;
//     case EXPRVAL_IDREF:
//         hres = disp_delete(exprval.u.idref.disp, exprval.u.idref.id, &ret);
//         IDispatch_Release(exprval.u.idref.disp);
//         if(FAILED(hres))
//             return hres;
//         break;
//     case EXPRVAL_INVALID:
//         ret = TRUE;
//         break;
//     default:
//         FIXME("Unsupported exprval\n");
//         exprval_release(&exprval);
//         return E_NOTIMPL;
//     }
//
//
//     return stack_push(ctx, jsval_bool(ret));
// }
//
// /* ECMA-262 3rd Edition    11.4.2 */
// static HRESULT interp_void(script_ctx_t *ctx)
// {
//     TRACE("\n");
//
//     stack_popn(ctx, 1);
//     return stack_push(ctx, jsval_undefined());
// }
//
// /* ECMA-262 3rd Edition    11.4.3 */
// static HRESULT typeof_string(jsval_t v, const WCHAR **ret)
// {
//     switch(jsval_type(v)) {
//     case JSV_UNDEFINED:
//         *ret = L"undefined";
//         break;
//     case JSV_NULL:
//         *ret = L"object";
//         break;
//     case JSV_OBJECT: {
//         jsdisp_t *dispex;
//
//         if((dispex = to_jsdisp(get_object(v)))) {
//             *ret = is_class(dispex, JSCLASS_FUNCTION) ? L"function" : L"object";
//         }else {
//             *ret = L"object";
//         }
//         break;
//     }
//     case JSV_STRING:
//         *ret = L"string";
//         break;
//     case JSV_NUMBER:
//         *ret = L"number";
//         break;
//     case JSV_BOOL:
//         *ret = L"boolean";
//         break;
//     case JSV_VARIANT:
//         FIXME("unhandled variant %s\n", debugstr_variant(get_variant(v)));
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.4.3 */
// static HRESULT interp_typeofid(script_ctx_t *ctx)
// {
//     const WCHAR *ret;
//     exprval_t ref;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!stack_pop_exprval(ctx, &ref))
//         return stack_push(ctx, jsval_string(jsstr_undefined()));
//
//     hres = exprval_propget(ctx, &ref, &v);
//     exprval_release(&ref);
//     if(FAILED(hres))
//         return stack_push_string(ctx, L"unknown");
//
//     hres = typeof_string(v, &ret);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push_string(ctx, ret);
// }
//
// /* ECMA-262 3rd Edition    11.4.3 */
// static HRESULT interp_typeofident(script_ctx_t *ctx)
// {
//     const BSTR arg = get_op_bstr(ctx, 0);
//     exprval_t exprval;
//     const WCHAR *ret;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_w(arg));
//
//     hres = identifier_eval(ctx, arg, &exprval);
//     if(FAILED(hres))
//         return hres;
//
//     if(exprval.type == EXPRVAL_INVALID)
//         return stack_push(ctx, jsval_string(jsstr_undefined()));
//
//     hres = exprval_to_value(ctx, &exprval, &v);
//     if(FAILED(hres))
//         return hres;
//
//     hres = typeof_string(v, &ret);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push_string(ctx, ret);
// }
//
// /* ECMA-262 3rd Edition    11.4.3 */
// static HRESULT interp_typeof(script_ctx_t *ctx)
// {
//     const WCHAR *ret;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = typeof_string(v, &ret);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push_string(ctx, ret);
// }
//
// /* ECMA-262 3rd Edition    11.4.7 */
// static HRESULT interp_minus(script_ctx_t *ctx)
// {
//     double n;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_pop_number(ctx, &n);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(-n));
// }
//
// /* ECMA-262 3rd Edition    11.4.6 */
// static HRESULT interp_tonum(script_ctx_t *ctx)
// {
//     jsval_t v;
//     double n;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = to_number(ctx, v, &n);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(n));
// }
//
// /* ECMA-262 3rd Edition    11.3.1 */
// static HRESULT interp_postinc(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//     exprval_t ref;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("%d\n", arg);
//
//     if(!stack_pop_exprval(ctx, &ref))
//         return JS_E_OBJECT_EXPECTED;
//
//     hres = exprval_propget(ctx, &ref, &v);
//     if(SUCCEEDED(hres)) {
//         double n;
//
//         hres = to_number(ctx, v, &n);
//         if(SUCCEEDED(hres))
//             hres = exprval_propput(ctx, &ref, jsval_number(n+(double)arg));
//         if(FAILED(hres))
//             jsval_release(v);
//     }
//     exprval_release(&ref);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, v);
// }
//
// /* ECMA-262 3rd Edition    11.4.4, 11.4.5 */
// static HRESULT interp_preinc(script_ctx_t *ctx)
// {
//     const int arg = get_op_int(ctx, 0);
//     exprval_t ref;
//     double ret;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("%d\n", arg);
//
//     if(!stack_pop_exprval(ctx, &ref))
//         return JS_E_OBJECT_EXPECTED;
//
//     hres = exprval_propget(ctx, &ref, &v);
//     if(SUCCEEDED(hres)) {
//         double n;
//
//         hres = to_number(ctx, v, &n);
//         jsval_release(v);
//         if(SUCCEEDED(hres)) {
//             ret = n+(double)arg;
//             hres = exprval_propput(ctx, &ref, jsval_number(ret));
//         }
//     }
//     exprval_release(&ref);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(ret));
// }
//
// /* ECMA-262 3rd Edition    11.9.3 */
// static HRESULT equal_values(script_ctx_t *ctx, jsval_t lval, jsval_t rval, BOOL *ret)
// {
//     if(jsval_type(lval) == jsval_type(rval) || (is_number(lval) && is_number(rval)))
//        return jsval_strict_equal(lval, rval, ret);
//
//     if((is_null(lval) && is_undefined(rval)) || (is_undefined(lval) && is_null(rval))) {
//         *ret = TRUE;
//         return S_OK;
//     }
//
//     if(is_string(lval) && is_number(rval)) {
//         double n;
//         HRESULT hres;
//
//         hres = to_number(ctx, lval, &n);
//         if(FAILED(hres))
//             return hres;
//
//         /* FIXME: optimize */
//         return equal_values(ctx, jsval_number(n), rval, ret);
//     }
//
//     if(is_string(rval) && is_number(lval)) {
//         double n;
//         HRESULT hres;
//
//         hres = to_number(ctx, rval, &n);
//         if(FAILED(hres))
//             return hres;
//
//         /* FIXME: optimize */
//         return equal_values(ctx, lval, jsval_number(n), ret);
//     }
//
//     if(is_bool(rval))
//         return equal_values(ctx, lval, jsval_number(get_bool(rval) ? 1 : 0), ret);
//
//     if(is_bool(lval))
//         return equal_values(ctx, jsval_number(get_bool(lval) ? 1 : 0), rval, ret);
//
//
//     if(is_object_instance(rval) && (is_string(lval) || is_number(lval))) {
//         jsval_t prim;
//         HRESULT hres;
//
//         hres = to_primitive(ctx, rval, &prim, NO_HINT);
//         if(FAILED(hres))
//             return hres;
//
//         hres = equal_values(ctx, lval, prim, ret);
//         jsval_release(prim);
//         return hres;
//     }
//
//
//     if(is_object_instance(lval) && (is_string(rval) || is_number(rval))) {
//         jsval_t prim;
//         HRESULT hres;
//
//         hres = to_primitive(ctx, lval, &prim, NO_HINT);
//         if(FAILED(hres))
//             return hres;
//
//         hres = equal_values(ctx, prim, rval, ret);
//         jsval_release(prim);
//         return hres;
//     }
//
//
//     *ret = FALSE;
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.9.1 */
// static HRESULT interp_eq(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s == %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = equal_values(ctx, l, r, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.9.2 */
// static HRESULT interp_neq(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s != %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = equal_values(ctx, l, r, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(!b));
// }
//
// /* ECMA-262 3rd Edition    11.9.4 */
// static HRESULT interp_eq2(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s === %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = jsval_strict_equal(r, l, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.9.5 */
// static HRESULT interp_neq2(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     hres = jsval_strict_equal(r, l, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(!b));
// }
//
// /* ECMA-262 3rd Edition    11.8.5 */
// static HRESULT less_eval(script_ctx_t *ctx, jsval_t lval, jsval_t rval, BOOL greater, BOOL *ret)
// {
//     double ln, rn;
//     jsval_t l, r;
//     HRESULT hres;
//
//     hres = to_primitive(ctx, lval, &l, NO_HINT);
//     if(FAILED(hres))
//         return hres;
//
//     hres = to_primitive(ctx, rval, &r, NO_HINT);
//     if(FAILED(hres)) {
//         jsval_release(l);
//         return hres;
//     }
//
//     if(is_string(l) && is_string(r)) {
//         *ret = (jsstr_cmp(get_string(l), get_string(r)) < 0) ^ greater;
//         jsstr_release(get_string(l));
//         jsstr_release(get_string(r));
//         return S_OK;
//     }
//
//     hres = to_number(ctx, l, &ln);
//     jsval_release(l);
//     if(SUCCEEDED(hres))
//         hres = to_number(ctx, r, &rn);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = !isnan(ln) && !isnan(rn) && ((ln < rn) ^ greater);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    11.8.1 */
// static HRESULT interp_lt(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s < %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = less_eval(ctx, l, r, FALSE, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.8.1 */
// static HRESULT interp_lteq(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s <= %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = less_eval(ctx, r, l, TRUE, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.8.2 */
// static HRESULT interp_gt(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s > %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = less_eval(ctx, r, l, FALSE, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.8.4 */
// static HRESULT interp_gteq(script_ctx_t *ctx)
// {
//     jsval_t l, r;
//     BOOL b;
//     HRESULT hres;
//
//     r = stack_pop(ctx);
//     l = stack_pop(ctx);
//
//     TRACE("%s >= %s\n", debugstr_jsval(l), debugstr_jsval(r));
//
//     hres = less_eval(ctx, l, r, TRUE, &b);
//     jsval_release(l);
//     jsval_release(r);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(b));
// }
//
// /* ECMA-262 3rd Edition    11.4.8 */
// static HRESULT interp_bneg(script_ctx_t *ctx)
// {
//     jsval_t v;
//     INT i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = to_int32(ctx, v, &i);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(~i));
// }
//
// /* ECMA-262 3rd Edition    11.4.9 */
// static HRESULT interp_neg(script_ctx_t *ctx)
// {
//     jsval_t v;
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = to_boolean(v, &b);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_bool(!b));
// }
//
// /* ECMA-262 3rd Edition    11.7.1 */
// static HRESULT interp_lshift(script_ctx_t *ctx)
// {
//     UINT32 r;
//     INT l;
//     HRESULT hres;
//
//     hres = stack_pop_uint(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_int(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l << (r&0x1f)));
// }
//
// /* ECMA-262 3rd Edition    11.7.2 */
// static HRESULT interp_rshift(script_ctx_t *ctx)
// {
//     UINT32 r;
//     INT l;
//     HRESULT hres;
//
//     hres = stack_pop_uint(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_int(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l >> (r&0x1f)));
// }
//
// /* ECMA-262 3rd Edition    11.7.3 */
// static HRESULT interp_rshift2(script_ctx_t *ctx)
// {
//     UINT32 r, l;
//     HRESULT hres;
//
//     hres = stack_pop_uint(ctx, &r);
//     if(FAILED(hres))
//         return hres;
//
//     hres = stack_pop_uint(ctx, &l);
//     if(FAILED(hres))
//         return hres;
//
//     return stack_push(ctx, jsval_number(l >> (r&0x1f)));
// }
//
// /* ECMA-262 3rd Edition    9.8 */
// static HRESULT interp_to_string(script_ctx_t *ctx)
// {
//     jsstr_t *str;
//     jsval_t v;
//     HRESULT hres;
//
//     v = stack_pop(ctx);
//     TRACE("%s\n", debugstr_jsval(v));
//     hres = to_string(ctx, v, &str);
//     jsval_release(v);
//     if(FAILED(hres)) {
//         WARN("failed %08lx\n", hres);
//         return hres;
//     }
//
//     return stack_push(ctx, jsval_string(str));
// }
//
// /* ECMA-262 3rd Edition    11.13.1 */
// static HRESULT interp_assign(script_ctx_t *ctx)
// {
//     exprval_t ref;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//
//     if(!stack_pop_exprval(ctx, &ref)) {
//         jsval_release(v);
//         return JS_E_ILLEGAL_ASSIGN;
//     }
//
//     hres = exprval_propput(ctx, &ref, v);
//     exprval_release(&ref);
//     if(FAILED(hres)) {
//         jsval_release(v);
//         return hres;
//     }
//
//     return stack_push(ctx, v);
// }
//
// /* ECMA-262 3rd Edition    11.13.1 */
// static HRESULT interp_set_member(script_ctx_t *ctx)
// {
//     jsval_t objv, namev, value;
//     const WCHAR *name;
//     IDispatch *obj;
//     HRESULT hres;
//
//     value = stack_pop(ctx);
//     namev = stack_pop(ctx);
//     assert(is_string(namev));
//     objv = stack_pop(ctx);
//
//     TRACE("%s.%s = %s\n", debugstr_jsval(objv), debugstr_jsval(namev), debugstr_jsval(value));
//
//     hres = to_object(ctx, objv, &obj);
//     jsval_release(objv);
//     if(SUCCEEDED(hres) && !(name = jsstr_flatten(get_string(namev)))) {
//         IDispatch_Release(obj);
//         hres = E_OUTOFMEMORY;
//     }
//     if(SUCCEEDED(hres)) {
//         hres = disp_propput_name(ctx, obj, name, value);
//         IDispatch_Release(obj);
//         jsstr_release(get_string(namev));
//     }
//     if(FAILED(hres)) {
//         WARN("failed %08lx\n", hres);
//         jsval_release(value);
//         return hres;
//     }
//
//     return stack_push(ctx, value);
// }
//
// /* JScript extension */
// static HRESULT interp_assign_call(script_ctx_t *ctx)
// {
//     const unsigned argc = get_op_uint(ctx, 0);
//     exprval_t ref;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("%u\n", argc);
//
//     if(!stack_topn_exprval(ctx, argc+1, &ref))
//         return JS_E_ILLEGAL_ASSIGN;
//
//     hres = exprval_call(ctx, &ref, DISPATCH_PROPERTYPUT, argc+1, stack_args(ctx, argc+1), NULL);
//     if(FAILED(hres))
//         return hres;
//
//     v = stack_pop(ctx);
//     stack_popn(ctx, argc+2);
//     return stack_push(ctx, v);
// }
//
// static HRESULT interp_undefined(script_ctx_t *ctx)
// {
//     TRACE("\n");
//
//     return stack_push(ctx, jsval_undefined());
// }
//
// static HRESULT interp_jmp(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//
//     TRACE("%u\n", arg);
//
//     jmp_abs(ctx, arg);
//     return S_OK;
// }
//
// static HRESULT interp_jmp_z(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//     BOOL b;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     v = stack_pop(ctx);
//     hres = to_boolean(v, &b);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     if(b)
//         jmp_next(ctx);
//     else
//         jmp_abs(ctx, arg);
//     return S_OK;
// }
//
// static HRESULT interp_pop(script_ctx_t *ctx)
// {
//     const unsigned arg = get_op_uint(ctx, 0);
//
//     TRACE("%u\n", arg);
//
//     stack_popn(ctx, arg);
//     return S_OK;
// }
//
// static HRESULT interp_ret(script_ctx_t *ctx)
// {
//     const unsigned clear_ret = get_op_uint(ctx, 0);
//     call_frame_t *frame = ctx->call_ctx;
//
//     TRACE("\n");
//
//     if(clear_ret)
//         jsval_release(steal_ret(frame));
//
//     if((frame->flags & EXEC_CONSTRUCTOR) && !is_object_instance(frame->ret)) {
//         jsval_release(frame->ret);
//         IDispatch_AddRef(frame->this_obj);
//         frame->ret = jsval_disp(frame->this_obj);
//     }
//
//     jmp_abs(ctx, -1);
//     return S_OK;
// }
//
// static HRESULT interp_setret(script_ctx_t *ctx)
// {
//     call_frame_t *frame = ctx->call_ctx;
//
//     TRACE("\n");
//
//     jsval_release(frame->ret);
//     frame->ret = stack_pop(ctx);
//     return S_OK;
// }
//
// static HRESULT interp_push_acc(script_ctx_t *ctx)
// {
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = stack_push(ctx, ctx->acc);
//     if(SUCCEEDED(hres))
//         ctx->acc = jsval_undefined();
//     return hres;
// }
//
// typedef HRESULT (*op_func_t)(script_ctx_t*);
//
// static const op_func_t op_funcs[] = {
// #define X(x,a,b,c) interp_##x,
// OP_LIST
// #undef X
// };
//
// static const unsigned op_move[] = {
// #define X(a,x,b,c) x,
// OP_LIST
// #undef X
// };
//
// static void pop_call_frame(script_ctx_t *ctx)
// {
//     call_frame_t *frame = ctx->call_ctx;
//
//     frame->stack_base -= frame->pop_locals + frame->pop_variables;
//
//     assert(frame->scope == frame->base_scope);
//
//     /* If current scope will be kept alive, we need to transfer local variables to its variable object. */
//     if(frame->scope && frame->scope->dispex.ref > 1) {
//         HRESULT hres = detach_variable_object(ctx, frame, TRUE);
//         if(FAILED(hres))
//             ERR("Failed to detach variable object: %08lx\n", hres);
//     }
//
//     if(frame->arguments_obj)
//         detach_arguments_object(frame);
//     if(frame->scope)
//         scope_release(frame->scope);
//
//     if(frame->pop_variables)
//         stack_popn(ctx, frame->pop_variables);
//     stack_popn(ctx, frame->pop_locals);
//
//     ctx->call_ctx = frame->prev_frame;
//
//     if(frame->function_instance)
//         jsdisp_release(frame->function_instance);
//     if(frame->variable_obj)
//         jsdisp_release(frame->variable_obj);
//     if(frame->this_obj)
//         IDispatch_Release(frame->this_obj);
//     jsval_release(frame->ret);
//     release_bytecode(frame->bytecode);
//     free(frame);
// }
//
// static void print_backtrace(script_ctx_t *ctx)
// {
//     unsigned depth = 0, i, line, char_pos;
//     call_frame_t *frame;
//
//     for(frame = ctx->call_ctx; frame; frame = frame->prev_frame) {
//         WARN("%u\t", depth);
//         depth++;
//
//         if(frame->this_obj)
//             WARN("%p->", frame->this_obj);
//         WARN("%s(", frame->function->name ? debugstr_w(frame->function->name) : "[unnamed]");
//         if(frame->base_scope && frame->base_scope->frame) {
//             for(i=0; i < frame->argc; i++) {
//                 if(i < frame->function->param_cnt)
//                     WARN("%s%s=%s", i ? ", " : "", debugstr_w(frame->function->params[i]),
//                          debugstr_jsval(ctx->stack[local_off(frame, -i-1)]));
//                 else
//                     WARN("%s%s", i ? ", " : "", debugstr_jsval(ctx->stack[local_off(frame, -i-1)]));
//             }
//         }else {
//             WARN("[detached frame]");
//         }
//         line = get_location_line(frame->bytecode, frame->bytecode->instrs[frame->ip].loc, &char_pos);
//         WARN(") context %s line %u char %u\n", wine_dbgstr_longlong(frame->bytecode->source_context), line, char_pos);
//
//         if(!(frame->flags & EXEC_RETURN_TO_INTERP)) {
//             WARN("%u\t[native code]\n", depth);
//             depth++;
//         }
//     }
// }
//
// static HRESULT unwind_exception(script_ctx_t *ctx, HRESULT exception_hres)
// {
//     except_frame_t *except_frame;
//     jsexcept_t *ei = ctx->ei;
//     call_frame_t *frame;
//     jsval_t except_val;
//     unsigned catch_off;
//     HRESULT hres;
//
//     if(WARN_ON!(__wine_dbch_jscript)) {
//         jsdisp_t *error_obj;
//         jsval_t msg;
//
//         WARN("Exception %08lx %s", exception_hres, debugstr_jsval(ei->valid_value ? ei->value : jsval_undefined()));
//         if(ei->valid_value && jsval_type(ei->value) == JSV_OBJECT) {
//             error_obj = to_jsdisp(get_object(ei->value));
//             if(error_obj) {
//                 hres = jsdisp_propget_name(error_obj, L"message", &msg);
//                 if(SUCCEEDED(hres)) {
//                     WARN(" (message %s)", debugstr_jsval(msg));
//                     jsval_release(msg);
//                 }
//             }
//         }
//         WARN(" in:\n");
//
//         print_backtrace(ctx);
//     }
//
//     frame = ctx->call_ctx;
//     if(exception_hres != DISP_E_EXCEPTION)
//         throw_error(ctx, exception_hres, NULL);
//     set_error_location(ei, frame->bytecode, frame->bytecode->instrs[frame->ip].loc, IDS_RUNTIME_ERROR, NULL);
//
//     while(!frame->except_frame) {
//         DWORD flags;
//
//         while(frame->scope != frame->base_scope)
//             scope_pop(&frame->scope);
//
//         stack_popn(ctx, ctx->stack_top-frame->stack_base);
//
//         flags = frame->flags;
//         pop_call_frame(ctx);
//         if(!(flags & EXEC_RETURN_TO_INTERP))
//             return DISP_E_EXCEPTION;
//         frame = ctx->call_ctx;
//     }
//
//     except_frame = frame->except_frame;
//     catch_off = except_frame->catch_off;
//
//     assert(except_frame->stack_top <= ctx->stack_top);
//     stack_popn(ctx, ctx->stack_top - except_frame->stack_top);
//
//     while(except_frame->scope != frame->scope)
//         scope_pop(&frame->scope);
//
//     frame->ip = catch_off ? catch_off : except_frame->finally_off;
//     assert(!catch_off || frame->bytecode->instrs[frame->ip].op == OP_enter_catch);
//
//     if(ei->valid_value) {
//         except_val = ctx->ei->value;
//         ei->valid_value = FALSE;
//     }else {
//         jsdisp_t *err;
//         if(!(err = create_builtin_error(ctx)))
//             return E_OUTOFMEMORY;
//         except_val = jsval_obj(err);
//     }
//
//     /* keep current except_frame if we're entering catch block with finally block associated */
//     if(catch_off && except_frame->finally_off) {
//         except_frame->catch_off = 0;
//     }else {
//         frame->except_frame = except_frame->next;
//         free(except_frame);
//     }
//
//     hres = stack_push(ctx, except_val);
//     if(FAILED(hres))
//         return hres;
//
//     if(!catch_off)
//         hres = stack_push(ctx, jsval_bool(FALSE));
//     return hres;
// }
//
// static HRESULT enter_bytecode(script_ctx_t *ctx, jsval_t *r)
// {
//     call_frame_t *frame;
//     jsop_t op;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     while(1) {
//         frame = ctx->call_ctx;
//         op = frame->bytecode->instrs[frame->ip].op;
//         hres = op_funcs[op](ctx);
//         if(FAILED(hres)) {
//             hres = unwind_exception(ctx, hres);
//             if(FAILED(hres))
//                 return hres;
//         }else if(frame->ip == -1) {
//             const DWORD return_to_interp = frame->flags & EXEC_RETURN_TO_INTERP;
//
//             assert(ctx->stack_top == frame->stack_base);
//             assert(frame->scope == frame->base_scope);
//
//             if(return_to_interp) {
//                 jsval_release(ctx->acc);
//                 ctx->acc = steal_ret(frame);
//             }else if(r) {
//                 *r = steal_ret(frame);
//             }
//             pop_call_frame(ctx);
//             if(!return_to_interp)
//                 break;
//         }else {
//             frame->ip += op_move[op];
//         }
//     }
//
//     return S_OK;
// }
//
// static HRESULT bind_event_target(script_ctx_t *ctx, function_code_t *func, jsdisp_t *func_obj)
// {
//     IBindEventHandler *target;
//     exprval_t exprval;
//     IDispatch *disp;
//     jsval_t v;
//     HRESULT hres;
//
//     hres = identifier_eval(ctx, func->event_target, &exprval);
//     if(FAILED(hres))
//         return hres;
//
//     hres = exprval_to_value(ctx, &exprval, &v);
//     if(FAILED(hres))
//         return hres;
//
//     if(!is_object_instance(v)) {
//         FIXME("Can't bind to %s\n", debugstr_jsval(v));
//         jsval_release(v);
//     }
//
//     disp = get_object(v);
//     hres = IDispatch_QueryInterface(disp, &IID_IBindEventHandler, (void**)&target);
//     if(SUCCEEDED(hres)) {
//         hres = IBindEventHandler_BindHandler(target, func->name, to_disp(func_obj));
//         IBindEventHandler_Release(target);
//         if(FAILED(hres))
//             WARN("BindEvent failed: %08lx\n", hres);
//     }else {
//         FIXME("No IBindEventHandler, not yet supported binding\n");
//     }
//
//     IDispatch_Release(disp);
//     return hres;
// }
//
// static HRESULT setup_scope(script_ctx_t *ctx, call_frame_t *frame, scope_chain_t *scope_chain, jsdisp_t *variable_object, unsigned argc, jsval_t *argv)
// {
//     const unsigned orig_stack = ctx->stack_top;
//     scope_chain_t *scope;
//     unsigned i;
//     jsval_t v;
//     HRESULT hres;
//
//     /* If arguments are already on the stack, we may use them. */
//     if(argv + argc == ctx->stack + ctx->stack_top) {
//         frame->arguments_off = argv - ctx->stack;
//         i = argc;
//     }else {
//         frame->arguments_off = ctx->stack_top;
//         for(i = 0; i < argc; i++) {
//             hres = jsval_copy(argv[i], &v);
//             if(SUCCEEDED(hres))
//                 hres = stack_push(ctx, v);
//             if(FAILED(hres)) {
//                 stack_popn(ctx, i);
//                 return hres;
//             }
//         }
//     }
//
//     /* If fewer than declared arguments were passed, fill remaining with undefined value. */
//     for(; i < frame->function->param_cnt; i++) {
//         hres = stack_push(ctx, jsval_undefined());
//         if(FAILED(hres)) {
//             stack_popn(ctx, ctx->stack_top - orig_stack);
//             return hres;
//         }
//     }
//
//     frame->pop_locals = ctx->stack_top - orig_stack;
//
//     frame->variables_off = ctx->stack_top;
//
//     for(i = 0; i < frame->function->var_cnt; i++) {
//         hres = stack_push(ctx, jsval_undefined());
//         if(FAILED(hres)) {
//             stack_popn(ctx, ctx->stack_top - orig_stack);
//             return hres;
//         }
//     }
//
//     frame->pop_variables = i;
//
//     hres = scope_push(ctx, scope_chain, to_disp(variable_object), &scope);
//     if(FAILED(hres)) {
//         stack_popn(ctx, ctx->stack_top - orig_stack);
//         return hres;
//     }
//
//     for(i = 0; i < frame->function->func_cnt; i++) {
//         if(frame->function->funcs[i].local_ref != INVALID_LOCAL_REF
//                 && !frame->function->funcs[i].scope_index)
//         {
//             jsdisp_t *func_obj;
//             unsigned off;
//
//             hres = create_source_function(ctx, frame->bytecode, frame->function->funcs+i, scope, &func_obj);
//             if(FAILED(hres)) {
//                 stack_popn(ctx, ctx->stack_top - orig_stack);
//                 scope_release(scope);
//                 return hres;
//             }
//
//             off = local_off(frame, frame->function->funcs[i].local_ref);
//             jsval_release(ctx->stack[off]);
//             ctx->stack[off] = jsval_obj(func_obj);
//         }
//     }
//
//     scope->frame = frame;
//     frame->base_scope = frame->scope = scope;
//     return S_OK;
// }
//
// HRESULT exec_source(script_ctx_t *ctx, DWORD flags, bytecode_t *bytecode, function_code_t *function, scope_chain_t *scope,
//         IDispatch *this_obj, jsdisp_t *function_instance, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *variable_obj;
//     call_frame_t *frame;
//     unsigned i;
//     HRESULT hres;
//
//     if(!ctx->stack) {
//         ctx->stack = malloc(stack_size * sizeof(*ctx->stack));
//         if(!ctx->stack)
//             return E_OUTOFMEMORY;
//     }
//
//     if(bytecode->named_item) {
//         if(!bytecode->named_item->script_obj) {
//             hres = create_named_item_script_obj(ctx, bytecode->named_item);
//             if(FAILED(hres)) return hres;
//         }
//     }
//
//     if(!ctx->ei->enter_notified) {
//         ctx->ei->enter_notified = TRUE;
//         IActiveScriptSite_OnEnterScript(ctx->site);
//     }
//
//     for(i = 0; i < function->func_cnt; i++) {
//         jsdisp_t *func_obj;
//
//         if(!function->funcs[i].event_target)
//             continue;
//
//         if (function->funcs[i].scope_index)
//         {
//             /* TODO: Add tests and handle in interp_push_scope(). */
//             FIXME("Event target with scope index are not properly handled.\n");
//         }
//
//         hres = create_source_function(ctx, bytecode, function->funcs+i, scope, &func_obj);
//         if(FAILED(hres))
//             return hres;
//
//         hres = bind_event_target(ctx, function->funcs+i, func_obj);
//         jsdisp_release(func_obj);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if((flags & EXEC_EVAL) && scope) {
//         variable_obj = jsdisp_addref(ctx->call_ctx->variable_obj);
//     }else if(!(flags & (EXEC_GLOBAL | EXEC_EVAL))) {
//         hres = create_dispex(ctx, NULL, NULL, &variable_obj);
//         if(FAILED(hres)) return hres;
//     }else if(bytecode->named_item) {
//         variable_obj = jsdisp_addref(bytecode->named_item->script_obj);
//     }else {
//         variable_obj = jsdisp_addref(ctx->global);
//     }
//
//     if(flags & (EXEC_GLOBAL | EXEC_EVAL)) {
//         named_item_t *item = bytecode->named_item;
//         DISPID id;
//
//         for(i=0; i < function->var_cnt; i++) {
//             TRACE("[%d] %s %d\n", i, debugstr_w(function->variables[i].name), function->variables[i].func_id);
//             if(function->variables[i].func_id != -1) {
//                 jsdisp_t *func_obj;
//
//                 if (function->funcs[function->variables[i].func_id].scope_index && flags & EXEC_EVAL)
//                 {
//                     /* TODO: Add tests and handle in interp_push_scope(). */
//                     FIXME("Functions with scope index inside eval() are not properly handled.\n");
//                 }
//
//                 hres = create_source_function(ctx, bytecode, function->funcs+function->variables[i].func_id, scope, &func_obj);
//                 if(FAILED(hres))
//                     goto fail;
//
//                 hres = jsdisp_propput_name(variable_obj, function->variables[i].name, jsval_obj(func_obj));
//                 jsdisp_release(func_obj);
//                 continue;
//             }
//
//             if(item && !(item->flags & SCRIPTITEM_CODEONLY)
//                 && SUCCEEDED(disp_get_id(ctx, item->disp, function->variables[i].name, function->variables[i].name, 0, &id)))
//                     continue;
//
//             if(!item && (flags & EXEC_GLOBAL) && lookup_global_members(ctx, function->variables[i].name, NULL))
//                 continue;
//
//             hres = jsdisp_get_id(variable_obj, function->variables[i].name, fdexNameEnsure, &id);
//             if(FAILED(hres))
//                 goto fail;
//         }
//     }
//
//     if(this_obj) {
//         jsdisp_t *jsthis = to_jsdisp(this_obj);
//
//         if(jsthis && jsthis->builtin_info->class == JSCLASS_GLOBAL)
//             this_obj = NULL;
//     }
//
//     if(scope && (flags & EXEC_EVAL)) {
//         hres = detach_variable_object(ctx, ctx->call_ctx, FALSE);
//         if(FAILED(hres))
//             goto fail;
//     }
//
//     frame = calloc(1, sizeof(*frame));
//     if(!frame) {
//         hres = E_OUTOFMEMORY;
//         goto fail;
//     }
//
//     frame->function = function;
//     frame->ret = jsval_undefined();
//     frame->argc = argc;
//     frame->bytecode = bytecode_addref(bytecode);
//
//     if(!(flags & (EXEC_GLOBAL|EXEC_EVAL))) {
//         hres = setup_scope(ctx, frame, scope, variable_obj, argc, argv);
//         if(FAILED(hres)) {
//             release_bytecode(frame->bytecode);
//             free(frame);
//             goto fail;
//         }
//     }else if(scope) {
//         frame->base_scope = frame->scope = scope_addref(scope);
//     }
//
//     frame->ip = function->instr_off;
//     frame->stack_base = ctx->stack_top;
//     if(this_obj) {
//         frame->this_obj = this_obj;
//         IDispatch_AddRef(frame->this_obj);
//     }
//
//     if(function_instance)
//         frame->function_instance = jsdisp_addref(function_instance);
//
//     frame->flags = flags;
//     frame->variable_obj = variable_obj;
//
//     frame->prev_frame = ctx->call_ctx;
//     ctx->call_ctx = frame;
//
//     if(flags & EXEC_RETURN_TO_INTERP) {
//         /*
//          * We're called directly from interpreter, so we may just setup call frame and return.
//          * Already running interpreter will take care of execution.
//          */
//         if(r)
//             *r = jsval_undefined();
//         return S_OK;
//     }
//
//     return enter_bytecode(ctx, r);
//
// fail:
//     jsdisp_release(variable_obj);
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
