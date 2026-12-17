use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PStore_impl {
    pub IPStore_iface: IPStore,
    pub ref_: LONG,
}

pub type PPStore_impl = *mut PStore_impl;

// WINE_DEFAULT_DEBUG_CHANNEL(pstores)

unsafe extern "C" fn impl_from_IPStore(iface: *mut IPStore) -> *mut PStore_impl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(PStore_impl, IPStore_iface)) as *mut PStore_impl;
}
unsafe extern "system" fn PStore_fnQueryInterface(
        iface: *mut IPStore,
        riid: REFIID,
        ppvObj: *mut LPVOID) -> HRESULT {
    let This: *mut PStore_impl = impl_from_IPStore(iface);

    *ppvObj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPStore)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IPStore_iface) as LPVOID;
    }

    if !(*ppvObj).is_null()
    {
        IUnknown_AddRef(*ppvObj as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn PStore_fnAddRef(iface: *mut IPStore) -> ULONG {
    let This: *mut PStore_impl = impl_from_IPStore(iface);

    WINE_TRACE!("%p %lu\n", This, (*This).ref_);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
}

unsafe extern "system" fn PStore_fnRelease(iface: *mut IPStore) -> ULONG {
    let This: *mut PStore_impl = impl_from_IPStore(iface);
    let mut ref_0: LONG;

    ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_0 == 0 {
        HeapFree(GetProcessHeap(), 0, This as PVOID);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn PStore_fnGetInfo(
    iface: *mut IPStore,
    ppProperties: *mut PPST_PROVIDERINFO,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnGetProvParam(
    iface: *mut IPStore,
    dwParam: DWORD,
    pcbData: *mut DWORD,
    ppbData: *mut *mut BYTE,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnSetProvParam(
    This: *mut IPStore,
    dwParam: DWORD,
    cbData: DWORD,
    pbData: *mut BYTE,
    dwFlags: *mut DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnCreateType(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pInfo: PPST_TYPEINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %08lx %s %p(%ld,%s) %08lx\n", This, Key, debugstr_guid(pType), pInfo, (*pInfo).cbSize, debugstr_w((*pInfo).szDisplayName), dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnGetTypeInfo(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    ppInfo: *mut *mut PPST_TYPEINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnDeleteType(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %ld %s %08lx\n", This, Key, debugstr_guid(pType), dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnCreateSubtype(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pSubtype: *const GUID,
    pInfo: PPST_TYPEINFO,
    pRules: PPST_ACCESSRULESET,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %08lx %s %s %p %p %08lx\n", This, Key, debugstr_guid(pType), debugstr_guid(pSubtype), pInfo, pRules, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnGetSubtypeInfo(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pSubtype: *const GUID,
    ppInfo: *mut *mut PPST_TYPEINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnDeleteSubtype(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pSubtype: *const GUID,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %lu %s %s %08lx\n", This, Key, debugstr_guid(pType), debugstr_guid(pSubtype), dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnReadAccessRuleset(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pSubtype: *const GUID,
    pInfo: PPST_TYPEINFO,
    ppRules: *mut *mut PPST_ACCESSRULESET,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnWriteAccessRuleset(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    pSubtype: *const GUID,
    pInfo: PPST_TYPEINFO,
    pRules: PPST_ACCESSRULESET,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnEnumTypes(
    This: *mut IPStore,
    Key: PST_KEY,
    dwFlags: DWORD,
    ppenum: *mut *mut IEnumPStoreTypes,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnEnumSubtypes(
    This: *mut IPStore,
    Key: PST_KEY,
    pType: *const GUID,
    dwFlags: DWORD,
    ppenum: *mut *mut IEnumPStoreTypes,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnDeleteItem(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubType: *const GUID,
    szItemName: LPCWSTR,
    pPromptInfo: PPST_PROMPTINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnReadItem(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubtype: *const GUID,
    szItemName: LPCWSTR,
    cbData: *mut DWORD,
    pbData: *mut *mut BYTE,
    pPromptInfo: PPST_PROMPTINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %08lx %s %s %s %p %p %p %08lx\n", This, Key, debugstr_guid(pItemType), debugstr_guid(pItemSubtype), debugstr_w(szItemName), cbData, pbData, pPromptInfo, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnWriteItem(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubtype: *const GUID,
    szItemName: LPCWSTR,
    cbData: DWORD,
    ppbData: *mut BYTE,
    pPromptInfo: PPST_PROMPTINFO,
    dwDefaultConfirmationStyle: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("%p %08lx %s %s %s %ld %p %p %08lx\n", This, Key, debugstr_guid(pItemType), debugstr_guid(pItemSubtype), debugstr_w(szItemName), cbData, ppbData, pPromptInfo, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnOpenItem(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubtype: *const GUID,
    szItemName: LPCWSTR,
    ModeFlags: PST_ACCESSMODE,
    pPromptInfo: PPST_PROMPTINFO,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p,%08lx,%s,%s,%s,%08lx,%p,%08lx) stub\n", This, Key, debugstr_guid(pItemType), debugstr_guid(pItemSubtype), debugstr_w(szItemName), ModeFlags, pPromptInfo, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnCloseItem(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubtype: *const GUID,
    szItemName: *mut LPCWSTR,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn PStore_fnEnumItems(
    This: *mut IPStore,
    Key: PST_KEY,
    pItemType: *const GUID,
    pItemSubtype: *const GUID,
    dwFlags: DWORD,
    ppenum: *mut *mut IEnumPStoreItems,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn PStoreCreateInstance(
    ppProvider: *mut *mut IPStore,
    pProviderID: *mut PST_PROVIDERID,
    pReserved: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut ips: *mut PStore_impl;

    ips = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<PStore_impl>() as SIZE_T) as *mut PStore_impl;
    if ips.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ips).IPStore_iface.lpVtbl = core::ptr::addr_of!(pstores_vtbl);
    (*ips).ref_ = 1;

    *ppProvider = core::ptr::addr_of_mut!((*ips).IPStore_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    iid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    FIXME!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(iid), ppv);
    CLASS_E_CLASSNOTAVAILABLE
}

// COM vtable tables — generated from pstorec.c by vtbl_gen.py
/// pstorec.c:313 `static const IPStoreVtbl pstores_vtbl`  (slot order: rust:types_amd64.rs)
pub static pstores_vtbl: IPStoreVtbl = IPStoreVtbl {
    QueryInterface: Some(PStore_fnQueryInterface),
    AddRef: Some(PStore_fnAddRef),
    Release: Some(PStore_fnRelease),
    GetInfo: Some(PStore_fnGetInfo),
    GetProvParam: Some(PStore_fnGetProvParam),
    SetProvParam: Some(PStore_fnSetProvParam),
    CreateType: Some(PStore_fnCreateType),
    GetTypeInfo: Some(PStore_fnGetTypeInfo),
    DeleteType: Some(PStore_fnDeleteType),
    CreateSubtype: Some(PStore_fnCreateSubtype),
    GetSubtypeInfo: Some(PStore_fnGetSubtypeInfo),
    DeleteSubtype: Some(PStore_fnDeleteSubtype),
    ReadAccessRuleset: Some(PStore_fnReadAccessRuleset),
    WriteAccessRuleset: Some(PStore_fnWriteAccessRuleset),
    EnumTypes: Some(PStore_fnEnumTypes),
    EnumSubtypes: Some(PStore_fnEnumSubtypes),
    DeleteItem: Some(PStore_fnDeleteItem),
    ReadItem: Some(PStore_fnReadItem),
    WriteItem: Some(PStore_fnWriteItem),
    OpenItem: Some(PStore_fnOpenItem),
    CloseItem: Some(PStore_fnCloseItem),
    EnumItems: Some(PStore_fnEnumItems),
};
