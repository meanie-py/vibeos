use crate::mshtml::main::debugstr_mshtml_guid;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct load_opt {
    pub option: DWORD,
    pub buffer: PVOID,
    pub size: DWORD,
    pub next: *mut load_opt,
}

#[repr(C)]
pub struct HTMLLoadOptions {
    pub IHtmlLoadOptions_iface: IHtmlLoadOptions,
    pub ref_: LONG,
    pub opts: *mut load_opt,
}

unsafe extern "system" fn HtmlLoadOptions_QueryInterface(iface: *mut IHtmlLoadOptions, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLLoadOptions = impl_from_IHtmlLoadOptions(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHtmlLoadOptions_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IOptionArray), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHtmlLoadOptions_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IHtmlLoadOptions), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHtmlLoadOptions_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HtmlLoadOptions_AddRef(iface: *mut IHtmlLoadOptions) -> ULONG {
    let This: *mut HTMLLoadOptions = impl_from_IHtmlLoadOptions(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HtmlLoadOptions_Release(mut iface: *mut IHtmlLoadOptions) -> ULONG {
    let mut This: *mut HTMLLoadOptions = impl_from_IHtmlLoadOptions(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        let mut iter: *mut load_opt = (*This).opts;
        let mut last: *mut load_opt = core::ptr::null_mut::<load_opt>();
        while !iter.is_null() {
            last = iter;
            iter = (*iter).next as *mut load_opt;
            heap_free((*last).buffer as *mut core::ffi::c_void);
            heap_free(last as *mut core::ffi::c_void);
        }
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HtmlLoadOptions_QueryOption(
    iface: *mut IHtmlLoadOptions,
    dwOption: DWORD,
    pBuffer: LPVOID,
    pcbBuf: *mut ULONG,
) -> HRESULT {
    let mut This: *mut HTMLLoadOptions = impl_from_IHtmlLoadOptions(iface);
    let mut iter: *mut load_opt;

    iter = (*This).opts;
    while !iter.is_null() {
        if (*iter).option == dwOption {
            break;
        }
        iter = (*iter).next;
    }

    if iter.is_null() {
        *pcbBuf = 0 as ULONG;
        return S_OK as HRESULT;
    }

    if *pcbBuf < (*iter).size {
        *pcbBuf = (*iter).size as ULONG;
        return E_FAIL as HRESULT;
    }

    memcpy(
        pBuffer as *mut core::ffi::c_void,
        (*iter).buffer as *const core::ffi::c_void,
        (*iter).size as usize,
    );
    *pcbBuf = (*iter).size as ULONG;

    return S_OK as HRESULT;
}

unsafe extern "system" fn HtmlLoadOptions_SetOption(iface: *mut IHtmlLoadOptions, dwOption: DWORD, pBuffer: LPVOID, cbBuf: ULONG) -> HRESULT {
    let This: *mut HTMLLoadOptions = impl_from_IHtmlLoadOptions(iface);
    let mut iter: *mut load_opt = core::ptr::null_mut();

    iter = (*This).opts;
    while !iter.is_null() {
        if (*iter).option == dwOption {
            break;
        }
        iter = (*iter).next;
    }

    if iter.is_null() {
        iter = heap_alloc(core::mem::size_of::<load_opt>() as size_t) as *mut load_opt;
        (*iter).next = (*This).opts;
        (*This).opts = iter;

        (*iter).option = dwOption;
    } else {
        heap_free((*iter).buffer);
    }

    if cbBuf == 0 {
        (*iter).buffer = core::ptr::null_mut();
        (*iter).size = 0;

        return S_OK;
    }

    (*iter).size = cbBuf;
    (*iter).buffer = heap_alloc(cbBuf as size_t) as LPVOID;
    memcpy((*iter).buffer, pBuffer, (*iter).size as size_t);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLLoadOptions_Create(mut pUnkOuter: *mut IUnknown, riid: *const IID, mut ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut ret: *mut HTMLLoadOptions = ::core::ptr::null_mut::<HTMLLoadOptions>();
    let mut hres: HRESULT = 0;
    ret = heap_alloc(::core::mem::size_of::<HTMLLoadOptions>() as usize) as *mut HTMLLoadOptions;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHtmlLoadOptions_iface.lpVtbl = core::ptr::addr_of!(HtmlLoadOptionsVtbl);
    (*ret).ref_ = 1;
    (*ret).opts = ::core::ptr::null_mut::<load_opt>();
    hres = IHtmlLoadOptions_QueryInterface(core::ptr::addr_of_mut!((*ret).IHtmlLoadOptions_iface), riid, ppv);
    IHtmlLoadOptions_Release(core::ptr::addr_of_mut!((*ret).IHtmlLoadOptions_iface));
    return hres;
}

// COM vtable tables — generated from loadopts.c by vtbl_gen.py
/// loadopts.c:165 `static const IHtmlLoadOptionsVtbl HtmlLoadOptionsVtbl`  (slot order: rust:types_amd64.rs)
pub static HtmlLoadOptionsVtbl: IHtmlLoadOptionsVtbl = IHtmlLoadOptionsVtbl {
    QueryInterface: Some(HtmlLoadOptions_QueryInterface),
    AddRef: Some(HtmlLoadOptions_AddRef),
    Release: Some(HtmlLoadOptions_Release),
    QueryOption: Some(HtmlLoadOptions_QueryOption),
    SetOption: Some(HtmlLoadOptions_SetOption),
};

unsafe fn impl_from_IHtmlLoadOptions(iface: *mut IHtmlLoadOptions) -> *mut HTMLLoadOptions {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLoadOptions, IHtmlLoadOptions_iface)) as *mut HTMLLoadOptions
}
