// Deterministic from shobjidl.h
#[repr(C)]
pub struct IShellItem {
    pub lpVtbl: *const IShellItemVtbl,
}
#[repr(C)]
pub struct IShellItemVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IShellItem,
        riid: REFIID,
        ppvObject: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IShellItem) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IShellItem) -> ULONG,
    pub BindToHandler: unsafe extern "system" fn(
        This: *mut IShellItem,
        pbc: *mut IBindCtx,
        rbhid: REFGUID,
        riid: REFIID,
        ppvOut: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub GetParent:
        unsafe extern "system" fn(This: *mut IShellItem, ppsi: *mut *mut IShellItem) -> HRESULT,
    pub GetDisplayName: unsafe extern "system" fn(
        This: *mut IShellItem,
        sigdnName: SIGDN,
        ppszName: *mut LPWSTR,
    ) -> HRESULT,
    pub GetAttributes: unsafe extern "system" fn(
        This: *mut IShellItem,
        sfgaoMask: SFGAOF,
        psfgaoAttribs: *mut SFGAOF,
    ) -> HRESULT,
    pub Compare: unsafe extern "system" fn(
        This: *mut IShellItem,
        psi: *mut IShellItem,
        hint: SICHINTF,
        piOrder: *mut i32,
    ) -> HRESULT,
}
extern "C" {
    pub static IID_IShellItem: IID;
}

// Deterministic from shobjidl.idl:446-510: `interface IShellItem2 : IShellItem`,
// uuid(7E9FB0D3-919F-4307-AB2E-9B1860310C93). Single inheritance, so the vtable is
// IShellItemVtbl's eight slots followed by IShellItem2's thirteen in IDL order (note
// GetInt32 precedes GetString). A pointer to an IShellItem2 is a valid IShellItem pointer:
// the IShellItem prefix is slot-for-slot identical.
#[repr(C)]
pub struct IShellItem2 {
    pub lpVtbl: *const IShellItem2Vtbl,
}
#[repr(C)]
pub struct IShellItem2Vtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IShellItem2,
        riid: REFIID,
        ppvObject: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IShellItem2) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IShellItem2) -> ULONG,
    pub BindToHandler: unsafe extern "system" fn(
        This: *mut IShellItem2,
        pbc: *mut IBindCtx,
        rbhid: REFGUID,
        riid: REFIID,
        ppvOut: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub GetParent:
        unsafe extern "system" fn(This: *mut IShellItem2, ppsi: *mut *mut IShellItem) -> HRESULT,
    pub GetDisplayName: unsafe extern "system" fn(
        This: *mut IShellItem2,
        sigdnName: SIGDN,
        ppszName: *mut LPWSTR,
    ) -> HRESULT,
    pub GetAttributes: unsafe extern "system" fn(
        This: *mut IShellItem2,
        sfgaoMask: SFGAOF,
        psfgaoAttribs: *mut SFGAOF,
    ) -> HRESULT,
    pub Compare: unsafe extern "system" fn(
        This: *mut IShellItem2,
        psi: *mut IShellItem,
        hint: SICHINTF,
        piOrder: *mut i32,
    ) -> HRESULT,
    pub GetPropertyStore: unsafe extern "system" fn(
        This: *mut IShellItem2,
        flags: GETPROPERTYSTOREFLAGS,
        riid: REFIID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub GetPropertyStoreWithCreateObject: unsafe extern "system" fn(
        This: *mut IShellItem2,
        flags: GETPROPERTYSTOREFLAGS,
        punkCreateObject: *mut IUnknown,
        riid: REFIID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub GetPropertyStoreForKeys: unsafe extern "system" fn(
        This: *mut IShellItem2,
        rgKeys: *const PROPERTYKEY,
        cKeys: UINT,
        flags: GETPROPERTYSTOREFLAGS,
        riid: REFIID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub GetPropertyDescriptionList: unsafe extern "system" fn(
        This: *mut IShellItem2,
        keyType: REFPROPERTYKEY,
        riid: REFIID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub Update: unsafe extern "system" fn(This: *mut IShellItem2, pbc: *mut IBindCtx) -> HRESULT,
    pub GetProperty: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        ppropvar: *mut PROPVARIANT,
    ) -> HRESULT,
    pub GetCLSID: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pclsid: *mut CLSID,
    ) -> HRESULT,
    pub GetFileTime: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pft: *mut FILETIME,
    ) -> HRESULT,
    pub GetInt32: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pi: *mut i32,
    ) -> HRESULT,
    pub GetString: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        ppsz: *mut LPWSTR,
    ) -> HRESULT,
    pub GetUInt32: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pui: *mut ULONG,
    ) -> HRESULT,
    pub GetUInt64: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pull: *mut ULONGLONG,
    ) -> HRESULT,
    pub GetBool: unsafe extern "system" fn(
        This: *mut IShellItem2,
        key: REFPROPERTYKEY,
        pf: *mut BOOL,
    ) -> HRESULT,
}
extern "C" {
    // sdk/lib/uuid (widl-generated shobjidl_i.c) from shobjidl.idl:448.
    pub static IID_IShellItem2: IID;
}

// Deterministic from shobjidl.h
#[repr(C)]
pub struct IPersistIDList {
    pub lpVtbl: *const IPersistIDListVtbl,
}
#[repr(C)]
pub struct IPersistIDListVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IPersistIDList,
        riid: REFIID,
        ppvObject: *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IPersistIDList) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IPersistIDList) -> ULONG,
    pub GetClassID:
        unsafe extern "system" fn(This: *mut IPersistIDList, pClassID: *mut CLSID) -> HRESULT,
    pub SetIDList:
        unsafe extern "system" fn(This: *mut IPersistIDList, pidl: PCIDLIST_ABSOLUTE) -> HRESULT,
    pub GetIDList: unsafe extern "system" fn(
        This: *mut IPersistIDList,
        ppidl: *mut PIDLIST_ABSOLUTE,
    ) -> HRESULT,
}
extern "C" {
    pub static IID_IPersistIDList: IID;
}

// Deterministic COM scaffold for CShellItem; method bodies are generated separately.
extern "system" {
    fn GetProcessHeap() -> HANDLE;
    fn HeapFree(heap: HANDLE, flags: DWORD, memory: *mut core::ffi::c_void) -> BOOL;
    fn Shell32RustObjectLock();
    fn Shell32RustObjectUnlock();
}
extern "C" {
    pub static IID_IUnknown: IID;
}

// Upstream 52eaf78aa02 ("Basic IShellItem2 implementation"): CShellItem now derives from
// IShellItem2 instead of IShellItem. IShellItem2 : IShellItem is single inheritance, so the
// C++ object still has ONE vptr for both and QueryInterface(IID_IShellItem) and
// (IID_IShellItem2) return the same pointer. Mirrored here the same way CMyDocsFolder
// carries IShellFolder2: the old IShellItem_iface slot becomes IShellItem2_iface (same
// offset, same size), and its vtable is the IShellItem2Vtbl, whose first eight slots are
// the IShellItem methods. Object size is unchanged.
#[repr(C)]
pub struct CShellItem {
    pub IShellItem2_iface: IShellItem2,
    pub IPersistIDList_iface: IPersistIDList,
    pub ref_count: core::sync::atomic::AtomicI32,
    pub m_pidl: LPITEMIDLIST,
}

unsafe extern "system" fn CShellItem_IShellItem2_QueryInterface(
    This: *mut IShellItem2,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CShellItem_IShellItem2_AddRef(This: *mut IShellItem2) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_AddRef(this)
}
unsafe extern "system" fn CShellItem_IShellItem2_Release(This: *mut IShellItem2) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_Release(this)
}
unsafe extern "system" fn CShellItem_IShellItem2_BindToHandler(
    This: *mut IShellItem2,
    pbc: *mut IBindCtx,
    rbhid: REFGUID,
    riid: REFIID,
    ppvOut: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_BindToHandler_body(this, pbc, rbhid, riid, ppvOut)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetParent(
    This: *mut IShellItem2,
    ppsi: *mut *mut IShellItem,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetParent_body(this, ppsi)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetDisplayName(
    This: *mut IShellItem2,
    sigdnName: SIGDN,
    ppszName: *mut LPWSTR,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetDisplayName_body(this, sigdnName, ppszName)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetAttributes(
    This: *mut IShellItem2,
    sfgaoMask: SFGAOF,
    psfgaoAttribs: *mut SFGAOF,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetAttributes_body(this, sfgaoMask, psfgaoAttribs)
}
unsafe extern "system" fn CShellItem_IShellItem2_Compare(
    This: *mut IShellItem2,
    psi: *mut IShellItem,
    hint: SICHINTF,
    piOrder: *mut i32,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_Compare_body(this, psi, hint, piOrder)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetPropertyStore(
    This: *mut IShellItem2,
    flags: GETPROPERTYSTOREFLAGS,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetPropertyStore_body(this, flags, riid, ppv)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetPropertyStoreWithCreateObject(
    This: *mut IShellItem2,
    flags: GETPROPERTYSTOREFLAGS,
    punkCreateObject: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetPropertyStoreWithCreateObject_body(this, flags, punkCreateObject, riid, ppv)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetPropertyStoreForKeys(
    This: *mut IShellItem2,
    rgKeys: *const PROPERTYKEY,
    cKeys: UINT,
    flags: GETPROPERTYSTOREFLAGS,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetPropertyStoreForKeys_body(this, rgKeys, cKeys, flags, riid, ppv)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetPropertyDescriptionList(
    This: *mut IShellItem2,
    keyType: REFPROPERTYKEY,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetPropertyDescriptionList_body(this, keyType, riid, ppv)
}
unsafe extern "system" fn CShellItem_IShellItem2_Update(
    This: *mut IShellItem2,
    pbc: *mut IBindCtx,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_Update_body(this, pbc)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetProperty(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    ppropvar: *mut PROPVARIANT,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetProperty_body(this, key, ppropvar)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetCLSID(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pclsid: *mut CLSID,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetCLSID_body(this, key, pclsid)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetFileTime(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pft: *mut FILETIME,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetFileTime_body(this, key, pft)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetInt32(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pi: *mut i32,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetInt32_body(this, key, pi)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetString(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    ppsz: *mut LPWSTR,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetString_body(this, key, ppsz)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetUInt32(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pui: *mut ULONG,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetUInt32_body(this, key, pui)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetUInt64(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pull: *mut ULONGLONG,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetUInt64_body(this, key, pull)
}
unsafe extern "system" fn CShellItem_IShellItem2_GetBool(
    This: *mut IShellItem2,
    key: REFPROPERTYKEY,
    pf: *mut BOOL,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IShellItem2_iface))
        as *mut CShellItem;
    CShellItem_GetBool_body(this, key, pf)
}

pub static CSHELLITEM_ISHELLITEM2_VTBL: IShellItem2Vtbl = IShellItem2Vtbl {
    QueryInterface: CShellItem_IShellItem2_QueryInterface,
    AddRef: CShellItem_IShellItem2_AddRef,
    Release: CShellItem_IShellItem2_Release,
    BindToHandler: CShellItem_IShellItem2_BindToHandler,
    GetParent: CShellItem_IShellItem2_GetParent,
    GetDisplayName: CShellItem_IShellItem2_GetDisplayName,
    GetAttributes: CShellItem_IShellItem2_GetAttributes,
    Compare: CShellItem_IShellItem2_Compare,
    GetPropertyStore: CShellItem_IShellItem2_GetPropertyStore,
    GetPropertyStoreWithCreateObject: CShellItem_IShellItem2_GetPropertyStoreWithCreateObject,
    GetPropertyStoreForKeys: CShellItem_IShellItem2_GetPropertyStoreForKeys,
    GetPropertyDescriptionList: CShellItem_IShellItem2_GetPropertyDescriptionList,
    Update: CShellItem_IShellItem2_Update,
    GetProperty: CShellItem_IShellItem2_GetProperty,
    GetCLSID: CShellItem_IShellItem2_GetCLSID,
    GetFileTime: CShellItem_IShellItem2_GetFileTime,
    GetInt32: CShellItem_IShellItem2_GetInt32,
    GetString: CShellItem_IShellItem2_GetString,
    GetUInt32: CShellItem_IShellItem2_GetUInt32,
    GetUInt64: CShellItem_IShellItem2_GetUInt64,
    GetBool: CShellItem_IShellItem2_GetBool,
};

unsafe extern "system" fn CShellItem_IPersistIDList_QueryInterface(
    This: *mut IPersistIDList,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CShellItem_IPersistIDList_AddRef(This: *mut IPersistIDList) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_AddRef(this)
}
unsafe extern "system" fn CShellItem_IPersistIDList_Release(This: *mut IPersistIDList) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_Release(this)
}
unsafe extern "system" fn CShellItem_IPersistIDList_GetClassID(
    This: *mut IPersistIDList,
    pClassID: *mut CLSID,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_GetClassID_body(this, pClassID)
}
unsafe extern "system" fn CShellItem_IPersistIDList_SetIDList(
    This: *mut IPersistIDList,
    pidl: PCIDLIST_ABSOLUTE,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_SetIDList_body(this, pidl)
}
unsafe extern "system" fn CShellItem_IPersistIDList_GetIDList(
    This: *mut IPersistIDList,
    ppidl: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CShellItem, IPersistIDList_iface))
        as *mut CShellItem;
    CShellItem_GetIDList_body(this, ppidl)
}

pub static CSHELLITEM_IPERSISTIDLIST_VTBL: IPersistIDListVtbl = IPersistIDListVtbl {
    QueryInterface: CShellItem_IPersistIDList_QueryInterface,
    AddRef: CShellItem_IPersistIDList_AddRef,
    Release: CShellItem_IPersistIDList_Release,
    GetClassID: CShellItem_IPersistIDList_GetClassID,
    SetIDList: CShellItem_IPersistIDList_SetIDList,
    GetIDList: CShellItem_IPersistIDList_GetIDList,
};

unsafe fn CShellItem_QueryInterface(
    this: *mut CShellItem,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();
    // COM_MAP: IID_IShellItem, IID_IShellItem2 (52eaf78aa02), IID_IPersistIDList. Both
    // IShellItem IIDs resolve to the one IShellItem2 vptr, as the C++ single base does.
    if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IUnknown))
        || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IShellItem))
        || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IShellItem2))
    {
        *ppv = core::ptr::addr_of_mut!((*this).IShellItem2_iface) as *mut core::ffi::c_void;
    } else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IPersistIDList)) {
        *ppv = core::ptr::addr_of_mut!((*this).IPersistIDList_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    CShellItem_AddRef(this);
    S_OK
}

unsafe fn CShellItem_AddRef(this: *mut CShellItem) -> ULONG {
    (*this)
        .ref_count
        .fetch_add(1, core::sync::atomic::Ordering::SeqCst) as ULONG
        + 1
}

unsafe fn CShellItem_Release(this: *mut CShellItem) -> ULONG {
    let refs = (*this)
        .ref_count
        .fetch_sub(1, core::sync::atomic::Ordering::SeqCst)
        - 1;
    if refs == 0 {
        CShellItem_dtor_body(this);
        Shell32RustObjectUnlock();
        HeapFree(GetProcessHeap(), 0, this as *mut core::ffi::c_void);
    }
    refs as ULONG
}

#[inline]
unsafe fn cpp_com_iid_equal(left: REFIID, right: REFIID) -> bool {
    !left.is_null()
        && !right.is_null()
        && (*left).Data1 == (*right).Data1
        && (*left).Data2 == (*right).Data2
        && (*left).Data3 == (*right).Data3
        && (*left).Data4 == (*right).Data4
}

// Activation: CLSID_ShellItem currently maps to CShellItem in shell32.cpp.
// The generated C++ adapter redirects ATL activation to this factory.
#[no_mangle]
pub unsafe extern "system" fn CShellItem_CreateInstance(
    outer: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    let this = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        (core::mem::size_of::<CShellItem>()) as _,
    ) as *mut CShellItem;
    if this.is_null() {
        return E_OUTOFMEMORY;
    }
    core::ptr::write(
        this,
        CShellItem {
            IShellItem2_iface: IShellItem2 {
                lpVtbl: core::ptr::addr_of!(CSHELLITEM_ISHELLITEM2_VTBL),
            },
            IPersistIDList_iface: IPersistIDList {
                lpVtbl: core::ptr::addr_of!(CSHELLITEM_IPERSISTIDLIST_VTBL),
            },
            ref_count: core::sync::atomic::AtomicI32::new(1),
            m_pidl: core::mem::zeroed(),
        },
    );
    Shell32RustObjectLock();
    CShellItem_ctor_body(this);
    let hr = CShellItem_QueryInterface(this, riid, ppv);
    CShellItem_Release(this);
    hr
}

// Deterministic C++ support closure selected from source identifiers.

extern "system" {
    fn ILFindLastID(pidl: LPCITEMIDLIST) -> LPITEMIDLIST;
    fn ILRemoveLastID(pidl: LPITEMIDLIST) -> BOOL;
    fn SHGetNameFromIDList(pidl: PCIDLIST_ABSOLUTE, sigdn: SIGDN, name: *mut PWSTR) -> HRESULT;
}

extern "C" {
}

extern "C" {
    static BHID_DataObject: GUID;
    static BHID_SFObject: GUID;
    static BHID_SFUIObject: GUID;
    static BHID_SFViewObject: GUID;
    static CLSID_ShellItem: GUID;
    static IID_IDataObject: GUID;
    static IID_IPersistFolder2: GUID;
    static IID_IShellFolder: GUID;
}

pub struct CppComPtrGuard<T> {
    slot: *mut *mut T,
}
impl<T> CppComPtrGuard<T> {
    pub const fn new(slot: *mut *mut T) -> Self {
        Self { slot }
    }
}
impl<T> Drop for CppComPtrGuard<T> {
    fn drop(&mut self) {
        unsafe {
            let value = *self.slot;
            if !value.is_null() {
                let unknown = value as *mut IUnknown;
                ((*(*unknown).lpVtbl).Release)(unknown);
                *self.slot = core::ptr::null_mut();
            }
        }
    }
}

use crate::shellcom::*;
// The crate's own functions: the definition is the declaration.
use crate::wine::pidl::ILClone;
use crate::wine::pidl::ILCombine;
use crate::wine::pidl::ILFree;
use crate::desktop_folder_tu::SHGetDesktopFolder;
use crate::wine::pidl::_ILIsDesktop;
// One declaration per external symbol: island.rs.
use crate::island::HeapAlloc;
use crate::types::*;
use core::ffi::c_void;
// 52eaf78aa02 (IShellItem2) and fe98aaf5443 (SHCreateItemInKnownFolder) dependencies.
use crate::wine::pidl::SHBindToParent;
use crate::wine::shellpath::SHGetKnownFolderIDList;
use crate::win32::IID_IShellFolder2;
use crate::island::{GetProcAddress, LoadLibraryW, SHStrDupW, PROPVARIANT};
use crate::prelude::{VariantChangeType, VariantClear};

pub unsafe fn CShellItem_ctor_body(this: *mut CShellItem) -> () {}

#[no_mangle]
pub unsafe extern "system" fn SHCreateShellItem(
    mut pidlParent: PCIDLIST_ABSOLUTE,
    psfParent: *mut IShellFolder,
    pidl: PCUITEMID_CHILD,
    ppsi: *mut *mut IShellItem,
) -> HRESULT {
    *ppsi = core::ptr::null_mut();

    if pidl.is_null() {
        return E_INVALIDARG;
    }

    let new_pidl: LPITEMIDLIST;
    if !pidlParent.is_null() || !psfParent.is_null() {
        let mut temp_parent: LPITEMIDLIST = core::ptr::null_mut();
        if pidlParent.is_null() {
            let mut ppf2_parent: *mut IPersistFolder2 = core::ptr::null_mut();
            let hr = ((*(*psfParent).lpVtbl).QueryInterface)(
                psfParent,
                core::ptr::addr_of!(IID_IPersistFolder2),
                core::ptr::addr_of_mut!(ppf2_parent).cast(),
            );
            if hr < 0 {
                if !ppf2_parent.is_null() {
                    ((*(*ppf2_parent).lpVtbl).Release)(ppf2_parent);
                }
                return E_NOINTERFACE;
            }

            let hr = ((*(*ppf2_parent).lpVtbl).GetCurFolder)(ppf2_parent, &mut temp_parent);
            ((*(*ppf2_parent).lpVtbl).Release)(ppf2_parent);
            if hr < 0 {
                return E_NOINTERFACE;
            }
            pidlParent = temp_parent;
        }

        new_pidl = ILCombine(pidlParent, pidl);
        ILFree(temp_parent);
        if new_pidl.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        new_pidl = ILClone(pidl);
        if new_pidl.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    let mut new_shell_item: *mut IShellItem = core::ptr::null_mut();
    let mut hr = CShellItem_CreateInstance(
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IShellItem),
        core::ptr::addr_of_mut!(new_shell_item).cast(),
    );
    if hr < 0 {
        ILFree(new_pidl);
        return hr;
    }

    let mut new_persist_id_list: *mut IPersistIDList = core::ptr::null_mut();
    hr = ((*(*new_shell_item).lpVtbl).QueryInterface)(
        new_shell_item,
        core::ptr::addr_of!(IID_IPersistIDList),
        core::ptr::addr_of_mut!(new_persist_id_list).cast(),
    );
    if hr >= 0 {
        hr = ((*(*new_persist_id_list).lpVtbl).SetIDList)(new_persist_id_list, new_pidl);
    }
    ILFree(new_pidl);

    if !new_persist_id_list.is_null() {
        ((*(*new_persist_id_list).lpVtbl).Release)(new_persist_id_list);
    }
    if hr < 0 {
        ((*(*new_shell_item).lpVtbl).Release)(new_shell_item);
        return hr;
    }

    *ppsi = new_shell_item;
    hr
}

pub unsafe fn CShellItem_dtor_body(this: *mut CShellItem) -> () {
    ILFree((*this).m_pidl);
}

pub unsafe fn CShellItem_get_parent_pidl_body(
    this: *mut CShellItem,
    parent_pidl: *mut LPITEMIDLIST,
) -> HRESULT {
    let cloned = ILClone((*this).m_pidl);
    *parent_pidl = cloned;
    if cloned.is_null() {
        *parent_pidl = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    if ILRemoveLastID(cloned) != 0 {
        return S_OK;
    }
    ILFree(cloned);
    *parent_pidl = core::ptr::null_mut();
    E_INVALIDARG
}

pub unsafe fn CShellItem_get_parent_shellfolder_body(
    this: *mut CShellItem,
    ppsf: *mut *mut IShellFolder,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut parent_pidl: LPITEMIDLIST = core::ptr::null_mut();

    hr = CShellItem_get_parent_pidl_body(this, &mut parent_pidl);
    if hr >= 0 {
        let mut desktop: *mut IShellFolder = core::ptr::null_mut();
        let _desktop_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(desktop));
        hr = SHGetDesktopFolder(&mut desktop as *mut *mut IShellFolder);
        if hr >= 0 {
            let riid = core::ptr::addr_of!(IID_IShellFolder);
            let ppv = ppsf.cast();
            hr = ((*(*desktop).lpVtbl).BindToObject)(
                desktop,
                parent_pidl,
                core::ptr::null_mut(),
                riid,
                ppv,
            );
        }
        ILFree(parent_pidl);
        if !desktop.is_null() {
            ((*(*desktop).lpVtbl).Release)(desktop);
            desktop = core::ptr::null_mut();
        }
    }

    hr
}

pub unsafe fn CShellItem_get_shellfolder_body(
    this: *mut CShellItem,
    pbc: *mut IBindCtx,
    riid: REFIID,
    ppvOut: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut psfDesktop: *mut IShellFolder = core::ptr::null_mut();
    let _psfDesktop_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psfDesktop));

    let ret = SHGetDesktopFolder((&mut psfDesktop) as *mut *mut IShellFolder);
    if ((ret) < 0) {
        return ret;
    }

    if _ILIsDesktop((*this).m_pidl) != 0 {
        if !psfDesktop.is_null() {
            ((*(*psfDesktop).lpVtbl).AddRef)(psfDesktop);
        }
        psf = psfDesktop;
    } else {
        let ret = ((*(*psfDesktop).lpVtbl).BindToObject)(
            psfDesktop,
            (*this).m_pidl,
            pbc,
            core::ptr::addr_of!(IID_IShellFolder),
            core::ptr::addr_of_mut!(psf).cast(),
        );
        if ((ret) < 0) {
            if !psfDesktop.is_null() {
                ((*(*psfDesktop).lpVtbl).Release)(psfDesktop);
                psfDesktop = core::ptr::null_mut();
            }
            return ret;
        }
    }

    let result = ((*(*psf).lpVtbl).QueryInterface)(psf, riid, ppvOut);

    if !psf.is_null() {
        ((*(*psf).lpVtbl).Release)(psf);
        psf = core::ptr::null_mut();
    }
    if !psfDesktop.is_null() {
        ((*(*psfDesktop).lpVtbl).Release)(psfDesktop);
        psfDesktop = core::ptr::null_mut();
    }

    result
}

pub unsafe fn CShellItem_get_property_from_folder_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pvar: *mut VARIANT,
) -> HRESULT {
    let mut psf: *mut IShellFolder2 = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidl: LPCITEMIDLIST = core::ptr::null();
    let hr = SHBindToParent(
        (*this).m_pidl,
        core::ptr::addr_of!(IID_IShellFolder2),
        core::ptr::addr_of_mut!(psf).cast(),
        &mut pidl,
    );
    if hr >= 0 {
        // PROPERTYKEY and SHCOLUMNID are the same { GUID fmtid; DWORD pid; } layout; the C
        // passes `(const SHCOLUMNID*)&key`.
        return ((*(*psf).lpVtbl).GetDetailsEx)(psf, pidl, key as *const SHCOLUMNID, pvar);
    }
    hr
}

pub unsafe fn CShellItem_BindToHandler_body(
    this: *mut CShellItem,
    pbc: *mut IBindCtx,
    rbhid: REFGUID,
    riid: REFIID,
    ppvOut: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppvOut = core::ptr::null_mut();

    if cpp_com_iid_equal(rbhid, core::ptr::addr_of!(BHID_SFObject)) {
        return CShellItem_get_shellfolder_body(this, pbc, riid, ppvOut);
    } else if cpp_com_iid_equal(rbhid, core::ptr::addr_of!(BHID_SFUIObject)) {
        let mut psf_parent: *mut IShellFolder = core::ptr::null_mut();
        let _psf_parent_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf_parent));
        let ret: HRESULT;
        if _ILIsDesktop((*this).m_pidl) != 0 {
            ret = SHGetDesktopFolder(&mut psf_parent as *mut *mut IShellFolder);
        } else {
            ret = CShellItem_get_parent_shellfolder_body(
                this,
                &mut psf_parent as *mut *mut IShellFolder,
            );
        }
        if ((ret) < 0) {
            return ret;
        }
        let pidl: LPCITEMIDLIST = ILFindLastID((*this).m_pidl);
        let hr = ((*(*psf_parent).lpVtbl).GetUIObjectOf)(
            psf_parent,
            core::ptr::null_mut(),
            1,
            &pidl as *const LPCITEMIDLIST,
            riid,
            core::ptr::null_mut::<core::ffi::c_uint>(),
            ppvOut,
        );
        ((*(*psf_parent).lpVtbl).Release)(psf_parent);
        psf_parent = core::ptr::null_mut();
        return hr;
    } else if cpp_com_iid_equal(rbhid, core::ptr::addr_of!(BHID_DataObject)) {
        return CShellItem_BindToHandler_body(
            this,
            pbc,
            &BHID_SFUIObject as *const GUID,
            &IID_IDataObject as *const GUID,
            ppvOut,
        );
    } else if cpp_com_iid_equal(rbhid, core::ptr::addr_of!(BHID_SFViewObject)) {
        let mut psf: *mut IShellFolder = core::ptr::null_mut();
        let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
        let ret: HRESULT;
        ret = CShellItem_get_shellfolder_body(
            this,
            core::ptr::null_mut::<IBindCtx>(),
            core::ptr::addr_of!(IID_IShellFolder),
            core::ptr::addr_of_mut!(psf).cast(),
        );
        if ((ret) < 0) {
            return ret;
        }
        let hr = ((*(*psf).lpVtbl).CreateViewObject)(psf, core::ptr::null_mut(), riid, ppvOut);
        ((*(*psf).lpVtbl).Release)(psf);
        psf = core::ptr::null_mut();
        return hr;
    }

    return MK_E_NOOBJECT;
}

pub unsafe fn CShellItem_GetParent_body(
    this: *mut CShellItem,
    ppsi: *mut *mut IShellItem,
) -> HRESULT {
    let mut parent_pidl: LPITEMIDLIST = core::ptr::null_mut();
    let mut hr = CShellItem_get_parent_pidl_body(this, &mut parent_pidl);
    if hr >= 0 {
        hr = SHCreateShellItem(core::ptr::null(), core::ptr::null_mut(), parent_pidl, ppsi);
        ILFree(parent_pidl);
    }
    hr
}

pub unsafe fn CShellItem_GetDisplayName_body(
    this: *mut CShellItem,
    sigdnName: SIGDN,
    ppszName: *mut LPWSTR,
) -> HRESULT {
    SHGetNameFromIDList((*this).m_pidl, sigdnName, ppszName)
}

pub unsafe fn CShellItem_GetAttributes_body(
    this: *mut CShellItem,
    sfgaoMask: SFGAOF,
    psfgaoAttribs: *mut SFGAOF,
) -> HRESULT {
    let mut parent_folder: *mut IShellFolder = core::ptr::null_mut();
    let _parent_folder_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(parent_folder));
    let child_pidl: LPCITEMIDLIST;
    let mut hr: HRESULT;

    if _ILIsDesktop((*this).m_pidl) != 0 {
        hr = SHGetDesktopFolder(&mut parent_folder as *mut *mut IShellFolder);
    } else {
        hr = CShellItem_get_parent_shellfolder_body(
            this,
            &mut parent_folder as *mut *mut IShellFolder,
        );
    }
    if ((hr) < 0) {
        if !parent_folder.is_null() {
            ((*(*parent_folder).lpVtbl).Release)(parent_folder);
            parent_folder = core::ptr::null_mut();
        }
        return hr;
    }

    child_pidl = ILFindLastID((*this).m_pidl);
    *psfgaoAttribs = sfgaoMask;
    hr = ((*(*parent_folder).lpVtbl).GetAttributesOf)(parent_folder, 1, &child_pidl, psfgaoAttribs);
    *psfgaoAttribs &= sfgaoMask;

    if ((hr) < 0) {
        if !parent_folder.is_null() {
            ((*(*parent_folder).lpVtbl).Release)(parent_folder);
            parent_folder = core::ptr::null_mut();
        }
        return hr;
    }

    let result = if sfgaoMask == *psfgaoAttribs {
        S_OK
    } else {
        S_FALSE
    };
    if !parent_folder.is_null() {
        ((*(*parent_folder).lpVtbl).Release)(parent_folder);
        parent_folder = core::ptr::null_mut();
    }
    result
}

pub unsafe fn CShellItem_Compare_body(
    this: *mut CShellItem,
    oth: *mut IShellItem,
    hint: SICHINTF,
    piOrder: *mut i32,
) -> HRESULT {
    if piOrder.is_null() || oth.is_null() {
        return E_POINTER;
    }
    let mut hr: HRESULT;
    let mut pIDList: *mut IPersistIDList = core::ptr::null_mut();
    let _pIDList_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pIDList));
    hr = ((*(*oth).lpVtbl).QueryInterface)(
        oth,
        core::ptr::addr_of!(IID_IPersistIDList),
        core::ptr::addr_of_mut!(pIDList).cast(),
    );
    if hr >= 0 {
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        hr = ((*(*pIDList).lpVtbl).GetIDList)(pIDList, &mut pidl as *mut LPITEMIDLIST);
        if hr >= 0 {
            let mut psfDesktop: *mut IShellFolder = core::ptr::null_mut();
            let _psfDesktop_cpp_com_guard =
                CppComPtrGuard::new(core::ptr::addr_of_mut!(psfDesktop));
            hr = SHGetDesktopFolder(&mut psfDesktop as *mut *mut IShellFolder);
            if hr >= 0 {
                hr = ((*(*psfDesktop).lpVtbl).CompareIDs)(
                    psfDesktop,
                    hint as LPARAM,
                    (*this).m_pidl,
                    pidl,
                );
                *piOrder = (((hr) as u32) & 0xffff) as i16 as i32;
            }
            if !psfDesktop.is_null() {
                ((*(*psfDesktop).lpVtbl).Release)(psfDesktop);
                psfDesktop = core::ptr::null_mut();
            }
        }
        ILFree(pidl);
    }
    if hr < 0 {
        if !pIDList.is_null() {
            ((*(*pIDList).lpVtbl).Release)(pIDList);
            pIDList = core::ptr::null_mut();
        }
        return hr;
    }
    let order = *piOrder;
    if !pIDList.is_null() {
        ((*(*pIDList).lpVtbl).Release)(pIDList);
        pIDList = core::ptr::null_mut();
    }
    if order != 0 {
        return S_FALSE;
    } else {
        return S_OK;
    }
}

// ── IShellItem2 (upstream 52eaf78aa02) ───────────────────────────────────────────────────
//
// The two prop.cpp helpers this needs (SHELL_VariantToPropVariant / SHELL_PropVariantChangeType,
// prop.h:55-58, added by the same commit) have no Rust home: prop.cpp's earlier helpers were
// translated module-locally into their one caller (shell_dispatch.rs's VariantToIdlist), and
// CShellItem is the only caller of these two, so they live here, 1:1 with prop.cpp.

// wtypes.idl:729-771 (VARENUM) and :699 (VARIANT_FALSE).
const VT_EMPTY: VARTYPE = 0;
const VT_I4: VARTYPE = 3;
const VT_DATE: VARTYPE = 7;
const VT_BSTR: VARTYPE = 8;
const VT_BOOL: VARTYPE = 11;
const VT_DECIMAL: VARTYPE = 14;
const VT_UI4: VARTYPE = 19;
const VT_UI8: VARTYPE = 21;
const VT_PTR: VARTYPE = 26;
const VT_LPWSTR: VARTYPE = 31;
const VT_FILETIME: VARTYPE = 64;
const VT_CLSID: VARTYPE = 72;
const VARIANT_FALSE: i16 = 0;
// winerror.h:29, :1027.
const FACILITY_WIN32: HRESULT = 7;
const ERROR_NOT_FOUND: LONG = 1168;
// limits.h
const INT_MAX: ULONG = 0x7fff_ffff;

/// `HRESULT_FACILITY(hr)` (winerror.h:191).
#[inline]
fn HRESULT_FACILITY(hr: HRESULT) -> HRESULT {
    (hr >> 16) & 0x1FFF
}

extern "system" {
    // oleauto.h:287
    fn VariantCopy(pvargDest: *mut VARIANT, pvargSrc: *const VARIANT) -> HRESULT;
    // oleauto.h:787
    fn VariantTimeToSystemTime(vtime: f64, lpSystemTime: *mut SYSTEMTIME) -> INT;
    // timezoneapi.h:139. FILETIME here is com-sys's: the one PROPVARIANT::filetime holds.
    fn SystemTimeToFileTime(
        lpSystemTime: *const SYSTEMTIME,
        lpFileTime: *mut com_sys::FILETIME,
    ) -> BOOL;
    // propidl.idl:444
    fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT;
}

extern "C" {
    // guiddef.h: the all-zero GUID, from sdk/lib/uuid (same declaration as CExtractIcon.rs).
    static GUID_NULL: GUID;
}

/// propsys `VariantToPropVariant` (propvarutil.h:121).
type VariantToPropVariantFn =
    unsafe extern "system" fn(pVar: *const VARIANT, pPropVar: *mut PROPVARIANT) -> HRESULT;
/// propsys `PropVariantChangeType` (propvarutil.h:84); `propvarSrc` is a `REFPROPVARIANT`
/// (a C++ reference: a pointer at the ABI) and `flags` a PROPVAR_CHANGE_FLAGS enum.
type PropVariantChangeTypeFn = unsafe extern "system" fn(
    ppvDest: *mut PROPVARIANT,
    pvSrc: *const PROPVARIANT,
    flags: i32,
    vt: VARTYPE,
) -> HRESULT;

// prop.cpp caches each export in a function-local `static FARPROC func`, falling back to its
// own implementation when propsys lacks it. Cached here as an address: 0 = not looked up yet,
// 1 = looked up and absent (use the fallback), anything else = the propsys export.
static PROPSYS_VARIANT_TO_PROPVARIANT: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);
static PROPSYS_PROPVARIANT_CHANGE_TYPE: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);

// L"PROPSYS"
const W_PROPSYS: [WCHAR; 8] = [
    b'P' as WCHAR, b'R' as WCHAR, b'O' as WCHAR, b'P' as WCHAR,
    b'S' as WCHAR, b'Y' as WCHAR, b'S' as WCHAR, 0,
];

/// Resolve (once) `name` from propsys; returns the export's address, or 0 if absent.
unsafe fn propsys_export(cache: &core::sync::atomic::AtomicUsize, name: &[u8]) -> usize {
    let mut addr = cache.load(core::sync::atomic::Ordering::Relaxed);
    if addr == 0 {
        addr = 1;
        let hPropSys = LoadLibraryW(W_PROPSYS.as_ptr());
        if !hPropSys.is_null() {
            if let Some(func) = GetProcAddress(hPropSys, name.as_ptr() as LPCSTR) {
                addr = func as usize;
            }
        }
        cache.store(addr, core::sync::atomic::Ordering::Relaxed);
    }
    if addr == 1 { 0 } else { addr }
}

/// prop.cpp `VariantTimeToFileTime` (prop.h:44).
unsafe fn VariantTimeToFileTime(vtime: f64, pft: *mut com_sys::FILETIME) -> bool {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    VariantTimeToSystemTime(vtime, &mut st) != 0 && SystemTimeToFileTime(&st, pft) != 0
}

/// prop.cpp `SHELL_VariantCopy`.
unsafe fn SHELL_VariantCopy(pvd: *mut VARIANT, pvs: *const VARIANT) -> HRESULT {
    // VariantCopy does not copy VT_DATE?
    let vt = (*pvs).n1.n2.vt;
    if vt <= VT_DATE || (VT_DECIMAL <= vt && vt <= VT_PTR) {
        core::ptr::copy_nonoverlapping(pvs, pvd, 1);
        return S_OK;
    }
    VariantCopy(pvd, pvs)
}

/// prop.cpp `FallbackVariantToPropVariant`.
unsafe extern "system" fn FallbackVariantToPropVariant(
    pVar: *const VARIANT,
    pPropVar: *mut PROPVARIANT,
) -> HRESULT {
    if pVar.is_null() || pPropVar.is_null() {
        return E_INVALIDARG;
    }
    SHELL_VariantCopy(pPropVar as *mut VARIANT, pVar)
}

/// prop.cpp `SHELL_VariantToPropVariant` (prop.h:56).
unsafe fn SHELL_VariantToPropVariant(pVar: *const VARIANT, pPropVar: *mut PROPVARIANT) -> HRESULT {
    let addr = propsys_export(&PROPSYS_VARIANT_TO_PROPVARIANT, b"VariantToPropVariant\0");
    let func: VariantToPropVariantFn = if addr == 0 {
        FallbackVariantToPropVariant
    } else {
        core::mem::transmute::<usize, VariantToPropVariantFn>(addr)
    };
    let hr = func(pVar, pPropVar);
    if hr < 0 && func as usize != FallbackVariantToPropVariant as usize {
        // propsys refuses VT_DATE; the fallback copies it.
        if (*pVar).n1.n2.vt == VT_DATE {
            return FallbackVariantToPropVariant(pVar, pPropVar);
        }
    }
    hr
}

/// prop.cpp `FallbackPropVariantChangeType`.
unsafe extern "system" fn FallbackPropVariantChangeType(
    ppvDest: *mut PROPVARIANT,
    pvSrc: *const PROPVARIANT,
    _reserved: i32,
    mut vt: VARTYPE,
) -> HRESULT {
    // MSDN: The source and destination PROPVARIANT structures must be separate structures.
    if ppvDest.is_null() || ppvDest as usize == pvSrc as usize {
        return E_INVALIDARG;
    }

    let finalvt = vt;
    match vt {
        VT_LPWSTR => vt = VT_BSTR,
        VT_FILETIME => vt = VT_DATE,
        _ => {}
    }

    // The C leaves `v` uninitialised, but both VariantCopy and VariantChangeType clear their
    // destination before writing it; start it VT_EMPTY so that clear is a no-op, not a free
    // of stack garbage.
    let mut v: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;
    if (*pvSrc).vt == vt {
        hr = SHELL_VariantCopy(&mut v, pvSrc as *const VARIANT);
    } else {
        hr = VariantChangeType(&mut v, pvSrc as *const VARIANT, 0, vt);
    }

    if hr < 0 {
        let src_vt = (*pvSrc).vt;
        let src_ul = (*pvSrc).__bindgen_anon_1.ulVal;
        if src_vt == VT_UI4 && finalvt == VT_UI8 {
            (*ppvDest).vt = finalvt;
            (*ppvDest).__bindgen_anon_1.uhVal.QuadPart = src_ul as ULONGLONG;
            return S_OK;
        }

        // `goto copy` in the C: VT_UI4 -> VT_I4 when it fits, and VT_UI4 -> VT_UI4.
        if src_vt == VT_UI4
            && ((finalvt == VT_I4 && src_ul as ULONG <= INT_MAX) || finalvt == VT_UI4)
        {
            core::ptr::copy_nonoverlapping(pvSrc, ppvDest, 1);
            (*ppvDest).vt = finalvt;
            return S_OK;
        }
        return hr;
    }

    match finalvt {
        VT_LPWSTR => {
            hr = SHStrDupW(v.n1.n2.n3.bstrVal, &mut (*ppvDest).__bindgen_anon_1.pwszVal);
            if hr >= 0 {
                (*ppvDest).vt = finalvt;
            }
            VariantClear(&mut v);
            return hr;
        }
        VT_FILETIME => {
            if VariantTimeToFileTime(
                v.n1.n2.n3.date,
                core::ptr::addr_of_mut!((*ppvDest).__bindgen_anon_1.filetime),
            ) {
                (*ppvDest).vt = finalvt;
                VariantClear(&mut v);
                return S_OK;
            }
        }
        _ => {}
    }

    hr = SHELL_VariantToPropVariant(&v, ppvDest);
    VariantClear(&mut v);
    hr
}

/// prop.cpp `SHELL_PropVariantChangeType` (prop.h:58).
unsafe fn SHELL_PropVariantChangeType(
    ppvDest: *mut PROPVARIANT,
    pvSrc: *const PROPVARIANT,
    vt: VARTYPE,
) -> HRESULT {
    let addr = propsys_export(&PROPSYS_PROPVARIANT_CHANGE_TYPE, b"PropVariantChangeType\0");
    let func: PropVariantChangeTypeFn = if addr == 0 {
        FallbackPropVariantChangeType
    } else {
        core::mem::transmute::<usize, PropVariantChangeTypeFn>(addr)
    };
    let hr = func(ppvDest, pvSrc, 0, vt);
    if hr < 0 && func as usize != FallbackPropVariantChangeType as usize {
        if vt == VT_FILETIME {
            return FallbackPropVariantChangeType(ppvDest, pvSrc, 0, vt);
        }
    }
    hr
}

pub unsafe fn CShellItem_GetPropertyStore_body(
    this: *mut CShellItem,
    flags: GETPROPERTYSTOREFLAGS,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    // UNIMPLEMENTED;
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

pub unsafe fn CShellItem_GetPropertyStoreWithCreateObject_body(
    this: *mut CShellItem,
    flags: GETPROPERTYSTOREFLAGS,
    punkCreateObject: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    if punkCreateObject.is_null() {
        return E_INVALIDARG;
    }
    // UNIMPLEMENTED;
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

pub unsafe fn CShellItem_GetPropertyStoreForKeys_body(
    this: *mut CShellItem,
    rgKeys: *const PROPERTYKEY,
    cKeys: UINT,
    flags: GETPROPERTYSTOREFLAGS,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    // UNIMPLEMENTED;
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

pub unsafe fn CShellItem_GetPropertyDescriptionList_body(
    this: *mut CShellItem,
    keyType: REFPROPERTYKEY,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    // UNIMPLEMENTED; // TODO: propsys::PSCreatePropertyDescriptionList? IShellItemArray::GetPropertyDescriptionList?
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

pub unsafe fn CShellItem_Update_body(this: *mut CShellItem, pbc: *mut IBindCtx) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

pub unsafe fn CShellItem_GetProperty_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    ppropvar: *mut PROPVARIANT,
) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let hr = CShellItem_get_property_from_folder_body(this, key, &mut v); // TODO: BHID_PropertyStore?
    if hr < 0 {
        if HRESULT_FACILITY(hr) == FACILITY_WIN32 && hr != E_INVALIDARG {
            return hr;
        }
        return HRESULT_FROM_WIN32(ERROR_NOT_FOUND);
    }
    let hr = SHELL_VariantToPropVariant(&v, ppropvar);
    // The C never clears `v`, leaking whatever GetDetailsEx allocated into it (a BSTR for
    // every string column). Both conversion paths DEEP-copy owned payloads (VariantCopy /
    // propsys VariantToPropVariant) and shallow-copy only scalars, so `v` is still ours.
    VariantClear(&mut v);
    hr
}

pub unsafe fn CShellItem_get_converted_property_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    ppropvar: *mut PROPVARIANT,
    vt: VARTYPE,
) -> HRESULT {
    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let mut hr = CShellItem_GetProperty_body(this, key, &mut pv);
    if hr < 0 {
        return hr;
    }
    hr = SHELL_PropVariantChangeType(ppropvar, &pv, vt);
    PropVariantClear(&mut pv);
    hr
}

pub unsafe fn CShellItem_GetCLSID_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pclsid: *mut CLSID,
) -> HRESULT {
    if pclsid.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_CLSID);
    if hr >= 0 {
        // `puuid` is com-sys's CLSID, `*pclsid` the island's: same 16 bytes.
        core::ptr::copy_nonoverlapping(pv.__bindgen_anon_1.puuid as *const CLSID, pclsid, 1);
    } else {
        *pclsid = GUID_NULL;
    }
    PropVariantClear(&mut pv);
    hr
}

pub unsafe fn CShellItem_GetFileTime_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pft: *mut FILETIME,
) -> HRESULT {
    if pft.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_FILETIME);
    if hr >= 0 {
        // `filetime` is com-sys's FILETIME, `*pft` the island's: same two DWORDs.
        core::ptr::copy_nonoverlapping(
            core::ptr::addr_of!(pv.__bindgen_anon_1.filetime) as *const FILETIME,
            pft,
            1,
        );
    } else {
        core::ptr::write_bytes(pft, 0, 1); // const FILETIME failval = {};
    }
    hr
}

pub unsafe fn CShellItem_GetString_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    ppsz: *mut LPWSTR,
) -> HRESULT {
    if ppsz.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_LPWSTR);
    // Transferring ownership, don't call PropVariantClear
    *ppsz = if hr >= 0 { pv.__bindgen_anon_1.pwszVal } else { core::ptr::null_mut() };
    hr
}

pub unsafe fn CShellItem_GetInt32_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pi: *mut i32,
) -> HRESULT {
    if pi.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_I4);
    *pi = if hr >= 0 { pv.__bindgen_anon_1.lVal } else { 0 };
    hr
}

pub unsafe fn CShellItem_GetUInt32_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pui: *mut ULONG,
) -> HRESULT {
    if pui.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_UI4);
    *pui = if hr >= 0 { pv.__bindgen_anon_1.ulVal as ULONG } else { 0 };
    hr
}

pub unsafe fn CShellItem_GetUInt64_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pull: *mut ULONGLONG,
) -> HRESULT {
    if pull.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_UI8);
    *pull = if hr >= 0 { pv.__bindgen_anon_1.uhVal.QuadPart } else { 0 };
    hr
}

pub unsafe fn CShellItem_GetBool_body(
    this: *mut CShellItem,
    key: REFPROPERTYKEY,
    pf: *mut BOOL,
) -> HRESULT {
    if pf.is_null() {
        return E_INVALIDARG;
    }

    let mut pv: PROPVARIANT = core::mem::zeroed();
    pv.vt = VT_EMPTY;
    let hr = CShellItem_get_converted_property_body(this, key, &mut pv, VT_BOOL);
    // V_BOOL((VARIANT*)&pv): boolVal sits at the same offset in both unions.
    *pf = (hr >= 0 && pv.__bindgen_anon_1.boolVal != VARIANT_FALSE) as BOOL;
    hr
}

pub unsafe fn CShellItem_GetClassID_body(this: *mut CShellItem, pClassID: *mut CLSID) -> HRESULT {
    *pClassID = CLSID_ShellItem;
    S_OK
}

pub unsafe fn CShellItem_SetIDList_body(
    this: *mut CShellItem,
    pidlx: PCIDLIST_ABSOLUTE,
) -> HRESULT {
    let new_pidl = ILClone(pidlx);
    if !new_pidl.is_null() {
        ILFree((*this).m_pidl);
        (*this).m_pidl = new_pidl;
        return S_OK;
    } else {
        return E_OUTOFMEMORY;
    }
}

pub unsafe fn CShellItem_GetIDList_body(
    this: *mut CShellItem,
    ppidl: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    let cloned_pidl = ILClone((*this).m_pidl);
    *ppidl = cloned_pidl as PIDLIST_ABSOLUTE;
    if !cloned_pidl.is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}

// Upstream-sync 2026-09: SHCreateItemFromIDList and SHGetItemFromObject are lost
// exports out of CShellItem.cpp (fully commented out; this Rust twin already covers
// CShellItem/CShellItemArray/SHCreateShellItem/SHCreateShellItemArrayFromDataObject but
// not these two). SHGetItemFromObject was the only one the scanner flagged;
// SHCreateItemFromIDList slipped past it (a separate scanner bug -- its spec line has a
// trailing `# Vista:330` comment that the entry regex doesn't tolerate, so it's never
// counted as an export at all -- flagged for the coordinator, not fixed here since it's
// outside the assigned 16). Implementing SHGetItemFromObject calls SHCreateItemFromIDList
// (comdlg32's itemdlg.c is a real caller of SHGetItemFromObject), so both are ported
// together here rather than leaving a dangling undefined-symbol dependency. Both are
// 1:1 with the C, built on SHCreateShellItem which already exists in this file.
#[no_mangle]
pub unsafe extern "system" fn SHCreateItemFromIDList(
    pidl: PCIDLIST_ABSOLUTE,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    if pidl.is_null() {
        return E_INVALIDARG;
    }

    let mut item: *mut IShellItem = core::ptr::null_mut();
    let hr = SHCreateShellItem(core::ptr::null(), core::ptr::null_mut(), pidl, &mut item);
    if hr < 0 {
        return hr;
    }

    let hr2 = ((*(*item).lpVtbl).QueryInterface)(item, riid, ppv);
    ((*(*item).lpVtbl).Release)(item);
    hr2
}

extern "system" {
    // wine/pidl.rs
    fn SHGetIDListFromObject(punk: *mut IUnknown, ppidl: *mut LPITEMIDLIST) -> HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetItemFromObject(
    punk: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let hr = SHGetIDListFromObject(punk, &mut pidl);
    let hr = if hr >= 0 {
        SHCreateItemFromIDList(pidl, riid, ppv)
    } else {
        hr
    };
    if !pidl.is_null() {
        ILFree(pidl);
    }
    hr
}

// Upstream-sync 2026-09 (round 2, after the scanner's tail-comment fix surfaced these):
// SHCreateItemFromParsingName / SHCreateItemFromRelativeName / SHCreateItemInKnownFolder /
// SHGetPropertyStoreFromParsingName. All four are 1:1 with CShellItem.cpp, built on the
// SHCreateItemFromIDList twin above.
struct PidlGuard {
    slot: *mut LPITEMIDLIST,
}
impl PidlGuard {
    const fn new(slot: *mut LPITEMIDLIST) -> Self {
        Self { slot }
    }
}
impl Drop for PidlGuard {
    fn drop(&mut self) {
        unsafe {
            let value = *self.slot;
            if !value.is_null() {
                ILFree(value);
                *self.slot = core::ptr::null_mut();
            }
        }
    }
}

extern "system" {
    // shlwapi/shell32 SDK import; already relied on by client/path.c-derived Rust and
    // the C original here (dll/win32/shell32/CShellItem.cpp:379).
    fn SHParseDisplayName(
        pszName: PCWSTR,
        pbc: *mut c_void,
        ppidl: *mut LPITEMIDLIST,
        sfgaoIn: DWORD,
        psfgaoOut: *mut DWORD,
    ) -> HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn SHCreateItemFromParsingName(
    pszPath: PCWSTR,
    pbc: *mut IBindCtx,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let _pidl_guard = PidlGuard::new(core::ptr::addr_of_mut!(pidl));

    let hr = SHParseDisplayName(
        pszPath,
        pbc.cast(),
        &mut pidl,
        0,
        core::ptr::null_mut(),
    );
    if hr >= 0 {
        SHCreateItemFromIDList(pidl, riid, ppv)
    } else {
        hr
    }
}

#[no_mangle]
pub unsafe extern "system" fn SHCreateItemFromRelativeName(
    parent: *mut IShellItem,
    pszName: PCWSTR,
    pbc: *mut IBindCtx,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    if pszName.is_null() {
        return E_INVALIDARG;
    }

    let mut pidl_folder: LPITEMIDLIST = core::ptr::null_mut();
    let _pidl_folder_guard = PidlGuard::new(core::ptr::addr_of_mut!(pidl_folder));
    let hr = SHGetIDListFromObject(parent as *mut IUnknown, &mut pidl_folder);
    if hr != S_OK {
        return hr;
    }

    let mut desktop: *mut IShellFolder = core::ptr::null_mut();
    let _desktop_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(desktop));
    let hr = SHGetDesktopFolder(&mut desktop);
    if hr < 0 {
        return hr;
    }

    let mut folder: *mut IShellFolder = core::ptr::null_mut();
    let _folder_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(folder));
    if _ILIsDesktop(pidl_folder) == 0 {
        let hr = ((*(*desktop).lpVtbl).BindToObject)(
            desktop,
            pidl_folder,
            core::ptr::null_mut(),
            core::ptr::addr_of!(IID_IShellFolder),
            core::ptr::addr_of_mut!(folder).cast(),
        );
        if hr < 0 {
            return hr;
        }
    }

    let psf_bind = if !folder.is_null() { folder } else { desktop };
    let mut pidl_child: LPITEMIDLIST = core::ptr::null_mut();
    let _pidl_child_guard = PidlGuard::new(core::ptr::addr_of_mut!(pidl_child));
    let hr = ((*(*psf_bind).lpVtbl).ParseDisplayName)(
        psf_bind,
        core::ptr::null_mut(),
        pbc,
        pszName as LPWSTR,
        core::ptr::null_mut(),
        &mut pidl_child,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    SHCreateItemFromIDList(pidl_child, riid, ppv)
}

// Upstream fe98aaf5443 (Wine-11.16 shellpath.c sync) imported SHGetKnownFolderIDList and
// dropped the `return E_NOTIMPL;` + `#if 0` around the real body, which is what this is now.
#[no_mangle]
pub unsafe extern "system" fn SHCreateItemInKnownFolder(
    kfid: REFGUID,
    dwFlags: DWORD,
    pszFileName: PCWSTR,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let _pidl_guard = PidlGuard::new(core::ptr::addr_of_mut!(pidl));
    let hr = SHGetKnownFolderIDList(kfid, dwFlags, core::ptr::null_mut(), &mut pidl);
    if hr != S_OK {
        return hr;
    }

    let mut parent: *mut IShellItem = core::ptr::null_mut();
    let _parent_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(parent));
    let hr = SHCreateItemFromIDList(
        pidl,
        core::ptr::addr_of!(IID_IShellItem),
        core::ptr::addr_of_mut!(parent).cast(),
    );
    if hr < 0 {
        return hr;
    }

    if !pszFileName.is_null() {
        SHCreateItemFromRelativeName(parent, pszFileName, core::ptr::null_mut(), riid, ppv)
    } else {
        ((*(*parent).lpVtbl).QueryInterface)(parent, riid, ppv)
    }
}

// IShellItem2 / IShellItem2Vtbl / IID_IShellItem2 are declared in full at the top of this
// file (CShellItem implements the interface since 52eaf78aa02); this caller reaches
// GetPropertyStore through them.

#[no_mangle]
pub unsafe extern "system" fn SHGetPropertyStoreFromParsingName(
    pszPath: PCWSTR,
    pbc: *mut IBindCtx,
    flags: crate::shellcom::GETPROPERTYSTOREFLAGS,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    let mut item: *mut IShellItem2 = core::ptr::null_mut();
    let _item_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(item));
    let hr = SHCreateItemFromParsingName(
        pszPath,
        pbc,
        core::ptr::addr_of!(IID_IShellItem2),
        core::ptr::addr_of_mut!(item).cast(),
    );
    if hr >= 0 {
        ((*(*item).lpVtbl).GetPropertyStore)(item, flags, riid, ppv)
    } else {
        hr
    }
}
