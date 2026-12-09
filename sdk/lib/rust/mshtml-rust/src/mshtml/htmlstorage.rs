use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn debugstr_w(s: *const WCHAR) -> *const i8;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLStorage_iface_tids: [tid_t; 2] = [IHTMLStorage_tid, NULL_tid];

static mut HTMLStorage_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLStorage_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStorage_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLStorage {
    pub dispex: DispatchEx,
    pub IHTMLStorage_iface: IHTMLStorage,
    pub ref_: LONG,
}

pub type PHTMLStorage = *mut HTMLStorage;

unsafe extern "system" fn HTMLStorage_QueryInterface(iface: *mut IHTMLStorage, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStorage_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IHTMLStorage), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStorage_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLStorage_AddRef(iface: *mut IHTMLStorage) -> ULONG {
    let This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLStorage_Release(iface: *mut IHTMLStorage) -> ULONG {
    let This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLStorage_GetTypeInfoCount(iface: *mut IHTMLStorage, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStorage_GetTypeInfo(iface: *mut IHTMLStorage, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStorage_GetIDsOfNames(iface: *mut IHTMLStorage, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStorage_Invoke(iface: *mut IHTMLStorage, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLStorage_get_length(iface: *mut IHTMLStorage, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStorage_get_remainingSpace(iface: *mut IHTMLStorage, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStorage_key(iface: *mut IHTMLStorage, lIndex: LONG, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, lIndex, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStorage_getItem(iface: *mut IHTMLStorage, bstrKey: BSTR, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(bstrKey as *const WCHAR), p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStorage_setItem(iface: *mut IHTMLStorage, bstrKey: BSTR, bstrValue: BSTR) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    WINE_FIXME!("(%p)->(%s %s)\n", This, debugstr_w(bstrKey as *const WCHAR), debugstr_w(bstrValue as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStorage_removeItem(iface: *mut IHTMLStorage, bstrKey: BSTR) -> HRESULT {
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(bstrKey as *const WCHAR));
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStorage_clear(iface: *mut IHTMLStorage) -> HRESULT {
    #[allow(unused_variables, unused_mut)]
    let mut This: *mut HTMLStorage = impl_from_IHTMLStorage(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_storage(p: *mut *mut IHTMLStorage) -> HRESULT {
    let mut storage: *mut HTMLStorage = core::ptr::null_mut::<HTMLStorage>();

    storage = heap_alloc_zero(core::mem::size_of::<HTMLStorage>() as usize) as *mut HTMLStorage;
    if storage.is_null() {
        return E_OUTOFMEMORY;
    }

    (*storage).IHTMLStorage_iface.lpVtbl = core::ptr::addr_of!(HTMLStorageVtbl);
    (*storage).ref_ = 1 as LONG;
    init_dispex(
        core::ptr::addr_of_mut!((*storage).dispex),
        core::ptr::addr_of_mut!((*storage).IHTMLStorage_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLStorage_dispex),
    );

    *p = core::ptr::addr_of_mut!((*storage).IHTMLStorage_iface);
    return S_OK;
}

// COM vtable tables — generated from htmlstorage.c by vtbl_gen.py
/// htmlstorage.c:160 `static const IHTMLStorageVtbl HTMLStorageVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStorageVtbl: IHTMLStorageVtbl = IHTMLStorageVtbl {
    QueryInterface: Some(HTMLStorage_QueryInterface),
    AddRef: Some(HTMLStorage_AddRef),
    Release: Some(HTMLStorage_Release),
    GetTypeInfoCount: Some(HTMLStorage_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStorage_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStorage_GetIDsOfNames),
    Invoke: Some(HTMLStorage_Invoke),
    get_length: Some(HTMLStorage_get_length),
    get_remainingSpace: Some(HTMLStorage_get_remainingSpace),
    key: Some(HTMLStorage_key),
    getItem: Some(HTMLStorage_getItem),
    setItem: Some(HTMLStorage_setItem),
    removeItem: Some(HTMLStorage_removeItem),
    clear: Some(HTMLStorage_clear),
};

unsafe fn impl_from_IHTMLStorage(iface: *mut IHTMLStorage) -> *mut HTMLStorage {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStorage, IHTMLStorage_iface)) as *mut HTMLStorage
}
