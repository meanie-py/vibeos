//! dispatch.rs — Rust translation of dll/win32/oleaut32/dispatch.c
//! (Dispatch API functions: DispInvoke/DispGetIDsOfNames/DispGetParam +
//! CreateStdDispatch's StdDispatch IDispatch implementation).
//!
//! Faithful 1:1. Copyright (original C): 2000 Francois Jacques, Macadamian
//! Technologies Inc. LGPL 2.1+.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(unused_unsafe, dead_code, unused_variables, unused_mut)]

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr::null_mut;

use super::olesys::*;

macro_rules! TRACE {
    ($($t:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($t)*) };
}
macro_rules! FIXME {
    ($fmt:literal $(, $e:expr)* $(,)?) => {
        super::olesys::dbg_print(format_args!(concat!("fixme:ole:dispatch ", $fmt, "\n") $(, $e)*))
    };
}

// oleaut32's own exports consumed here (still-C or Phase-1/2 Rust; resolved
// at link): variant.c
extern "system" {
    pub fn VariantChangeType(
        pvargDest: *mut VARIANTARG,
        pvargSrc: *mut VARIANTARG,
        wFlags: USHORT,
        vt: VARTYPE,
    ) -> HRESULT;
}

/******************************************************************************
 *		DispInvoke (OLEAUT32.30)
 *
 * Call an object method using the information from its type library.
 */
#[no_mangle]
pub unsafe extern "system" fn DispInvoke(
    _this: *mut c_void,
    ptinfo: *mut ITypeInfo,
    dispidMember: DISPID,
    wFlags: USHORT,
    pparams: *mut DISPPARAMS,
    pvarResult: *mut VARIANT,
    pexcepinfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    TRACE!();

    ((*(*ptinfo).lpVtbl).Invoke)(
        ptinfo,
        _this,
        dispidMember,
        wFlags as WORD,
        pparams,
        pvarResult,
        pexcepinfo,
        puArgErr,
    )
}

/******************************************************************************
 *		DispGetIDsOfNames (OLEAUT32.29)
 *
 * Convert a set of parameter names to DISPIDs for DispInvoke().
 */
#[no_mangle]
pub unsafe extern "system" fn DispGetIDsOfNames(
    ptinfo: *mut ITypeInfo,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    rgdispid: *mut DISPID,
) -> HRESULT {
    ((*(*ptinfo).lpVtbl).GetIDsOfNames)(ptinfo, rgszNames, cNames, rgdispid)
}

/******************************************************************************
 *		DispGetParam (OLEAUT32.28)
 *
 * Retrieve a parameter from a DISPPARAMS structure and coerce it to the
 * specified variant type. Coercion is done using system (0) locale.
 */
#[no_mangle]
pub unsafe extern "system" fn DispGetParam(
    pdispparams: *mut DISPPARAMS,
    position: UINT,
    vtTarg: VARTYPE,
    pvarResult: *mut VARIANT,
    puArgErr: *mut UINT,
) -> HRESULT {
    /* position is counted backwards */
    let mut pos: UINT;
    let mut hr: HRESULT;

    TRACE!();

    if position < (*pdispparams).cArgs {
        /* positional arg? */
        pos = (*pdispparams).cArgs - position - 1;
    } else {
        /* FIXME: is this how to handle named args? */
        pos = 0;
        while pos < (*pdispparams).cNamedArgs {
            if *(*pdispparams).rgdispidNamedArgs.add(pos as usize) == position as DISPID {
                break;
            }
            pos += 1;
        }

        if pos == (*pdispparams).cNamedArgs {
            return DISP_E_PARAMNOTFOUND;
        }
    }

    'done: {
        if (*pdispparams).cArgs > 0 && (*pdispparams).rgvarg.is_null() {
            hr = E_INVALIDARG;
            break 'done;
        }

        if pvarResult.is_null() {
            hr = E_INVALIDARG;
            break 'done;
        }

        hr = VariantChangeType(pvarResult, (*pdispparams).rgvarg.add(pos as usize), 0, vtTarg);
    }

    // done:
    if FAILED(hr) {
        *puArgErr = pos;
    }

    hr
}

// ---------------------------------------------------------------------------
// StdDispatch — the standard IDispatch implementation (CreateStdDispatch)
// ---------------------------------------------------------------------------

// wine-11.19: StdDispatch is aggregatable. The IDispatch methods delegate their IUnknown
// half to `outer_unk` -- the caller's controlling unknown, or our own `IUnknown_inner` when
// there is none -- and the object's identity and lifetime live on the inner IUnknown.
#[repr(C)]
struct StdDispatch {
    IDispatch_iface: IDispatch,
    IUnknown_inner: IUnknown,
    outer_unk: *mut IUnknown,
    pvThis: *mut c_void,
    pTypeInfo: *mut ITypeInfo,
    ref_: LONG,
}

#[inline]
unsafe fn impl_from_IDispatch(iface: *mut IDispatch) -> *mut StdDispatch {
    (iface as *mut u8).sub(offset_of!(StdDispatch, IDispatch_iface)) as *mut StdDispatch
}

#[inline]
unsafe fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut StdDispatch {
    (iface as *mut u8).sub(offset_of!(StdDispatch, IUnknown_inner)) as *mut StdDispatch
}

unsafe extern "system" fn StdDispatch_QueryInterface(
    iface: LPDISPATCH,
    riid: REFIID,
    ppvObject: *mut *mut c_void,
) -> HRESULT {
    let outer = (*impl_from_IDispatch(iface)).outer_unk;
    ((*(*outer).lpVtbl).QueryInterface)(outer, riid, ppvObject)
}

unsafe extern "system" fn StdDispatch_AddRef(iface: LPDISPATCH) -> ULONG {
    let outer = (*impl_from_IDispatch(iface)).outer_unk;
    ((*(*outer).lpVtbl).AddRef)(outer)
}

unsafe extern "system" fn StdDispatch_Release(iface: LPDISPATCH) -> ULONG {
    let outer = (*impl_from_IDispatch(iface)).outer_unk;
    ((*(*outer).lpVtbl).Release)(outer)
}

unsafe extern "system" fn std_dispatch_inner_QueryInterface(
    iface: *mut IUnknown,
    riid: REFIID,
    obj: *mut *mut c_void,
) -> HRESULT {
    let dispatch = impl_from_IUnknown(iface);

    if guid_eq(riid, &IID_IUnknown) {
        *obj = iface as *mut c_void;
    } else if guid_eq(riid, &IID_IDispatch) {
        *obj = &raw mut (*dispatch).IDispatch_iface as *mut c_void;
    } else {
        TRACE!(); // C: WARN("Unsupported interface %s.\n")
        *obj = null_mut();
        return E_NOINTERFACE;
    }

    let unk = *obj as *mut IUnknown;
    ((*(*unk).lpVtbl).AddRef)(unk);
    S_OK
}

unsafe extern "system" fn std_dispatch_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let dispatch = impl_from_IUnknown(iface);
    let refcount = InterlockedIncrement(&raw mut (*dispatch).ref_) as ULONG;

    TRACE!();

    refcount
}

unsafe extern "system" fn std_dispatch_inner_Release(iface: *mut IUnknown) -> ULONG {
    let dispatch = impl_from_IUnknown(iface);
    let refcount = InterlockedDecrement(&raw mut (*dispatch).ref_) as ULONG;

    TRACE!();

    if refcount == 0 {
        let ti = (*dispatch).pTypeInfo;
        ((*(*ti).lpVtbl).Release)(ti);
        CoTaskMemFree(dispatch as PVOID);
    }

    refcount
}

static std_dispatch_inner_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: std_dispatch_inner_QueryInterface,
    AddRef: std_dispatch_inner_AddRef,
    Release: std_dispatch_inner_Release,
};

unsafe extern "system" fn StdDispatch_GetTypeInfoCount(
    iface: LPDISPATCH,
    pctinfo: *mut UINT,
) -> HRESULT {
    TRACE!();
    *pctinfo = 1;
    S_OK
}

unsafe extern "system" fn StdDispatch_GetTypeInfo(
    iface: LPDISPATCH,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This = impl_from_IDispatch(iface);
    TRACE!();

    *ppTInfo = null_mut();
    if iTInfo != 0 {
        return DISP_E_BADINDEX;
    }

    *ppTInfo = (*This).pTypeInfo;
    ((*(**ppTInfo).lpVtbl).AddRef)(*ppTInfo);

    S_OK
}

unsafe extern "system" fn StdDispatch_GetIDsOfNames(
    iface: LPDISPATCH,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This = impl_from_IDispatch(iface);
    TRACE!();

    if !guid_eq(riid, &IID_NULL) {
        FIXME!(" expected riid == IID_NULL");
        return E_INVALIDARG;
    }
    DispGetIDsOfNames((*This).pTypeInfo, rgszNames, cNames, rgDispId)
}

unsafe extern "system" fn StdDispatch_Invoke(
    iface: LPDISPATCH,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This = impl_from_IDispatch(iface);
    TRACE!();

    if !guid_eq(riid, &IID_NULL) {
        FIXME!(" expected riid == IID_NULL");
        return E_INVALIDARG;
    }
    DispInvoke(
        (*This).pvThis,
        (*This).pTypeInfo,
        dispIdMember,
        wFlags as USHORT,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    )
}

static StdDispatch_VTable: IDispatchVtbl = IDispatchVtbl {
    QueryInterface: StdDispatch_QueryInterface,
    AddRef: StdDispatch_AddRef,
    Release: StdDispatch_Release,
    GetTypeInfoCount: StdDispatch_GetTypeInfoCount,
    GetTypeInfo: StdDispatch_GetTypeInfo,
    GetIDsOfNames: StdDispatch_GetIDsOfNames,
    Invoke: StdDispatch_Invoke,
};

/******************************************************************************
 * CreateStdDispatch [OLEAUT32.32]
 *
 * Create and return a standard IDispatch object.
 *
 * NOTES
 *  Aggregatable since wine-11.19: punkOuter, when given, is the controlling unknown.
 */
#[no_mangle]
pub unsafe extern "system" fn CreateStdDispatch(
    punkOuter: *mut IUnknown,
    pvThis: *mut c_void,
    ptinfo: *mut ITypeInfo,
    stddisp: *mut *mut IUnknown,
) -> HRESULT {
    TRACE!();

    if pvThis.is_null() || ptinfo.is_null() || stddisp.is_null() {
        return E_INVALIDARG;
    }

    let pStdDispatch = CoTaskMemAlloc((size_of::<StdDispatch>()) as _) as *mut StdDispatch;
    if pStdDispatch.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pStdDispatch).IDispatch_iface.lpVtbl = &StdDispatch_VTable;
    (*pStdDispatch).IUnknown_inner.lpVtbl = &std_dispatch_inner_vtbl;
    (*pStdDispatch).outer_unk = if punkOuter.is_null() {
        &raw mut (*pStdDispatch).IUnknown_inner
    } else {
        punkOuter
    };
    (*pStdDispatch).pvThis = pvThis;
    (*pStdDispatch).pTypeInfo = ptinfo;
    (*pStdDispatch).ref_ = 1;

    /* we keep a reference to the type info so prevent it from
     * being destroyed until we are done with it */
    ((*(*ptinfo).lpVtbl).AddRef)(ptinfo);
    // wine-11.19: the caller gets the INNER unknown, which is what an aggregator holds.
    *stddisp = &raw mut (*pStdDispatch).IUnknown_inner;

    S_OK
}
