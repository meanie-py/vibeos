// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_AAEB94F421D7: [u16; 7] = [0x0073u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x003A, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type PIFURLITEM = *mut IFURLITEM;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CInternetFolder {
    pub IShellFolder_iface: IShellFolder,
    pub IPersistFolder_iface: IPersistFolder,
    pub refCount: LONG,
}
pub type PCInternetFolder = *mut CInternetFolder;

pub const MAX_URL_LENGTH: u32 = 1024;
pub const PT_INTERNET_URL: u32 = 0x61;
pub const IFUIF_UNICODE: u32 = 0x80;

// Note: the static COM vtables `ShellFolderVtbl` and `PersistFolderVtbl` are
// generated deterministically by vtbl_gen.py and are intentionally omitted here.
unsafe extern "C" fn GetSchemeCharType(c: WCHAR) -> i32 {
    if (b'A' as WCHAR <= c && c <= b'Z' as WCHAR) || (b'a' as WCHAR <= c && c <= b'z' as WCHAR) {
        return 0;
    }
    if c == b'+' as WCHAR || c == b'-' as WCHAR || c == b'.' as WCHAR {
        1
    } else {
        -1
    }
}

unsafe extern "C" fn GetSchemeLength(s: PCWSTR) -> ::core::ffi::c_uint {
    if GetSchemeCharType(*s.offset(0 as isize)) != 0 {
        return 0;
    }
    let mut i: ::core::ffi::c_uint = 0;
    loop {
        i = i.wrapping_add(1);
        if *s.offset(i as isize) as ::core::ffi::c_int == ':' as i32 {
            i = i.wrapping_add(1);
            return i;
        }
        if GetSchemeCharType(*s.offset(i as isize)) < 0 {
            return 0;
        }
    }
}

unsafe extern "C" fn CreateUrlItem(pszUrl: PCWSTR) -> LPITEMIDLIST {
    let cch: UINT = (lstrlenW(pszUrl as LPCWSTR) as UINT).wrapping_add(1);
    let cb: UINT = core::mem::offset_of!(IFURLITEM, Url) as UINT
        + (cch as usize * core::mem::size_of::<WCHAR>()) as UINT;
    let pidl: *mut IFURLITEM = SHAlloc((cb as SIZE_T).wrapping_add(core::mem::size_of::<WORD>() as SIZE_T)) as *mut IFURLITEM;
    if pidl.is_null() {
        return pidl as LPITEMIDLIST;
    }
    (*pidl).cb = cb as WORD;
    (*pidl).Type = PT_INTERNET_URL as BYTE;
    (*pidl).Flags = IFUIF_UNICODE as BYTE;
    (*pidl).Unknown = 0 as UINT;
    CopyMemory!(
        core::ptr::addr_of_mut!((*pidl).Url) as *mut WCHAR as *mut core::ffi::c_void,
        pszUrl as *const core::ffi::c_void,
        (cch as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    (*ILGetNext(pidl as LPITEMIDLIST)).mkid.cb = 0 as WORD;
    return pidl as LPITEMIDLIST;
}

unsafe extern "C" fn IsUrlItem(pidl: LPCITEMIDLIST) -> *mut IFURLITEM {
    let p: *mut IFURLITEM = pidl as *mut IFURLITEM;
    if !p.is_null()
        && ((*p).cb as usize) > core::mem::offset_of!(IFURLITEM, Url)
        && ((*p).Type as i32) == (PT_INTERNET_URL as i32)
    {
        return p;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn GetUrl(pUrl: *mut IFURLITEM, Buffer: PWSTR) -> PWSTR {
    if (*pUrl).Flags as i32 & (IFUIF_UNICODE as i32) != 0 {
        return core::ptr::addr_of_mut!((*pUrl).Url) as PWSTR;
    }
    SHAnsiToUnicodeCP(
        CP_ACP,
        core::ptr::addr_of_mut!((*pUrl).Url) as *mut u8 as PCSTR,
        Buffer as LPWSTR,
        (MAX_URL_LENGTH as i32),
    );
    Buffer
}

unsafe extern "C" fn CreateUrlShortcut(
    Url: PCWSTR,
    ppv: *mut *mut IUniformResourceLocatorW,
) -> HRESULT {
    let mut hr: HRESULT = CoCreateInstance(
        &raw const CLSID_InternetShortcut,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &raw const IID_IUniformResourceLocatorW,
        ppv as *mut LPVOID,
    );
    if ((hr) >= 0) {
        hr = (*(**ppv).lpVtbl).SetURL.unwrap_unchecked()(
            *ppv,
            Url as LPCWSTR,
            0,
        );
    }
    return hr;
}

unsafe extern "C" fn Unknown_QueryInterface(This: *mut CInternetFolder, riid: REFIID, ppvObject: *mut PVOID) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", This, debugstr_guid(riid), ppvObject);
    *ppvObject = core::ptr::null_mut();
    if IsEqualGUID!(&IID_IUnknown, riid) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IShellFolder_iface) as PVOID;
    } else if IsEqualGUID!(&IID_IShellFolder, riid) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IShellFolder_iface) as PVOID;
    } else if IsEqualGUID!(&IID_IPersist, riid) != false || IsEqualGUID!(&IID_IPersistFolder, riid) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IPersistFolder_iface) as PVOID;
    } else {
        return E_NOINTERFACE;
    }
    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn Unknown_AddRef(This: *mut CInternetFolder) -> ULONG {
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refCount) as *mut LONG) as ULONG;
}

unsafe extern "C" fn Unknown_Release(This: *mut CInternetFolder) -> ULONG {
    let count: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refCount) as *mut core::ffi::c_long) as ULONG;
    if count == 0 {
        SHFree(This as LPVOID);
        unlock_module();
    }
    return count;
}
unsafe extern "system" fn ShellFolder_QueryInterface(
    This: *mut IShellFolder,
    riid: *const IID,
    ppvObject: *mut PVOID,
) -> HRESULT {
    return Unknown_QueryInterface(
        CONTAINING_RECORD!(This, CInternetFolder, IShellFolder_iface),
        riid,
        ppvObject,
    );
}

unsafe extern "system" fn ShellFolder_AddRef(This: *mut IShellFolder) -> ULONG {
    Unknown_AddRef(CONTAINING_RECORD!(This, CInternetFolder, IShellFolder_iface))
}

unsafe extern "system" fn ShellFolder_Release(This: *mut IShellFolder) -> ULONG {
    Unknown_Release(CONTAINING_RECORD!(This, CInternetFolder, IShellFolder_iface))
}

unsafe extern "system" fn ParseDisplayName(This: *mut IShellFolder, hwnd: HWND, pbc: *mut IBindCtx, pszDisplayName: LPWSTR, pchEaten: *mut ULONG, ppidl: *mut PIDLIST_RELATIVE, pdwAttributes: *mut ULONG) -> HRESULT {
    let mut len: UINT;

    *ppidl = core::ptr::null_mut();
    len = GetSchemeLength(pszDisplayName as PCWSTR) as UINT;
    if len != 0 {
        if len + 1 == core::mem::size_of::<[u8; 7]>() as UINT {
            let mut szBuf: [WCHAR; 100] = [0; 100];
            lstrcpynW(szBuf.as_mut_ptr(), pszDisplayName as LPCWSTR, (core::mem::size_of::<[u8; 7]>()) as i32);
            if lstrcmpiW(szBuf.as_ptr(), RUSTCONV_WSTR_AAEB94F421D7.as_ptr()) == 0 {
                return E_FAIL;
            }
        }

        *ppidl = CreateUrlItem(pszDisplayName as PCWSTR) as PIDLIST_RELATIVE;
        if (*ppidl).is_null() {
            return E_OUTOFMEMORY;
        }
        if !pchEaten.is_null() {
            *pchEaten = lstrlenW(pszDisplayName as LPCWSTR) as ULONG;
        }
        if !pdwAttributes.is_null() {
            IShellFolder_GetAttributesOf(This, 1 as UINT, ppidl as PCUITEMID_CHILD_ARRAY, pdwAttributes as *mut SFGAOF);
        }
        return S_OK;
    }
    return E_FAIL;
}

unsafe extern "system" fn ShellFolder_EnumObjects(
    This: *mut IShellFolder,
    hwndOwner: HWND,
    grfFlags: SHCONTF,
    ppenumIDList: *mut *mut IEnumIDList,
) -> HRESULT {
    *ppenumIDList = core::ptr::null_mut();
    return E_NOTIMPL;
}

unsafe extern "system" fn BindToObject(
    This: *mut IShellFolder,
    pidl: PCUIDLIST_RELATIVE,
    pbc: *mut IBindCtx,
    riid: REFIID,
    ppvOut: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppvOut = core::ptr::null_mut();
    return E_NOTIMPL;
}

unsafe extern "system" fn BindToStorage(
    This: *mut IShellFolder,
    pidl: PCUIDLIST_RELATIVE,
    pbc: *mut IBindCtx,
    riid: REFIID,
    ppvOut: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppvOut = core::ptr::null_mut();
    return E_NOTIMPL;
}
unsafe extern "system" fn CompareIDs(
    This: *mut IShellFolder,
    lParam: LPARAM,
    pidl1: PCUIDLIST_RELATIVE,
    pidl2: PCUIDLIST_RELATIVE,
) -> HRESULT {
    let pUrl1: *mut IFURLITEM = IsUrlItem(pidl1 as LPCITEMIDLIST);
    let pUrl2: *mut IFURLITEM = IsUrlItem(pidl2 as LPCITEMIDLIST);
    if !pUrl1.is_null() && !pUrl2.is_null() {
        let mut szUrl1: [WCHAR; (MAX_URL_LENGTH) as _] = [0; (MAX_URL_LENGTH) as _];
        let pszUrl1: PWSTR = GetUrl(pUrl1, szUrl1.as_mut_ptr());
        let mut szUrl2: [WCHAR; (MAX_URL_LENGTH) as _] = [0; (MAX_URL_LENGTH) as _];
        let pszUrl2: PWSTR = GetUrl(pUrl2, szUrl2.as_mut_ptr());
        let cmp: ::core::ffi::c_int = lstrcmpiW(pszUrl1 as LPCWSTR, pszUrl2 as LPCWSTR);
        return if cmp < 0 {
            0xffff
        } else {
            (cmp != 0) as HRESULT
        };
    }
    E_FAIL
}

unsafe extern "system" fn CreateViewObject(
    This: *mut IShellFolder,
    hwndOwner: HWND,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

unsafe extern "system" fn GetAttributesOf(
    This: *mut IShellFolder,
    cidl: UINT,
    apidl: PCUITEMID_CHILD_ARRAY,
    rgfInOut: *mut SFGAOF,
) -> HRESULT {
    let mut i: UINT;

    if cidl == 0 {
        *rgfInOut &= SFGAO_FOLDER | SFGAO_CANLINK | SFGAO_STREAM;
        return S_OK;
    }

    i = 0;
    while i < cidl {
        let pUrl: *mut IFURLITEM = IsUrlItem(*apidl.offset(i as isize));
        if pUrl.is_null() {
            return E_FAIL;
        }
        *rgfInOut &= SFGAO_CANLINK | SFGAO_BROWSABLE | SFGAO_STREAM;
        i = i.wrapping_add(1);
    }
    return S_OK;
}
unsafe extern "system" fn GetUIObjectOf(
    This: *mut IShellFolder,
    hwndOwner: HWND,
    cidl: UINT,
    apidl: PCUITEMID_CHILD_ARRAY,
    riid: *const IID,
    rgfReserved: *mut UINT,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pUrl: *mut IFURLITEM = core::ptr::null_mut::<IFURLITEM>();
    if cidl == 1 && {
        pUrl = IsUrlItem(*apidl.offset(0 as isize));
        !pUrl.is_null()
    } {
        if ((IsEqualIID!(riid, &raw const IID_IExtractIconW)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IExtractIconA)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IContextMenu)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IDataObject)) != 0)
            || ((IsEqualIID!(riid, &raw const IID_IQueryInfo)) != 0)
        {
            let mut pUrlLnk: *mut IUniformResourceLocatorW =
                core::ptr::null_mut::<IUniformResourceLocatorW>();
            let mut szUrl: [WCHAR; (MAX_URL_LENGTH) as _] = [0; (MAX_URL_LENGTH) as _];
            let mut pszUrl: PWSTR = GetUrl(pUrl, &raw mut szUrl as PWSTR);
            let mut hr: HRESULT = CreateUrlShortcut(pszUrl as PCWSTR, &raw mut pUrlLnk);
            if hr >= 0 {
                hr = IUnknown_QueryInterface((pUrlLnk).cast(), riid, ppv);
                IUnknown_Release((pUrlLnk).cast());
            }
            return hr;
        }
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn GetDisplayNameOf(
    This: *mut IShellFolder,
    pidl: PCUITEMID_CHILD,
    uFlags: SHGDNF,
    pSR: *mut STRRET,
) -> HRESULT {
    let pUrl: *mut IFURLITEM = IsUrlItem(pidl as LPCITEMIDLIST);
    if !pUrl.is_null() {
        let mut szUrl: [WCHAR; (MAX_URL_LENGTH) as _] = [0; (MAX_URL_LENGTH) as _];
        let pszUrl: *mut WCHAR = GetUrl(pUrl, szUrl.as_mut_ptr() as PWSTR) as *mut WCHAR;
        (*pSR).uType = STRRET_WSTR;
        return SHStrDupW(pszUrl as LPCWSTR, &raw mut (*pSR).__bindgen_anon_1.pOleStr);
    }
    return E_FAIL;
}

unsafe extern "system" fn SetNameOf(
    This: *mut IShellFolder,
    hwndOwner: HWND,
    pidl: PCUITEMID_CHILD,
    pszName: LPCWSTR,
    uFlags: SHGDNF,
    ppidlOut: *mut PITEMID_CHILD,
) -> HRESULT {
    if !ppidlOut.is_null() {
        *ppidlOut = core::ptr::null_mut();
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn PersistFolder_QueryInterface(This: *mut IPersistFolder, riid: REFIID, ppvObject: *mut PVOID) -> HRESULT {
    return Unknown_QueryInterface(CONTAINING_RECORD!(This, CInternetFolder, IPersistFolder_iface), riid, ppvObject);
}

unsafe extern "system" fn PersistFolder_AddRef(This: *mut IPersistFolder) -> ULONG {
    return Unknown_AddRef(CONTAINING_RECORD!(This, CInternetFolder, IPersistFolder_iface));
}

unsafe extern "system" fn PersistFolder_Release(This: *mut IPersistFolder) -> ULONG {
    return Unknown_Release(CONTAINING_RECORD!(This, CInternetFolder, IPersistFolder_iface) as *mut CInternetFolder);
}
unsafe extern "system" fn PersistFolder_GetClassID(This: *mut IPersistFolder, pClassID: *mut CLSID) -> HRESULT {
    *pClassID = CLSID_Internet;
    return S_OK;
}
unsafe extern "system" fn PersistFolder_Initialize(
    This: *mut IPersistFolder,
    pidl: PCIDLIST_ABSOLUTE,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn CreateInstance() -> *mut CInternetFolder {
    let mut obj: *mut CInternetFolder =
        SHAlloc(::core::mem::size_of::<CInternetFolder>() as SIZE_T) as *mut CInternetFolder;
    if !obj.is_null() {
        (*obj).IShellFolder_iface.lpVtbl = &raw const ShellFolderVtbl;
        (*obj).IPersistFolder_iface.lpVtbl = &raw const PersistFolderVtbl;
        (*obj).refCount = 1;
        lock_module();
    }
    return obj;
}

#[no_mangle]
pub unsafe extern "system" fn CInternetFolder_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pThis: *mut CInternetFolder = core::ptr::null_mut();

    *ppv = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    pThis = CreateInstance();
    if !pThis.is_null() {
        let hr: HRESULT = Unknown_QueryInterface(pThis, riid, ppv as *mut PVOID);
        Unknown_Release(pThis);
        return hr;
    }
    return E_OUTOFMEMORY;
}

// COM vtable tables — generated from inetfolder.c by vtbl_gen.py
/// inetfolder.c:304 `static const IShellFolderVtbl ShellFolderVtbl`  (slot order: rust:types_amd64.rs)
pub static ShellFolderVtbl: IShellFolderVtbl = IShellFolderVtbl {
    QueryInterface: Some(ShellFolder_QueryInterface),
    AddRef: Some(ShellFolder_AddRef),
    Release: Some(ShellFolder_Release),
    ParseDisplayName: Some(ParseDisplayName),
    EnumObjects: Some(ShellFolder_EnumObjects),
    BindToObject: Some(BindToObject),
    BindToStorage: Some(BindToStorage),
    CompareIDs: Some(CompareIDs),
    CreateViewObject: Some(CreateViewObject),
    GetAttributesOf: Some(GetAttributesOf),
    GetUIObjectOf: Some(GetUIObjectOf),
    GetDisplayNameOf: Some(GetDisplayNameOf),
    SetNameOf: Some(SetNameOf),
};

/// inetfolder.c:320 `static const IPersistFolderVtbl PersistFolderVtbl`  (slot order: rust:types_amd64.rs)
pub static PersistFolderVtbl: IPersistFolderVtbl = IPersistFolderVtbl {
    QueryInterface: Some(PersistFolder_QueryInterface),
    AddRef: Some(PersistFolder_AddRef),
    Release: Some(PersistFolder_Release),
    GetClassID: Some(PersistFolder_GetClassID),
    Initialize: Some(PersistFolder_Initialize),
};
