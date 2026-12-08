use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut about_blankW: [WCHAR; 12] = [
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[no_mangle]
pub static mut GUID_CUSTOM_CONFIRMOBJECTSAFETY: GUID = _GUID {
    Data1: 0x10200490 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfa38 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// No file-scope declarations to emit: the two `/* ... */` lines are comments, and the `InternetHostSecurityManagerVtbl` table is a COM vtable that is generated separately by vtbl_gen.py.

unsafe extern "C" fn impl_from_IInternetHostSecurityManager(
    iface: *mut IInternetHostSecurityManager,
) -> *mut HTMLDocumentNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentNode, IInternetHostSecurityManager_iface)) as *mut HTMLDocumentNode
}

unsafe extern "system" fn InternetHostSecurityManager_QueryInterface(iface: *mut IInternetHostSecurityManager, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn InternetHostSecurityManager_AddRef(iface: *mut IInternetHostSecurityManager) -> ULONG {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn InternetHostSecurityManager_Release(iface: *mut IInternetHostSecurityManager) -> ULONG {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn InternetHostSecurityManager_GetSecurityId(iface: *mut IInternetHostSecurityManager, pbSecurityId: *mut BYTE, pcbSecurityId: *mut DWORD, dwReserved: DWORD_PTR) -> HRESULT {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    let _ = (This, pbSecurityId, pcbSecurityId, dwReserved);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetHostSecurityManager_ProcessUrlAction(iface: *mut IInternetHostSecurityManager, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, pContext: *mut BYTE, cbContext: DWORD, dwFlags: DWORD, dwReserved: DWORD) -> HRESULT {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    let url: *const WCHAR;

    if (*This).basedoc.window.is_null() {
        return E_UNEXPECTED;
    }

    url = if !(*(*This).basedoc.window).url.is_null() {
        (*(*This).basedoc.window).url as *const WCHAR
    } else {
        about_blankW.as_ptr()
    };

    return IInternetSecurityManager_ProcessUrlAction((*(*This).basedoc.window).secmgr, url, dwAction, pPolicy, cbPolicy,
            pContext, cbContext, dwFlags, dwReserved);
}
unsafe extern "C" fn confirm_safety_load(This: *mut HTMLDocumentNode, cs: *mut CONFIRMSAFETY, ret: *mut DWORD) -> HRESULT {
    let mut obj_safety: *mut IObjectSafety = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface((*cs).pUnk, &IID_IObjectSafety, &mut obj_safety as *mut *mut IObjectSafety as *mut *mut core::ffi::c_void);
    if hres >= 0 {
        hres = IObjectSafety_SetInterfaceSafetyOptions(obj_safety, &IID_IDispatch, INTERFACESAFE_FOR_UNTRUSTED_DATA, INTERFACESAFE_FOR_UNTRUSTED_DATA);
        IObjectSafety_Release(obj_safety);
        *ret = if hres >= 0 { URLPOLICY_ALLOW } else { URLPOLICY_DISALLOW };
    } else {
        let mut init_catid: CATID = CATID_SafeForInitializing;

        hres = ICatInformation_IsClassOfCategories((*This).catmgr, core::ptr::addr_of_mut!((*cs).clsid), 1, &mut init_catid, 0, core::ptr::null_mut());
        assert!(hres >= 0);
        *ret = if hres == S_OK { URLPOLICY_ALLOW } else { URLPOLICY_DISALLOW };
    }

    return S_OK;
}
unsafe extern "C" fn confirm_safety(This: *mut HTMLDocumentNode, url: *const WCHAR, cs: *mut CONFIRMSAFETY, ret: *mut DWORD) -> HRESULT {
    let mut policy: DWORD = 0;
    let mut enabled_opts: DWORD = 0;
    let mut supported_opts: DWORD = 0;
    let mut obj_safety: *mut IObjectSafety = core::ptr::null_mut::<IObjectSafety>();
    let mut hres: HRESULT;

    hres = IInternetSecurityManager_ProcessUrlAction(
        (*(*This).basedoc.window).secmgr,
        url as LPCWSTR,
        URLACTION_SCRIPT_SAFE_ACTIVEX as DWORD,
        &raw mut policy as *mut BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
        core::ptr::null_mut::<BYTE>(),
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
    );
    if hres < 0 || policy != URLPOLICY_ALLOW as DWORD {
        *ret = URLPOLICY_DISALLOW as DWORD;
        return S_OK as HRESULT;
    }

    hres = IUnknown_QueryInterface(
        (*cs).pUnk,
        &raw const IID_IObjectSafety,
        &raw mut obj_safety as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IObjectSafety_GetInterfaceSafetyOptions(
            obj_safety,
            &raw const IID_IDispatchEx,
            &raw mut supported_opts,
            &raw mut enabled_opts,
        );
        if hres < 0 {
            supported_opts = 0 as DWORD;
        }

        enabled_opts = INTERFACESAFE_FOR_UNTRUSTED_CALLER as DWORD;
        if supported_opts & (INTERFACE_USES_SECURITY_MANAGER as DWORD) != 0 {
            enabled_opts |= INTERFACE_USES_SECURITY_MANAGER as DWORD;
        }

        hres = IObjectSafety_SetInterfaceSafetyOptions(
            obj_safety,
            &raw const IID_IDispatchEx,
            enabled_opts,
            enabled_opts,
        );
        if hres < 0 {
            enabled_opts &= !(INTERFACE_USES_SECURITY_MANAGER as DWORD);
            hres = IObjectSafety_SetInterfaceSafetyOptions(
                obj_safety,
                &raw const IID_IDispatch,
                enabled_opts,
                enabled_opts,
            );
        }
        IObjectSafety_Release(obj_safety);

        if hres < 0 {
            *ret = URLPOLICY_DISALLOW as DWORD;
            return S_OK as HRESULT;
        }
    } else {
        let mut scripting_catid: CATID = CATID_SafeForScripting;

        if (*This).catmgr.is_null() {
            hres = CoCreateInstance(
                &raw const CLSID_StdComponentCategoriesMgr,
                core::ptr::null_mut::<IUnknown>(),
                CLSCTX_INPROC_SERVER as DWORD,
                &raw const IID_ICatInformation,
                &raw mut (*This).catmgr as *mut LPVOID,
            );
            if hres < 0 {
                return hres;
            }
        }

        hres = ICatInformation_IsClassOfCategories(
            (*This).catmgr,
            &raw mut (*cs).clsid,
            1 as ULONG,
            &raw mut scripting_catid,
            0 as ULONG,
            core::ptr::null_mut::<CATID>(),
        );
        if hres < 0 {
            return hres;
        }

        if hres != S_OK {
            *ret = URLPOLICY_DISALLOW as DWORD;
            return S_OK as HRESULT;
        }
    }

    if (*cs).dwFlags & (CONFIRMSAFETYACTION_LOADOBJECT as DWORD) != 0 {
        return confirm_safety_load(This, cs, ret);
    }

    *ret = URLPOLICY_ALLOW as DWORD;
    return S_OK as HRESULT;
}

unsafe extern "system" fn InternetHostSecurityManager_QueryCustomPolicy(
    iface: *mut IInternetHostSecurityManager,
    guidKey: *const GUID,
    ppPolicy: *mut *mut BYTE,
    pcbPolicy: *mut DWORD,
    pContext: *mut BYTE,
    cbContext: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    let This: *mut HTMLDocumentNode = impl_from_IInternetHostSecurityManager(iface);
    let mut url: *const WCHAR;
    let mut hres: HRESULT;

    if (*This).basedoc.window.is_null() {
        return E_UNEXPECTED;
    }

    url = if !(*(*This).basedoc.window).url.is_null() {
        (*(*This).basedoc.window).url as *const WCHAR
    } else {
        &raw const about_blankW as *const WCHAR
    };

    hres = IInternetSecurityManager_QueryCustomPolicy(
        (*(*This).basedoc.window).secmgr,
        url as LPCWSTR,
        guidKey,
        ppPolicy,
        pcbPolicy,
        pContext,
        cbContext,
        dwReserved,
    );
    if hres != HRESULT_FROM_WIN32(ERROR_NOT_FOUND) {
        return hres;
    }

    if IsEqualGUID(&GUID_CUSTOM_CONFIRMOBJECTSAFETY, guidKey) {
        let mut active_script: *mut IActiveScript = core::ptr::null_mut();
        let mut cs: *mut CONFIRMSAFETY;
        let mut policy: DWORD = 0;

        if cbContext as usize != core::mem::size_of::<CONFIRMSAFETY>() as usize {
            return E_FAIL;
        }

        cs = pContext as *mut CONFIRMSAFETY;

        hres = IUnknown_QueryInterface(
            (*cs).pUnk,
            &raw const IID_IActiveScript,
            &raw mut active_script as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IActiveScript_Release(active_script);
            return E_FAIL;
        }

        hres = confirm_safety(This, url, cs, &raw mut policy);
        if hres < 0 {
            return hres;
        }

        *ppPolicy = CoTaskMemAlloc(core::mem::size_of::<DWORD>() as SIZE_T) as *mut BYTE;
        if (*ppPolicy).is_null() {
            return E_OUTOFMEMORY;
        }

        *(*ppPolicy as *mut DWORD) = policy;
        *pcbPolicy = core::mem::size_of::<DWORD>() as DWORD;
        return S_OK;
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocumentNode_SecMgr_Init(This: *mut HTMLDocumentNode) {
    (*This).IInternetHostSecurityManager_iface.lpVtbl = &InternetHostSecurityManagerVtbl;
}

// COM vtable tables — generated from secmgr.c by vtbl_gen.py
/// secmgr.c:221 `static const IInternetHostSecurityManagerVtbl InternetHostSecurityManagerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetHostSecurityManagerVtbl: IInternetHostSecurityManagerVtbl = IInternetHostSecurityManagerVtbl {
    QueryInterface: Some(InternetHostSecurityManager_QueryInterface),
    AddRef: Some(InternetHostSecurityManager_AddRef),
    Release: Some(InternetHostSecurityManager_Release),
    GetSecurityId: Some(InternetHostSecurityManager_GetSecurityId),
    ProcessUrlAction: Some(InternetHostSecurityManager_ProcessUrlAction),
    QueryCustomPolicy: Some(InternetHostSecurityManager_QueryCustomPolicy),
};
