use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[cfg(target_arch = "x86")]
#[repr(C)]
#[derive(Clone, Copy)]
pub union _jsval_t_u_s_u {
    pub obj: *mut IDispatch,
    pub str: *mut jsstr_t,
    pub b: BOOL,
    pub v: *mut VARIANT,
    pub as_uintptr: UINT_PTR,
}

#[cfg(target_arch = "x86")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct _jsval_t_u_s {
    pub u: _jsval_t_u_s_u,
    pub tag: jsval_type_t,
}

#[cfg(target_arch = "x86")]
#[repr(C)]
#[derive(Clone, Copy)]
pub union _jsval_t_u {
    pub n: f64,
    pub s: _jsval_t_u_s,
}

#[cfg(target_arch = "x86")]
const _: () = assert!(core::mem::size_of::<_jsval_t>() == core::mem::size_of::<f64>());

#[cfg(not(target_arch = "x86"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub union _jsval_t_u {
    pub obj: *mut IDispatch,
    pub str: *mut jsstr_t,
    pub n: f64,
    pub b: BOOL,
    pub v: *mut VARIANT,
}

pub unsafe extern "C" fn jsval_bool(b: BOOL) -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(*core::ptr::addr_of_mut!(ret)) = JSV_BOOL;
    __JSVAL_BOOL!(*core::ptr::addr_of_mut!(ret)) = b;
    return ret;
}

pub unsafe extern "C" fn jsval_string(str: *mut jsstr_t) -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(*core::ptr::addr_of_mut!(ret)) = JSV_STRING;
    __JSVAL_STR!(*core::ptr::addr_of_mut!(ret)) = str;
    return ret;
}

pub unsafe extern "C" fn jsval_disp(obj: *mut IDispatch) -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(*core::ptr::addr_of_mut!(ret)) = JSV_OBJECT;
    __JSVAL_OBJ!(*core::ptr::addr_of_mut!(ret)) = obj;
    return ret;
}

pub unsafe extern "C" fn jsval_obj(mut obj: *mut jsdisp_t) -> jsval_t {
    return jsval_disp(to_disp(obj));
}

pub unsafe extern "C" fn jsval_null() -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(ret) = JSV_NULL;
    __JSVAL_BOOL!(ret) = FALSE;
    return ret;
}

pub unsafe extern "C" fn jsval_null_disp() -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(ret) = JSV_NULL as jsval_type_t;
    __JSVAL_BOOL!(ret) = TRUE as BOOL;
    return ret;
}

pub unsafe extern "C" fn jsval_undefined() -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    __JSVAL_TYPE!(ret) = JSV_UNDEFINED;
    return ret;
}

pub unsafe extern "C" fn jsval_number(mut n: f64) -> jsval_t {
    let mut ret: jsval_t = core::mem::zeroed();
    #[cfg(target_arch = "x86")]
    {
        ret.u.n = n;
        /* normalize NaN value */
        if (ret.u.s.tag & 0x7ff00000) == 0x7ff00000 {
            /* isinf */
            if (ret.u.s.tag & 0xfffff) != 0 {
                ret.u.s.tag = 0x7ff80000;
                ret.u.s.u.as_uintptr = !0;
            } else if ret.u.s.u.as_uintptr != 0 {
                ret.u.s.tag = 0x7ff80000;
            }
        }
    }
    #[cfg(not(target_arch = "x86"))]
    {
        __JSVAL_TYPE!(ret) = JSV_NUMBER;
        ret.u.n = n;
    }
    return ret;
}

pub unsafe extern "C" fn is_object_instance(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) as ::core::ffi::c_uint == JSV_OBJECT as ::core::ffi::c_uint) as BOOL;
}

pub unsafe extern "C" fn is_undefined(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) == JSV_UNDEFINED) as BOOL;
}

pub unsafe extern "C" fn is_null(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) == JSV_NULL) as BOOL;
}

pub unsafe extern "C" fn is_null_disp(v: jsval_t) -> i32 {
    return (is_null(v) != 0 && __JSVAL_BOOL!(v) != 0) as i32;
}

pub unsafe extern "C" fn is_string(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) == JSV_STRING) as BOOL;
}

pub unsafe extern "C" fn is_number(mut v: jsval_t) -> BOOL {
    #[cfg(target_arch = "x86")]
    {
        return ((v.u.s.tag & 0x7ff10000) != 0x7ff10000) as BOOL;
    }
    #[cfg(not(target_arch = "x86"))]
    {
        return (v.type_ as ::core::ffi::c_uint
            == JSV_NUMBER as ::core::ffi::c_uint) as BOOL;
    }
}

pub unsafe extern "C" fn is_variant(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) == JSV_VARIANT) as BOOL;
}

pub unsafe extern "C" fn is_bool(v: jsval_t) -> BOOL {
    return (__JSVAL_TYPE!(v) == JSV_BOOL) as BOOL;
}
pub unsafe extern "C" fn jsval_type(mut v: jsval_t) -> jsval_type_t {
    #[cfg(target_arch = "x86")]
    {
        return if is_number(v) != 0 { JSV_NUMBER } else { v.u.s.tag };
    }
    #[cfg(not(target_arch = "x86"))]
    {
        return v.type_;
    }
}

pub unsafe extern "C" fn get_object(v: jsval_t) -> *mut IDispatch {
    __JSVAL_OBJ!(v)
}

pub unsafe extern "C" fn get_number(v: jsval_t) -> f64 {
    return v.u.n;
}

pub unsafe extern "C" fn get_string(v: jsval_t) -> *mut jsstr_t {
    __JSVAL_STR!(v)
}

pub unsafe extern "C" fn get_variant(v: jsval_t) -> *mut VARIANT {
    __JSVAL_VAR!(v)
}

pub unsafe extern "C" fn get_bool(v: jsval_t) -> BOOL {
    __JSVAL_BOOL!(v)
}
