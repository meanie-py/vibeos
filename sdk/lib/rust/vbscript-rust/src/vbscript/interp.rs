use crate::vbscript::vbregexp::create_regexp;
use crate::vbscript::utils::create_safearray_iter;
use crate::vbscript::vbdisp::create_vbdisp;
use crate::vbscript::vbdisp::disp_call;
use crate::vbscript::vbdisp::disp_get_id;
use crate::vbscript::vbdisp::disp_propput;
use crate::vbscript::global::get_builtin_id;
use crate::vbscript::vbdisp::get_disp_value;
use crate::vbscript::vbscript_main::get_vbscript_error_string;
use crate::vbscript::vbscript_main::get_vbscript_string;
use crate::vbscript::vbscript_main::heap_pool_free;
use crate::vbscript::vbscript_main::heap_pool_init;
use crate::vbscript::vbscript::lookup_named_item;
use crate::vbscript::vbdisp::map_hres;
use crate::vbscript::vbscript::report_script_error;
use crate::vbscript::global::to_int;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut propput_dispid: DISPID = DISPID_PROPERTYPUT;

static mut op_funcs: [instr_func_t; 57] = unsafe {
    [
        Some(interp_add as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_and as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_assign_ident as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_assign_member as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_bool as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_catch as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_case as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_concat as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_const as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_dim as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_div as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_double as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_empty as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_enumnext as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_equal as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_hres as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_errmode as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_eqv as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_exp as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_gt as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_gteq as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_icall as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_icallv as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_idiv as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_imp as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_incc as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_int as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_is as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_jmp as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_jmp_false as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_jmp_true as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_lt as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_lteq as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_mcall as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_mcallv as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_me as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_mod as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_mul as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_neg as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_nequal as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_new as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_newenum as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_not as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_nothing as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_null as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_or as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_pop as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_ret as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_retval as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_set_ident as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_set_member as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_step as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_stop as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_string as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_sub as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_val as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
        Some(interp_xor as unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT),
    ]
};

static mut op_move: [::core::ffi::c_uint; 57] = [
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
    0 as ::core::ffi::c_int as ::core::ffi::c_uint,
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
];

// WINE_DEFAULT_DEBUG_CHANNEL(vbscript);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct exec_ctx_t {
    pub code: *mut vbscode_t,
    pub instr: *mut instr_t,
    pub script: *mut script_ctx_t,
    pub func: *mut function_t,
    pub this_obj: *mut IDispatch,
    pub vbthis: *mut vbdisp_t,

    pub args: *mut VARIANT,
    pub vars: *mut VARIANT,
    pub arrays: *mut *mut SAFEARRAY,

    pub dynamic_vars: *mut dynamic_var_t,
    pub heap: heap_pool_t,

    pub resume_next: BOOL,

    pub stack_size: u32,
    pub top: u32,
    pub stack: *mut VARIANT,

    pub ret_val: VARIANT,
}

pub type instr_func_t = Option<unsafe extern "C" fn(*mut exec_ctx_t) -> HRESULT>;

pub type ref_type_t = i32;
pub const REF_NONE: ref_type_t = 0;
pub const REF_DISP: ref_type_t = 1;
pub const REF_VAR: ref_type_t = 2;
pub const REF_OBJ: ref_type_t = 3;
pub const REF_CONST: ref_type_t = 4;
pub const REF_FUNC: ref_type_t = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_t_u_d {
    pub disp: *mut IDispatch,
    pub id: DISPID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union ref_t_u {
    pub d: ref_t_u_d,
    pub v: *mut VARIANT,
    pub f: *mut function_t,
    pub obj: *mut IDispatch,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_t {
    pub type_: ref_type_t,
    pub u: ref_t_u,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct variant_val_t {
    pub v: *mut VARIANT,
    pub store: VARIANT,
    pub owned: BOOL,
}

unsafe extern "C" fn lookup_dynamic_vars(
    mut var: *mut dynamic_var_t,
    mut name: *const WCHAR,
    mut ref_0: *mut ref_t,
) -> BOOL {
    while !var.is_null() {
        if wcsicmp((*var).name as *const WCHAR, name) == 0 {
            (*ref_0).type_ = if (*var).is_const != 0 {
                REF_CONST
            } else {
                REF_VAR
            };
            (*ref_0).u.v = core::ptr::addr_of_mut!((*var).v);
            return (TRUE) as BOOL;
        }
        var = (*var).next as *mut dynamic_var_t;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn lookup_identifier(
    ctx: *mut exec_ctx_t,
    name: BSTR,
    invoke_type: vbdisp_invoke_type_t,
    ref_0: *mut ref_t,
) -> HRESULT {
    let mut item: *mut named_item_t = ::core::ptr::null_mut::<named_item_t>();
    let mut func: *mut function_t = ::core::ptr::null_mut::<function_t>();
    let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;
    if invoke_type as ::core::ffi::c_uint == VBDISP_LET as ::core::ffi::c_uint
        && ((*(*ctx).func).type_ as ::core::ffi::c_uint
            == FUNC_FUNCTION as ::core::ffi::c_uint
            || (*(*ctx).func).type_ as ::core::ffi::c_uint
                == FUNC_PROPGET as ::core::ffi::c_uint
            || (*(*ctx).func).type_ as ::core::ffi::c_uint
                == FUNC_DEFGET as ::core::ffi::c_uint)
        && wcsicmp(
            name as *const wchar_t,
            (*(*ctx).func).name as *const wchar_t,
        ) == 0
    {
        (*ref_0).type_ = REF_VAR;
        (*ref_0).u.v = &raw mut (*ctx).ret_val;
        return S_OK;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*(*ctx).func).var_cnt {
        if wcsicmp(
            (*(*(*ctx).func).vars.offset(i as isize)).name as *const wchar_t,
            name as *const wchar_t,
        ) == 0
        {
            (*ref_0).type_ = REF_VAR;
            (*ref_0).u.v = (*ctx).vars.offset(i as isize);
            return (TRUE) as HRESULT;
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*(*ctx).func).arg_cnt {
        if wcsicmp(
            (*(*(*ctx).func).args.offset(i as isize)).name as *const wchar_t,
            name as *const wchar_t,
        ) == 0
        {
            (*ref_0).type_ = REF_VAR;
            (*ref_0).u.v = (*ctx).args.offset(i as isize);
            return S_OK;
        }
        i = i.wrapping_add(1);
    }
    if lookup_dynamic_vars(
        if (*(*ctx).func).type_ as ::core::ffi::c_uint
            == FUNC_GLOBAL as ::core::ffi::c_uint
        {
            (*(*ctx).script).global_vars
        } else {
            (*ctx).dynamic_vars
        },
        name as *const WCHAR,
        ref_0,
    ) != 0
    {
        return S_OK;
    }
    if (*(*ctx).func).type_ as ::core::ffi::c_uint
        != FUNC_GLOBAL as ::core::ffi::c_uint
    {
        if !(*ctx).vbthis.is_null() {
            i = 0 as ::core::ffi::c_uint;
            while i < (*(*(*ctx).vbthis).desc).prop_cnt {
                if wcsicmp(
                    (*(*(*(*ctx).vbthis).desc).props.offset(i as isize)).name as *const wchar_t,
                    name as *const wchar_t,
                ) == 0
                {
                    (*ref_0).type_ = REF_VAR;
                    (*ref_0).u.v =
                        (&raw mut (*(*ctx).vbthis).props as *mut VARIANT).offset(i as isize);
                    return S_OK;
                }
                i = i.wrapping_add(1);
            }
        }
        hres = disp_get_id(
            (*ctx).this_obj,
            name,
            invoke_type,
            (TRUE) as BOOL,
            &raw mut id,
        );
        if hres >= 0 {
            (*ref_0).type_ = REF_DISP;
            (*ref_0).u.d.disp = (*ctx).this_obj;
            (*ref_0).u.d.id = id;
            return S_OK;
        }
    }
    if !(*(*ctx).func).code_ctx.is_null() && !(*(*(*ctx).func).code_ctx).context.is_null() {
        hres = disp_get_id(
            (*(*(*ctx).func).code_ctx).context,
            name,
            invoke_type,
            (TRUE) as BOOL,
            &raw mut id,
        );
        if hres >= 0 {
            (*ref_0).type_ = REF_DISP;
            (*ref_0).u.d.disp = (*(*(*ctx).func).code_ctx).context;
            (*ref_0).u.d.id = id;
            return S_OK;
        }
    }
    if (*(*ctx).func).type_ as ::core::ffi::c_uint
        != FUNC_GLOBAL as ::core::ffi::c_uint
        && lookup_dynamic_vars((*(*ctx).script).global_vars, name as *const WCHAR, ref_0) != 0
    {
        return S_OK;
    }
    func = (*(*ctx).script).global_funcs;
    while !func.is_null() {
        if wcsicmp((*func).name as *const wchar_t, name as *const wchar_t) == 0 {
            (*ref_0).type_ = REF_FUNC;
            (*ref_0).u.f = func;
            return S_OK;
        }
        func = (*func).next;
    }
    hres = get_builtin_id(
        (*(*ctx).script).global_obj,
        name as *const WCHAR,
        &raw mut id,
    );
    if hres >= 0 {
        (*ref_0).type_ = REF_DISP;
        (*ref_0).u.d.disp = &raw mut (*(*(*ctx).script).global_obj).IDispatch_iface;
        (*ref_0).u.d.id = id;
        return S_OK;
    }
    disp = lookup_named_item(
        (*ctx).script,
        name as *const WCHAR,
        SCRIPTITEM_ISVISIBLE as ::core::ffi::c_uint,
    );
    if !disp.is_null() {
        (*ref_0).type_ = REF_OBJ;
        (*ref_0).u.obj = disp;
        return S_OK;
    }
    item = ((*(*ctx).script).named_items.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(named_item_t, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut named_item_t;
    while &raw mut (*item).entry != &raw mut (*(*ctx).script).named_items {
        if ((*item).flags & SCRIPTITEM_GLOBALMEMBERS as DWORD) != 0 {
            hres = disp_get_id(
                (*item).disp,
                name,
                invoke_type,
                (FALSE) as BOOL,
                &raw mut id,
            );
            if hres >= 0 {
                (*ref_0).type_ = REF_DISP;
                (*ref_0).u.d.disp = (*item).disp;
                (*ref_0).u.d.id = id;
                return S_OK;
            }
        }
        item = ((*item).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(named_item_t, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut named_item_t;
    }
    (*ref_0).type_ = REF_NONE;
    return S_OK;
}

unsafe extern "C" fn add_dynamic_var(
    mut ctx: *mut exec_ctx_t,
    mut name: *const WCHAR,
    mut is_const: BOOL,
    mut out_var: *mut *mut VARIANT,
) -> HRESULT {
    let mut new_var: *mut dynamic_var_t = core::ptr::null_mut::<dynamic_var_t>();
    let mut heap: *mut heap_pool_t = core::ptr::null_mut::<heap_pool_t>();
    let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut size: core::ffi::c_uint = 0;

    heap = if (*(*ctx).func).type_ as core::ffi::c_uint == FUNC_GLOBAL as core::ffi::c_uint {
        &raw mut (*(*ctx).script).heap
    } else {
        &raw mut (*ctx).heap
    };

    new_var = heap_pool_alloc(heap, core::mem::size_of::<dynamic_var_t>() as size_t)
        as *mut dynamic_var_t;
    if new_var.is_null() {
        return E_OUTOFMEMORY;
    }

    size = ((lstrlenW(name as LPCWSTR) + 1) as usize)
        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as core::ffi::c_uint;
    str = heap_pool_alloc(heap, size as size_t) as *mut WCHAR;
    if str.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        str as *mut core::ffi::c_void,
        name as *const core::ffi::c_void,
        size as size_t,
    );
    (*new_var).name = str;
    (*new_var).is_const = is_const;
    V_VT!(&raw mut (*new_var).v) = (VT_EMPTY) as u16;

    if (*(*ctx).func).type_ as core::ffi::c_uint == FUNC_GLOBAL as core::ffi::c_uint {
        (*new_var).next = (*(*ctx).script).global_vars as *mut _dynamic_var_t;
        (*(*ctx).script).global_vars = new_var;
    } else {
        (*new_var).next = (*ctx).dynamic_vars as *mut _dynamic_var_t;
        (*ctx).dynamic_vars = new_var;
    }

    *out_var = &raw mut (*new_var).v;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn clear_ei(ei: *mut EXCEPINFO) {
    SysFreeString((*ei).bstrSource);
    SysFreeString((*ei).bstrDescription);
    SysFreeString((*ei).bstrHelpFile);
    memset(ei as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<EXCEPINFO>());
}

unsafe extern "C" fn stack_pop(ctx: *mut exec_ctx_t) -> *mut VARIANT {
    ASSERT!(((*ctx).top) != 0);
    (*ctx).top = (*ctx).top.wrapping_sub(1);
    return (*ctx).stack.offset((*ctx).top as isize);
}

unsafe extern "C" fn stack_top(ctx: *mut exec_ctx_t, n: ::core::ffi::c_uint) -> *mut VARIANT {
    assert!((*ctx).top >= n);
    return (*ctx).stack.offset(
        (*ctx)
            .top
            .wrapping_sub(n)
            .wrapping_sub(1) as isize,
    );
}

unsafe extern "C" fn stack_push(ctx: *mut exec_ctx_t, v: *mut VARIANT) -> HRESULT {
    if (*ctx).stack_size == (*ctx).top {
        let mut new_stack: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
        new_stack = heap_realloc(
            (*ctx).stack as *mut core::ffi::c_void,
            (((*ctx).stack_size.wrapping_mul(2) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<VARIANT>() as SIZE_T)) as _,
        ) as *mut VARIANT;
        if new_stack.is_null() {
            VariantClear(v);
            return E_OUTOFMEMORY;
        }

        (*ctx).stack = new_stack;
        (*ctx).stack_size = (*ctx).stack_size.wrapping_mul(2);
    }

    let fresh16 = (*ctx).top;
    (*ctx).top = (*ctx).top.wrapping_add(1);
    *(*ctx).stack.offset(fresh16 as isize) = *v;
    return S_OK;
}

unsafe extern "C" fn stack_push_null(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    V_VT!(&raw mut v) = VT_NULL as VARTYPE;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn stack_popn(ctx: *mut exec_ctx_t, mut n: u32) {
    while n != 0 {
        n = n.wrapping_sub(1);
        VariantClear(stack_pop(ctx));
    }
}

unsafe extern "C" fn stack_pop_deref(ctx: *mut exec_ctx_t, r: *mut variant_val_t) {
    let mut v: *mut VARIANT = core::ptr::null_mut();
    v = stack_pop(ctx);
    if (V_VT!(v)) as i32 == (VT_BYREF | VT_VARIANT) {
        (*r).owned = (FALSE as i32);
        (*r).v = V_VARIANTREF!(v);
    } else {
        (*r).owned = (TRUE as i32);
        (*r).v = v;
    }
}

unsafe extern "C" fn release_val(v: *mut variant_val_t) {
    if (*v).owned != 0 {
        VariantClear((*v).v);
    }
}

unsafe extern "C" fn stack_pop_val(ctx: *mut exec_ctx_t, r: *mut variant_val_t) -> HRESULT {
    stack_pop_deref(ctx, r);

    if V_VT!((*r).v) == (VT_DISPATCH as u16) {
        let mut hres: HRESULT = 0;

        hres = get_disp_value((*ctx).script, V_DISPATCH!((*r).v), core::ptr::addr_of_mut!((*r).store));
        if (*r).owned != 0 && !V_DISPATCH!((*r).v).is_null() {
            IDispatch_Release(V_DISPATCH!((*r).v));
        }
        if hres < 0 {
            return hres;
        }

        (*r).owned = (TRUE as i32);
        (*r).v = core::ptr::addr_of_mut!((*r).store);
    }

    return S_OK;
}

unsafe extern "C" fn stack_assume_val(mut ctx: *mut exec_ctx_t, mut n: ::core::ffi::c_uint) -> HRESULT {
    let mut v: *mut VARIANT = stack_top(ctx, n);
    let mut hres: HRESULT = 0;

    if (*v).n1.n2.vt as ::core::ffi::c_int == (VT_BYREF | VT_VARIANT) {
        let mut ref_0: *mut VARIANT = (*v).n1.n2.n3.pvarVal;

        (*v).n1.n2.vt = VT_EMPTY as VARTYPE;
        hres = VariantCopy(v as *mut VARIANTARG, ref_0);
        if hres < 0 {
            return hres;
        }
    }

    if (*v).n1.n2.vt as ::core::ffi::c_int == VT_DISPATCH {
        let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();

        disp = (*v).n1.n2.n3.pdispVal;
        hres = get_disp_value((*ctx).script, disp, v);
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}

unsafe extern "C" fn stack_pop_bool(ctx: *mut exec_ctx_t, b: *mut BOOL) -> HRESULT {
    let mut val: variant_val_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    match (V_VT!(val.v)) as u32 {
        VT_BOOL => {
            *b = (V_BOOL!(val.v)) as i32;
        }
        VT_NULL => {
            *b = (FALSE as i32);
        }
        VT_I2 => {
            *b = (V_I2!(val.v)) as i32;
        }
        VT_I4 => {
            *b = V_I4!(val.v);
        }
        _ => {
            FIXME!("unsupported for %s\n", debugstr_variant(val.v));
            release_val(core::ptr::addr_of_mut!(val));
            return E_NOTIMPL;
        }
    }
    S_OK
}

unsafe extern "C" fn stack_pop_disp(ctx: *mut exec_ctx_t, ret: *mut *mut IDispatch) -> HRESULT {
    let mut v: *mut VARIANT = stack_pop(ctx);

    if V_VT!(v) == (VT_DISPATCH as u16) {
        *ret = V_DISPATCH!(v);
        return S_OK;
    }

    if (V_VT!(v)) as i32 != (VT_VARIANT | VT_BYREF) {
        WINE_FIXME!("not supported type: %s\n", debugstr_variant(v));
        VariantClear(v);
        return E_FAIL;
    }

    v = V_BYREF!(v) as *mut VARIANT;
    if V_VT!(v) != (VT_DISPATCH as u16) {
        WINE_FIXME!("not disp %s\n", debugstr_variant(v));
        return E_FAIL;
    }

    if V_DISPATCH!(v) != core::ptr::null_mut() {
        IDispatch_AddRef(V_DISPATCH!(v));
    }
    *ret = V_DISPATCH!(v);
    return S_OK;
}

unsafe extern "C" fn stack_assume_disp(ctx: *mut exec_ctx_t, n: ::core::ffi::c_uint, disp: *mut *mut IDispatch) -> HRESULT {
    let v: *mut VARIANT = stack_top(ctx, n);
    let mut ref_: *mut VARIANT = core::ptr::null_mut();

    if V_VT!(v) != (VT_DISPATCH as u16) {
        if (V_VT!(v)) as i32 != (VT_VARIANT | VT_BYREF) {
            FIXME!("not supported type: %s\n", debugstr_variant(v));
            return E_FAIL;
        }

        ref_ = V_VARIANTREF!(v);
        if V_VT!(ref_) != (VT_DISPATCH as u16) {
            FIXME!("not disp %s\n", debugstr_variant(ref_));
            return E_FAIL;
        }

        V_VT!(v) = (VT_DISPATCH as u16);
        V_DISPATCH!(v) = V_DISPATCH!(ref_);
        if !V_DISPATCH!(v).is_null() {
            IDispatch_AddRef(V_DISPATCH!(v));
        }
    }

    if !disp.is_null() {
        *disp = V_DISPATCH!(v);
    }
    return S_OK;
}

unsafe extern "C" fn instr_jmp(ctx: *mut exec_ctx_t, addr: core::ffi::c_uint) {
    (*ctx).instr = (*(*ctx).code).instrs.offset(addr as isize);
}

unsafe extern "C" fn vbstack_to_dp(ctx: *mut exec_ctx_t, arg_cnt: core::ffi::c_uint, is_propput: BOOL, dp: *mut DISPPARAMS) {
    (*dp).cNamedArgs = (if is_propput != 0 {
        1
    } else {
        0
    }) as UINT;
    (*dp).cArgs = (arg_cnt as UINT).wrapping_add((*dp).cNamedArgs);
    (*dp).rgdispidNamedArgs = if is_propput != 0 {
        core::ptr::addr_of_mut!(propput_dispid)
    } else {
        core::ptr::null_mut::<DISPID>()
    };

    if arg_cnt != 0 {
        let mut tmp: VARIANT = core::mem::zeroed();
        let mut i: core::ffi::c_uint;

        assert!((*ctx).top >= arg_cnt);

        i = 1;
        while i.wrapping_mul(2) <= arg_cnt {
            tmp = *(*ctx).stack.offset((*ctx).top.wrapping_sub(i) as isize);
            *(*ctx).stack.offset((*ctx).top.wrapping_sub(i) as isize) = *(*ctx).stack.offset(
                (*ctx)
                    .top
                    .wrapping_sub(arg_cnt)
                    .wrapping_add(i)
                    .wrapping_sub(1) as isize,
            );
            *(*ctx).stack.offset(
                (*ctx)
                    .top
                    .wrapping_sub(arg_cnt)
                    .wrapping_add(i)
                    .wrapping_sub(1) as isize,
            ) = tmp;
            i = i.wrapping_add(1);
        }

        (*dp).rgvarg = (*ctx)
            .stack
            .offset((*ctx).top as isize)
            .offset(-((*dp).cArgs as isize)) as *mut VARIANTARG;
    } else {
        (*dp).rgvarg = (if is_propput != 0 {
            (*ctx)
                .stack
                .offset((*ctx).top as isize)
                .offset(-(1 as isize))
        } else {
            core::ptr::null_mut::<VARIANT>()
        }) as *mut VARIANTARG;
    }
}

unsafe extern "C" fn array_access(ctx: *mut exec_ctx_t, array: *mut SAFEARRAY, dp: *mut DISPPARAMS, ret: *mut *mut VARIANT) -> HRESULT {
    let mut i: core::ffi::c_uint;
    let argc: core::ffi::c_uint = arg_cnt(dp);
    let mut indices: *mut LONG;
    let mut hres: HRESULT;

    if array.is_null() {
        return E_FAIL;
    }

    hres = SafeArrayLock(array);
    if hres < 0 {
        return hres;
    }

    if (*array).cDims as core::ffi::c_uint != argc {
        SafeArrayUnlock(array);
        return E_FAIL;
    }

    indices = heap_alloc(((core::mem::size_of::<LONG>() as SIZE_T).wrapping_mul(argc as SIZE_T)) as _) as *mut LONG;
    if indices.is_null() {
        SafeArrayUnlock(array);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < argc {
        hres = to_int(get_arg(dp, i as DWORD), indices.offset(i as isize));
        if hres < 0 {
            heap_free(indices as *mut core::ffi::c_void);
            SafeArrayUnlock(array);
            return hres;
        }
        i = i.wrapping_add(1);
    }

    hres = SafeArrayPtrOfIndex(array, indices, ret as *mut *mut core::ffi::c_void);
    SafeArrayUnlock(array);
    heap_free(indices as *mut core::ffi::c_void);
    return hres;
}

unsafe extern "C" fn do_icall(ctx: *mut exec_ctx_t, res: *mut VARIANT) -> HRESULT {
    let identifier: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: ::core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut ref_: ref_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = lookup_identifier(ctx, identifier, VBDISP_CALLGET, core::ptr::addr_of_mut!(ref_));
    if hres < 0 {
        return hres;
    }

    'sw: {
        match ref_.type_ {
            REF_VAR | REF_CONST => {
                let mut v: *mut VARIANT = core::ptr::null_mut();

                if res.is_null() {
                    FIXME!("REF_VAR no res\n");
                    return E_NOTIMPL;
                }

                v = if (V_VT!(ref_.u.v)) as i32 == (VT_VARIANT | VT_BYREF) {
                    V_VARIANTREF!(ref_.u.v)
                } else {
                    ref_.u.v
                };

                if arg_cnt != 0 {
                    let mut array: *mut SAFEARRAY = core::ptr::null_mut();

                    let vt_ = V_VT!(v);
                    match (vt_) as i32 {
                        x if (x) as i32 == (VT_ARRAY | VT_BYREF | VT_VARIANT) => {
                            array = *V_ARRAYREF!(ref_.u.v);
                        }
                        x if (x) as i32 == (VT_ARRAY | VT_VARIANT) => {
                            array = V_ARRAY!(ref_.u.v);
                        }
                        x if (x) as i32 == VT_DISPATCH => {
                            vbstack_to_dp(ctx, arg_cnt, (FALSE) as BOOL, core::ptr::addr_of_mut!(dp));
                            hres = disp_call(
                                (*ctx).script,
                                V_DISPATCH!(v),
                                (DISPID_VALUE) as DISPID,
                                core::ptr::addr_of_mut!(dp),
                                res,
                            );
                            if hres < 0 {
                                return hres;
                            }
                        }
                        _ => {
                            FIXME!("arguments not implemented\n");
                            return E_NOTIMPL;
                        }
                    }

                    if array.is_null() {
                        break 'sw;
                    }

                    vbstack_to_dp(ctx, arg_cnt, (FALSE) as BOOL, core::ptr::addr_of_mut!(dp));
                    hres = array_access(ctx, array, core::ptr::addr_of_mut!(dp), core::ptr::addr_of_mut!(v));
                    if hres < 0 {
                        return hres;
                    }
                }

                (*res).n1.n2.vt = (VT_BYREF | VT_VARIANT) as VARTYPE;
                (*res).n1.n2.n3.byref = v as PVOID;
            }
            REF_DISP => {
                vbstack_to_dp(ctx, arg_cnt, (FALSE) as BOOL, core::ptr::addr_of_mut!(dp));
                hres = disp_call(
                    (*ctx).script,
                    ref_.u.d.disp,
                    ref_.u.d.id,
                    core::ptr::addr_of_mut!(dp),
                    res,
                );
                if hres < 0 {
                    return hres;
                }
            }
            REF_FUNC => {
                vbstack_to_dp(ctx, arg_cnt, (FALSE) as BOOL, core::ptr::addr_of_mut!(dp));
                hres = exec_script(
                    (*ctx).script,
                    (FALSE) as BOOL,
                    ref_.u.f,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(dp),
                    res,
                );
                if hres < 0 {
                    return hres;
                }
            }
            REF_OBJ => {
                if arg_cnt != 0 {
                    FIXME!("arguments on object\n");
                    return E_NOTIMPL;
                }

                if !res.is_null() {
                    IDispatch_AddRef(ref_.u.obj);
                    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                    (*res).n1.n2.n3.pdispVal = ref_.u.obj;
                }
            }
            REF_NONE => {
                if !res.is_null()
                    && (*(*(*ctx).func).code_ctx).option_explicit == 0
                    && arg_cnt == 0
                {
                    let mut new: *mut VARIANT = core::ptr::null_mut();
                    hres = add_dynamic_var(
                        ctx,
                        identifier as *const WCHAR,
                        (FALSE) as BOOL,
                        core::ptr::addr_of_mut!(new),
                    );
                    if hres < 0 {
                        return hres;
                    }
                    (*res).n1.n2.vt = (VT_BYREF | VT_VARIANT) as VARTYPE;
                    (*res).n1.n2.n3.byref = new as PVOID;
                    break 'sw;
                }
                FIXME!("%s not found\n", debugstr_w(identifier as *const WCHAR));
                return DISP_E_UNKNOWNNAME;
            }
            _ => {}
        }
    }

    stack_popn(ctx, arg_cnt);
    return S_OK;
}

unsafe extern "C" fn interp_icall(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = do_icall(ctx, core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_icallv(ctx: *mut exec_ctx_t) -> HRESULT {
    // TRACE("\n");
    do_icall(ctx, core::ptr::null_mut())
}

unsafe extern "C" fn do_mcall(ctx: *mut exec_ctx_t, res: *mut VARIANT) -> HRESULT {
    let identifier: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: u32 = (*(*ctx).instr).arg2.uint;
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;

    hres = stack_pop_disp(ctx, core::ptr::addr_of_mut!(obj));
    if hres < 0 {
        return hres;
    }

    if obj.is_null() {
        FIXME!("NULL obj\n");
        return E_FAIL;
    }

    vbstack_to_dp(ctx, arg_cnt, (FALSE) as BOOL, core::ptr::addr_of_mut!(dp));

    hres = disp_get_id(
        obj,
        identifier,
        VBDISP_CALLGET,
        (FALSE) as BOOL,
        core::ptr::addr_of_mut!(id),
    );
    if hres >= 0 {
        hres = disp_call((*ctx).script, obj, id, core::ptr::addr_of_mut!(dp), res);
    }
    IDispatch_Release(obj);
    if hres < 0 {
        return hres;
    }

    stack_popn(ctx, arg_cnt);
    return S_OK;
}

unsafe extern "C" fn interp_mcall(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = do_mcall(ctx, core::ptr::addr_of_mut!(res));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(res));
}

unsafe extern "C" fn interp_mcallv(ctx: *mut exec_ctx_t) -> HRESULT {
    // TRACE("\n");
    do_mcall(ctx, core::ptr::null_mut())
}

unsafe extern "C" fn assign_value(ctx: *mut exec_ctx_t, dst: *mut VARIANT, src: *mut VARIANT, flags: WORD) -> HRESULT {
    let mut value: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    V_VT!(&raw mut value) = (VT_EMPTY) as u16;
    hres = VariantCopyInd(&raw mut value, src);
    if hres < 0 {
        return hres;
    }

    if V_VT!(&raw mut value) == (VT_DISPATCH as u16) && (flags & (DISPATCH_PROPERTYPUTREF as WORD)) == 0 {
        let disp: *mut IDispatch = V_DISPATCH!(&raw mut value);

        V_VT!(&raw mut value) = (VT_EMPTY) as u16;
        hres = get_disp_value((*ctx).script, disp, &raw mut value);
        if !disp.is_null() {
            IDispatch_Release(disp);
        }
        if hres < 0 {
            return hres;
        }
    }

    VariantClear(dst);
    *dst = value;
    return S_OK;
}

unsafe extern "C" fn assign_ident(ctx: *mut exec_ctx_t, name: BSTR, flags: WORD, dp: *mut DISPPARAMS) -> HRESULT {
    let mut ref_0: ref_t = core::mem::zeroed::<ref_t>();
    let mut hres: HRESULT = 0;
    hres = lookup_identifier(ctx, name, VBDISP_LET, core::ptr::addr_of_mut!(ref_0));
    if hres < 0 {
        return hres;
    }
    match (ref_0.type_ as ::core::ffi::c_uint) as i32 {
        REF_VAR => {
            let mut v: *mut VARIANT = ref_0.u.v;
            if (V_VT!(v)) as i32 == (VT_VARIANT | VT_BYREF) {
                v = V_VARIANTREF!(v);
            }
            if arg_cnt(dp) != 0 {
                let mut array: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
                if (V_VT!(v) & (VT_ARRAY as u16)) == 0 {
                    return E_FAIL;
                }
                match (V_VT!(v)) as i32 {
                    // C `case VT_ARRAY|VT_BYREF|VT_VARIANT:` is ONE value; a bare `(A | B)` pattern would match any of them.
                    x if x == (VT_ARRAY | VT_BYREF | VT_VARIANT) => {
                        array = *V_ARRAYREF!(v);
                    }
                    // C `case VT_ARRAY|VT_VARIANT:` is ONE value; a bare `(A | B)` pattern would match any of them.
                    x if x == (VT_ARRAY | VT_VARIANT) => {
                        array = V_ARRAY!(v);
                    }
                    _ => {
                        FIXME!("Unsupported array type %x\n", (V_VT!(v)) as ::core::ffi::c_uint);
                        return E_NOTIMPL;
                    }
                }
                if array.is_null() {
                    return E_FAIL;
                }
                hres = array_access(ctx, array, dp, core::ptr::addr_of_mut!(v));
                if hres < 0 {
                    return hres;
                }
            } else if (V_VT!(v)) as i32 == (VT_ARRAY | VT_BYREF | VT_VARIANT) {
                return E_NOTIMPL;
            }
            hres = assign_value(ctx, v, (*dp).rgvarg as *mut VARIANT, flags);
        }
        REF_DISP => {
            hres = disp_propput((*ctx).script, ref_0.u.d.disp, ref_0.u.d.id, flags, dp);
        }
        REF_FUNC => {
            FIXME!("functions not implemented\n");
            return E_NOTIMPL;
        }
        REF_OBJ => {
            FIXME!("REF_OBJ\n");
            return E_NOTIMPL;
        }
        REF_CONST => {
            FIXME!("REF_CONST\n");
            return E_NOTIMPL;
        }
        REF_NONE => {
            if (*(*(*ctx).func).code_ctx).option_explicit != 0 {
                hres = E_FAIL;
            } else {
                let mut new_var: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
                if arg_cnt(dp) != 0 {
                    FIXME!("arg_cnt %d not supported\n", arg_cnt(dp));
                    return E_NOTIMPL;
                }
                hres = add_dynamic_var(ctx, name, (FALSE) as BOOL, core::ptr::addr_of_mut!(new_var));
                if hres >= 0 {
                    hres = assign_value(ctx, new_var, (*dp).rgvarg as *mut VARIANT, flags);
                }
            }
        }
        _ => {}
    }
    return hres;
}

unsafe extern "C" fn interp_assign_ident(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: ::core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut hres: HRESULT;

    vbstack_to_dp(ctx, arg_cnt, (TRUE) as BOOL, core::ptr::addr_of_mut!(dp));
    hres = assign_ident(ctx, arg, (DISPATCH_PROPERTYPUT) as WORD, core::ptr::addr_of_mut!(dp));
    if hres < 0 {
        return hres;
    }

    stack_popn(ctx, arg_cnt + 1);
    return S_OK;
}

unsafe extern "C" fn interp_set_ident(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut hres: HRESULT;

    TRACE!("%s\n", debugstr_w(arg as *const WCHAR));

    if arg_cnt != 0 {
        FIXME!("arguments not supported\n");
        return E_NOTIMPL;
    }

    hres = stack_assume_disp(ctx, 0, core::ptr::null_mut());
    if hres < 0 {
        return hres;
    }

    vbstack_to_dp(ctx, 0, (TRUE) as BOOL, &mut dp);
    hres = assign_ident(
        ctx,
        (*(*ctx).instr).arg1.bstr,
        (DISPATCH_PROPERTYPUTREF) as WORD,
        &mut dp,
    );
    if hres < 0 {
        return hres;
    }

    stack_popn(ctx, 1);
    return S_OK;
}

unsafe extern "C" fn interp_assign_member(ctx: *mut exec_ctx_t) -> HRESULT {
    let identifier: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: ::core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;

    TRACE!("%s\n", debugstr_w(identifier as *const WCHAR));

    hres = stack_assume_disp(ctx, arg_cnt + 1 as ::core::ffi::c_uint, &mut obj);
    if hres < 0 {
        return hres;
    }

    if obj.is_null() {
        FIXME!("NULL obj\n");
        return E_FAIL;
    }

    hres = disp_get_id(obj, identifier, VBDISP_LET, (FALSE) as BOOL, &mut id);
    if hres >= 0 {
        vbstack_to_dp(ctx, arg_cnt, (TRUE) as BOOL, &mut dp);
        hres = disp_propput(
            (*ctx).script,
            obj,
            id,
            DISPATCH_PROPERTYPUT as WORD,
            &mut dp,
        );
    }
    if hres < 0 {
        return hres;
    }

    stack_popn(ctx, arg_cnt + 2 as ::core::ffi::c_uint);
    return S_OK;
}

unsafe extern "C" fn interp_set_member(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let mut identifier: BSTR = (*(*ctx).instr).arg1.bstr;
    let arg_cnt: ::core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut obj: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut dp: DISPPARAMS = tagDISPPARAMS {
        rgvarg: ::core::ptr::null_mut::<VARIANTARG>(),
        rgdispidNamedArgs: ::core::ptr::null_mut::<DISPID>(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut id: DISPID = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("%s\n", debugstr_w(identifier as *const WCHAR));
    if arg_cnt != 0 {
        WINE_FIXME!("arguments not supported\n");
        return E_NOTIMPL;
    }

    hres = stack_assume_disp(ctx, 1 as ::core::ffi::c_uint, &raw mut obj);
    if hres < 0 {
        return hres;
    }

    if obj.is_null() {
        WINE_FIXME!("NULL obj\n");
        return E_FAIL;
    }

    hres = stack_assume_disp(
        ctx,
        0 as ::core::ffi::c_uint,
        ::core::ptr::null_mut::<*mut IDispatch>(),
    );
    if hres < 0 {
        return hres;
    }

    hres = disp_get_id(
        obj,
        identifier,
        VBDISP_SET,
        (FALSE) as BOOL,
        &raw mut id,
    );
    if hres >= 0 {
        vbstack_to_dp(ctx, arg_cnt, (TRUE) as BOOL, &raw mut dp);
        hres = disp_propput(
            (*ctx).script,
            obj,
            id,
            DISPATCH_PROPERTYPUTREF as WORD,
            &raw mut dp,
        );
    }
    if hres < 0 {
        return hres;
    }

    stack_popn(ctx, 2 as ::core::ffi::c_uint);
    return S_OK;
}

unsafe extern "C" fn interp_const(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: BSTR = (*(*ctx).instr).arg1.bstr;
    let mut v: *mut VARIANT = core::ptr::null_mut();
    let mut ref_0: ref_t = core::mem::zeroed::<ref_t>();
    let mut hres: HRESULT = 0;

    assert!((*(*ctx).func).type_ == FUNC_GLOBAL);

    hres = lookup_identifier(ctx, arg, VBDISP_CALLGET, core::ptr::addr_of_mut!(ref_0));
    if (hres) < 0 {
        return hres;
    }

    if ref_0.type_ != REF_NONE {
        return E_FAIL;
    }

    hres = stack_assume_val(ctx, 0);
    if (hres) < 0 {
        return hres;
    }

    hres = add_dynamic_var(ctx, arg, (TRUE) as BOOL, core::ptr::addr_of_mut!(v));
    if (hres) < 0 {
        return hres;
    }

    *v = *stack_pop(ctx);
    return S_OK;
}

unsafe extern "C" fn interp_val(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let mut val: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, &raw mut val);
    if hres < 0 {
        return hres;
    }

    if val.owned == 0 {
        V_VT!(&raw mut v) = VT_EMPTY as VARTYPE;
        hres = VariantCopy(&raw mut v, val.v);
        if hres < 0 {
            return hres;
        }
    }

    return stack_push(ctx, if val.owned != 0 { val.v } else { &raw mut v });
}

unsafe extern "C" fn interp_pop(ctx: *mut exec_ctx_t) -> HRESULT {
    let n: u32 = (*(*ctx).instr).arg1.uint;

    stack_popn(ctx, n);
    return S_OK;
}

unsafe extern "C" fn interp_new(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut arg: *const WCHAR = (*(*ctx).instr).arg1.bstr as *const WCHAR;
    let mut class_desc: *mut class_desc_t = core::ptr::null_mut();
    let mut obj: *mut vbdisp_t = core::ptr::null_mut();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    static regexpW: [WCHAR; 7] = [0x0072u16, 0x0065, 0x0067, 0x0065, 0x0078, 0x0070, 0x0000];

    WINE_TRACE!("%s\n", debugstr_w(arg));

    if wcsicmp(arg as *const wchar_t, core::ptr::addr_of!(regexpW) as *const wchar_t) == 0 {
        V_VT!(&raw mut v) = VT_DISPATCH as VARTYPE;
        hres = create_regexp(&raw mut V_DISPATCH!(&raw mut v));
        if hres < 0 {
            return hres;
        }

        return stack_push(ctx, &raw mut v);
    }

    class_desc = (*(*ctx).script).classes;
    while !class_desc.is_null() {
        if wcsicmp((*class_desc).name as *const wchar_t, arg as *const wchar_t) == 0 {
            break;
        }
        class_desc = (*class_desc).next as *mut class_desc_t;
    }
    if class_desc.is_null() {
        WINE_FIXME!("Class %s not found\n", debugstr_w(arg));
        return E_FAIL;
    }

    hres = create_vbdisp(class_desc, &raw mut obj);
    if hres < 0 {
        return hres;
    }

    V_VT!(&raw mut v) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(&raw mut v) = &raw mut (*obj).IDispatchEx_iface as *mut IDispatch;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_dim(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let ident: BSTR = (*(*ctx).instr).arg1.bstr;
    let array_id: ::core::ffi::c_uint = (*(*ctx).instr).arg2.uint;
    let mut array_desc: *const array_desc_t = ::core::ptr::null::<array_desc_t>();
    let mut ref_0: ref_t = ref_t {
        type_: REF_NONE,
        u: ref_t_u {
            d: ref_t_u_d {
                disp: ::core::ptr::null_mut::<IDispatch>(),
                id: 0,
            },
        },
    };
    let mut hres: HRESULT = 0;
    WINE_TRACE!("%s\n", debugstr_w(ident as *const WCHAR));
    assert!(array_id < (*(*ctx).func).array_cnt);
    if (*ctx).arrays.is_null() {
        (*ctx).arrays = heap_alloc_zero(
            (((*(*ctx).func).array_cnt as SIZE_T)
                .wrapping_mul(core::mem::size_of::<*mut SAFEARRAY>() as SIZE_T)) as _,
        ) as *mut *mut SAFEARRAY;
        if (*ctx).arrays.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    hres = lookup_identifier(
        ctx,
        ident,
        VBDISP_LET,
        core::ptr::addr_of_mut!(ref_0),
    );
    if hres < 0 {
        WINE_FIXME!("lookup %s failed: %08x\n", debugstr_w(ident as *const WCHAR), hres);
        return hres;
    }
    if ref_0.type_ as ::core::ffi::c_uint
        != REF_VAR as ::core::ffi::c_uint
    {
        WINE_FIXME!("got ref.type_ = %d\n", ref_0.type_ as ::core::ffi::c_uint);
        return E_FAIL;
    }
    if !(*(*ctx).arrays.offset(array_id as isize)).is_null() {
        WINE_FIXME!("Array already initialized\n");
        return E_FAIL;
    }
    array_desc = (*(*ctx).func).array_descs.offset(array_id as isize);
    if (*array_desc).dim_cnt != 0 {
        let ref mut fresh17 = *(*ctx).arrays.offset(array_id as isize);
        *fresh17 = SafeArrayCreate(
            VT_VARIANT as VARTYPE,
            (*array_desc).dim_cnt as UINT,
            (*array_desc).bounds,
        );
        if (*(*ctx).arrays.offset(array_id as isize)).is_null() {
            return E_OUTOFMEMORY;
        }
    }
    (*ref_0.u.v).n1.n2.vt = (VT_ARRAY
        | VT_BYREF
        | VT_VARIANT) as VARTYPE;
    (*ref_0.u.v).n1.n2.n3.pparray = (*ctx).arrays.offset(array_id as isize);
    return S_OK;
}

unsafe extern "C" fn interp_step(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let ident: BSTR = (*(*ctx).instr).arg2.bstr;
    let mut gteq_zero: BOOL = 0;
    let mut zero: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut ref_0: ref_t = ref_t {
        type_: REF_NONE,
        u: ref_t_u {
            d: ref_t_u_d {
                disp: ::core::ptr::null_mut::<IDispatch>(),
                id: 0,
            },
        },
    };
    let mut hres: HRESULT = 0;
    WINE_TRACE!("%s\n", debugstr_w(ident as *const WCHAR));
    zero.n1.n2.vt = VT_I2 as VARTYPE;
    zero.n1.n2.n3.iVal = 0 as SHORT;
    hres = VarCmp(
        stack_top(ctx, 0) as LPVARIANT,
        &raw mut zero,
        (*(*ctx).script).lcid,
        0 as ULONG,
    );
    if hres < 0 {
        return hres;
    }
    gteq_zero = (hres == (VARCMP_GT as HRESULT) || hres == (VARCMP_EQ as HRESULT)) as ::core::ffi::c_int as BOOL;
    hres = lookup_identifier(ctx, ident, VBDISP_ANY, &raw mut ref_0);
    if hres < 0 {
        return hres;
    }
    if ref_0.type_ as ::core::ffi::c_uint != REF_VAR as ::core::ffi::c_uint {
        WINE_FIXME!("%s is not REF_VAR\n", debugstr_w(ident as *const WCHAR));
        return E_FAIL;
    }
    hres = VarCmp(
        ref_0.u.v as LPVARIANT,
        stack_top(ctx, 1) as LPVARIANT,
        (*(*ctx).script).lcid,
        0 as ULONG,
    );
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_EQ as HRESULT)
        || hres == (if gteq_zero != 0 { (VARCMP_LT as i32) } else { (VARCMP_GT as i32) })
    {
        (*ctx).instr = (*ctx).instr.offset(1);
    } else {
        stack_popn(ctx, 2 as ::core::ffi::c_uint);
        instr_jmp(ctx, (*(*ctx).instr).arg1.uint);
    }
    return S_OK;
}

unsafe extern "C" fn interp_newenum(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: variant_val_t = core::mem::zeroed();
    let mut r: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    stack_pop_deref(ctx, core::ptr::addr_of_mut!(v));
    assert!(V_VT!(stack_top(ctx, 0)) == (VT_EMPTY) as u16);
    r = stack_top(ctx, 0);

    let vt: i32 = (*v.v).n1.n2.vt as i32;
    if vt == (VT_DISPATCH | VT_BYREF) || vt == VT_DISPATCH {
        let mut iter: *mut IEnumVARIANT = core::ptr::null_mut();
        let mut dp: DISPPARAMS = core::mem::zeroed();
        let mut iterv: VARIANT = core::mem::zeroed();

        hres = disp_call(
            (*ctx).script,
            if ((V_VT!(v.v) as u32 & VT_BYREF as u32) != 0) { *V_DISPATCHREF!(v.v) } else { V_DISPATCH!(v.v) },
            DISPID_NEWENUM,
            core::ptr::addr_of_mut!(dp),
            core::ptr::addr_of_mut!(iterv),
        );
        release_val(core::ptr::addr_of_mut!(v));
        if hres < 0 {
            return hres;
        }

        if (V_VT!(core::ptr::addr_of_mut!(iterv))) as u32 != VT_UNKNOWN
            && V_VT!(core::ptr::addr_of_mut!(iterv)) != (VT_DISPATCH as u16)
        {
            VariantClear(core::ptr::addr_of_mut!(iterv));
            return hres;
        }

        hres = IUnknown_QueryInterface(
            V_UNKNOWN!(core::ptr::addr_of_mut!(iterv)),
            core::ptr::addr_of!(IID_IEnumVARIANT),
            core::ptr::addr_of_mut!(iter) as *mut *mut core::ffi::c_void,
        );
        IUnknown_Release(V_UNKNOWN!(core::ptr::addr_of_mut!(iterv)));
        if hres < 0 {
            return hres;
        }

        (*r).n1.n2.vt = VT_UNKNOWN as VARTYPE;
        (*r).n1.n2.n3.punkVal = iter as *mut IUnknown;
    } else if vt == (VT_VARIANT | VT_ARRAY)
        || vt == (VT_VARIANT | VT_ARRAY | VT_BYREF)
    {
        let mut iter: *mut IEnumVARIANT = core::ptr::null_mut();

        hres = create_safearray_iter(
            if ((V_VT!(v.v) as u32 & VT_BYREF as u32) != 0) { *V_ARRAYREF!(v.v) } else { V_ARRAY!(v.v) },
            core::ptr::addr_of_mut!(iter),
        );
        if hres < 0 {
            return hres;
        }

        (*r).n1.n2.vt = VT_UNKNOWN as VARTYPE;
        (*r).n1.n2.n3.punkVal = iter as *mut IUnknown;
    } else {
        FIXME!("Unsupported for %s\n", debugstr_variant(v.v));
        release_val(core::ptr::addr_of_mut!(v));
        return E_NOTIMPL;
    }

    return S_OK;
}

unsafe extern "C" fn interp_enumnext(ctx: *mut exec_ctx_t) -> HRESULT {
    let loop_end: ::core::ffi::c_uint = (*(*ctx).instr).arg1.uint;
    let ident: BSTR = (*(*ctx).instr).arg2.bstr;
    let mut v: VARIANT = core::mem::zeroed();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(v),
        rgdispidNamedArgs: core::ptr::addr_of_mut!(propput_dispid),
        cArgs: 1 as UINT,
        cNamedArgs: 1 as UINT,
    };
    let mut iter: *mut IEnumVARIANT;
    let mut do_continue: BOOL;
    let mut hres: HRESULT;

    if (*stack_top(ctx, 0)).n1.n2.vt as ::core::ffi::c_int
        == VT_EMPTY as ::core::ffi::c_int
    {
        return E_FAIL as HRESULT;
    }

    assert!(
        (*stack_top(ctx, 0)).n1.n2.vt as ::core::ffi::c_int
            == VT_UNKNOWN as ::core::ffi::c_int,
    );
    iter = (*stack_top(ctx, 0)).n1.n2.n3.punkVal
        as *mut IEnumVARIANT;

    v.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = IEnumVARIANT_Next(
        iter,
        1 as ULONG,
        core::ptr::addr_of_mut!(v),
        core::ptr::null_mut(),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    do_continue = (hres == S_OK as HRESULT) as BOOL;
    hres = assign_ident(
        ctx,
        ident,
        (DISPATCH_PROPERTYPUT | DISPATCH_PROPERTYPUTREF) as WORD,
        core::ptr::addr_of_mut!(dp),
    );
    VariantClear(core::ptr::addr_of_mut!(v));
    if hres < 0 as HRESULT {
        return hres;
    }

    if do_continue != 0 {
        (*ctx).instr = (*ctx).instr.offset(1);
    } else {
        stack_popn(ctx, 1 as ::core::ffi::c_uint);
        instr_jmp(ctx, loop_end);
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn interp_jmp(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: core::ffi::c_uint = (*(*ctx).instr).arg1.uint;

    instr_jmp(ctx, arg);
    return S_OK;
}

unsafe extern "C" fn interp_jmp_false(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: u32 = (*(*ctx).instr).arg1.uint;
    let mut hres: HRESULT = 0;
    let mut b: BOOL = 0;

    hres = stack_pop_bool(ctx, core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return hres;
    }

    if b != 0 {
        (*ctx).instr = (*ctx).instr.add(1);
    } else {
        instr_jmp(ctx, (*(*ctx).instr).arg1.uint);
    }
    return S_OK;
}

unsafe extern "C" fn interp_jmp_true(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: ::core::ffi::c_uint = (*(*ctx).instr).arg1.uint;
    let _ = arg;
    let mut hres: HRESULT = 0;
    let mut b: BOOL = 0;

    hres = stack_pop_bool(ctx, core::ptr::addr_of_mut!(b)) as HRESULT;
    if (hres < 0) {
        return hres;
    }

    if b != 0 {
        instr_jmp(ctx, (*(*ctx).instr).arg1.uint);
    } else {
        (*ctx).instr = (*ctx).instr.offset(1);
    }
    return S_OK;
}

unsafe extern "C" fn interp_ret(ctx: *mut exec_ctx_t) -> HRESULT {
    (*ctx).instr = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "C" fn interp_retval(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut val: variant_val_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    if val.owned != 0 {
        VariantClear(core::ptr::addr_of_mut!((*ctx).ret_val));
        (*ctx).ret_val = *val.v;
    } else {
        hres = VariantCopy(core::ptr::addr_of_mut!((*ctx).ret_val), val.v);
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}

unsafe extern "C" fn interp_stop(ctx: *mut exec_ctx_t) -> HRESULT {
    WARN!("\n");
    S_OK
}

unsafe extern "C" fn interp_me(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();

    WINE_TRACE!("\n");
    IDispatch_AddRef((*ctx).this_obj);
    V_VT!(core::ptr::addr_of_mut!(v)) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(core::ptr::addr_of_mut!(v)) = (*ctx).this_obj;
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_bool(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: VARIANT_BOOL = (*(*ctx).instr).arg1.lng as VARIANT_BOOL;
    let mut v: VARIANT = core::mem::zeroed();

    (*(&raw mut v as *mut tagVARIANT)).n1.n2.vt = (VT_BOOL) as u16;
    (*(&raw mut v as *mut tagVARIANT)).n1.n2.n3.boolVal = arg;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_errmode(ctx: *mut exec_ctx_t) -> HRESULT {
    let err_mode: i32 = (*(*ctx).instr).arg1.uint as i32;
    WINE_TRACE!("%d\n", err_mode);
    (*ctx).resume_next = err_mode as BOOL;
    clear_ei(core::ptr::addr_of_mut!((*(*ctx).script).ei));
    return S_OK;
}

unsafe extern "C" fn interp_string(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();

    V_VT!(core::ptr::addr_of_mut!(v)) = (VT_BSTR) as u16;
    V_BSTR!(core::ptr::addr_of_mut!(v)) = SysAllocString((*(*ctx).instr).arg1.str_ as *const OLECHAR);
    if ((*V_BSTR!(core::ptr::addr_of_mut!(v))) == 0) {
        return E_OUTOFMEMORY;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_int(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: LONG = (*(*ctx).instr).arg1.lng;
    let mut v: VARIANT = core::mem::zeroed();
    WINE_TRACE!("%d\n", arg);
    if arg == arg as INT16 as ::core::ffi::c_int {
        V_VT!(&raw mut v) = (VT_I2) as u16;
        V_I2!(&raw mut v) = arg as SHORT;
    } else {
        V_VT!(&raw mut v) = (VT_I4) as u16;
        V_I4!(&raw mut v) = arg;
    }
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_double(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: *const DOUBLE = (*(*ctx).instr).arg1.dbl;
    let mut v: VARIANT = core::mem::zeroed();

    TRACE!("%lf\n", *arg);

    V_VT!(&raw mut v) = VT_R8 as VARTYPE;
    V_R8!(&raw mut v) = *arg;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_empty(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();

    V_VT!(&raw mut v) = VT_EMPTY as VARTYPE;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_null(ctx: *mut exec_ctx_t) -> HRESULT {
    // TRACE("\n");
    stack_push_null(ctx)
}

unsafe extern "C" fn interp_nothing(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();

    v.n1.n2.vt = VT_DISPATCH as VARTYPE;
    v.n1.n2.n3.pdispVal = core::ptr::null_mut();
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_hres(ctx: *mut exec_ctx_t) -> HRESULT {
    let arg = (*(*ctx).instr).arg1.uint;
    let mut v: VARIANT = core::mem::zeroed();

    V_VT!(core::ptr::addr_of_mut!(v)) = (VT_ERROR) as u16;
    V_ERROR!(core::ptr::addr_of_mut!(v)) = (arg) as i32;
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_not(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut val: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    hres = VarNot(val.v, core::ptr::addr_of_mut!(v));
    release_val(core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_and(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarAnd(l.v as LPVARIANT, r.v as LPVARIANT, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_or(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarOr(
            l.v as LPVARIANT,
            r.v as LPVARIANT,
            core::ptr::addr_of_mut!(v),
        );
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_xor(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarXor(l.v, r.v, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_eqv(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");
    hres = stack_pop_val(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }
    hres = stack_pop_val(ctx, &raw mut l);
    if hres >= 0 {
        hres = VarEqv(l.v, r.v, &raw mut v);
        release_val(&raw mut l);
    }
    release_val(&raw mut r);
    if hres < 0 {
        return hres;
    }
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_imp(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    // WINE_TRACE("\n") elided: the trace macro is blanked in the C source.

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarImp(l.v, r.v, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn var_cmp(ctx: *mut exec_ctx_t, l: *mut VARIANT, r: *mut VARIANT) -> HRESULT {
    return VarCmp(l, r, (*(*ctx).script).lcid, 0);
}

unsafe extern "C" fn cmp_oper(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut l: variant_val_t = core::mem::zeroed();
    let mut r: variant_val_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = var_cmp(ctx, l.v, r.v);
        release_val(core::ptr::addr_of_mut!(l));
    }

    release_val(core::ptr::addr_of_mut!(r));
    return hres;
}

unsafe extern "C" fn interp_equal(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");
    hres = cmp_oper(ctx);
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    v.n1.n2.vt = VT_BOOL as VARTYPE;
    v.n1.n2.n3.boolVal = (if hres == (VARCMP_EQ as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_nequal(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = cmp_oper(ctx);
    if (hres) < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    V_VT!(core::ptr::addr_of_mut!(v)) = VT_BOOL as VARTYPE;
    V_BOOL!(core::ptr::addr_of_mut!(v)) = (if hres != (VARCMP_EQ as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_gt(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = cmp_oper(ctx);
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    V_VT!(core::ptr::addr_of_mut!(v)) = (VT_BOOL) as u16;
    V_BOOL!(core::ptr::addr_of_mut!(v)) = if hres == (VARCMP_GT as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_gteq(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = cmp_oper(ctx);
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    V_VT!(core::ptr::addr_of_mut!(v)) = (VT_BOOL) as u16;
    V_BOOL!(core::ptr::addr_of_mut!(v)) = if hres == (VARCMP_GT as HRESULT) || hres == (VARCMP_EQ as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_lt(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = cmp_oper(ctx);
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    v.n1.n2.vt = VT_BOOL as VARTYPE;
    v.n1.n2.n3.boolVal = (if hres == (VARCMP_LT as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_lteq(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = cmp_oper(ctx);
    if hres < 0 {
        return hres;
    }
    if hres == (VARCMP_NULL as HRESULT) {
        return stack_push_null(ctx);
    }

    V_VT!(core::ptr::addr_of_mut!(v)) = (VT_BOOL) as u16;
    V_BOOL!(core::ptr::addr_of_mut!(v)) = if hres == (VARCMP_LT as HRESULT) || hres == (VARCMP_EQ as HRESULT) {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_case(mut ctx: *mut exec_ctx_t) -> HRESULT {
    let arg: ::core::ffi::c_uint = (*(*ctx).instr).arg1.uint;
    let mut v: variant_val_t = variant_val_t {
        v: ::core::ptr::null_mut::<VARIANT>(),
        store: tagVARIANT {
            n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                    vt: 0,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
                },
            },
        },
        owned: 0,
    };
    let mut hres: HRESULT = 0;
    WINE_TRACE!("%d\n", arg);

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    hres = var_cmp(
        ctx,
        stack_top(ctx, 0),
        v.v,
    );
    release_val(core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    if hres == (VARCMP_EQ as HRESULT) {
        stack_popn(ctx, 1);
        instr_jmp(ctx, arg);
    } else {
        (*ctx).instr = (*ctx).instr.offset(1);
    }

    return S_OK;
}

unsafe extern "C" fn disp_cmp(disp1: *mut IDispatch, disp2: *mut IDispatch, ret: *mut VARIANT_BOOL) -> HRESULT {
    let mut identity: *mut IObjectIdentity = core::ptr::null_mut();
    let mut unk1: *mut IUnknown = core::ptr::null_mut();
    let mut unk2: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    if disp1 == disp2 {
        *ret = VARIANT_TRUE;
        return S_OK;
    }

    if disp1.is_null() || disp2.is_null() {
        *ret = VARIANT_FALSE;
        return S_OK;
    }

    hres = IDispatch_QueryInterface(
        disp1,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk1) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = IDispatch_QueryInterface(
        disp2,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk2) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        IUnknown_Release(unk1);
        return hres;
    }

    if unk1 == unk2 {
        *ret = VARIANT_TRUE;
    } else {
        hres = IUnknown_QueryInterface(
            unk1,
            core::ptr::addr_of!(IID_IObjectIdentity),
            core::ptr::addr_of_mut!(identity) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IObjectIdentity_IsEqualObject(identity, unk2);
            IObjectIdentity_Release(identity);
            *ret = if hres == S_OK {
                VARIANT_TRUE
            } else {
                VARIANT_FALSE
            };
        } else {
            *ret = VARIANT_FALSE;
        }
    }

    IUnknown_Release(unk1);
    IUnknown_Release(unk2);
    return S_OK;
}

unsafe extern "C" fn interp_is(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut l: *mut IDispatch = core::ptr::null_mut();
    let mut r: *mut IDispatch = core::ptr::null_mut();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_disp(ctx, &raw mut r);
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_disp(ctx, &raw mut l);
    if hres >= 0 {
        V_VT!(&raw mut v) = VT_BOOL as VARTYPE;
        hres = disp_cmp(l, r, &raw mut V_BOOL!(&raw mut v));
        if !l.is_null() {
            IDispatch_Release(l);
        }
    }
    if !r.is_null() {
        IDispatch_Release(r);
    }
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, &raw mut v);
}

unsafe extern "C" fn interp_concat(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarCat(
            l.v as LPVARIANT,
            r.v as LPVARIANT,
            core::ptr::addr_of_mut!(v),
        );
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_add(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarAdd(
            l.v as LPVARIANT,
            r.v as LPVARIANT,
            core::ptr::addr_of_mut!(v),
        );
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_sub(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarSub(l.v as LPVARIANT, r.v as LPVARIANT, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_mod(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarMod(l.v, r.v, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_idiv(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarIdiv(
            l.v as LPVARIANT,
            r.v as LPVARIANT,
            core::ptr::addr_of_mut!(v),
        );
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_div(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed::<variant_val_t>();
    let mut l: variant_val_t = core::mem::zeroed::<variant_val_t>();
    let mut v: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if ((hres) < 0) {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if ((hres) >= 0) {
        hres = VarDiv(l.v as LPVARIANT, r.v as LPVARIANT, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if ((hres) < 0) {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_mul(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarMul(
            l.v as LPVARIANT,
            r.v as LPVARIANT,
            core::ptr::addr_of_mut!(v),
        );
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_exp(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut r: variant_val_t = core::mem::zeroed();
    let mut l: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    TRACE!("\n");

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(l));
    if hres >= 0 {
        hres = VarPow(l.v, r.v, core::ptr::addr_of_mut!(v));
        release_val(core::ptr::addr_of_mut!(l));
    }
    release_val(core::ptr::addr_of_mut!(r));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_neg(ctx: *mut exec_ctx_t) -> HRESULT {
    let mut val: variant_val_t = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = stack_pop_val(ctx, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    hres = VarNeg(val.v as LPVARIANT, core::ptr::addr_of_mut!(v));
    release_val(core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    return stack_push(ctx, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn interp_incc(ctx: *mut exec_ctx_t) -> HRESULT {
    let ident: BSTR = (*(*ctx).instr).arg1.bstr;
    let mut v: VARIANT = core::mem::zeroed();
    let mut ref_: ref_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = lookup_identifier(ctx, ident, VBDISP_LET, core::ptr::addr_of_mut!(ref_));
    if hres < 0 {
        return hres;
    }

    if ref_.type_ as ::core::ffi::c_uint != (REF_VAR as u32) {
        return E_FAIL;
    }

    hres = VarAdd(
        stack_top(ctx, 0) as LPVARIANT,
        ref_.u.v as LPVARIANT,
        core::ptr::addr_of_mut!(v),
    );
    if hres < 0 {
        return hres;
    }

    VariantClear(ref_.u.v);
    *ref_.u.v = v;
    return S_OK;
}

unsafe extern "C" fn interp_catch(ctx: *mut exec_ctx_t) -> HRESULT {
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn release_dynamic_vars(mut var: *mut dynamic_var_t) {
    while !var.is_null() {
        VariantClear(core::ptr::addr_of_mut!((*var).v));
        var = (*var).next as *mut dynamic_var_t;
    }
}

unsafe extern "C" fn release_exec(ctx: *mut exec_ctx_t) {
    let mut i: ::core::ffi::c_uint = 0;

    VariantClear(core::ptr::addr_of_mut!((*ctx).ret_val));
    release_dynamic_vars((*ctx).dynamic_vars);

    if !(*ctx).this_obj.is_null() {
        IDispatch_Release((*ctx).this_obj);
    }

    if !(*ctx).args.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*(*ctx).func).arg_cnt {
            VariantClear((*ctx).args.add(i as usize));
            i = i.wrapping_add(1);
        }
    }

    if !(*ctx).vars.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*(*ctx).func).var_cnt {
            VariantClear((*ctx).vars.add(i as usize));
            i = i.wrapping_add(1);
        }
    }

    if !(*ctx).arrays.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*(*ctx).func).var_cnt {
            if !(*(*ctx).arrays.add(i as usize)).is_null() {
                SafeArrayDestroy(*(*ctx).arrays.add(i as usize));
            }
            i = i.wrapping_add(1);
        }
        heap_free((*ctx).arrays as *mut ::core::ffi::c_void);
    }

    heap_pool_free(core::ptr::addr_of_mut!((*ctx).heap));
    heap_free((*ctx).args as *mut ::core::ffi::c_void);
    heap_free((*ctx).vars as *mut ::core::ffi::c_void);
    heap_free((*ctx).stack as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn exec_script(ctx: *mut script_ctx_t, extern_caller: BOOL, func: *mut function_t, vbthis: *mut vbdisp_t, dp: *mut DISPPARAMS, res: *mut VARIANT) -> HRESULT {
    let mut exec: exec_ctx_t = core::mem::zeroed();
    let mut op: vbsop_t = OP_add;
    let mut hres: HRESULT = S_OK;

    exec.code = (*func).code_ctx;

    let arg_mismatch: bool = if !dp.is_null() {
        (*func).arg_cnt != arg_cnt(dp)
    } else {
        (*func).arg_cnt != 0
    };
    if arg_mismatch {
        return E_FAIL;
    }

    heap_pool_init(core::ptr::addr_of_mut!(exec.heap));

    if (*func).arg_cnt != 0 {
        let mut v: *mut VARIANT = core::ptr::null_mut();
        let mut i: u32 = 0;

        exec.args = heap_alloc_zero(
            ((*func).arg_cnt as usize).wrapping_mul(core::mem::size_of::<VARIANT>()),
        ) as *mut VARIANT;
        if exec.args.is_null() {
            release_exec(core::ptr::addr_of_mut!(exec));
            return E_OUTOFMEMORY;
        }

        while i < (*func).arg_cnt {
            v = get_arg(dp, i);
            if (V_VT!(v)) as i32 == (VT_VARIANT | VT_BYREF) {
                if (*(*func).args.offset(i as isize)).by_ref != 0 {
                    *exec.args.offset(i as isize) = *v;
                } else {
                    hres = VariantCopyInd(
                        exec.args.offset(i as isize),
                        V_VARIANTREF!(v),
                    );
                }
            } else {
                hres = VariantCopyInd(exec.args.offset(i as isize), v);
            }
            if hres < 0 {
                release_exec(core::ptr::addr_of_mut!(exec));
                return hres;
            }
            i = i.wrapping_add(1);
        }
    } else {
        exec.args = core::ptr::null_mut();
    }

    if (*func).var_cnt != 0 {
        exec.vars = heap_alloc_zero(
            ((*func).var_cnt as usize).wrapping_mul(core::mem::size_of::<VARIANT>()),
        ) as *mut VARIANT;
        if exec.vars.is_null() {
            release_exec(core::ptr::addr_of_mut!(exec));
            return E_OUTOFMEMORY;
        }
    } else {
        exec.vars = core::ptr::null_mut();
    }

    exec.stack_size = 16;
    exec.top = 0;
    exec.stack = heap_alloc(
        (exec.stack_size as usize).wrapping_mul(core::mem::size_of::<VARIANT>()),
    ) as *mut VARIANT;
    if exec.stack.is_null() {
        release_exec(core::ptr::addr_of_mut!(exec));
        return E_OUTOFMEMORY;
    }

    if extern_caller != 0 {
        IActiveScriptSite_OnEnterScript((*ctx).site);
    }

    if !vbthis.is_null() {
        exec.this_obj = core::ptr::addr_of_mut!((*vbthis).IDispatchEx_iface) as *mut IDispatch;
        exec.vbthis = vbthis;
    } else if !(*ctx).host_global.is_null() {
        exec.this_obj = (*ctx).host_global;
    } else {
        exec.this_obj = core::ptr::addr_of_mut!((*(*ctx).script_obj).IDispatchEx_iface) as *mut IDispatch;
    }
    IDispatch_AddRef(exec.this_obj);

    exec.instr = (*exec.code).instrs.offset((*func).code_off as isize);
    exec.script = ctx;
    exec.func = func;

    while !exec.instr.is_null() {
        op = (*exec.instr).op;
        hres = ((op_funcs[op as usize]).unwrap_unchecked())(core::ptr::addr_of_mut!(exec));
        if hres < 0 {
            if hres as u32 != SCRIPT_E_RECORDED {
                clear_ei(core::ptr::addr_of_mut!((*ctx).ei));

                hres = map_hres(hres);
                (*ctx).ei.scode = hres as _;
                (*ctx).ei.bstrSource = get_vbscript_string((VBS_RUNTIME_ERROR as i32));
                (*ctx).ei.bstrDescription = get_vbscript_error_string(hres);
            } else {
                hres = (*ctx).ei.scode as HRESULT;
            }

            if exec.resume_next != 0 {
                let mut stack_off: u32 = 0;

                WARN!("Failed %08x in resume next mode\n", hres);

                /*
                 * Unwinding here is simple. We need to find the next OP_catch, which contains
                 * information about expected stack size and jump offset on error. Generated
                 * bytecode needs to guarantee, that simple jump and stack adjustment will
                 * guarantee proper execution continuation.
                 */
                exec.instr = exec.instr.offset(1);
                while (*exec.instr).op != OP_catch {
                    exec.instr = exec.instr.offset(1);
                }

                stack_off = (*exec.instr).arg2.uint;
                instr_jmp(core::ptr::addr_of_mut!(exec), (*exec.instr).arg1.uint);

                if exec.top > stack_off {
                    stack_popn(core::ptr::addr_of_mut!(exec), exec.top.wrapping_sub(stack_off));
                } else if exec.top < stack_off {
                    let mut v: VARIANT = core::mem::zeroed();

                    v.n1.n2.vt = VT_EMPTY as VARTYPE;
                    while exec.top < stack_off {
                        hres = stack_push(core::ptr::addr_of_mut!(exec), core::ptr::addr_of_mut!(v));
                        if hres < 0 {
                            break;
                        }
                    }
                }

                continue;
            } else {
                WARN!("Failed %08x\n", hres);
                stack_popn(core::ptr::addr_of_mut!(exec), exec.top);
                break;
            }
        }

        exec.instr = exec.instr.offset(op_move[op as usize] as isize);
    }

    ASSERT!(!exec.top);

    if extern_caller != 0 {
        IActiveScriptSite_OnLeaveScript((*ctx).site);
        if hres < 0 {
            if (*ctx).ei.scode == 0 {
                (*ctx).ei.scode = hres as _;
            }
            hres = report_script_error(ctx);
        }
    }

    if hres >= 0 && !res.is_null() {
        *res = exec.ret_val;
        exec.ret_val.n1.n2.vt = VT_EMPTY as VARTYPE;
    }

    release_exec(core::ptr::addr_of_mut!(exec));
    return hres;
}
