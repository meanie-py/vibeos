use crate::rpcrt4::cproxy::StdProxy_Construct;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0DC1C5F33375: [u16; 15] = [
    0x0054u16, 0x0068, 0x0072, 0x0065, 0x0061, 0x0064, 0x0069, 0x006E, 0x0067, 0x004D,
    0x006F, 0x0064, 0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_2139C7D0E50B: [u16; 5] = [0x0042u16, 0x006F, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_2926BE6FFA1D: [u16; 11] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x0066, 0x0061, 0x0063, 0x0065, 0x005C,
    0x0000,
];
pub static RUSTCONV_WSTR_413E08D7429F: [u16; 15] = [
    0x0049u16, 0x006E, 0x0050, 0x0072, 0x006F, 0x0063, 0x0053, 0x0065, 0x0072, 0x0076,
    0x0065, 0x0072, 0x0033, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_6C946D4E069A: [u16; 16] = [
    0x0050u16, 0x0053, 0x0046, 0x0061, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0042,
    0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_6E342AB1A0F1: [u16; 7] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_91CA93065D2C: [u16; 11] = [
    0x004Eu16, 0x0075, 0x006D, 0x004D, 0x0065, 0x0074, 0x0068, 0x006F, 0x0064, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_E924AD6AA6C6: [u16; 17] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x0053, 0x0074, 0x0075, 0x0062, 0x0043,
    0x006C, 0x0073, 0x0069, 0x0064, 0x0033, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_FF65F7182CB1: [u16; 51] = [
    0x007Bu16, 0x0025, 0x0030, 0x0038, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058,
    0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058,
    0x0025, 0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025,
    0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032,
    0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x007D,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: flag-only macro with no value, no Rust declaration emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(ole): default debug channel name for this file.
unsafe extern "C" fn format_clsid(buffer: *mut WCHAR, clsid: *const CLSID) {
    swprintf(
        buffer,
        RUSTCONV_WSTR_FF65F7182CB1.as_ptr(),
        (*clsid).Data1,
        (*clsid).Data2 as core::ffi::c_uint,
        (*clsid).Data3 as core::ffi::c_uint,
        (*clsid).Data4[0 as usize] as core::ffi::c_uint,
        (*clsid).Data4[1 as usize] as core::ffi::c_uint,
        (*clsid).Data4[2 as usize] as core::ffi::c_uint,
        (*clsid).Data4[3 as usize] as core::ffi::c_uint,
        (*clsid).Data4[4 as usize] as core::ffi::c_uint,
        (*clsid).Data4[5 as usize] as core::ffi::c_uint,
        (*clsid).Data4[6 as usize] as core::ffi::c_uint,
        (*clsid).Data4[7 as usize] as core::ffi::c_uint,
    );
}

unsafe extern "C" fn FindProxyInfo(
    mut pProxyFileList: *mut *const ProxyFileInfo,
    riid: *const IID,
    mut pProxyInfo: *mut *const ProxyFileInfo,
    mut pIndex: *mut ::core::ffi::c_int,
) -> BOOL {
    while !(*pProxyFileList).is_null() {
        if (**pProxyFileList)
            .pIIDLookupRtn
            .unwrap_unchecked()(riid, pIndex)
            != 0
        {
            *pProxyInfo = *pProxyFileList;
            WINE_TRACE!("found: ProxyInfo %p Index %d\n", *pProxyInfo, *pIndex);
            return (TRUE) as BOOL;
        }
        pProxyFileList = pProxyFileList.offset(1);
    }
    WINE_TRACE!("not found\n");
    return (FALSE) as BOOL;
}

unsafe extern "system" fn CStdPSFactory_QueryInterface(
    mut iface: LPPSFACTORYBUFFER,
    riid: *const IID,
    mut obj: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut CStdPSFactoryBuffer = iface as *mut CStdPSFactoryBuffer;
    WINE_TRACE!("(%p)->QueryInterface(%s,%p)\n", iface, debugstr_guid(riid as *const _GUID), obj);
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid)
        || IsEqualGUID!(core::ptr::addr_of!(IID_IPSFactoryBuffer), riid)
    {
        *obj = This as LPVOID;
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).RefCount) as *mut ::core::ffi::c_long);
        return S_OK;
    }
    return E_NOINTERFACE;
}
unsafe extern "system" fn CStdPSFactory_AddRef(mut iface: LPPSFACTORYBUFFER) -> ULONG {
    let mut This: *mut CStdPSFactoryBuffer = iface as *mut CStdPSFactoryBuffer;
    WINE_TRACE!("(%p)->AddRef()\n", iface);
    return InterlockedIncrement(
        &raw mut (*This).RefCount as *mut ::core::ffi::c_long,
    ) as ULONG;
}
unsafe extern "system" fn CStdPSFactory_Release(mut iface: LPPSFACTORYBUFFER) -> ULONG {
    let mut This: *mut CStdPSFactoryBuffer = iface as *mut CStdPSFactoryBuffer;
    WINE_TRACE!("(%p)->Release()\n", iface);
    return InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).RefCount) as *mut ::core::ffi::c_long,
    ) as ULONG;
}

unsafe extern "system" fn CStdPSFactory_CreateProxy(
    iface: LPPSFACTORYBUFFER,
    pUnkOuter: LPUNKNOWN,
    riid: *const IID,
    ppProxy: *mut LPRPCPROXYBUFFER,
    ppv: *mut LPVOID,
) -> HRESULT {
    let This: *mut CStdPSFactoryBuffer = iface as *mut CStdPSFactoryBuffer;
    let mut ProxyInfo: *const ProxyFileInfo = core::ptr::null();
    let mut Index: i32 = 0;
    if FindProxyInfo(
        (*This).pProxyFileList,
        riid,
        core::ptr::addr_of_mut!(ProxyInfo),
        core::ptr::addr_of_mut!(Index),
    ) == 0
    {
        return E_NOINTERFACE;
    }
    return StdProxy_Construct(riid, pUnkOuter, ProxyInfo, Index, iface, ppProxy, ppv);
}

unsafe extern "system" fn CStdPSFactory_CreateStub(
    iface: LPPSFACTORYBUFFER,
    riid: REFIID,
    pUnkServer: LPUNKNOWN,
    ppStub: *mut LPRPCSTUBBUFFER,
) -> HRESULT {
    let This: *mut CStdPSFactoryBuffer = iface as *mut CStdPSFactoryBuffer;
    let mut ProxyInfo: *const ProxyFileInfo = core::ptr::null::<ProxyFileInfo>();
    let mut Index: i32 = 0;
    TRACE!(
        "(%p)->CreateStub(%s,%p,%p)\n",
        iface,
        debugstr_guid(riid as *const _GUID),
        pUnkServer,
        ppStub
    );
    if FindProxyInfo(
        (*This).pProxyFileList,
        riid,
        core::ptr::addr_of_mut!(ProxyInfo),
        core::ptr::addr_of_mut!(Index),
    ) == 0
    {
        return E_NOINTERFACE;
    }

    if !(*ProxyInfo).pDelegatedIIDs.is_null()
        && !(*(*ProxyInfo).pDelegatedIIDs.offset(Index as isize)).is_null()
    {
        return CStdStubBuffer_Delegating_Construct(
            riid,
            pUnkServer,
            *(*ProxyInfo).pNamesArray.offset(Index as isize),
            *(*ProxyInfo).pStubVtblList.offset(Index as isize) as *mut CInterfaceStubVtbl,
            *(*ProxyInfo).pDelegatedIIDs.offset(Index as isize),
            iface,
            ppStub,
        );
    }

    return CStdStubBuffer_Construct(
        riid,
        pUnkServer,
        *(*ProxyInfo).pNamesArray.offset(Index as isize),
        *(*ProxyInfo).pStubVtblList.offset(Index as isize) as *mut CInterfaceStubVtbl,
        iface,
        ppStub,
    );
}

unsafe extern "C" fn init_psfactory(
    psfac: *mut CStdPSFactoryBuffer,
    file_list: *mut *const ProxyFileInfo,
) {
    let mut i: DWORD;
    let mut j: DWORD;
    let mut k: DWORD;

    (*psfac).lpVtbl = &raw const CStdPSFactory_Vtbl;
    (*psfac).RefCount = 0 as LONG;
    (*psfac).pProxyFileList = file_list;
    i = 0 as DWORD;
    while !(*file_list.offset(i as isize)).is_null() {
        let proxies: *const PCInterfaceProxyVtblList =
            (**file_list.offset(i as isize)).pProxyVtblList;
        let stubs: *const PCInterfaceStubVtblList =
            (**file_list.offset(i as isize)).pStubVtblList;

        j = 0 as DWORD;
        while (j as usize) < ((**file_list.offset(i as isize)).TableSize as usize) {
            /* FIXME: i think that different vtables should be copied for
             * async interfaces */
            let mut pSrcRpcStubVtbl: *const *mut ::core::ffi::c_void =
                &raw const CStdStubBuffer_Vtbl as *const *mut ::core::ffi::c_void;
            let pRpcStubVtbl: *mut *mut ::core::ffi::c_void =
                &raw mut (**stubs.offset(j as isize)).Vtbl as *mut *mut ::core::ffi::c_void;

            if !(**file_list.offset(i as isize)).pDelegatedIIDs.is_null()
                && !(*(**file_list.offset(i as isize))
                    .pDelegatedIIDs
                    .offset(j as isize))
                .is_null()
            {
                let mut vtbl: *mut *mut ::core::ffi::c_void =
                    &raw mut (**proxies.offset(j as isize)).Vtbl as *mut *mut ::core::ffi::c_void;
                if ((**file_list.offset(i as isize)).TableVersion as DWORD) > (1 as DWORD) {
                    vtbl = vtbl.offset(1);
                }
                fill_delegated_proxy_table(
                    vtbl as *mut IUnknownVtbl,
                    (**stubs.offset(j as isize)).header.DispatchTableCount as DWORD,
                );
                pSrcRpcStubVtbl =
                    &raw const CStdStubBuffer_Delegating_Vtbl as *const *mut ::core::ffi::c_void;
            }

            k = 0 as DWORD;
            while (k as usize)
                < (::core::mem::size_of::<IRpcStubBufferVtbl>())
                    / (::core::mem::size_of::<*mut ::core::ffi::c_void>())
            {
                if (*pRpcStubVtbl.offset(k as isize)).is_null() {
                    *pRpcStubVtbl.offset(k as isize) = *pSrcRpcStubVtbl.offset(k as isize);
                }
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrDllGetClassObject(rclsid: *const CLSID, iid: *const IID, ppv: *mut LPVOID, pProxyFileList: *const *const ProxyFileInfo, pclsid: *const CLSID, pPSFactoryBuffer: *mut CStdPSFactoryBuffer) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if (*pPSFactoryBuffer).lpVtbl.is_null() {
        init_psfactory(pPSFactoryBuffer, pProxyFileList as *mut *const ProxyFileInfo);
    }

    if !pclsid.is_null() && IsEqualGUID!(rclsid, pclsid) != false {
        return IPSFactoryBuffer_QueryInterface(pPSFactoryBuffer as LPPSFACTORYBUFFER, iid, ppv);
    } else {
        let mut info: *const ProxyFileInfo = core::ptr::null();
        let mut index: i32 = 0;
        /* otherwise, the dll may be using the iid as the clsid, so
         * search for it in the proxy file list */
        if FindProxyInfo(pProxyFileList as *mut *const ProxyFileInfo, rclsid, &mut info, &mut index) != 0 {
            return IPSFactoryBuffer_QueryInterface(pPSFactoryBuffer as LPPSFACTORYBUFFER, iid, ppv);
        }

        WARN!("class %s not available\n", debugstr_guid(rclsid));
        return CLASS_E_CLASSNOTAVAILABLE;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrDllCanUnloadNow(pPSFactoryBuffer: *mut CStdPSFactoryBuffer) -> HRESULT {
    return if (*pPSFactoryBuffer).RefCount != 0 {
        S_FALSE
    } else {
        S_OK
    };
}

#[no_mangle]
pub unsafe extern "system" fn NdrDllRegisterProxy(
    mut hDll: HMODULE,
    mut pProxyFileList: *const *const ProxyFileInfo,
    mut pclsid: *const CLSID,
) -> HRESULT {
    let mut clsid: [WCHAR; 39] = [0; 39];
    let mut keyname: [WCHAR; 50] = [0; 50];
    let mut module: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut key: HKEY = core::ptr::null_mut();
    let mut subkey: HKEY = core::ptr::null_mut();
    let mut len: DWORD = 0;

    WINE_TRACE!("(%p,%p,%s)\n", hDll, pProxyFileList, debugstr_guid(pclsid as *const _GUID));

    if hDll.is_null() {
        return E_HANDLE;
    }
    if (*pProxyFileList).is_null() {
        return E_NOINTERFACE;
    }

    if !pclsid.is_null() {
        format_clsid(&raw mut clsid as *mut WCHAR, pclsid);
    } else if (**pProxyFileList).TableSize > 0 {
        format_clsid(
            &raw mut clsid as *mut WCHAR,
            (**(**pProxyFileList).pStubVtblList.offset(0 as isize))
                .header
                .piid as *const CLSID,
        );
    } else {
        return E_NOINTERFACE;
    }

    /* register interfaces to point to clsid */
    while !(*pProxyFileList).is_null() {
        let mut u: c_uint = 0;
        u = 0 as c_uint;
        while u < (**pProxyFileList).TableSize as c_uint {
            let mut proxy: *mut CInterfaceStubVtbl =
                *(**pProxyFileList).pStubVtblList.offset(u as isize) as *mut CInterfaceStubVtbl;
            let mut name: PCInterfaceName = *(**pProxyFileList).pNamesArray.offset(u as isize);

            WINE_TRACE!("registering %s %s => %s\n", debugstr_a(name as *const c_char), debugstr_guid((*proxy).header.piid as *const _GUID), debugstr_w(&raw mut clsid as *mut WCHAR));

            lstrcpyW(&raw mut keyname as *mut WCHAR, RUSTCONV_WSTR_2926BE6FFA1D.as_ptr());
            format_clsid(
                (&raw mut keyname as *mut WCHAR)
                    .offset(lstrlenW(&raw mut keyname as *mut WCHAR as LPCWSTR) as isize),
                (*proxy).header.piid as *const CLSID,
            );
            if RegCreateKeyW(
                HKEY_CLASSES_ROOT,
                &raw mut keyname as *mut WCHAR as LPCWSTR,
                &raw mut key,
            ) == ERROR_SUCCESS as LSTATUS
            {
                let mut num: [WCHAR; 10] = [0; 10];
                if !name.is_null() {
                    RegSetValueExA(
                        key,
                        core::ptr::null::<CHAR>(),
                        0,
                        REG_SZ,
                        name as *const BYTE,
                        (strlen(name as *const c_char) + 1) as DWORD,
                    );
                }
                RegSetValueW(
                    key,
                    RUSTCONV_WSTR_E924AD6AA6C6.as_ptr(),
                    REG_SZ,
                    &raw mut clsid as *mut WCHAR as LPCWSTR,
                    0,
                );
                swprintf(
                    &raw mut num as *mut WCHAR,
                    RUSTCONV_WSTR_69A283E639E4.as_ptr(),
                    (*proxy).header.DispatchTableCount,
                );
                RegSetValueW(
                    key,
                    RUSTCONV_WSTR_91CA93065D2C.as_ptr(),
                    REG_SZ,
                    &raw mut num as *mut WCHAR as LPCWSTR,
                    0,
                );
                RegCloseKey(key);
            }
            u = u.wrapping_add(1);
        }
        pProxyFileList = pProxyFileList.offset(1);
    }

    /* register clsid to point to module */
    lstrcpyW(&raw mut keyname as *mut WCHAR, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    lstrcatW(&raw mut keyname as *mut WCHAR, &raw mut clsid as *mut WCHAR);
    len = GetModuleFileNameW(hDll, &raw mut module as *mut WCHAR, ARRAY_SIZE!(module));
    if len != 0 && (len as usize) < core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() {
        WINE_TRACE!("registering CLSID %s => %s\n", debugstr_w(&raw mut clsid as *mut WCHAR), debugstr_w(&raw mut module as *mut WCHAR));
        if RegCreateKeyW(
            HKEY_CLASSES_ROOT,
            &raw mut keyname as *mut WCHAR as LPCWSTR,
            &raw mut key,
        ) == ERROR_SUCCESS as LSTATUS
        {
            RegSetValueExW(
                key,
                core::ptr::null::<WCHAR>(),
                0,
                REG_SZ,
                RUSTCONV_WSTR_6C946D4E069A.as_ptr() as *const BYTE,
                core::mem::size_of_val(&[
    0x0050u16, 0x0053, 0x0046, 0x0061, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0042,
    0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x0000,
]) as DWORD,
            );
            if RegCreateKeyW(key, RUSTCONV_WSTR_413E08D7429F.as_ptr(), &raw mut subkey)
                == ERROR_SUCCESS as LSTATUS
            {
                RegSetValueExW(
                    subkey,
                    core::ptr::null::<WCHAR>(),
                    0,
                    REG_SZ,
                    &raw mut module as *mut WCHAR as LPBYTE as *const BYTE,
                    ((lstrlenW(&raw mut module as *mut WCHAR as LPCWSTR)
                        + 1) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
                );
                RegSetValueExW(
                    subkey,
                    RUSTCONV_WSTR_0DC1C5F33375.as_ptr(),
                    0,
                    REG_SZ,
                    RUSTCONV_WSTR_2139C7D0E50B.as_ptr() as *const BYTE,
                    core::mem::size_of_val(&[0x0042u16, 0x006F, 0x0074, 0x0068, 0x0000]) as DWORD,
                );
                RegCloseKey(subkey);
            }
            RegCloseKey(key);
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn NdrDllUnregisterProxy(
    hDll: HMODULE,
    mut pProxyFileList: *mut *const ProxyFileInfo,
    pclsid: *const CLSID,
) -> HRESULT {
    let mut keyname: [WCHAR; 50] = [0; 50];
    let mut clsid: [WCHAR; 39] = [0; 39];

    if !pclsid.is_null() {
        format_clsid(clsid.as_mut_ptr(), pclsid);
    } else if (**pProxyFileList).TableSize as core::ffi::c_int > 0 {
        format_clsid(
            clsid.as_mut_ptr(),
            (**(**pProxyFileList)
                .pStubVtblList
                .offset(0 as isize))
            .header
            .piid as *const CLSID,
        );
    } else {
        return E_NOINTERFACE;
    }

    /* unregister interfaces */
    while !(*pProxyFileList).is_null() {
        let mut u: core::ffi::c_uint = 0;
        while u < (**pProxyFileList).TableSize as core::ffi::c_uint {
            let proxy: *mut CInterfaceStubVtbl =
                *(**pProxyFileList).pStubVtblList.offset(u as isize) as *mut CInterfaceStubVtbl;
            let name: PCInterfaceName = *(**pProxyFileList).pNamesArray.offset(u as isize);

            lstrcpyW(keyname.as_mut_ptr(), RUSTCONV_WSTR_2926BE6FFA1D.as_ptr());
            format_clsid(
                (keyname.as_mut_ptr())
                    .offset(lstrlenW(keyname.as_mut_ptr() as LPCWSTR) as isize),
                (*proxy).header.piid as *const CLSID,
            );
            RegDeleteTreeW(HKEY_CLASSES_ROOT, keyname.as_mut_ptr() as LPCWSTR);

            u = u.wrapping_add(1);
        }
        pProxyFileList = pProxyFileList.offset(1);
    }

    /* unregister clsid */
    lstrcpyW(keyname.as_mut_ptr(), RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    lstrcatW(keyname.as_mut_ptr(), clsid.as_mut_ptr());
    RegDeleteTreeW(HKEY_CLASSES_ROOT, keyname.as_mut_ptr() as LPCWSTR);

    return S_OK;
}

// COM vtable tables — generated from cpsf.c by vtbl_gen.py
/// cpsf.c:132 `static const IPSFactoryBufferVtbl CStdPSFactory_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static CStdPSFactory_Vtbl: IPSFactoryBufferVtbl = IPSFactoryBufferVtbl {
    QueryInterface: Some(CStdPSFactory_QueryInterface),
    AddRef: Some(CStdPSFactory_AddRef),
    Release: Some(CStdPSFactory_Release),
    CreateProxy: Some(CStdPSFactory_CreateProxy),
    CreateStub: Some(CStdPSFactory_CreateStub),
};
