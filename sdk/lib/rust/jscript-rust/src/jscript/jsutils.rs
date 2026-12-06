// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::bool::create_bool;
use crate::jscript::number::create_number;
use crate::jscript::string::create_string;
use crate::jscript::vbarray::create_vbarray;
use crate::jscript::jsstr::jsstr_null_bstr;
use crate::jscript::jsstr::jsstr_to_bstr;
use crate::jscript::date::variant_date_to_number;
use crate::jscript::date::variant_date_to_string;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_0ECF85F15477: [u16; 9] = [0x0049u16, 0x006E, 0x0066, 0x0069, 0x006E, 0x0069, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_8DC34E6D02C8: [u16; 8] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_9D03BE56949D: [u16; 10] = [0x002Du16, 0x0049, 0x006E, 0x0066, 0x0069, 0x006E, 0x0069, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_F078EF1160A2: [u16; 5] = [0x006Eu16, 0x0075, 0x006C, 0x006C, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MIN_BLOCK_SIZE: usize = 128;

pub const ARENA_FREE_FILLER: u8 = 0xaa;
#[no_mangle]
pub unsafe extern "C" fn debugstr_jsval(v: jsval_t) -> *const ::core::ffi::c_char {
    match jsval_type(v) {
        JSV_UNDEFINED => {
            return b"undefined\0".as_ptr() as *const core::ffi::c_char;
        }
        JSV_NULL => {
            return b"null\0".as_ptr() as *const core::ffi::c_char;
        }
        JSV_OBJECT => {
            return wine_dbg_sprintf(
                b"obj(%p)\0".as_ptr() as *const core::ffi::c_char,
                get_object(v),
            );
        }
        JSV_STRING => {
            return wine_dbg_sprintf(
                b"str(%s)\0".as_ptr() as *const core::ffi::c_char,
                debugstr_jsstr(get_string(v)),
            );
        }
        JSV_NUMBER => {
            return wine_dbg_sprintf(
                b"%lf\0".as_ptr() as *const core::ffi::c_char,
                get_number(v),
            );
        }
        JSV_BOOL => {
            return if get_bool(v) != 0 {
                b"true\0".as_ptr() as *const core::ffi::c_char
            } else {
                b"false\0".as_ptr() as *const core::ffi::c_char
            };
        }
        JSV_VARIANT => {
            return debugstr_variant(get_variant(v));
        }
        _ => {}
    }

    assert!(false);
    core::ptr::null()
}
unsafe extern "C" fn block_size(block: DWORD) -> DWORD {
    (MIN_BLOCK_SIZE << block) as _
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_init(heap: *mut heap_pool_t) {
    memset(heap as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<heap_pool_t>());
    list_init(core::ptr::addr_of_mut!((*heap).custom_blocks));
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_alloc(heap: *mut heap_pool_t, size: DWORD) -> *mut ::core::ffi::c_void {
    let mut list: *mut list = core::ptr::null_mut();
    let mut tmp: *mut core::ffi::c_void = core::ptr::null_mut();
    if (*heap).block_cnt == 0 {
        if (*heap).blocks.is_null() {
            (*heap).blocks = malloc(core::mem::size_of::<*mut core::ffi::c_void>() as size_t)
                as *mut *mut core::ffi::c_void;
            if (*heap).blocks.is_null() {
                return core::ptr::null_mut();
            }
        }
        tmp = malloc(block_size(0) as size_t);
        if tmp.is_null() {
            return core::ptr::null_mut();
        }
        *(*heap).blocks.offset(0 as isize) = tmp;
        (*heap).block_cnt = 1;
    }
    if (*heap).offset.wrapping_add(size) <= block_size((*heap).last_block) {
        tmp = ((*(*heap).blocks.offset((*heap).last_block as isize)) as *mut BYTE)
            .offset((*heap).offset as isize) as *mut core::ffi::c_void;
        (*heap).offset = (*heap).offset.wrapping_add(size);
        return tmp;
    }
    if size <= block_size((*heap).last_block.wrapping_add(1)) {
        if (*heap).last_block.wrapping_add(1) == (*heap).block_cnt {
            tmp = realloc(
                (*heap).blocks as *mut core::ffi::c_void,
                ((*heap).block_cnt.wrapping_add(1) as size_t)
                    .wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as size_t),
            );
            if tmp.is_null() {
                return core::ptr::null_mut();
            }
            (*heap).blocks = tmp as *mut *mut core::ffi::c_void;
            *(*heap).blocks.offset((*heap).block_cnt as isize) =
                malloc(block_size((*heap).block_cnt) as size_t);
            if (*(*heap).blocks.offset((*heap).block_cnt as isize)).is_null() {
                return core::ptr::null_mut();
            }
            (*heap).block_cnt = (*heap).block_cnt.wrapping_add(1);
        }
        (*heap).last_block = (*heap).last_block.wrapping_add(1);
        (*heap).offset = size;
        return *(*heap).blocks.offset((*heap).last_block as isize);
    }
    list = malloc((size as size_t).wrapping_add(core::mem::size_of::<list>() as size_t))
        as *mut list;
    if list.is_null() {
        return core::ptr::null_mut();
    }
    list_add_head(core::ptr::addr_of_mut!((*heap).custom_blocks), list);
    return list.offset(1 as isize) as *mut core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_grow(heap: *mut heap_pool_t, mem: *mut ::core::ffi::c_void, size: DWORD, inc: DWORD) -> *mut ::core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void = core::ptr::null_mut();
    if mem
        == (*(*heap).blocks.offset((*heap).last_block as isize) as *mut BYTE)
            .offset((*heap).offset as isize)
            .offset(-(size as isize)) as *mut core::ffi::c_void
        && (*heap).offset.wrapping_add(inc) < block_size((*heap).last_block)
    {
        (*heap).offset = (*heap).offset.wrapping_add(inc);
        return mem;
    }
    ret = heap_pool_alloc(heap, size.wrapping_add(inc));
    if !ret.is_null() {
        memcpy(ret, mem, size as usize);
    }
    ret
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_clear(heap: *mut heap_pool_t) {
    let mut tmp: *mut list;

    if heap.is_null() {
        return;
    }

    loop {
        tmp = list_head(core::ptr::addr_of_mut!((*heap).custom_blocks));
        if tmp.is_null() {
            break;
        }
        list_remove(tmp);
        free(tmp as *mut core::ffi::c_void);
    }

    if ((WARN_ON!(__wine_dbch_heap)) != 0) {
        let mut i: DWORD;

        i = 0;
        while i < (*heap).block_cnt {
            memset(
                *(*heap).blocks.offset(i as isize),
                ARENA_FREE_FILLER as core::ffi::c_int,
                block_size(i) as size_t,
            );
            i = i.wrapping_add(1);
        }
    }

    (*heap).offset = 0;
    (*heap).last_block = (*heap).offset;
    (*heap).mark = (FALSE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_free(heap: *mut heap_pool_t) {
    let mut i: DWORD;
    heap_pool_clear(heap);
    i = 0;
    while i < (*heap).block_cnt {
        free(*(*heap).blocks.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*heap).blocks as *mut core::ffi::c_void);
    heap_pool_init(heap);
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_mark(heap: *mut heap_pool_t) -> *mut heap_pool_t {
    if (*heap).mark != 0 {
        return core::ptr::null_mut();
    }
    (*heap).mark = TRUE as BOOL;
    heap
}
#[no_mangle]
pub unsafe extern "C" fn jsval_release(val: jsval_t) {
    match jsval_type(val) {
        JSV_OBJECT => {
            IDispatch_Release(get_object(val));
        }
        JSV_STRING => {
            jsstr_release(get_string(val));
        }
        JSV_VARIANT => {
            VariantClear(get_variant(val));
            free(get_variant(val) as *mut core::ffi::c_void);
        }
        _ => {}
    }
}
unsafe extern "C" fn jsval_variant(val: *mut jsval_t, var: *mut VARIANT) -> HRESULT {
    let mut v: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
    let mut hres: HRESULT;
    __JSVAL_TYPE!(*val) = JSV_VARIANT;
    v = malloc(core::mem::size_of::<VARIANT>() as size_t) as *mut VARIANT;
    __JSVAL_VAR!(*val) = v;
    if v.is_null() {
        *val = jsval_undefined();
        return E_OUTOFMEMORY;
    }

    (*v).n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantCopy(v as *mut VARIANTARG, var);
    if hres < 0 as HRESULT {
        *val = jsval_undefined();
        free(v as *mut core::ffi::c_void);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsval_copy(v: jsval_t, r: *mut jsval_t) -> HRESULT {
    match jsval_type(v) {
        JSV_UNDEFINED | JSV_NULL | JSV_NUMBER | JSV_BOOL => {
            *r = v;
            return S_OK;
        }
        JSV_OBJECT => {
            IDispatch_AddRef(get_object(v));
            *r = v;
            return S_OK;
        }
        JSV_STRING => {
            jsstr_addref(get_string(v));
            *r = v;
            return S_OK;
        }
        JSV_VARIANT => {
            return jsval_variant(r, get_variant(v));
        }
        _ => {}
    }

    assert!(false);
    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn variant_to_jsval(ctx: *mut script_ctx_t, mut var: *mut VARIANT, r: *mut jsval_t) -> HRESULT {
    if V_VT!(var) == (VT_VARIANT | VT_BYREF) {
        var = V_VARIANTREF!(var);
    }

    match V_VT!(var) {
        VT_EMPTY => {
            *r = jsval_undefined();
            return S_OK;
        }
        VT_NULL => {
            *r = jsval_null();
            return S_OK;
        }
        VT_BOOL => {
            *r = jsval_bool(V_BOOL!(var) as i32);
            return S_OK;
        }
        VT_I4 => {
            *r = jsval_number((V_I4!(var)) as f64);
            return S_OK;
        }
        VT_R8 => {
            *r = jsval_number((V_R8!(var)) as f64);
            return S_OK;
        }
        VT_BSTR => {
            let str: *mut jsstr_t;
            if !V_BSTR!(var).is_null() {
                str = jsstr_alloc_len(V_BSTR!(var), SysStringLen(V_BSTR!(var)));
                if str.is_null() {
                    return E_OUTOFMEMORY;
                }
            } else {
                str = jsstr_null_bstr();
            }

            *r = jsval_string(str);
            return S_OK;
        }
        VT_DISPATCH => {
            if V_DISPATCH!(var).is_null() {
                *r = if (*ctx).html_mode != 0 {
                    jsval_null()
                } else {
                    jsval_null_disp()
                };
                return S_OK;
            }
            if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD {
                let mut disp_host: *mut IWineJSDispatchHost =
                    ::core::ptr::null_mut::<IWineJSDispatchHost>();
                let mut hres: HRESULT;
                hres = IDispatch_QueryInterface(
                    V_DISPATCH!(var),
                    &raw const IID_IWineJSDispatchHost,
                    &raw mut disp_host as *mut *mut ::core::ffi::c_void,
                );
                if hres >= 0 {
                    let mut jsdisp_iface: *mut IWineJSDispatch =
                        ::core::ptr::null_mut::<IWineJSDispatch>();
                    hres = IWineJSDispatchHost_GetJSDispatch(disp_host, &raw mut jsdisp_iface);
                    IWineJSDispatchHost_Release(disp_host);
                    if hres >= 0 {
                        let jsdisp: *mut jsdisp_t =
                            to_jsdisp(jsdisp_iface as *mut IDispatch);
                        if (*jsdisp).ctx == ctx {
                            *r = jsval_obj(jsdisp);
                            return S_OK;
                        } else {
                            jsdisp_release(jsdisp);
                        }
                    }
                }
            }
            IDispatch_AddRef(V_DISPATCH!(var));
            *r = jsval_disp(V_DISPATCH!(var));
            return S_OK;
        }
        VT_I1 => {
            *r = jsval_number((V_I1!(var)) as f64);
            return S_OK;
        }
        VT_UI1 => {
            *r = jsval_number((V_UI1!(var)) as f64);
            return S_OK;
        }
        VT_I2 => {
            *r = jsval_number((V_I2!(var)) as f64);
            return S_OK;
        }
        VT_UI2 => {
            *r = jsval_number((V_UI2!(var)) as f64);
            return S_OK;
        }
        VT_INT => {
            *r = jsval_number((V_INT!(var)) as f64);
            return S_OK;
        }
        VT_UI4 => {
            *r = jsval_number((V_UI4!(var)) as f64);
            return S_OK;
        }
        VT_UI8 => {
            /*
             * Native doesn't support VT_UI8 here, but it's needed for IE9+ APIs
             * (native IE9 doesn't use jscript.dll for JavaScript).
             */
            *r = jsval_number((V_UI8!(var)) as f64);
            return S_OK;
        }
        VT_R4 => {
            *r = jsval_number((V_R4!(var)) as f64);
            return S_OK;
        }
        VT_CY => {
            /* FIXME: Native converts VT_CY to a special kind number type, which is
             * never converted to VT_I4 when it's converted back to VARIANT. */
            *r = jsval_number(V_CY!(var).int64 as f64 / 10000.0);
            WARN!(
                b"VT_CY: %lf\n\0".as_ptr() as PCHAR,
                get_number(*r),
            );
            return S_OK;
        }
        VT_UNKNOWN => {
            if !V_UNKNOWN!(var).is_null() {
                let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
                let mut hres: HRESULT;

                hres = IUnknown_QueryInterface(
                    V_UNKNOWN!(var),
                    &raw const IID_IDispatch,
                    &raw mut disp as *mut *mut ::core::ffi::c_void,
                );
                if hres >= 0 {
                    *r = jsval_disp(disp);
                    return S_OK;
                }
                return jsval_variant(r, var);
            } else {
                *r = if (*ctx).html_mode != 0 {
                    jsval_null()
                } else {
                    jsval_null_disp()
                };
                return S_OK;
            }
        }
        _ => {
            return jsval_variant(r, var);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn jsval_to_variant(val: jsval_t, retv: *mut VARIANT) -> HRESULT {
    match jsval_type(val) {
        JSV_UNDEFINED => {
            (*retv).n1.n2.vt = VT_EMPTY as VARTYPE;
            return S_OK;
        }
        JSV_NULL => {
            if get_bool(val) != 0 {
                (*retv).n1.n2.vt = VT_DISPATCH as VARTYPE;
                (*retv).n1.n2.n3.pdispVal = core::ptr::null_mut();
                return S_OK;
            }
            (*retv).n1.n2.vt = VT_NULL as VARTYPE;
            return S_OK;
        }
        JSV_OBJECT => {
            let host_disp: *mut IWineJSDispatchHost = get_host_dispatch(get_object(val));
            (*retv).n1.n2.vt = VT_DISPATCH as VARTYPE;
            if !host_disp.is_null() {
                (*retv).n1.n2.n3.pdispVal = host_disp as *mut IDispatch;
                return S_OK;
            }

            (*retv).n1.n2.n3.pdispVal = get_object(val);
            IDispatch_AddRef(get_object(val));
            return S_OK;
        }
        JSV_STRING => {
            (*retv).n1.n2.vt = VT_BSTR as VARTYPE;
            return jsstr_to_bstr(get_string(val), &raw mut (*retv).n1.n2.n3.bstrVal);
        }
        JSV_NUMBER => {
            let n: f64 = get_number(val);

            if is_int32(n) != 0 {
                (*retv).n1.n2.vt = VT_I4 as VARTYPE;
                (*retv).n1.n2.n3.lVal = n as LONG;
            } else {
                (*retv).n1.n2.vt = VT_R8 as VARTYPE;
                (*retv).n1.n2.n3.dblVal = n as DOUBLE;
            }

            return S_OK;
        }
        JSV_BOOL => {
            (*retv).n1.n2.vt = VT_BOOL as VARTYPE;
            (*retv).n1.n2.n3.boolVal = (if get_bool(val) != 0 {
                VARIANT_TRUE
            } else {
                VARIANT_FALSE
            }) as VARIANT_BOOL;
            return S_OK;
        }
        JSV_VARIANT => {
            (*retv).n1.n2.vt = VT_EMPTY as VARTYPE;
            return VariantCopy(retv as *mut VARIANTARG, get_variant(val));
        }
        _ => {}
    }

    assert!(0 != 0);
    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn to_primitive(ctx: *mut script_ctx_t, val: jsval_t, ret: *mut jsval_t, mut hint: hint_t) -> HRESULT {
    if is_object_instance(val) != 0 {
        let mut jsdisp: *mut jsdisp_t;
        let mut prim: jsval_t = core::mem::zeroed();
        let mut id: DISPID = core::mem::zeroed();
        let mut hres: HRESULT;

        jsdisp = iface_to_jsdisp(get_object(val));
        if jsdisp.is_null() {
            return disp_propget(ctx, get_object(val), (DISPID_VALUE) as DISPID, ret);
        }

        if hint == NO_HINT {
            hint = if is_class(jsdisp, JSCLASS_DATE) != 0 {
                HINT_STRING
            } else {
                HINT_NUMBER
            };
        }

        /* Native implementation doesn't throw TypeErrors, returns strange values */

        hres = jsdisp_get_id(
            jsdisp,
            if hint == HINT_STRING { RUSTCONV_WSTR_BA604A4F9B54.as_ptr() } else { RUSTCONV_WSTR_8DC34E6D02C8.as_ptr() },
            0,
            &mut id,
        );
        if hres >= 0 {
            hres = jsdisp_call(
                jsdisp,
                id,
                (DISPATCH_METHOD) as WORD,
                0,
                core::ptr::null_mut(),
                &mut prim,
            );
            if hres < 0 {
                WARN!("call error - forwarding exception\n");
                jsdisp_release(jsdisp);
                return hres;
            } else if is_object_instance(prim) == 0 {
                jsdisp_release(jsdisp);
                *ret = prim;
                return S_OK;
            } else {
                IDispatch_Release(get_object(prim));
            }
        } else if hres != DISP_E_UNKNOWNNAME {
            jsdisp_release(jsdisp);
            return hres;
        }

        hres = jsdisp_get_id(
            jsdisp,
            if hint == HINT_STRING { RUSTCONV_WSTR_8DC34E6D02C8.as_ptr() } else { RUSTCONV_WSTR_BA604A4F9B54.as_ptr() },
            0,
            &mut id,
        );
        if hres >= 0 {
            hres = jsdisp_call(
                jsdisp,
                id,
                (DISPATCH_METHOD) as WORD,
                0,
                core::ptr::null_mut(),
                &mut prim,
            );
            if hres < 0 {
                WARN!("call error - forwarding exception\n");
                jsdisp_release(jsdisp);
                return hres;
            } else if is_object_instance(prim) == 0 {
                jsdisp_release(jsdisp);
                *ret = prim;
                return S_OK;
            } else {
                IDispatch_Release(get_object(prim));
            }
        } else if hres != DISP_E_UNKNOWNNAME {
            jsdisp_release(jsdisp);
            return hres;
        }

        jsdisp_release(jsdisp);

        WARN!("failed\n");
        return JS_E_TO_PRIMITIVE;
    }

    jsval_copy(val, ret)
}
#[no_mangle]
pub unsafe extern "C" fn to_boolean(val: jsval_t, ret: *mut BOOL) -> HRESULT {
    match jsval_type(val) {
        JSV_UNDEFINED | JSV_NULL => {
            *ret = (FALSE as i32);
            return S_OK;
        }
        JSV_OBJECT => {
            *ret = (TRUE as i32);
            return S_OK;
        }
        JSV_STRING => {
            *ret = (jsstr_length(get_string(val)) != 0) as BOOL;
            return S_OK;
        }
        JSV_NUMBER => {
            *ret = ((isnan!(get_number(val)) == 0) && get_number(val) != 0.0) as BOOL;
            return S_OK;
        }
        JSV_BOOL => {
            *ret = get_bool(val);
            return S_OK;
        }
        JSV_VARIANT => {
            WINE_FIXME!("unimplemented for variant %s\n", debugstr_variant(get_variant(val)));
            return E_NOTIMPL;
        }
        _ => {}
    }

    assert!(false);
    return E_FAIL;
}
unsafe extern "C" fn hex_to_int(c: WCHAR) -> i32 {
    if '0' as i32 <= c as i32 && c as i32 <= '9' as i32 {
        return c as i32 - '0' as i32;
    }

    if 'a' as i32 <= c as i32 && c as i32 <= 'f' as i32 {
        return c as i32 - 'a' as i32 + 10;
    }

    if 'A' as i32 <= c as i32 && c as i32 <= 'F' as i32 {
        return c as i32 - 'A' as i32 + 10;
    }

    return -1;
}
unsafe extern "C" fn str_to_number(str: *mut jsstr_t, ret: *mut DOUBLE) -> HRESULT {
    let mut ptr: *const WCHAR;
    let mut neg: BOOL = (FALSE) as BOOL;
    let mut d: DOUBLE = 0.0;

    static infinityW: [WCHAR; 9] = [0x0049u16, 0x006E, 0x0066, 0x0069, 0x006E, 0x0069, 0x0074, 0x0079, 0x0000];

    ptr = jsstr_flatten(str);
    if ptr.is_null() {
        return E_OUTOFMEMORY;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if *ptr == '-' as WCHAR {
        neg = (TRUE) as BOOL;
        ptr = ptr.offset(1);
    } else if *ptr == '+' as WCHAR {
        ptr = ptr.offset(1);
    }

    if wcsncmp(
        ptr,
        infinityW.as_ptr(),
        (ARRAY_SIZE!(infinityW) - 1) as usize,
    ) == 0
    {
        ptr = ptr.offset((ARRAY_SIZE!(infinityW) - 1) as isize);
        while *ptr != 0 && iswspace(*ptr) != 0 {
            ptr = ptr.offset(1);
        }

        if *ptr != 0 {
            *ret = NAN;
        } else {
            *ret = if neg != 0 {
                -(INFINITY)
            } else {
                INFINITY
            };
        }
        return S_OK;
    }

    if *ptr == '0' as WCHAR && *ptr.offset((1) as isize) == 'x' as WCHAR {
        let mut l: DWORD = 0;

        ptr = ptr.offset((2) as isize);
        loop {
            l = hex_to_int(*ptr) as DWORD;
            if l == ((1 as u32).wrapping_neg() as DWORD) {
                break;
            }
            d = d * (16 as DOUBLE) + l as DOUBLE;
            ptr = ptr.offset(1);
        }

        *ret = d;
        return S_OK;
    }

    while is_digit(*ptr) != 0 {
        let c = *ptr;
        ptr = ptr.offset(1);
        d = d * (10 as DOUBLE) + (c as core::ffi::c_int - '0' as core::ffi::c_int) as DOUBLE;
    }

    if *ptr == 'e' as WCHAR || *ptr == 'E' as WCHAR {
        let mut eneg: BOOL = (FALSE) as BOOL;
        let mut l: LONG = 0;

        ptr = ptr.offset(1);
        if *ptr == '-' as WCHAR {
            ptr = ptr.offset(1);
            eneg = (TRUE) as BOOL;
        } else if *ptr == '+' as WCHAR {
            ptr = ptr.offset(1);
        }

        while is_digit(*ptr) != 0 {
            let c = *ptr;
            ptr = ptr.offset(1);
            l = l * (10 as LONG) + (c as core::ffi::c_int - '0' as core::ffi::c_int) as LONG;
        }
        if eneg != 0 {
            l = -l;
        }

        d *= pow((10) as DOUBLE, l as DOUBLE);
    } else if *ptr == '.' as WCHAR {
        let mut dec: DOUBLE = 0.1;

        ptr = ptr.offset(1);
        while is_digit(*ptr) != 0 {
            let c = *ptr;
            ptr = ptr.offset(1);
            d += dec * ((c as core::ffi::c_int - '0' as core::ffi::c_int) as DOUBLE);
            dec *= 0.1;
        }
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if *ptr != 0 {
        *ret = NAN;
        return S_OK;
    }

    if neg != 0 {
        d = -d;
    }

    *ret = d;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn to_number(ctx: *mut script_ctx_t, val: jsval_t, ret: *mut DOUBLE) -> HRESULT {
    match jsval_type(val) as ::core::ffi::c_uint {
        JSV_UNDEFINED => {
            *ret = NAN;
            return S_OK;
        }
        JSV_NULL => {
            *ret = 0.0;
            return S_OK;
        }
        JSV_NUMBER => {
            *ret = get_number(val);
            return S_OK;
        }
        JSV_STRING => {
            return str_to_number(get_string(val), ret);
        }
        JSV_OBJECT => {
            let mut prim: jsval_t = core::mem::zeroed();
            let mut hres: HRESULT;

            hres = to_primitive(ctx, val, &mut prim as *mut jsval_t, HINT_NUMBER);
            if hres < 0 {
                return hres;
            }

            hres = to_number(ctx, prim, ret);
            jsval_release(prim);
            return hres;
        }
        JSV_BOOL => {
            *ret = if get_bool(val) != 0 {
                1.0
            } else {
                0.0
            };
            return S_OK;
        }
        JSV_VARIANT => {
            let v: *const VARIANT = get_variant(val);
            match V_VT!(v) {
                VT_DATE => {
                    return variant_date_to_number(V_DATE!(v), ret);
                }
                _ => {
                    FIXME!("unimplemented for variant %s\n", debugstr_variant(v));
                    return E_NOTIMPL;
                }
            }
        }
        _ => {}
    }

    assert!(false);
    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn to_integer(ctx: *mut script_ctx_t, v: jsval_t, ret: *mut DOUBLE) -> HRESULT {
    let mut n: DOUBLE = 0.0;
    let mut hres: HRESULT;

    hres = to_number(ctx, v, &mut n);
    if hres < 0 {
        return hres;
    }

    if (isnan!(n) != 0) {
        *ret = 0.0;
    } else {
        *ret = if n >= 0.0 {
            floor(n)
        } else {
            -floor(-n)
        };
    }
    return S_OK;
}
unsafe extern "C" fn double_to_int32(number: DOUBLE) -> INT32 {
    union Bits {
        d: DOUBLE,
        n: INT64,
    }
    let mut exp: INT32;
    let mut result: INT32;
    let mut bits: Bits = Bits { d: 0.0 };

    bits.d = number;
    exp = (((bits.n >> 52) as INT32) & 0x7ff) - 0x3ff;

    if exp < 0 || exp > 83 {
        return 0;
    }

    result = (if exp > 52 {
        bits.n << (exp - 52)
    } else {
        bits.n >> (52 - exp)
    }) as INT32;

    if exp < 32 {
        let missing_one: INT32 = 1 << exp;
        result &= missing_one - 1;
        result = result.wrapping_add(missing_one);
    }

    if bits.n < 0 {
        result.wrapping_neg()
    } else {
        result
    }
}
#[no_mangle]
pub unsafe extern "C" fn to_int32(ctx: *mut script_ctx_t, v: jsval_t, ret: *mut INT) -> HRESULT {
    let mut n: DOUBLE = 0.0;
    let mut hres: HRESULT;

    hres = to_number(ctx, v, &mut n);
    if hres < 0 {
        return hres;
    }

    *ret = double_to_int32(n);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn to_long(ctx: *mut script_ctx_t, v: jsval_t, ret: *mut LONG) -> HRESULT {
    return to_int32(ctx, v, ret as *mut INT);
}
#[no_mangle]
pub unsafe extern "C" fn to_uint32(ctx: *mut script_ctx_t, val: jsval_t, ret: *mut UINT32) -> HRESULT {
    let mut n: DOUBLE = 0.0;
    let mut hres: HRESULT;
    hres = to_number(ctx, val, &mut n);
    if hres < 0 {
        return hres;
    }
    *ret = double_to_int32(n) as UINT32;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn double_to_string(n: f64, str: *mut *mut jsstr_t) -> HRESULT {
    if isnan!(n) != 0 {
        *str = jsstr_nan();
    } else if isinf!(n) != 0 {
        *str = jsstr_alloc(if n < 0 as f64 {
            RUSTCONV_WSTR_9D03BE56949D.as_ptr()
        } else {
            RUSTCONV_WSTR_0ECF85F15477.as_ptr()
        });
    } else if is_int32(n) != 0 {
        let mut buf: [WCHAR; 12] = [0; 12];

        swprintf(
            buf.as_mut_ptr(),
            (ARRAY_SIZE!(buf)) as _,
            RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
            n as core::ffi::c_int,
        );

        *str = jsstr_alloc(buf.as_ptr());
    } else {
        let mut strv: VARIANT = core::mem::zeroed();
        let mut v: VARIANT = core::mem::zeroed();
        let mut hres: HRESULT;

        V_VT!(&raw mut v) = VT_R8 as VARTYPE;
        V_R8!(&raw mut v) = n as DOUBLE;
        V_VT!(&raw mut strv) = VT_EMPTY as VARTYPE;
        hres = VariantChangeTypeEx(
            &raw mut strv,
            &raw mut v,
            MAKELCID!(MAKELANGID!(LANG_ENGLISH, SUBLANG_ENGLISH_US), SORT_DEFAULT),
            0,
            (VT_BSTR as u16),
        );
        if hres < 0 {
            return hres;
        }

        *str = jsstr_alloc(V_BSTR!(&raw mut strv));
        SysFreeString(V_BSTR!(&raw mut strv));
    }

    if !(*str).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}
#[no_mangle]
pub unsafe extern "C" fn to_string(ctx: *mut script_ctx_t, val: jsval_t, str: *mut *mut jsstr_t) -> HRESULT {
    match jsval_type(val) {
        JSV_UNDEFINED => {
            *str = jsstr_undefined();
            return S_OK;
        }
        JSV_NULL => {
            *str = jsstr_alloc(RUSTCONV_WSTR_F078EF1160A2.as_ptr());
        }
        JSV_NUMBER => {
            return double_to_string(get_number(val), str);
        }
        JSV_STRING => {
            *str = jsstr_addref(get_string(val));
        }
        JSV_OBJECT => {
            let mut prim: jsval_t = core::mem::zeroed();
            let mut hres: HRESULT;

            hres = to_primitive(ctx, val, &mut prim, HINT_STRING);
            if hres < 0 {
                return hres;
            }

            hres = to_string(ctx, prim, str);
            jsval_release(prim);
            return hres;
        }
        JSV_BOOL => {
            *str = jsstr_alloc(if get_bool(val) != 0 {
                RUSTCONV_WSTR_CD28B1A69262.as_ptr()
            } else {
                RUSTCONV_WSTR_44C8518BCAAF.as_ptr()
            });
        }
        _ => {
            let v = get_variant(val);
            match V_VT!(v) {
                VT_DATE => {
                    return variant_date_to_string(ctx, V_DATE!(v), str);
                }
                _ => {
                    FIXME!(b"unsupported %s\n\0".as_ptr() as PCHAR, debugstr_variant(v));
                    return E_NOTIMPL;
                }
            }
        }
    }

    return if !(*str).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}
#[no_mangle]
pub unsafe extern "C" fn to_flat_string(ctx: *mut script_ctx_t, val: jsval_t, str: *mut *mut jsstr_t, ret_str: *mut *const WCHAR) -> HRESULT {
    let hres: HRESULT = to_string(ctx, val, str);
    if hres < 0 {
        return hres;
    }
    *ret_str = jsstr_flatten(*str);
    if (*ret_str).is_null() {
        jsstr_release(*str);
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn to_object(ctx: *mut script_ctx_t, val: jsval_t, disp: *mut *mut IDispatch) -> HRESULT {
    let mut dispex: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    match jsval_type(val) {
        JSV_STRING => {
            hres = create_string(ctx, get_string(val), &mut dispex);
            if hres < 0 {
                return hres;
            }
            *disp = to_disp(dispex);
        }
        JSV_NUMBER => {
            hres = create_number(ctx, get_number(val), &mut dispex);
            if hres < 0 {
                return hres;
            }
            *disp = to_disp(dispex);
        }
        JSV_OBJECT => {
            *disp = get_object(val);
            IDispatch_AddRef(*disp);
        }
        JSV_BOOL => {
            hres = create_bool(ctx, get_bool(val), &mut dispex);
            if hres < 0 {
                return hres;
            }
            *disp = to_disp(dispex);
        }
        JSV_NULL => {
            if is_null_disp(val) != 0 {
                return JS_E_OBJECT_REQUIRED;
            }
            WARN!("object expected\n");
            return JS_E_OBJECT_EXPECTED;
        }
        JSV_UNDEFINED => {
            WARN!("object expected\n");
            return JS_E_OBJECT_EXPECTED;
        }
        JSV_VARIANT => {
            match V_VT!(get_variant(val)) {
                x if x == VT_ARRAY | VT_VARIANT => {
                    hres = create_vbarray(ctx, V_ARRAY!(get_variant(val)), &mut dispex);
                    if hres < 0 {
                        return hres;
                    }
                    *disp = to_disp(dispex);
                }
                _ => {
                    FIXME!("Unsupported %s\n", debugstr_variant(get_variant(val)));
                    return E_NOTIMPL;
                }
            }
        }
        _ => {}
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn variant_change_type(ctx: *mut script_ctx_t, dst: *mut VARIANT, src: *mut VARIANT, vt: VARTYPE) -> HRESULT {
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut val: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = variant_to_jsval(ctx, src, &mut val);
    if hres < 0 {
        return hres;
    }

    enter_script(ctx, &mut ei);

    match vt {
        VT_I2 | VT_I4 => {
            let mut i: INT = 0;
            hres = to_int32(ctx, val, &mut i);
            if hres >= 0 {
                if vt == (VT_I4 as VARTYPE) {
                    (*dst).n1.n2.n3.lVal = i as LONG;
                } else {
                    (*dst).n1.n2.n3.iVal = i as SHORT;
                }
            }
        }
        VT_UI2 => {
            let mut i: UINT32 = 0;
            hres = to_uint32(ctx, val, &mut i);
            if hres >= 0 {
                (*dst).n1.n2.n3.uiVal = i as USHORT;
            }
        }
        VT_R8 => {
            let mut n: DOUBLE = 0.0;
            hres = to_number(ctx, val, &mut n);
            if hres >= 0 {
                (*dst).n1.n2.n3.dblVal = n;
            }
        }
        VT_R4 => {
            let mut n: DOUBLE = 0.0;
            hres = to_number(ctx, val, &mut n);
            if hres >= 0 {
                (*dst).n1.n2.n3.fltVal = n as FLOAT;
            }
        }
        VT_BOOL => {
            let mut b: BOOL = 0;
            hres = to_boolean(val, &mut b);
            if hres >= 0 {
                (*dst).n1.n2.n3.boolVal = if b != 0 {
                    VARIANT_TRUE
                } else {
                    VARIANT_FALSE
                } as VARIANT_BOOL;
            }
        }
        VT_BSTR => {
            let mut str: *mut jsstr_t = core::ptr::null_mut();
            hres = to_string(ctx, val, &mut str);
            if hres < 0 {
                // break out of the switch
            } else {
                hres = jsstr_to_bstr(str, &mut (*dst).n1.n2.n3.bstrVal);
                jsstr_release(str);
            }
        }
        VT_EMPTY => {
            hres = if (*src).n1.n2.vt == (VT_EMPTY as VARTYPE) {
                S_OK
            } else {
                E_NOTIMPL
            };
        }
        VT_NULL => {
            hres = if (*src).n1.n2.vt == (VT_NULL as VARTYPE) {
                S_OK
            } else {
                E_NOTIMPL
            };
        }
        VT_UNKNOWN | VT_DISPATCH => {
            if (*src).n1.n2.vt != vt {
                hres = E_NOTIMPL;
            } else {
                IUnknown_AddRef((*src).n1.n2.n3.punkVal);
                (*dst).n1.n2.n3.punkVal = (*src).n1.n2.n3.punkVal;
                hres = S_OK;
            }
        }
        _ => {
            FIXME!("vt %d not implemented\n", vt as ::core::ffi::c_int);
            hres = E_NOTIMPL;
        }
    }

    jsval_release(val);
    leave_script(ctx, hres);
    if hres < 0 {
        return hres;
    }

    (*dst).n1.n2.vt = vt;
    return S_OK;
}
unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut JSCaller {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(JSCaller, IServiceProvider_iface)) as *mut JSCaller
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JSCaller_QueryInterface(iface: *mut IServiceProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IServiceProvider, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(b"(%p)->(%s %p)\n\0".as_ptr() as PCHAR, This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JSCaller_QueryInterface(iface: *mut IServiceProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IServiceProvider, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(b"(%p)->(%s %p)\n\0".as_ptr() as PCHAR, This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JSCaller_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    ref_ as ULONG
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JSCaller_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    ref_ as ULONG
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JSCaller_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        assert!(((((*This).ctx.is_null()) as core::ffi::c_int) != 0));
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JSCaller_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        assert!(((((*This).ctx.is_null()) as core::ffi::c_int) != 0));
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JSCaller_QueryService(iface: *mut IServiceProvider, guidService: REFGUID, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(guidService, &IID_IActiveScriptSite) != false {
        if !(*This).ctx.is_null() && !(*(*This).ctx).site.is_null() {
            return IActiveScriptSite_QueryInterface((*(*This).ctx).site, riid, ppv);
        }
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    if IsEqualGUID!(guidService, &SID_GetCaller) != false {
        *ppv = core::ptr::null_mut();
        if (*This).caller.is_null() {
            return S_OK;
        }
        return if (*This).caller == (usize::MAX as *mut IServiceProvider) {
            E_NOINTERFACE
        } else {
            IServiceProvider_QueryInterface((*This).caller, riid, ppv)
        };
    }

    if IsEqualGUID!(guidService, &SID_VariantConversion) != false
        && !(*This).ctx.is_null()
        && !(*(*This).ctx).active_script.is_null()
    {
        return IActiveScript_QueryInterface((*(*This).ctx).active_script, riid, ppv);
    }

    WINE_FIXME!("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService), debugstr_guid(riid), ppv);
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JSCaller_QueryService(iface: *mut IServiceProvider, guidService: REFGUID, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut JSCaller = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(guidService, &IID_IActiveScriptSite) != false {
        if !(*This).ctx.is_null() && !(*(*This).ctx).site.is_null() {
            return IActiveScriptSite_QueryInterface((*(*This).ctx).site, riid, ppv);
        }
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    if IsEqualGUID!(guidService, &SID_GetCaller) != false {
        *ppv = core::ptr::null_mut();
        if (*This).caller.is_null() {
            return S_OK;
        }
        return if (*This).caller == (usize::MAX as *mut IServiceProvider) {
            E_NOINTERFACE
        } else {
            IServiceProvider_QueryInterface((*This).caller, riid, ppv)
        };
    }

    if IsEqualGUID!(guidService, &SID_VariantConversion) != false
        && !(*This).ctx.is_null()
        && !(*(*This).ctx).active_script.is_null()
    {
        return IActiveScript_QueryInterface((*(*This).ctx).active_script, riid, ppv);
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
#[no_mangle]
pub unsafe extern "C" fn create_jscaller(ctx: *mut script_ctx_t) -> HRESULT {
    let mut ret: *mut JSCaller;

    ret = malloc(::core::mem::size_of::<JSCaller>() as size_t) as *mut JSCaller;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IServiceProvider_iface.lpVtbl = &ServiceProviderVtbl;
    (*ret).ref_ = 1;
    (*ret).ctx = ctx;
    (*ret).caller = (usize::MAX as *mut IServiceProvider);

    (*ctx).jscaller = ret;
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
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
//
// #include <wine/config.h>
// #include <wine/port.h>
//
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
// WINE_DECLARE_DEBUG_CHANNEL(heap);
//
// const char *debugstr_jsval(const jsval_t v)
// {
//     switch(jsval_type(v)) {
//     case JSV_UNDEFINED:
//         return "undefined";
//     case JSV_NULL:
//         return "null";
//     case JSV_OBJECT:
//         return wine_dbg_sprintf("obj(%p)", get_object(v));
//     case JSV_STRING:
//         return wine_dbg_sprintf("str(%s)", debugstr_jsstr(get_string(v)));
//     case JSV_NUMBER:
//         return wine_dbg_sprintf("%lf", get_number(v));
//     case JSV_BOOL:
//         return get_bool(v) ? "true" : "false";
//     case JSV_VARIANT:
//         return debugstr_variant(get_variant(v));
//     }
//
//     assert(0);
//     return NULL;
// }
//
// #define MIN_BLOCK_SIZE  128
// #define ARENA_FREE_FILLER  0xaa
//
// static inline DWORD block_size(DWORD block)
// {
//     return MIN_BLOCK_SIZE << block;
// }
//
// void heap_pool_init(heap_pool_t *heap)
// {
//     memset(heap, 0, sizeof(*heap));
//     list_init(&heap->custom_blocks);
// }
//
// void *heap_pool_alloc(heap_pool_t *heap, DWORD size)
// {
//     struct list *list;
//     void *tmp;
//
//     if(!heap->block_cnt) {
//         if(!heap->blocks) {
//             heap->blocks = malloc(sizeof(void*));
//             if(!heap->blocks)
//                 return NULL;
//         }
//
//         tmp = malloc(block_size(0));
//         if(!tmp)
//             return NULL;
//
//         heap->blocks[0] = tmp;
//         heap->block_cnt = 1;
//     }
//
//     if(heap->offset + size <= block_size(heap->last_block)) {
//         tmp = ((BYTE*)heap->blocks[heap->last_block])+heap->offset;
//         heap->offset += size;
//         return tmp;
//     }
//
//     if(size <= block_size(heap->last_block+1)) {
//         if(heap->last_block+1 == heap->block_cnt) {
//             tmp = realloc(heap->blocks, (heap->block_cnt+1)*sizeof(void*));
//             if(!tmp)
//                 return NULL;
//
//             heap->blocks = tmp;
//             heap->blocks[heap->block_cnt] = malloc(block_size(heap->block_cnt));
//             if(!heap->blocks[heap->block_cnt])
//                 return NULL;
//
//             heap->block_cnt++;
//         }
//
//         heap->last_block++;
//         heap->offset = size;
//         return heap->blocks[heap->last_block];
//     }
//
//     list = malloc(size + sizeof(struct list));
//     if(!list)
//         return NULL;
//
//     list_add_head(&heap->custom_blocks, list);
//     return list+1;
// }
//
// void *heap_pool_grow(heap_pool_t *heap, void *mem, DWORD size, DWORD inc)
// {
//     void *ret;
//
//     if(mem == (BYTE*)heap->blocks[heap->last_block] + heap->offset-size
//        && heap->offset+inc < block_size(heap->last_block)) {
//         heap->offset += inc;
//         return mem;
//     }
//
//     ret = heap_pool_alloc(heap, size+inc);
//     if(ret) /* FIXME: avoid copying for custom blocks */
//         memcpy(ret, mem, size);
//     return ret;
// }
//
// void heap_pool_clear(heap_pool_t *heap)
// {
//     struct list *tmp;
//
//     if(!heap)
//         return;
//
//     while((tmp = list_head(&heap->custom_blocks))) {
//         list_remove(tmp);
//         free(tmp);
//     }
//
//     if(WARN_ON!(__wine_dbch_heap)) {
//         DWORD i;
//
//         for(i=0; i < heap->block_cnt; i++)
//             memset(heap->blocks[i], ARENA_FREE_FILLER, block_size(i));
//     }
//
//     heap->last_block = heap->offset = 0;
//     heap->mark = FALSE;
// }
//
// void heap_pool_free(heap_pool_t *heap)
// {
//     DWORD i;
//
//     heap_pool_clear(heap);
//
//     for(i=0; i < heap->block_cnt; i++)
//         free(heap->blocks[i]);
//     free(heap->blocks);
//
//     heap_pool_init(heap);
// }
//
// heap_pool_t *heap_pool_mark(heap_pool_t *heap)
// {
//     if(heap->mark)
//         return NULL;
//
//     heap->mark = TRUE;
//     return heap;
// }
//
// void jsval_release(jsval_t val)
// {
//     switch(jsval_type(val)) {
//     case JSV_OBJECT:
//         IDispatch_Release(get_object(val));
//         break;
//     case JSV_STRING:
//         jsstr_release(get_string(val));
//         break;
//     case JSV_VARIANT:
//         VariantClear(get_variant(val));
//         free(get_variant(val));
//         break;
//     default:
//         break;
//     }
// }
//
// static HRESULT jsval_variant(jsval_t *val, VARIANT *var)
// {
//     VARIANT *v;
//     HRESULT hres;
//
//     __JSVAL_TYPE(*val) = JSV_VARIANT;
//     __JSVAL_VAR(*val) = v = malloc(sizeof(VARIANT));
//     if(!v) {
//         *val = jsval_undefined();
//         return E_OUTOFMEMORY;
//     }
//
//     V_VT(v) = VT_EMPTY;
//     hres = VariantCopy(v, var);
//     if(FAILED(hres)) {
//         *val = jsval_undefined();
//         free(v);
//     }
//     return hres;
// }
//
// HRESULT jsval_copy(jsval_t v, jsval_t *r)
// {
//     switch(jsval_type(v)) {
//     case JSV_UNDEFINED:
//     case JSV_NULL:
//     case JSV_NUMBER:
//     case JSV_BOOL:
//         *r = v;
//         return S_OK;
//     case JSV_OBJECT:
//         IDispatch_AddRef(get_object(v));
//         *r = v;
//         return S_OK;
//     case JSV_STRING: {
//         jsstr_addref(get_string(v));
//         *r = v;
//         return S_OK;
//     }
//     case JSV_VARIANT:
//         return jsval_variant(r, get_variant(v));
//     }
//
//     assert(0);
//     return E_FAIL;
// }
//
// HRESULT variant_to_jsval(script_ctx_t *ctx, VARIANT *var, jsval_t *r)
// {
//     if(V_VT(var) == (VT_VARIANT|VT_BYREF))
//         var = V_VARIANTREF(var);
//
//     switch(V_VT(var)) {
//     case VT_EMPTY:
//         *r = jsval_undefined();
//         return S_OK;
//     case VT_NULL:
//         *r = jsval_null();
//         return S_OK;
//     case VT_BOOL:
//         *r = jsval_bool(V_BOOL(var));
//         return S_OK;
//     case VT_I4:
//         *r = jsval_number(V_I4(var));
//         return S_OK;
//     case VT_R8:
//         *r = jsval_number(V_R8(var));
//         return S_OK;
//     case VT_BSTR: {
//         jsstr_t *str;
//
//         if(V_BSTR(var)) {
//             str = jsstr_alloc_len(V_BSTR(var), SysStringLen(V_BSTR(var)));
//             if(!str)
//                 return E_OUTOFMEMORY;
//         }else {
//             str = jsstr_null_bstr();
//         }
//
//         *r = jsval_string(str);
//         return S_OK;
//     }
//     case VT_DISPATCH:
//         if(!V_DISPATCH(var)) {
//             *r = ctx->html_mode ? jsval_null() : jsval_null_disp();
//             return S_OK;
//         }
//         if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5) {
//             IWineJSDispatchHost *disp_host;
//             HRESULT hres;
//             hres = IDispatch_QueryInterface(V_DISPATCH(var), &IID_IWineJSDispatchHost, (void **)&disp_host);
//             if(SUCCEEDED(hres)) {
//                 IWineJSDispatch *jsdisp_iface;
//                 hres = IWineJSDispatchHost_GetJSDispatch(disp_host, &jsdisp_iface);
//                 IWineJSDispatchHost_Release(disp_host);
//                 if(SUCCEEDED(hres)) {
//                     jsdisp_t *jsdisp = to_jsdisp((IDispatch *)jsdisp_iface);
//                     if(jsdisp->ctx == ctx) {
//                         *r = jsval_obj(jsdisp);
//                         return S_OK;
//                     }else {
//                         jsdisp_release(jsdisp);
//                     }
//                 }
//             }
//         }
//         IDispatch_AddRef(V_DISPATCH(var));
//         *r = jsval_disp(V_DISPATCH(var));
//         return S_OK;
//     case VT_I1:
//         *r = jsval_number(V_I1(var));
//         return S_OK;
//     case VT_UI1:
//         *r = jsval_number(V_UI1(var));
//         return S_OK;
//     case VT_I2:
//         *r = jsval_number(V_I2(var));
//         return S_OK;
//     case VT_UI2:
//         *r = jsval_number(V_UI2(var));
//         return S_OK;
//     case VT_INT:
//         *r = jsval_number(V_INT(var));
//         return S_OK;
//     case VT_UI4:
//         *r = jsval_number(V_UI4(var));
//         return S_OK;
//     case VT_UI8:
//         /*
//          * Native doesn't support VT_UI8 here, but it's needed for IE9+ APIs
//          * (native IE9 doesn't use jscript.dll for JavaScript).
//          */
//         *r = jsval_number(V_UI8(var));
//         return S_OK;
//     case VT_R4:
//         *r = jsval_number(V_R4(var));
//         return S_OK;
//     case VT_CY:
//         /* FIXME: Native converts VT_CY to a special kind number type, which is
//          * never converted to VT_I4 when it's converted back to VARIANT. */
//         *r = jsval_number((double)V_CY(var).int64 / 10000.0);
//         WARN("VT_CY: %lf\n", get_number(*r));
//         return S_OK;
//     case VT_UNKNOWN:
//         if(V_UNKNOWN(var)) {
//             IDispatch *disp;
//             HRESULT hres;
//
//             hres = IUnknown_QueryInterface(V_UNKNOWN(var), &IID_IDispatch, (void**)&disp);
//             if(SUCCEEDED(hres)) {
//                 *r = jsval_disp(disp);
//                 return S_OK;
//             }
//         }else {
//             *r = ctx->html_mode ? jsval_null() : jsval_null_disp();
//             return S_OK;
//         }
//         /* fall through */
//     default:
//         return jsval_variant(r, var);
//     }
// }
//
// HRESULT jsval_to_variant(jsval_t val, VARIANT *retv)
// {
//     switch(jsval_type(val)) {
//     case JSV_UNDEFINED:
//         V_VT(retv) = VT_EMPTY;
//         return S_OK;
//     case JSV_NULL:
//         if(get_bool(val)) {
//             V_VT(retv) = VT_DISPATCH;
//             V_DISPATCH(retv) = NULL;
//             return S_OK;
//         }
//         V_VT(retv) = VT_NULL;
//         return S_OK;
//     case JSV_OBJECT: {
//         IWineJSDispatchHost *host_disp = get_host_dispatch(get_object(val));
//         V_VT(retv) = VT_DISPATCH;
//         if(host_disp) {
//             V_DISPATCH(retv) = (IDispatch *)host_disp;
//             return S_OK;
//         }
//
//         V_DISPATCH(retv) = get_object(val);
//         IDispatch_AddRef(get_object(val));
//         return S_OK;
//     }
//     case JSV_STRING:
//         V_VT(retv) = VT_BSTR;
//         return jsstr_to_bstr(get_string(val), &V_BSTR(retv));
//     case JSV_NUMBER: {
//         double n = get_number(val);
//
//         if(is_int32(n)) {
//             V_VT(retv) = VT_I4;
//             V_I4(retv) = n;
//         }else {
//             V_VT(retv) = VT_R8;
//             V_R8(retv) = n;
//         }
//
//         return S_OK;
//     }
//     case JSV_BOOL:
//         V_VT(retv) = VT_BOOL;
//         V_BOOL(retv) = get_bool(val) ? VARIANT_TRUE : VARIANT_FALSE;
//         return S_OK;
//     case JSV_VARIANT:
//         V_VT(retv) = VT_EMPTY;
//         return VariantCopy(retv, get_variant(val));
//     }
//
//     assert(0);
//     return E_FAIL;
// }
//
// /* ECMA-262 3rd Edition    9.1 */
// HRESULT to_primitive(script_ctx_t *ctx, jsval_t val, jsval_t *ret, hint_t hint)
// {
//     if(is_object_instance(val)) {
//         jsdisp_t *jsdisp;
//         jsval_t prim;
//         DISPID id;
//         HRESULT hres;
//
//         jsdisp = iface_to_jsdisp(get_object(val));
//         if(!jsdisp)
//             return disp_propget(ctx, get_object(val), DISPID_VALUE, ret);
//
//         if(hint == NO_HINT)
//             hint = is_class(jsdisp, JSCLASS_DATE) ? HINT_STRING : HINT_NUMBER;
//
//         /* Native implementation doesn't throw TypeErrors, returns strange values */
//
//         hres = jsdisp_get_id(jsdisp, hint == HINT_STRING ? L"toString" : L"valueOf", 0, &id);
//         if(SUCCEEDED(hres)) {
//             hres = jsdisp_call(jsdisp, id, DISPATCH_METHOD, 0, NULL, &prim);
//             if(FAILED(hres)) {
//                 WARN("call error - forwarding exception\n");
//                 jsdisp_release(jsdisp);
//                 return hres;
//             }else if(!is_object_instance(prim)) {
//                 jsdisp_release(jsdisp);
//                 *ret = prim;
//                 return S_OK;
//             }else {
//                 IDispatch_Release(get_object(prim));
//             }
//         }else if(hres != DISP_E_UNKNOWNNAME) {
//             jsdisp_release(jsdisp);
//             return hres;
//         }
//
//         hres = jsdisp_get_id(jsdisp, hint == HINT_STRING ? L"valueOf" : L"toString", 0, &id);
//         if(SUCCEEDED(hres)) {
//             hres = jsdisp_call(jsdisp, id, DISPATCH_METHOD, 0, NULL, &prim);
//             if(FAILED(hres)) {
//                 WARN("call error - forwarding exception\n");
//                 jsdisp_release(jsdisp);
//                 return hres;
//             }else if(!is_object_instance(prim)) {
//                 jsdisp_release(jsdisp);
//                 *ret = prim;
//                 return S_OK;
//             }else {
//                 IDispatch_Release(get_object(prim));
//             }
//         }else if(hres != DISP_E_UNKNOWNNAME) {
//             jsdisp_release(jsdisp);
//             return hres;
//         }
//
//         jsdisp_release(jsdisp);
//
//         WARN("failed\n");
//         return JS_E_TO_PRIMITIVE;
//     }
//
//     return jsval_copy(val, ret);
//
// }
//
// /* ECMA-262 3rd Edition    9.2 */
// HRESULT to_boolean(jsval_t val, BOOL *ret)
// {
//     switch(jsval_type(val)) {
//     case JSV_UNDEFINED:
//     case JSV_NULL:
//         *ret = FALSE;
//         return S_OK;
//     case JSV_OBJECT:
//         *ret = TRUE;
//         return S_OK;
//     case JSV_STRING:
//         *ret = jsstr_length(get_string(val)) != 0;
//         return S_OK;
//     case JSV_NUMBER:
//         *ret = !isnan(get_number(val)) && get_number(val);
//         return S_OK;
//     case JSV_BOOL:
//         *ret = get_bool(val);
//         return S_OK;
//     case JSV_VARIANT:
//         FIXME("unimplemented for variant %s\n", debugstr_variant(get_variant(val)));
//         return E_NOTIMPL;
//     }
//
//     assert(0);
//     return E_FAIL;
// }
//
//
// static inline __attribute__((always_inline)) int hex_to_int(WCHAR c)
//
//
//
// {
//     if('0' <= c && c <= '9')
//         return c-'0';
//
//     if('a' <= c && c <= 'f')
//         return c-'a'+10;
//
//     if('A' <= c && c <= 'F')
//         return c-'A'+10;
//
//     return -1;
// }
//
// /* ECMA-262 3rd Edition    9.3.1 */
// static HRESULT str_to_number(jsstr_t *str, double *ret)
// {
//     const WCHAR *ptr;
//     BOOL neg = FALSE;
//     DOUBLE d = 0.0;
//
//     static const WCHAR infinityW[] = L"Infinity";
//
//     ptr = jsstr_flatten(str);
//     if(!ptr)
//         return E_OUTOFMEMORY;
//
//     while(iswspace(*ptr))
//         ptr++;
//
//     if(*ptr == '-') {
//         neg = TRUE;
//         ptr++;
//     }else if(*ptr == '+') {
//         ptr++;
//     }
//
//     if(!wcsncmp(ptr, infinityW, ARRAY_SIZE(infinityW)-1)) {
//         ptr += ARRAY_SIZE(infinityW) - 1;
//         while(*ptr && iswspace(*ptr))
//             ptr++;
//
//         if(*ptr)
//             *ret = NAN;
//         else
//             *ret = neg ? -INFINITY : INFINITY;
//         return S_OK;
//     }
//
//     if(*ptr == '0' && ptr[1] == 'x') {
//         DWORD l = 0;
//
//         ptr += 2;
//         while((l = hex_to_int(*ptr)) != -1) {
//             d = d*16 + l;
//             ptr++;
//         }
//
//         *ret = d;
//         return S_OK;
//     }
//
//     while(is_digit(*ptr))
//         d = d*10 + (*ptr++ - '0');
//
//     if(*ptr == 'e' || *ptr == 'E') {
//         BOOL eneg = FALSE;
//         LONG l = 0;
//
//         ptr++;
//         if(*ptr == '-') {
//             ptr++;
//             eneg = TRUE;
//         }else if(*ptr == '+') {
//             ptr++;
//         }
//
//         while(is_digit(*ptr))
//             l = l*10 + (*ptr++ - '0');
//         if(eneg)
//             l = -l;
//
//         d *= pow(10, l);
//     }else if(*ptr == '.') {
//         DOUBLE dec = 0.1;
//
//         ptr++;
//         while(is_digit(*ptr)) {
//             d += dec * (*ptr++ - '0');
//             dec *= 0.1;
//         }
//     }
//
//     while(iswspace(*ptr))
//         ptr++;
//
//     if(*ptr) {
//         *ret = NAN;
//         return S_OK;
//     }
//
//     if(neg)
//         d = -d;
//
//     *ret = d;
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    9.3 */
// HRESULT to_number(script_ctx_t *ctx, jsval_t val, double *ret)
// {
//     switch(jsval_type(val)) {
//     case JSV_UNDEFINED:
//         *ret = NAN;
//         return S_OK;
//     case JSV_NULL:
//         *ret = 0;
//         return S_OK;
//     case JSV_NUMBER:
//         *ret = get_number(val);
//         return S_OK;
//     case JSV_STRING:
//         return str_to_number(get_string(val), ret);
//     case JSV_OBJECT: {
//         jsval_t prim;
//         HRESULT hres;
//
//         hres = to_primitive(ctx, val, &prim, HINT_NUMBER);
//         if(FAILED(hres))
//             return hres;
//
//         hres = to_number(ctx, prim, ret);
//         jsval_release(prim);
//         return hres;
//     }
//     case JSV_BOOL:
//         *ret = get_bool(val) ? 1 : 0;
//         return S_OK;
//     case JSV_VARIANT: {
//         const VARIANT *v = get_variant(val);
//         switch(V_VT(v)) {
//         case VT_DATE:
//             return variant_date_to_number(V_DATE(v), ret);
//         default:
//             FIXME("unimplemented for variant %s\n", debugstr_variant(v));
//             return E_NOTIMPL;
//         }
//     }
//     };
//
//     assert(0);
//     return E_FAIL;
// }
//
// /* ECMA-262 3rd Edition    9.4 */
// HRESULT to_integer(script_ctx_t *ctx, jsval_t v, double *ret)
// {
//     double n;
//     HRESULT hres;
//
//     hres = to_number(ctx, v, &n);
//     if(FAILED(hres))
//         return hres;
//
//     if(isnan(n))
//         *ret = 0;
//     else
//         *ret = n >= 0.0 ? floor(n) : -floor(-n);
//     return S_OK;
// }
//
// static INT32 double_to_int32(double number)
// {
//     INT32 exp, result;
//     union {
//         double d;
//         INT64 n;
//     } bits;
//
//     bits.d = number;
//     exp = ((INT32)(bits.n >> 52) & 0x7ff) - 0x3ff;
//
//     /* If exponent < 0 there will be no bits to the left of the decimal point
//      * after rounding; if the exponent is > 83 then no bits of precision can be
//      * left in the low 32-bit range of the result (IEEE-754 doubles have 52 bits
//      * of fractional precision).
//      * Note this case handles 0, -0, and all infinite, NaN & denormal values. */
//     if(exp < 0 || exp > 83)
//         return 0;
//
//     /* Select the appropriate 32-bits from the floating point mantissa.  If the
//      * exponent is 52 then the bits we need to select are already aligned to the
//      * lowest bits of the 64-bit integer representation of the number, no need
//      * to shift.  If the exponent is greater than 52 we need to shift the value
//      * left by (exp - 52), if the value is less than 52 we need to shift right
//      * accordingly. */
//     result = (exp > 52) ? bits.n << (exp - 52) : bits.n >> (52 - exp);
//
//     /* IEEE-754 double precision values are stored omitting an implicit 1 before
//      * the decimal point; we need to reinsert this now.  We may also the shifted
//      * invalid bits into the result that are not a part of the mantissa (the sign
//      * and exponent bits from the floatingpoint representation); mask these out. */
//     if(exp < 32) {
//         INT32 missing_one = 1 << exp;
//         result &= missing_one - 1;
//         result += missing_one;
//     }
//
//     /* If the input value was negative (we could test either 'number' or 'bits',
//      * but testing 'bits' is likely faster) invert the result appropriately. */
//     return bits.n < 0 ? -result : result;
// }
//
// /* ECMA-262 3rd Edition    9.5 */
// HRESULT to_int32(script_ctx_t *ctx, jsval_t v, INT *ret)
// {
//     double n;
//     HRESULT hres;
//
//     hres = to_number(ctx, v, &n);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = double_to_int32(n);
//     return S_OK;
// }
//
// HRESULT to_long(script_ctx_t *ctx, jsval_t v, LONG *ret)
// {
//     return to_int32(ctx, v, (INT*)ret);
// }
//
// /* ECMA-262 3rd Edition    9.6 */
// HRESULT to_uint32(script_ctx_t *ctx, jsval_t val, UINT32 *ret)
// {
//     double n;
//     HRESULT hres;
//
//     hres = to_number(ctx, val, &n);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = double_to_int32(n);
//     return S_OK;
// }
//
// HRESULT double_to_string(double n, jsstr_t **str)
// {
//     if(isnan(n)) {
//         *str = jsstr_nan();
//     }else if(isinf(n)) {
//         *str = jsstr_alloc(n<0 ? L"-Infinity" : L"Infinity");
//     }else if(is_int32(n)) {
//         WCHAR buf[12];
//
//         swprintf(buf, ARRAY_SIZE(buf), L"%d", (int)n);
//
//
//
//         *str = jsstr_alloc(buf);
//     }else {
//         VARIANT strv, v;
//         HRESULT hres;
//
//         /* FIXME: Don't use VariantChangeTypeEx */
//         V_VT(&v) = VT_R8;
//         V_R8(&v) = n;
//         V_VT(&strv) = VT_EMPTY;
//         hres = VariantChangeTypeEx(&strv, &v, MAKELCID(MAKELANGID(LANG_ENGLISH,SUBLANG_ENGLISH_US),SORT_DEFAULT), 0, VT_BSTR);
//         if(FAILED(hres))
//             return hres;
//
//         *str = jsstr_alloc(V_BSTR(&strv));
//         SysFreeString(V_BSTR(&strv));
//     }
//
//     return *str ? S_OK : E_OUTOFMEMORY;
// }
//
// /* ECMA-262 3rd Edition    9.8 */
// HRESULT to_string(script_ctx_t *ctx, jsval_t val, jsstr_t **str)
// {
//     switch(jsval_type(val)) {
//     case JSV_UNDEFINED:
//         *str = jsstr_undefined();
//         return S_OK;
//     case JSV_NULL:
//         *str = jsstr_alloc(L"null");
//         break;
//     case JSV_NUMBER:
//         return double_to_string(get_number(val), str);
//     case JSV_STRING:
//         *str = jsstr_addref(get_string(val));
//         break;
//     case JSV_OBJECT: {
//         jsval_t prim;
//         HRESULT hres;
//
//         hres = to_primitive(ctx, val, &prim, HINT_STRING);
//         if(FAILED(hres))
//             return hres;
//
//         hres = to_string(ctx, prim, str);
//         jsval_release(prim);
//         return hres;
//     }
//     case JSV_BOOL:
//         *str = jsstr_alloc(get_bool(val) ? L"true" : L"false");
//         break;
//     default: {
//         const VARIANT *v = get_variant(val);
//         switch(V_VT(v))
//         {
//         case VT_DATE:
//             return variant_date_to_string(ctx, V_DATE(v), str);
//         default:
//             FIXME("unsupported %s\n", debugstr_variant(v));
//             return E_NOTIMPL;
//         }
//     }
//     }
//
//     return *str ? S_OK : E_OUTOFMEMORY;
// }
//
// HRESULT to_flat_string(script_ctx_t *ctx, jsval_t val, jsstr_t **str, const WCHAR **ret_str)
// {
//     HRESULT hres;
//
//     hres = to_string(ctx, val, str);
//     if(FAILED(hres))
//         return hres;
//
//     *ret_str = jsstr_flatten(*str);
//     if(!*ret_str) {
//         jsstr_release(*str);
//         return E_OUTOFMEMORY;
//     }
//
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    9.9 */
// HRESULT to_object(script_ctx_t *ctx, jsval_t val, IDispatch **disp)
// {
//     jsdisp_t *dispex;
//     HRESULT hres;
//
//     switch(jsval_type(val)) {
//     case JSV_STRING:
//         hres = create_string(ctx, get_string(val), &dispex);
//         if(FAILED(hres))
//             return hres;
//
//         *disp = to_disp(dispex);
//         break;
//     case JSV_NUMBER:
//         hres = create_number(ctx, get_number(val), &dispex);
//         if(FAILED(hres))
//             return hres;
//
//         *disp = to_disp(dispex);
//         break;
//     case JSV_OBJECT:
//         *disp = get_object(val);
//         IDispatch_AddRef(*disp);
//         break;
//     case JSV_BOOL:
//         hres = create_bool(ctx, get_bool(val), &dispex);
//         if(FAILED(hres))
//             return hres;
//
//         *disp = to_disp(dispex);
//         break;
//     case JSV_NULL:
//         if(is_null_disp(val))
//             return JS_E_OBJECT_REQUIRED;
//         /* fall through */
//     case JSV_UNDEFINED:
//         WARN("object expected\n");
//         return JS_E_OBJECT_EXPECTED;
//     case JSV_VARIANT:
//         switch(V_VT(get_variant(val))) {
//         case VT_ARRAY|VT_VARIANT:
//             hres = create_vbarray(ctx, V_ARRAY(get_variant(val)), &dispex);
//             if(FAILED(hres))
//                 return hres;
//
//             *disp = to_disp(dispex);
//             break;
//
//         default:
//             FIXME("Unsupported %s\n", debugstr_variant(get_variant(val)));
//             return E_NOTIMPL;
//         }
//         break;
//     }
//
//     return S_OK;
// }
//
// HRESULT variant_change_type(script_ctx_t *ctx, VARIANT *dst, VARIANT *src, VARTYPE vt)
// {
//     jsexcept_t ei;
//     jsval_t val;
//     HRESULT hres;
//
//     hres = variant_to_jsval(ctx, src, &val);
//     if(FAILED(hres))
//         return hres;
//
//     enter_script(ctx, &ei);
//
//     switch(vt) {
//     case VT_I2:
//     case VT_I4: {
//         INT i;
//
//         hres = to_int32(ctx, val, &i);
//         if(SUCCEEDED(hres)) {
//             if(vt == VT_I4)
//                 V_I4(dst) = i;
//             else
//                 V_I2(dst) = i;
//         }
//         break;
//     }
//     case VT_UI2: {
//         UINT32 i;
//
//         hres = to_uint32(ctx, val, &i);
//         if(SUCCEEDED(hres))
//             V_UI2(dst) = i;
//         break;
//     }
//     case VT_R8: {
//         double n;
//         hres = to_number(ctx, val, &n);
//         if(SUCCEEDED(hres))
//             V_R8(dst) = n;
//         break;
//     }
//     case VT_R4: {
//         double n;
//
//         hres = to_number(ctx, val, &n);
//         if(SUCCEEDED(hres))
//             V_R4(dst) = n;
//         break;
//     }
//     case VT_BOOL: {
//         BOOL b;
//
//         hres = to_boolean(val, &b);
//         if(SUCCEEDED(hres))
//             V_BOOL(dst) = b ? VARIANT_TRUE : VARIANT_FALSE;
//         break;
//     }
//     case VT_BSTR: {
//         jsstr_t *str;
//
//         hres = to_string(ctx, val, &str);
//         if(FAILED(hres))
//             break;
//
//         hres = jsstr_to_bstr(str, &V_BSTR(dst));
//         jsstr_release(str);
//         break;
//     }
//     case VT_EMPTY:
//         hres = V_VT(src) == VT_EMPTY ? S_OK : E_NOTIMPL;
//         break;
//     case VT_NULL:
//         hres = V_VT(src) == VT_NULL ? S_OK : E_NOTIMPL;
//         break;
//     case VT_UNKNOWN:
//     case VT_DISPATCH:
//         if(V_VT(src) != vt)
//             hres = E_NOTIMPL;
//         else {
//             IUnknown_AddRef(V_UNKNOWN(src));
//             V_UNKNOWN(dst) = V_UNKNOWN(src);
//             hres = S_OK;
//         }
//         break;
//     default:
//         FIXME("vt %d not implemented\n", vt);
//         hres = E_NOTIMPL;
//     }
//
//     jsval_release(val);
//     leave_script(ctx, hres);
//     if(FAILED(hres))
//         return hres;
//
//     V_VT(dst) = vt;
//     return S_OK;
// }
//
// static inline JSCaller *impl_from_IServiceProvider(IServiceProvider *iface)
// {
//     return CONTAINING_RECORD(iface, JSCaller, IServiceProvider_iface);
// }
//
// static HRESULT WINAPI JSCaller_QueryInterface(IServiceProvider *iface, REFIID riid, void **ppv)
// {
//     JSCaller *This = impl_from_IServiceProvider(iface);
//
//     if(IsEqualGUID(&IID_IUnknown, riid)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", This, ppv);
//         *ppv = &This->IServiceProvider_iface;
//     }else if(IsEqualGUID(&IID_IServiceProvider, riid)) {
//         TRACE("(%p)->(IID_IServiceProvider %p)\n", This, ppv);
//         *ppv = &This->IServiceProvider_iface;
//     }else {
//         WARN("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     IUnknown_AddRef((IUnknown*)*ppv);
//     return S_OK;
// }
//
// static ULONG WINAPI JSCaller_AddRef(IServiceProvider *iface)
// {
//     JSCaller *This = impl_from_IServiceProvider(iface);
//     LONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI JSCaller_Release(IServiceProvider *iface)
// {
//     JSCaller *This = impl_from_IServiceProvider(iface);
//     LONG ref = InterlockedDecrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     if(!ref) {
//         assert(!This->ctx);
//         free(This);
//     }
//
//     return ref;
// }
//
// static HRESULT WINAPI JSCaller_QueryService(IServiceProvider *iface, REFGUID guidService,
//         REFIID riid, void **ppv)
// {
//     JSCaller *This = impl_from_IServiceProvider(iface);
//
//     if(IsEqualGUID(guidService, &IID_IActiveScriptSite)) {
//         TRACE("(%p)->(IID_IActiveScriptSite)\n", This);
//         if(This->ctx && This->ctx->site)
//             return IActiveScriptSite_QueryInterface(This->ctx->site, riid, ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     if(IsEqualGUID(guidService, &SID_GetCaller)) {
//         TRACE("(%p)->(SID_GetCaller)\n", This);
//         *ppv = NULL;
//         if(!This->caller)
//             return S_OK;
//         return (This->caller == (usize::MAX as *mut IServiceProvider)) ? E_NOINTERFACE : IServiceProvider_QueryInterface(This->caller, riid, ppv);
//     }
//
//     if(IsEqualGUID(guidService, &SID_VariantConversion) && This->ctx && This->ctx->active_script) {
//         TRACE("(%p)->(SID_VariantConversion)\n", This);
//         return IActiveScript_QueryInterface(This->ctx->active_script, riid, ppv);
//     }
//
//     FIXME("(%p)->(%s %s %p)\n", This, debugstr_guid(guidService), debugstr_guid(riid), ppv);
//
//     *ppv = NULL;
//     return E_NOINTERFACE;
// }
//
// static const IServiceProviderVtbl ServiceProviderVtbl = {
//     JSCaller_QueryInterface,
//     JSCaller_AddRef,
//     JSCaller_Release,
//     JSCaller_QueryService
// };
//
// HRESULT create_jscaller(script_ctx_t *ctx)
// {
//     JSCaller *ret;
//
//     ret = malloc(sizeof(*ret));
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     ret->IServiceProvider_iface.lpVtbl = &ServiceProviderVtbl;
//     ret->ref = 1;
//     ret->ctx = ctx;
//     ret->caller = (usize::MAX as *mut IServiceProvider);
//
//     ctx->jscaller = ret;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// VARENUM values, typed VARTYPE (u16) as the Variant fields are. sdk/include/psdk/wtypes.idl:729-776.
// These shadow the prelude's `i32` clang-facts VT_* (a `match` on a u16 can only take u16 patterns).
#[allow(dead_code)] pub const VT_EMPTY: u16 = 0;
#[allow(dead_code)] pub const VT_NULL: u16 = 1;
#[allow(dead_code)] pub const VT_I2: u16 = 2;
#[allow(dead_code)] pub const VT_I4: u16 = 3;
#[allow(dead_code)] pub const VT_R4: u16 = 4;
#[allow(dead_code)] pub const VT_R8: u16 = 5;
#[allow(dead_code)] pub const VT_CY: u16 = 6;
#[allow(dead_code)] pub const VT_DATE: u16 = 7;
#[allow(dead_code)] pub const VT_BSTR: u16 = 8;
#[allow(dead_code)] pub const VT_DISPATCH: u16 = 9;
#[allow(dead_code)] pub const VT_BOOL: u16 = 11;
#[allow(dead_code)] pub const VT_VARIANT: u16 = 12;
#[allow(dead_code)] pub const VT_UNKNOWN: u16 = 13;
#[allow(dead_code)] pub const VT_I1: u16 = 16;
#[allow(dead_code)] pub const VT_UI1: u16 = 17;
#[allow(dead_code)] pub const VT_UI2: u16 = 18;
#[allow(dead_code)] pub const VT_UI4: u16 = 19;
#[allow(dead_code)] pub const VT_UI8: u16 = 21;
#[allow(dead_code)] pub const VT_INT: u16 = 22;
#[allow(dead_code)] pub const VT_ARRAY: u16 = 0x2000;
#[allow(dead_code)] pub const VT_BYREF: u16 = 0x4000;

// dll/win32/jscript/jsutils.c:1102 `static const IServiceProviderVtbl ServiceProviderVtbl`.
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(JSCaller_QueryInterface),
    AddRef: Some(JSCaller_AddRef),
    Release: Some(JSCaller_Release),
    QueryService: Some(JSCaller_QueryService),
};
