use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const CHARS_IN_GUID: usize = 39;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RegistryPropertyBag {
    pub IPropertyBag_iface: IPropertyBag,
    pub m_cRef: LONG,
    pub m_hInitPropertyBagKey: HKEY,
}
pub type PRegistryPropertyBag = *mut RegistryPropertyBag;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InstanceObjectFactory {
    pub IClassFactory_iface: IClassFactory,
    pub m_cRef: LONG,
    pub m_clsidInstance: CLSID,
    pub m_pPropertyBag: *mut IPropertyBag,
}
pub type PInstanceObjectFactory = *mut InstanceObjectFactory;

unsafe extern "C" fn impl_from_IPropertyBag(iface: *mut IPropertyBag) -> *mut RegistryPropertyBag {
    return CONTAINING_RECORD!(iface, RegistryPropertyBag, IPropertyBag_iface);
}

unsafe extern "system" fn RegistryPropertyBag_IPropertyBag_QueryInterface(
    iface: *mut IPropertyBag,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!(
        "(iface=%p, riid=%s, ppv=%p)\n",
        iface,
        debugstr_guid(riid),
        ppv
    );
    let This: *mut RegistryPropertyBag = impl_from_IPropertyBag(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, riid) != 0
        || IsEqualIID!(&raw const IID_IPropertyBag, riid) != 0
    {
        *ppv = &raw mut (*This).IPropertyBag_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn RegistryPropertyBag_IPropertyBag_AddRef(
    iface: *mut IPropertyBag,
) -> ULONG {
    TRACE!("(iface=%p)\n", iface);
    let This: *mut RegistryPropertyBag = impl_from_IPropertyBag(iface);
    let mut cRef: ULONG;

    cRef = InterlockedIncrement(core::ptr::addr_of_mut!((*This).m_cRef) as *mut LONG) as ULONG;

    if cRef == 1 {
        SHDOCVW_LockModule();
    }

    return cRef;
}

unsafe extern "system" fn RegistryPropertyBag_IPropertyBag_Release(
    iface: *mut IPropertyBag,
) -> ULONG {
    TRACE!("(iface=%p)\n", iface);
    let This: *mut RegistryPropertyBag = impl_from_IPropertyBag(iface);
    let mut cRef: ULONG;

    cRef = InterlockedDecrement(&raw mut (*This).m_cRef as *mut LONG) as ULONG;

    if cRef == 0 {
        TRACE!("Destroying This=%p)\n", This);
        RegCloseKey((*This).m_hInitPropertyBagKey);
        heap_free(This as *mut core::ffi::c_void);
        SHDOCVW_UnlockModule();
    }

    cRef
}
unsafe extern "system" fn RegistryPropertyBag_IPropertyBag_Read(
    iface: *mut IPropertyBag,
    pwszPropName: LPCOLESTR,
    pVar: *mut VARIANT,
    pErrorLog: *mut IErrorLog,
) -> HRESULT {
    let This: *mut RegistryPropertyBag = impl_from_IPropertyBag(iface);
    let mut pwszValue: *mut WCHAR;
    let mut dwType: DWORD = core::mem::zeroed();
    let mut cbData: DWORD = core::mem::zeroed();
    let mut res: LONG;
    let vtDst: VARTYPE = V_VT!(pVar);
    let mut hr: HRESULT = S_OK;

    TRACE!(
        "(iface=%p, pwszPropName=%s, pVar=%p, pErrorLog=%p)\n",
        iface,
        debugstr_w(pwszPropName),
        pVar,
        pErrorLog
    );
    res = RegQueryValueExW(
        (*This).m_hInitPropertyBagKey,
        pwszPropName,
        core::ptr::null_mut(),
        &mut dwType,
        core::ptr::null_mut(),
        &mut cbData,
    );
    if res != (ERROR_SUCCESS as LONG) {
        return E_INVALIDARG;
    }

    pwszValue = heap_alloc((cbData) as _) as *mut WCHAR;
    if pwszValue.is_null() {
        return E_OUTOFMEMORY;
    }

    res = RegQueryValueExW(
        (*This).m_hInitPropertyBagKey,
        pwszPropName,
        core::ptr::null_mut(),
        &mut dwType,
        pwszValue as LPBYTE,
        &mut cbData,
    );
    if res != (ERROR_SUCCESS as LONG) {
        heap_free(pwszValue as *mut core::ffi::c_void);
        return E_INVALIDARG;
    }

    (*pVar).n1.n2.vt = (VT_BSTR as u16);
    (*pVar).n1.n2.n3.bstrVal = SysAllocString(pwszValue);
    heap_free(pwszValue as *mut core::ffi::c_void);

    if vtDst != (VT_BSTR as VARTYPE) {
        hr = VariantChangeTypeEx(
            pVar as *mut VARIANTARG,
            pVar as *mut VARIANTARG,
            LOCALE_SYSTEM_DEFAULT,
            0,
            vtDst,
        );
        if hr < 0 {
            SysFreeString((*pVar).n1.n2.n3.bstrVal);
        }
    }

    return hr;
}
unsafe extern "system" fn RegistryPropertyBag_IPropertyBag_Write(
    iface: *mut IPropertyBag,
    pwszPropName: LPCOLESTR,
    pVar: *mut VARIANT,
) -> HRESULT {
    FIXME!(
        "(iface=%p, pwszPropName=%s, pVar=%p) stub\n",
        iface,
        debugstr_w(pwszPropName),
        pVar
    );
    E_NOTIMPL
}

unsafe extern "C" fn RegistryPropertyBag_Constructor(
    hInitPropertyBagKey: HKEY,
    riid: *const CLSID,
    ppvObject: *mut LPVOID,
) -> HRESULT {
    TRACE!(
        "(hInitPropertyBagKey=%p, riid=%s, ppvObject=%p)\n",
        hInitPropertyBagKey,
        debugstr_guid(riid),
        ppvObject
    );
    let mut hr: HRESULT = E_FAIL;
    let mut pRegistryPropertyBag: *mut RegistryPropertyBag;

    pRegistryPropertyBag =
        heap_alloc(core::mem::size_of::<RegistryPropertyBag>()) as *mut RegistryPropertyBag;
    if !pRegistryPropertyBag.is_null() {
        (*pRegistryPropertyBag).IPropertyBag_iface.lpVtbl =
            core::ptr::addr_of!(RegistryPropertyBag_IPropertyBagVtbl) as _;
        (*pRegistryPropertyBag).m_cRef = 0;
        (*pRegistryPropertyBag).m_hInitPropertyBagKey = hInitPropertyBagKey;

        /* The clasping AddRef/Release is for the case that QueryInterface fails, which will result
         * in a reference count of 0 in the Release call, which will result in object destruction.*/
        IPropertyBag_AddRef(core::ptr::addr_of_mut!(
            (*pRegistryPropertyBag).IPropertyBag_iface
        ));
        hr = IPropertyBag_QueryInterface(
            core::ptr::addr_of_mut!((*pRegistryPropertyBag).IPropertyBag_iface),
            riid,
            ppvObject,
        );
        IPropertyBag_Release(core::ptr::addr_of_mut!(
            (*pRegistryPropertyBag).IPropertyBag_iface
        ));
    }

    return hr;
}

unsafe extern "C" fn impl_from_IClassFactory(
    iface: *mut IClassFactory,
) -> *mut InstanceObjectFactory {
    return CONTAINING_RECORD!(iface, InstanceObjectFactory, IClassFactory_iface);
}
unsafe extern "system" fn InstanceObjectFactory_IClassFactory_QueryInterface(
    iface: *mut IClassFactory,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!(
        "iface=%p, riid=%s, ppv=%p)\n",
        iface,
        debugstr_guid(riid),
        ppv
    );
    let This: *mut InstanceObjectFactory = impl_from_IClassFactory(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, riid) != 0
        || IsEqualIID!(&raw const IID_IClassFactory, riid) != 0
    {
        *ppv = &raw mut (*This).IClassFactory_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn InstanceObjectFactory_IClassFactory_AddRef(
    iface: *mut IClassFactory,
) -> ULONG {
    TRACE!("(iface=%p)\n", iface);
    let This: *mut InstanceObjectFactory = impl_from_IClassFactory(iface);
    let mut cRef: ULONG;

    cRef = InterlockedIncrement(&raw mut (*This).m_cRef as *mut ::core::ffi::c_long) as ULONG;

    if cRef == 1 {
        IClassFactory_LockServer(iface, (TRUE) as BOOL);
    }

    return cRef;
}

unsafe extern "system" fn InstanceObjectFactory_IClassFactory_Release(
    iface: *mut IClassFactory,
) -> ULONG {
    TRACE!("(iface=%p)\n", iface);
    let mut This: *mut InstanceObjectFactory = impl_from_IClassFactory(iface);
    let mut cRef: ULONG;

    cRef = InterlockedDecrement(core::ptr::addr_of_mut!((*This).m_cRef) as *mut core::ffi::c_long)
        as ULONG;

    if cRef == 0 {
        IClassFactory_LockServer(iface, (FALSE) as BOOL);
        IPropertyBag_Release((*This).m_pPropertyBag);
        heap_free(This as *mut core::ffi::c_void);
    }

    cRef
}

unsafe extern "system" fn InstanceObjectFactory_IClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: *mut IUnknown,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    TRACE!(
        "(pUnkOuter=%p, riid=%s, ppvObj=%p)\n",
        pUnkOuter,
        debugstr_guid(riid),
        ppvObj
    );
    let This: *mut InstanceObjectFactory = impl_from_IClassFactory(iface);
    let mut pPersistPropertyBag: *mut IPersistPropertyBag = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CoCreateInstance(
        &raw mut (*This).m_clsidInstance,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &raw const IID_IPersistPropertyBag,
        &raw mut pPersistPropertyBag as *mut LPVOID,
    );
    if hr < 0 {
        TRACE!(
            "Failed to create instance of %s. hr = %08x\n",
            debugstr_guid(&raw const (*This).m_clsidInstance),
            hr
        );
        return hr;
    }

    hr = IPersistPropertyBag_Load(
        pPersistPropertyBag,
        (*This).m_pPropertyBag,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        TRACE!(
            "Failed to initialize object from PropertyBag: hr = %08x\n",
            hr
        );
        IPersistPropertyBag_Release(pPersistPropertyBag);
        return hr;
    }

    hr = IPersistPropertyBag_QueryInterface(pPersistPropertyBag, riid, ppvObj);
    IPersistPropertyBag_Release(pPersistPropertyBag);

    return hr;
}

unsafe extern "system" fn InstanceObjectFactory_IClassFactory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    TRACE!("(iface=%p, fLock=%d) stub\n", iface, fLock);
    if fLock != 0 {
        SHDOCVW_LockModule();
    } else {
        SHDOCVW_UnlockModule();
    }

    return S_OK;
}

unsafe extern "C" fn InstanceObjectFactory_Constructor(
    rclsid: *const CLSID,
    pPropertyBag: *mut IPropertyBag,
    riid: *const IID,
    ppvObject: *mut LPVOID,
) -> HRESULT {
    TRACE!(
        "(RegistryPropertyBag=%p, riid=%s, ppvObject=%p)\n",
        pPropertyBag,
        debugstr_guid(riid),
        ppvObject
    );
    let mut pInstanceObjectFactory: *mut InstanceObjectFactory = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;

    pInstanceObjectFactory =
        heap_alloc((core::mem::size_of::<InstanceObjectFactory>() as SIZE_T) as _)
            as *mut InstanceObjectFactory;
    if !pInstanceObjectFactory.is_null() {
        (*pInstanceObjectFactory).IClassFactory_iface.lpVtbl =
            core::ptr::addr_of!(InstanceObjectFactory_IClassFactoryVtbl) as _;
        (*pInstanceObjectFactory).m_cRef = 0;
        (*pInstanceObjectFactory).m_clsidInstance = *rclsid;
        (*pInstanceObjectFactory).m_pPropertyBag = pPropertyBag;
        IPropertyBag_AddRef(pPropertyBag);

        IClassFactory_AddRef(core::ptr::addr_of_mut!(
            (*pInstanceObjectFactory).IClassFactory_iface
        ));
        hr = IClassFactory_QueryInterface(
            core::ptr::addr_of_mut!((*pInstanceObjectFactory).IClassFactory_iface),
            riid,
            ppvObject,
        );
        IClassFactory_Release(core::ptr::addr_of_mut!(
            (*pInstanceObjectFactory).IClassFactory_iface
        ));
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_GetShellInstanceObjectClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppvClassObj: *mut LPVOID,
) -> HRESULT {
    TRACE!(
        "(rclsid=%s, riid=%s, ppvClassObject=%p)\n",
        debugstr_guid(rclsid),
        debugstr_guid(riid),
        ppvClassObj
    );
    let mut wszInstanceKey: [WCHAR; 54] = [
        0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x007B, 0x0030, 0x0030, 0x0030, 0x0030,
        0x0030, 0x0030, 0x0030, 0x0030, 0x002D, 0x0030, 0x0030, 0x0030, 0x0030, 0x002D, 0x0030,
        0x0030, 0x0030, 0x0030, 0x002D, 0x0030, 0x0030, 0x0030, 0x0030, 0x002D, 0x0030, 0x0030,
        0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x0030, 0x007D,
        0x005C, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x0000,
    ];
    static mut wszCLSID: [WCHAR; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
    static mut wszInitPropertyBag: [WCHAR; 16] = [
        0x0049u16, 0x006E, 0x0069, 0x0074, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074,
        0x0079, 0x0042, 0x0061, 0x0067, 0x0000,
    ];
    let mut wszCLSIDInstance: [WCHAR; CHARS_IN_GUID] = [0; CHARS_IN_GUID];
    let mut clsidInstance: CLSID = core::mem::zeroed();
    let mut hInstanceKey: HKEY = core::ptr::null_mut();
    let mut hInitPropertyBagKey: HKEY = core::ptr::null_mut();
    let mut dwType: DWORD = 0;
    let mut cbBytes: DWORD = core::mem::size_of_val(&wszCLSIDInstance) as DWORD;
    let mut pInitPropertyBag: *mut IPropertyBag = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut res: LONG;

    /* Figure if there is an 'Instance' subkey for the given CLSID and acquire a handle. */
    if ((StringFromGUID2(
        rclsid,
        wszInstanceKey.as_mut_ptr().add(6),
        (CHARS_IN_GUID) as INT,
    )) == 0)
    {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    wszInstanceKey[(5 + CHARS_IN_GUID) as usize] = '\\' as WCHAR; /* Repair the null-termination. */
    if ERROR_SUCCESS
        != (RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            wszInstanceKey.as_ptr(),
            0,
            KEY_READ,
            &mut hInstanceKey,
        )) as u32
    {
        /* If there is no 'Instance' subkey, then it's not a Shell Instance Object. */
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    if ERROR_SUCCESS
        != (RegQueryValueExW(
            hInstanceKey,
            wszCLSID.as_ptr(),
            core::ptr::null_mut(),
            &mut dwType,
            wszCLSIDInstance.as_mut_ptr() as LPBYTE,
            &mut cbBytes,
        )) as u32
        || (CLSIDFromString(wszCLSIDInstance.as_ptr(), &mut clsidInstance)) < 0
    {
        /* 'Instance' should have a 'CLSID' value with a well-formed clsid-string. */
        FIXME!(
            "Failed to infer instance CLSID! %s\n",
            debugstr_w(wszCLSIDInstance.as_ptr())
        );
        RegCloseKey(hInstanceKey);
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    /* Try to open the 'InitPropertyBag' subkey. */
    res = RegOpenKeyExW(
        hInstanceKey,
        wszInitPropertyBag.as_ptr(),
        0,
        KEY_READ,
        &mut hInitPropertyBagKey,
    );
    RegCloseKey(hInstanceKey);
    if res != (ERROR_SUCCESS as LONG) {
        /* Besides 'InitPropertyBag's, shell instance objects might be initialized by streams.
         * So this case might not be an error. */
        TRACE!("No InitPropertyBag key found!\n");
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    /* If the construction succeeds, the new RegistryPropertyBag is responsible for closing
     * hInitPropertyBagKey. */
    hr = RegistryPropertyBag_Constructor(
        hInitPropertyBagKey,
        &IID_IPropertyBag,
        &mut pInitPropertyBag as *mut *mut IPropertyBag as *mut LPVOID,
    );
    if hr < 0 {
        RegCloseKey(hInitPropertyBagKey);
        return hr;
    }

    /* Construct an Instance Object Factory, which creates objects of class 'clsidInstance'
     * and asks them to initialize themselves with the help of the 'pInitiPropertyBag' */
    hr = InstanceObjectFactory_Constructor(&mut clsidInstance, pInitPropertyBag, riid, ppvClassObj);
    IPropertyBag_Release(pInitPropertyBag); /* The factory will hold a reference the bag. */

    hr
}

// COM vtable tables — generated from shlinstobj.c by vtbl_gen.py
/// shlinstobj.c:164 `static const IPropertyBagVtbl RegistryPropertyBag_IPropertyBagVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static RegistryPropertyBag_IPropertyBagVtbl: IPropertyBagVtbl = IPropertyBagVtbl {
    QueryInterface: Some(RegistryPropertyBag_IPropertyBag_QueryInterface),
    AddRef: Some(RegistryPropertyBag_IPropertyBag_AddRef),
    Release: Some(RegistryPropertyBag_IPropertyBag_Release),
    Read: Some(RegistryPropertyBag_IPropertyBag_Read),
    Write: Some(RegistryPropertyBag_IPropertyBag_Write),
};

/// shlinstobj.c:313 `static const IClassFactoryVtbl InstanceObjectFactory_IClassFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InstanceObjectFactory_IClassFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(InstanceObjectFactory_IClassFactory_QueryInterface),
    AddRef: Some(InstanceObjectFactory_IClassFactory_AddRef),
    Release: Some(InstanceObjectFactory_IClassFactory_Release),
    CreateInstance: Some(InstanceObjectFactory_IClassFactory_CreateInstance),
    LockServer: Some(InstanceObjectFactory_IClassFactory_LockServer),
};
