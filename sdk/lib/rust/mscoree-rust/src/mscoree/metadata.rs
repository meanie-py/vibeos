use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MetaDataDispenser {
    pub IMetaDataDispenserEx_iface: IMetaDataDispenserEx,
    pub ref_: LONG,
}

pub type PMetaDataDispenser = *mut MetaDataDispenser;
unsafe extern "C" fn impl_from_IMetaDataDispenserEx(iface: *mut IMetaDataDispenserEx) -> *mut MetaDataDispenser {
    return CONTAINING_RECORD!(iface, MetaDataDispenser, IMetaDataDispenserEx_iface);
}
unsafe extern "system" fn MetaDataDispenser_QueryInterface(iface: *mut IMetaDataDispenserEx, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IMetaDataDispenserEx) != false
        || IsEqualGUID!(riid, &raw const IID_IMetaDataDispenser) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IMetaDataDispenserEx_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn MetaDataDispenser_AddRef(iface: *mut IMetaDataDispenserEx) -> ULONG {
    let This: *mut MetaDataDispenser = impl_from_IMetaDataDispenserEx(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn MetaDataDispenser_Release(iface: *mut IMetaDataDispenserEx) -> ULONG {
    let This: *mut MetaDataDispenser = impl_from_IMetaDataDispenserEx(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn MetaDataDispenser_DefineScope(
    iface: *mut IMetaDataDispenserEx,
    rclsid: REFCLSID,
    dwCreateFlags: DWORD,
    riid: REFIID,
    ppIUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p %s %lx %s %p\n", iface, debugstr_guid(rclsid), dwCreateFlags, debugstr_guid(riid), ppIUnk);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_OpenScope(
    iface: *mut IMetaDataDispenserEx,
    szScope: LPCWSTR,
    dwOpenFlags: DWORD,
    riid: REFIID,
    ppIUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p %s %lx %s %p\n", iface, debugstr_w(szScope), dwOpenFlags, debugstr_guid(riid), ppIUnk);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_OpenScopeOnMemory(
    iface: *mut IMetaDataDispenserEx,
    pData: *const core::ffi::c_void,
    cbData: ULONG,
    dwOpenFlags: DWORD,
    riid: REFIID,
    ppIUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p %p %lu %lx %s %p\n", iface, pData, cbData, dwOpenFlags, debugstr_guid(riid), ppIUnk);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_SetOption(
    iface: *mut IMetaDataDispenserEx,
    optionid: REFGUID,
    value: *const VARIANT,
) -> HRESULT {
    // FIXME("%p %s\n", iface, debugstr_guid(optionid));
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_GetOption(
    iface: *mut IMetaDataDispenserEx,
    optionid: REFGUID,
    pvalue: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p %s\n", iface, debugstr_guid(optionid));
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_OpenScopeOnITypeInfo(
    iface: *mut IMetaDataDispenserEx,
    pITI: *mut ITypeInfo,
    dwOpenFlags: DWORD,
    riid: REFIID,
    ppIUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p %p %lu %s %p\n", iface, pITI, dwOpenFlags, debugstr_guid(riid), ppIUnk);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_GetCORSystemDirectory(
    iface: *mut IMetaDataDispenserEx,
    szBuffer: LPWSTR,
    cchBuffer: DWORD,
    pchBuffer: *mut DWORD,
) -> HRESULT {
    // FIXME("%p %p %lu %p\n", iface, szBuffer, cchBuffer, pchBuffer);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_FindAssembly(
    iface: *mut IMetaDataDispenserEx,
    szAppBase: LPCWSTR,
    szPrivateBin: LPCWSTR,
    szGlobalBin: LPCWSTR,
    szAssemblyName: LPCWSTR,
    szName: LPWSTR,
    cchName: ULONG,
    pcName: *mut ULONG,
) -> HRESULT {
    // FIXME("%p %s %s %s %s %p %lu %p\n", iface, debugstr_w(szAppBase), debugstr_w(szPrivateBin), debugstr_w(szGlobalBin), debugstr_w(szAssemblyName), szName, cchName, pcName);
    E_NOTIMPL
}
unsafe extern "system" fn MetaDataDispenser_FindAssemblyModule(
    iface: *mut IMetaDataDispenserEx,
    szAppBase: LPCWSTR,
    szPrivateBin: LPCWSTR,
    szGlobalBin: LPCWSTR,
    szAssemblyName: LPCWSTR,
    szModuleName: LPCWSTR,
    szName: LPWSTR,
    cchName: ULONG,
    pcName: *mut ULONG,
) -> HRESULT {
    // FIXME("%p %s %s %s %s %s %p %lu %p\n", iface, debugstr_w(szAppBase), debugstr_w(szPrivateBin), debugstr_w(szGlobalBin), debugstr_w(szAssemblyName), debugstr_w(szModuleName), szName, cchName, pcName);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MetaDataDispenser_CreateInstance(ppUnk: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut MetaDataDispenser;

    This = malloc(core::mem::size_of::<MetaDataDispenser>()) as *mut MetaDataDispenser;

    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMetaDataDispenserEx_iface.lpVtbl = core::ptr::addr_of!(MetaDataDispenserVtbl) as *const IMetaDataDispenserExVtbl;
    (*This).ref_ = 1;

    *ppUnk = core::ptr::addr_of_mut!((*This).IMetaDataDispenserEx_iface) as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from metadata.c by vtbl_gen.py
/// metadata.c:173 `static const IMetaDataDispenserExVtbl MetaDataDispenserVtbl`  (slot order: rust:types_amd64.rs)
pub static MetaDataDispenserVtbl: IMetaDataDispenserExVtbl = IMetaDataDispenserExVtbl {
    QueryInterface: Some(MetaDataDispenser_QueryInterface),
    AddRef: Some(MetaDataDispenser_AddRef),
    Release: Some(MetaDataDispenser_Release),
    DefineScope: Some(MetaDataDispenser_DefineScope),
    OpenScope: Some(MetaDataDispenser_OpenScope),
    OpenScopeOnMemory: Some(MetaDataDispenser_OpenScopeOnMemory),
    SetOption: Some(MetaDataDispenser_SetOption),
    GetOption: Some(MetaDataDispenser_GetOption),
    OpenScopeOnITypeInfo: Some(MetaDataDispenser_OpenScopeOnITypeInfo),
    GetCORSystemDirectory: Some(MetaDataDispenser_GetCORSystemDirectory),
    FindAssembly: Some(MetaDataDispenser_FindAssembly),
    FindAssemblyModule: Some(MetaDataDispenser_FindAssemblyModule),
};
