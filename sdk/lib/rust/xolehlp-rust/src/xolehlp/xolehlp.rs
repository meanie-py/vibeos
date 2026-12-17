// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_ITransactionImportWhereabouts: GUID = _GUID {
    Data1: 0x141fda4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x8fc0 as ::core::ffi::c_ushort,
    Data3: 0x11ce as ::core::ffi::c_ushort,
    Data4: [
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ITransactionImport: GUID = _GUID {
    Data1: 0xe1cf9b5a as ::core::ffi::c_uint,
    Data2: 0x8745 as ::core::ffi::c_ushort,
    Data3: 0x11ce as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IResourceManagerFactory: GUID = _GUID {
    Data1: 0x13741d20 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x87eb as ::core::ffi::c_ushort,
    Data3: 0x11ce as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IResourceManagerFactory2: GUID = _GUID {
    Data1: 0x6b369c21 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfbd2 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(xolehlp)
// COBJMACROS: no value, nothing to emit.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ResourceManager {
    pub IResourceManager_iface: IResourceManager,
    pub ref_: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TransactionOptions {
    pub ITransactionOptions_iface: ITransactionOptions,
    pub ref_: LONG,
    pub opts: XACTOPT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Transaction {
    pub ITransaction_iface: ITransaction,
    pub ref_: LONG,
    pub info: XACTTRANSINFO,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TransactionManager {
    pub ITransactionDispenser_iface: ITransactionDispenser,
    pub ref_: LONG,
    pub IResourceManagerFactory2_iface: IResourceManagerFactory2,
    pub ITransactionImportWhereabouts_iface: ITransactionImportWhereabouts,
    pub ITransactionImport_iface: ITransactionImport,
}
unsafe extern "C" fn impl_from_IResourceManager(iface: *mut IResourceManager) -> *mut ResourceManager {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(ResourceManager, IResourceManager_iface) as ULONG_PTR,
    ) as *mut ResourceManager;
}

unsafe extern "system" fn ResourceManager_QueryInterface(iface: *mut IResourceManager, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut ResourceManager = impl_from_IResourceManager(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IResourceManager, iid) != 0
    {
        *ppv = &raw mut (*This).IResourceManager_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ResourceManager_AddRef(mut iface: *mut IResourceManager) -> ULONG {
    let mut This: *mut ResourceManager = impl_from_IResourceManager(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn ResourceManager_Release(iface: *mut IResourceManager) -> ULONG {
    let This: *mut ResourceManager = impl_from_IResourceManager(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn ResourceManager_Enlist(
    iface: *mut IResourceManager,
    pTransaction: *mut ITransaction,
    pRes: *mut ITransactionResourceAsync,
    pUOW: *mut XACTUOW,
    pisoLevel: *mut LONG,
    ppEnlist: *mut *mut ITransactionEnlistmentAsync,
) -> HRESULT {
    FIXME!("(%p, %p, %p, %p, %p, %p): stub\n", iface, pTransaction,pRes,pUOW, pisoLevel,ppEnlist);
    E_NOTIMPL
}
unsafe extern "system" fn ResourceManager_Reenlist(
    iface: *mut IResourceManager,
    pPrepInfo: *mut byte,
    cbPrepInfo: ULONG,
    lTimeout: DWORD,
    pXactStat: *mut XACTSTAT,
) -> HRESULT {
    FIXME!("(%p, %p, %lu, %lu, %p): stub\n", iface, pPrepInfo, cbPrepInfo, lTimeout, pXactStat);
    E_NOTIMPL
}
unsafe extern "system" fn ResourceManager_ReenlistmentComplete(
    iface: *mut IResourceManager,
) -> HRESULT {
    FIXME!("(%p): stub\n", iface);
    S_OK
}
unsafe extern "system" fn ResourceManager_GetDistributedTransactionManager(
    iface: *mut IResourceManager,
    iid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("(%p, %s, %p): stub\n", iface, debugstr_guid(iid), ppvObject);
    E_NOTIMPL
}

unsafe extern "C" fn ResourceManager_Create(riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut ResourceManager = core::ptr::null_mut();
    let mut ret: HRESULT;

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    This = malloc(core::mem::size_of::<ResourceManager>() as usize) as *mut ResourceManager;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IResourceManager_iface.lpVtbl = core::ptr::addr_of!(ResourceManager_Vtbl);
    (*This).ref_ = 1;

    ret = IResourceManager_QueryInterface(core::ptr::addr_of_mut!((*This).IResourceManager_iface), riid, ppv);
    IResourceManager_Release(core::ptr::addr_of_mut!((*This).IResourceManager_iface));

    return ret;
}

unsafe extern "C" fn impl_from_ITransactionOptions(iface: *mut ITransactionOptions) -> *mut TransactionOptions {
    return (iface as *mut u8).sub(core::mem::offset_of!(TransactionOptions, ITransactionOptions_iface)) as *mut TransactionOptions;
}

unsafe extern "system" fn TransactionOptions_QueryInterface(iface: *mut ITransactionOptions, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionOptions = impl_from_ITransactionOptions(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_ITransactionOptions), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).ITransactionOptions_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn TransactionOptions_AddRef(iface: *mut ITransactionOptions) -> ULONG {
    let This: *mut TransactionOptions = impl_from_ITransactionOptions(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn TransactionOptions_Release(iface: *mut ITransactionOptions) -> ULONG {
    let This: *mut TransactionOptions = impl_from_ITransactionOptions(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn TransactionOptions_SetOptions(iface: *mut ITransactionOptions, pOptions: *mut XACTOPT) -> HRESULT {
    let This: *mut TransactionOptions = impl_from_ITransactionOptions(iface);

    if pOptions.is_null() { return E_INVALIDARG; }
    (*This).opts = *pOptions;
    return S_OK;
}

unsafe extern "system" fn TransactionOptions_GetOptions(
    iface: *mut ITransactionOptions,
    pOptions: *mut XACTOPT,
) -> HRESULT {
    let This: *mut TransactionOptions = impl_from_ITransactionOptions(iface);
    if pOptions.is_null() {
        return E_INVALIDARG;
    }
    *pOptions = (*This).opts;
    return S_OK;
}

unsafe extern "C" fn TransactionOptions_Create(ppv: *mut *mut ITransactionOptions) -> HRESULT {
    let mut This: *mut TransactionOptions = core::ptr::null_mut();
    if ppv.is_null() {
        return E_INVALIDARG;
    }
    This = malloc(core::mem::size_of::<TransactionOptions>() as size_t) as *mut TransactionOptions;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).ITransactionOptions_iface.lpVtbl = core::ptr::addr_of!(TransactionOptions_Vtbl);
    (*This).ref_ = 1;
    *ppv = core::ptr::addr_of_mut!((*This).ITransactionOptions_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_ITransaction(iface: *mut ITransaction) -> *mut Transaction {
    return CONTAINING_RECORD!(iface, Transaction, ITransaction_iface);
}

unsafe extern "system" fn Transaction_QueryInterface(iface: *mut ITransaction, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut Transaction = impl_from_ITransaction(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_ITransaction), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).ITransaction_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn Transaction_AddRef(iface: *mut ITransaction) -> ULONG {
    let This: *mut Transaction = impl_from_ITransaction(iface);
    let mut ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn Transaction_Release(iface: *mut ITransaction) -> ULONG {
    let This: *mut Transaction = impl_from_ITransaction(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn Transaction_Commit(
    iface: *mut ITransaction,
    fRetaining: BOOL,
    grfTC: DWORD,
    grfRM: DWORD,
) -> HRESULT {
    FIXME!("(%p, %d, %08lx, %08lx): stub\n", iface, fRetaining, grfTC, grfRM);
    E_NOTIMPL
}
unsafe extern "system" fn Transaction_Abort(
    iface: *mut ITransaction,
    pboidReason: *mut BOID,
    fRetaining: BOOL,
    fAsync: BOOL,
) -> HRESULT {
    FIXME!("(%p, %p, %d, %d): stub\n", iface, pboidReason, fRetaining, fAsync);
    E_NOTIMPL
}

unsafe extern "system" fn Transaction_GetTransactionInfo(
    iface: *mut ITransaction,
    pinfo: *mut XACTTRANSINFO,
) -> HRESULT {
    let mut This: *mut Transaction = impl_from_ITransaction(iface);
    TRACE!("(%p, %p)\n", iface, pinfo);
    if pinfo.is_null() {
        return E_INVALIDARG;
    }
    *pinfo = (*This).info;
    return S_OK;
}

unsafe extern "C" fn Transaction_Create(
    mut isoLevel: ISOLEVEL,
    mut isoFlags: ULONG,
    mut pOptions: *mut ITransactionOptions,
    mut ppv: *mut *mut ITransaction,
) -> HRESULT {
    let mut This: *mut Transaction = core::ptr::null_mut::<Transaction>();
    if ppv.is_null() {
        return E_INVALIDARG;
    }
    This = calloc(1, (core::mem::size_of::<Transaction>()) as _) as *mut Transaction;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).ITransaction_iface.lpVtbl = core::ptr::addr_of!(Transaction_Vtbl);
    (*This).ref_ = 1;
    (*This).info.isoLevel = isoLevel;
    (*This).info.isoFlags = isoFlags;
    *ppv = core::ptr::addr_of_mut!((*This).ITransaction_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_ITransactionDispenser(
    mut iface: *mut ITransactionDispenser,
) -> *mut TransactionManager {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(TransactionManager, ITransactionDispenser_iface)
            as usize,
    ) as *mut TransactionManager;
}

unsafe extern "system" fn TransactionDispenser_QueryInterface(iface: *mut ITransactionDispenser, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionManager = impl_from_ITransactionDispenser(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_ITransactionDispenser), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IResourceManagerFactory), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IResourceManagerFactory2), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IResourceManagerFactory2_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_ITransactionImportWhereabouts), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ITransactionImportWhereabouts_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_ITransactionImport), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ITransactionImport_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn TransactionDispenser_AddRef(iface: *mut ITransactionDispenser) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_ITransactionDispenser(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn TransactionDispenser_Release(iface: *mut ITransactionDispenser) -> ULONG {
    let This: *mut TransactionManager = impl_from_ITransactionDispenser(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn TransactionDispenser_GetOptionsObject(
    iface: *mut ITransactionDispenser,
    ppOptions: *mut *mut ITransactionOptions,
) -> HRESULT {
    if ppOptions.is_null() {
        return E_INVALIDARG;
    }
    return TransactionOptions_Create(ppOptions);
}

unsafe extern "system" fn TransactionDispenser_BeginTransaction(
    iface: *mut ITransactionDispenser,
    punkOuter: *mut IUnknown,
    isoLevel: ISOLEVEL,
    isoFlags: ULONG,
    pOptions: *mut ITransactionOptions,
    ppTransaction: *mut *mut ITransaction,
) -> HRESULT {
    if ppTransaction.is_null() {
        return E_INVALIDARG;
    }
    if !punkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    return Transaction_Create(isoLevel, isoFlags, pOptions, ppTransaction);
}

unsafe extern "C" fn impl_from_IResourceManagerFactory2(iface: *mut IResourceManagerFactory2) -> *mut TransactionManager {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(TransactionManager, IResourceManagerFactory2_iface)) as *mut TransactionManager;
}
unsafe extern "system" fn ResourceManagerFactory2_QueryInterface(iface: *mut IResourceManagerFactory2, iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionManager = impl_from_IResourceManagerFactory2(iface);
    return TransactionDispenser_QueryInterface(&raw mut (*This).ITransactionDispenser_iface, iid, ppv);
}
unsafe extern "system" fn ResourceManagerFactory2_AddRef(iface: *mut IResourceManagerFactory2) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_IResourceManagerFactory2(iface);
    return TransactionDispenser_AddRef(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}
unsafe extern "system" fn ResourceManagerFactory2_Release(iface: *mut IResourceManagerFactory2) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_IResourceManagerFactory2(iface);
    return TransactionDispenser_Release(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}
unsafe extern "system" fn ResourceManagerFactory2_Create(
    iface: *mut IResourceManagerFactory2,
    pguidRM: *mut GUID,
    pszRMName: *mut CHAR,
    pIResMgrSink: *mut IResourceManagerSink,
    ppResMgr: *mut *mut IResourceManager,
) -> HRESULT {
    WINE_FIXME!("(%p, %s, %s, %p, %p): semi-stub\n", iface, debugstr_guid(pguidRM), debugstr_a(pszRMName), pIResMgrSink, ppResMgr);
    return ResourceManager_Create(
        core::ptr::addr_of!(IID_IResourceManager),
        ppResMgr as *mut *mut ::core::ffi::c_void,
    );
}
unsafe extern "system" fn ResourceManagerFactory2_CreateEx(
    iface: *mut IResourceManagerFactory2,
    pguidRM: *mut GUID,
    pszRMName: *mut CHAR,
    pIResMgrSink: *mut IResourceManagerSink,
    riidRequested: *const IID,
    ppResMgr: *mut *mut core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("(%p, %s, %s, %p, %s, %p): semi-stub\n", iface, debugstr_guid(pguidRM), debugstr_a(pszRMName), pIResMgrSink, debugstr_guid(riidRequested as *const GUID), ppResMgr);
    return ResourceManager_Create(riidRequested, ppResMgr);
}

unsafe extern "C" fn impl_from_ITransactionImportWhereabouts(
    iface: *mut ITransactionImportWhereabouts,
) -> *mut TransactionManager {
    return CONTAINING_RECORD!(iface, TransactionManager, ITransactionImportWhereabouts_iface);
}
unsafe extern "system" fn TransactionImportWhereabouts_QueryInterface(iface: *mut ITransactionImportWhereabouts, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionManager = impl_from_ITransactionImportWhereabouts(iface);
    return TransactionDispenser_QueryInterface(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface), iid, ppv);
}
unsafe extern "system" fn TransactionImportWhereabouts_AddRef(iface: *mut ITransactionImportWhereabouts) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_ITransactionImportWhereabouts(iface);
    return TransactionDispenser_AddRef(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}

unsafe extern "system" fn TransactionImportWhereabouts_Release(iface: *mut ITransactionImportWhereabouts) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_ITransactionImportWhereabouts(iface);
    return TransactionDispenser_Release(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}

unsafe extern "system" fn TransactionImportWhereabouts_GetWhereaboutsSize(iface: *mut ITransactionImportWhereabouts, pcbWhereabouts: *mut ULONG) -> HRESULT {
    let _ = iface;
    if pcbWhereabouts.is_null() { return E_INVALIDARG; }
    *pcbWhereabouts = 1;
    return S_OK;
}

unsafe extern "system" fn TransactionImportWhereabouts_GetWhereabouts(
    iface: *mut ITransactionImportWhereabouts,
    cbWhereabouts: ULONG,
    rgbWhereabouts: *mut BYTE,
    pcbUsed: *mut ULONG,
) -> HRESULT {
    FIXME!(
        "(%p, %lu, %p, %p): stub returning fake value\n",
        iface,
        cbWhereabouts,
        rgbWhereabouts,
        pcbUsed
    );

    if rgbWhereabouts.is_null() || pcbUsed.is_null() {
        return E_INVALIDARG;
    }
    *rgbWhereabouts = 0 as BYTE;
    *pcbUsed = 1 as ULONG;
    return S_OK;
}

unsafe extern "C" fn impl_from_ITransactionImport(
    mut iface: *mut ITransactionImport,
) -> *mut TransactionManager {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(TransactionManager, ITransactionImport_iface),
    ) as *mut TransactionManager;
}

unsafe extern "system" fn TransactionImport_QueryInterface(iface: *mut ITransactionImport, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionManager = impl_from_ITransactionImport(iface);
    return TransactionDispenser_QueryInterface(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface), iid, ppv);
}
unsafe extern "system" fn TransactionImport_AddRef(iface: *mut ITransactionImport) -> ULONG {
    let mut This: *mut TransactionManager = impl_from_ITransactionImport(iface);
    return TransactionDispenser_AddRef(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}

unsafe extern "system" fn TransactionImport_Release(iface: *mut ITransactionImport) -> ULONG {
    let This: *mut TransactionManager = impl_from_ITransactionImport(iface);
    return TransactionDispenser_Release(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));
}
unsafe extern "system" fn TransactionImport_Import(
    mut iface: *mut ITransactionImport,
    mut cbTransactionCookie: ULONG,
    mut rgbTransactionCookie: *mut byte,
    mut piid: *mut IID,
    mut ppvTransaction: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("(%p, %lu, %p, %s, %p): stub\n", iface, cbTransactionCookie, rgbTransactionCookie, debugstr_guid(piid), ppvTransaction);
    if rgbTransactionCookie.is_null() || piid.is_null() || ppvTransaction.is_null() {
        return E_INVALIDARG;
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn TransactionManager_Create(riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TransactionManager;
    let mut ret: HRESULT;

    This = malloc(core::mem::size_of::<TransactionManager>()) as *mut TransactionManager;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).ITransactionDispenser_iface.lpVtbl = core::ptr::addr_of!(TransactionDispenser_Vtbl);
    (*This).IResourceManagerFactory2_iface.lpVtbl = core::ptr::addr_of!(ResourceManagerFactory2_Vtbl);
    (*This).ITransactionImportWhereabouts_iface.lpVtbl = core::ptr::addr_of!(TransactionImportWhereabouts_Vtbl);
    (*This).ITransactionImport_iface.lpVtbl = core::ptr::addr_of!(TransactionImport_Vtbl);
    (*This).ref_ = 1 as LONG;

    ret = ITransactionDispenser_QueryInterface(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface), riid, ppv);
    ITransactionDispenser_Release(core::ptr::addr_of_mut!((*This).ITransactionDispenser_iface));

    return ret;
}

unsafe extern "C" fn is_local_machineA(server: *const CHAR) -> BOOL {
    static mut dot: [CHAR; 2] = [b'.' as CHAR, 0];
    let mut buffer: [CHAR; (MAX_COMPUTERNAME_LENGTH + 1) as _] = [0; (MAX_COMPUTERNAME_LENGTH + 1) as _];
    let mut len: DWORD = ARRAY_SIZE!(buffer) as DWORD;

    if server.is_null() || strcmp(server, core::ptr::addr_of!(dot) as *const CHAR) == 0 {
        return (TRUE) as BOOL;
    }
    if GetComputerNameA(core::ptr::addr_of_mut!(buffer) as LPSTR, core::ptr::addr_of_mut!(len)) != 0
        && lstrcmpiA(server as LPCSTR, core::ptr::addr_of_mut!(buffer) as *mut CHAR as LPCSTR) == 0
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_local_machineW(server: *const WCHAR) -> BOOL {
    let mut buffer: [WCHAR; (MAX_COMPUTERNAME_LENGTH + 1) as _] = [0; (MAX_COMPUTERNAME_LENGTH + 1) as _];
    let mut len: DWORD = ARRAY_SIZE!(buffer);

    if server.is_null() || wcscmp(server, RUSTCONV_WSTR_C245AFF91259.as_ptr()) == 0 {
        return (TRUE) as BOOL;
    }
    if GetComputerNameW(buffer.as_mut_ptr(), core::ptr::addr_of_mut!(len)) != 0 && wcsicmp(server, buffer.as_mut_ptr()) == 0 {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn DtcGetTransactionManager(host: *mut core::ffi::c_char, tm_name: *mut core::ffi::c_char, riid: *const IID, dwReserved1: DWORD, wcbReserved2: WORD, pvReserved2: *mut core::ffi::c_void, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if is_local_machineA(host) == 0 {
        return E_NOTIMPL;
    }
    return TransactionManager_Create(riid, ppv);
}

#[no_mangle]
pub unsafe extern "C" fn DtcGetTransactionManagerExA(
    mut host: *mut CHAR,
    mut tm_name: *mut CHAR,
    mut riid: *const IID,
    mut options: DWORD,
    mut config: *mut ::core::ffi::c_void,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("(%s, %s, %s, %ld, %p, %p)\n", debugstr_a(host), debugstr_a(tm_name), debugstr_guid(riid as *const _GUID), options, config, ppv);
    if is_local_machineA(host) == 0 {
        WINE_FIXME!("remote computer not supported\n");
        return E_NOTIMPL;
    }
    return TransactionManager_Create(riid, ppv);
}

#[no_mangle]
pub unsafe extern "C" fn DtcGetTransactionManagerExW(
    mut host: *mut WCHAR,
    mut tm_name: *mut WCHAR,
    riid: *const IID,
    mut options: DWORD,
    mut config: *mut core::ffi::c_void,
    mut ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("(%s, %s, %s, %ld, %p, %p)\n", debugstr_w(host), debugstr_w(tm_name), debugstr_guid(riid as *const _GUID), options, config, ppv);
    if is_local_machineW(host) == 0 {
        WINE_FIXME!("remote computer not supported\n");
        return E_NOTIMPL;
    }
    return TransactionManager_Create(riid, ppv);
}

// COM vtable tables — generated from xolehlp.c by vtbl_gen.py
/// xolehlp.c:116 `static const IResourceManagerVtbl ResourceManager_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ResourceManager_Vtbl: IResourceManagerVtbl = IResourceManagerVtbl {
    QueryInterface: Some(ResourceManager_QueryInterface),
    AddRef: Some(ResourceManager_AddRef),
    Release: Some(ResourceManager_Release),
    Enlist: Some(ResourceManager_Enlist),
    Reenlist: Some(ResourceManager_Reenlist),
    ReenlistmentComplete: Some(ResourceManager_ReenlistmentComplete),
    GetDistributedTransactionManager: Some(ResourceManager_GetDistributedTransactionManager),
};

/// xolehlp.c:229 `static const ITransactionOptionsVtbl TransactionOptions_Vtbl`  (slot order: rust:types_amd64.rs)
pub static TransactionOptions_Vtbl: ITransactionOptionsVtbl = ITransactionOptionsVtbl {
    QueryInterface: Some(TransactionOptions_QueryInterface),
    AddRef: Some(TransactionOptions_AddRef),
    Release: Some(TransactionOptions_Release),
    SetOptions: Some(TransactionOptions_SetOptions),
    GetOptions: Some(TransactionOptions_GetOptions),
};

/// xolehlp.c:339 `static const ITransactionVtbl Transaction_Vtbl`  (slot order: rust:types_amd64.rs)
pub static Transaction_Vtbl: ITransactionVtbl = ITransactionVtbl {
    QueryInterface: Some(Transaction_QueryInterface),
    AddRef: Some(Transaction_AddRef),
    Release: Some(Transaction_Release),
    Commit: Some(Transaction_Commit),
    Abort: Some(Transaction_Abort),
    GetTransactionInfo: Some(Transaction_GetTransactionInfo),
};

/// xolehlp.c:469 `static const ITransactionDispenserVtbl TransactionDispenser_Vtbl`  (slot order: rust:types_amd64.rs)
pub static TransactionDispenser_Vtbl: ITransactionDispenserVtbl = ITransactionDispenserVtbl {
    QueryInterface: Some(TransactionDispenser_QueryInterface),
    AddRef: Some(TransactionDispenser_AddRef),
    Release: Some(TransactionDispenser_Release),
    GetOptionsObject: Some(TransactionDispenser_GetOptionsObject),
    BeginTransaction: Some(TransactionDispenser_BeginTransaction),
};

/// xolehlp.c:515 `static const IResourceManagerFactory2Vtbl ResourceManagerFactory2_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ResourceManagerFactory2_Vtbl: IResourceManagerFactory2Vtbl = IResourceManagerFactory2Vtbl {
    QueryInterface: Some(ResourceManagerFactory2_QueryInterface),
    AddRef: Some(ResourceManagerFactory2_AddRef),
    Release: Some(ResourceManagerFactory2_Release),
    Create: Some(ResourceManagerFactory2_Create),
    CreateEx: Some(ResourceManagerFactory2_CreateEx),
};

/// xolehlp.c:565 `static const ITransactionImportWhereaboutsVtbl TransactionImportWhereabouts_Vtbl`  (slot order: rust:types_amd64.rs)
pub static TransactionImportWhereabouts_Vtbl: ITransactionImportWhereaboutsVtbl = ITransactionImportWhereaboutsVtbl {
    QueryInterface: Some(TransactionImportWhereabouts_QueryInterface),
    AddRef: Some(TransactionImportWhereabouts_AddRef),
    Release: Some(TransactionImportWhereabouts_Release),
    GetWhereaboutsSize: Some(TransactionImportWhereabouts_GetWhereaboutsSize),
    GetWhereabouts: Some(TransactionImportWhereabouts_GetWhereabouts),
};

/// xolehlp.c:604 `static const ITransactionImportVtbl TransactionImport_Vtbl`  (slot order: rust:types_amd64.rs)
pub static TransactionImport_Vtbl: ITransactionImportVtbl = ITransactionImportVtbl {
    QueryInterface: Some(TransactionImport_QueryInterface),
    AddRef: Some(TransactionImport_AddRef),
    Release: Some(TransactionImport_Release),
    Import: Some(TransactionImport_Import),
};
