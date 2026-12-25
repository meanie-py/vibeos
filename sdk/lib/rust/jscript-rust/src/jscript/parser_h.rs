use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub union ccval_t_u {
    pub b: BOOL,
    pub n: f64,
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct literal_regexp_t {
    pub str_: *mut jsstr_t,
    pub flags: DWORD,
}

#[repr(C)]
pub union literal_u {
    pub dval: f64,
    pub str_: *mut jsstr_t,
    pub bval: BOOL,
    pub regexp: literal_regexp_t,
}



pub unsafe extern "C" fn parser_alloc(ctx: *mut parser_ctx_t, size: DWORD) -> *mut core::ffi::c_void {
    return heap_pool_alloc(core::ptr::addr_of_mut!((*ctx).heap), size);
}

unsafe extern "C" fn parser_alloc_tmp(ctx: *mut parser_ctx_t, size: DWORD) -> *mut core::ffi::c_void {
    return heap_pool_alloc(core::ptr::addr_of_mut!((*(*ctx).script).tmp_heap), size);
}

pub unsafe extern "C" fn ccval_num(n: f64) -> ccval_t {
    let mut r: ccval_t = core::mem::zeroed();
    r.is_num = TRUE;
    r.u.n = n;
    return r;
}

pub unsafe extern "C" fn ccval_bool(b: BOOL) -> ccval_t {
    let mut r: ccval_t = core::mem::zeroed();
    r.is_num = FALSE;
    r.u.b = b;
    return r;
}

pub unsafe extern "C" fn get_ccbool(v: ccval_t) -> BOOL {
    return if v.is_num != 0 {
        (v.u.n != (0) as f64) as BOOL
    } else {
        v.u.b
    };
}

unsafe extern "C" fn get_ccnum(v: ccval_t) -> f64 {
    return if v.is_num != 0 {
        v.u.n
    } else {
        v.u.b as f64
    };
}
