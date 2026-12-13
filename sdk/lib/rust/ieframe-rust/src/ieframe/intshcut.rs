use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InternetShortcut {
    pub IUniformResourceLocatorA_iface: IUniformResourceLocatorA,
    pub IUniformResourceLocatorW_iface: IUniformResourceLocatorW,
    pub IPersistFile_iface: IPersistFile,
    pub IPropertySetStorage_iface: IPropertySetStorage,
    pub refCount: LONG,
    pub property_set_storage: *mut IPropertySetStorage,
    pub url: *mut WCHAR,
    pub isDirty: BOOLEAN,
    pub currentFile: LPOLESTR,
}

pub type PInternetShortcut = *mut InternetShortcut;
unsafe extern "C" fn impl_from_IUniformResourceLocatorA(iface: *mut IUniformResourceLocatorA) -> *mut InternetShortcut {
    return CONTAINING_RECORD!(iface, InternetShortcut, IUniformResourceLocatorA_iface);
}
unsafe extern "C" fn impl_from_IUniformResourceLocatorW(iface: *mut IUniformResourceLocatorW) -> *mut InternetShortcut {
    return CONTAINING_RECORD!(iface, InternetShortcut, IUniformResourceLocatorW_iface);
}

unsafe extern "C" fn impl_from_IPersistFile(iface: *mut IPersistFile) -> *mut InternetShortcut {
    CONTAINING_RECORD!(iface, InternetShortcut, IPersistFile_iface)
}

unsafe extern "C" fn impl_from_IPropertySetStorage(iface: *mut IPropertySetStorage) -> *mut InternetShortcut {
    return CONTAINING_RECORD!(iface, InternetShortcut, IPropertySetStorage_iface);
}

unsafe extern "C" fn run_winemenubuilder(args: *const WCHAR) -> BOOL {
    static menubuilder: [u16; 21] = [
    0x005Cu16, 0x0077, 0x0069, 0x006E, 0x0065, 0x006D, 0x0065, 0x006E, 0x0075, 0x0062,
    0x0075, 0x0069, 0x006C, 0x0064, 0x0065, 0x0072, 0x002E, 0x0065, 0x0078, 0x0065,
    0x0000,
];
    let mut len: LONG;
    let mut buffer: LPWSTR;
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    let mut ret: BOOL;
    let mut app: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut redir: *mut core::ffi::c_void = core::ptr::null_mut();

    GetSystemDirectoryW(app.as_mut_ptr(), MAX_PATH - ARRAY_SIZE!(menubuilder));
    lstrcatW(app.as_mut_ptr(), menubuilder.as_ptr());

    len = (lstrlenW(app.as_ptr()) + lstrlenW(args) + 1)
        * core::mem::size_of::<WCHAR>() as LONG;
    buffer = malloc(len as usize) as LPWSTR;
    if buffer.is_null() {
        return (FALSE) as BOOL;
    }

    lstrcpyW(buffer, app.as_ptr());
    lstrcatW(buffer, args);

    memset(&mut si as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<STARTUPINFOW>());
    si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;

    Wow64DisableWow64FsRedirection(&mut redir);
    ret = CreateProcessW(
        app.as_ptr(),
        buffer,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        DETACHED_PROCESS,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &mut si,
        &mut pi,
    );
    Wow64RevertWow64FsRedirection(redir);

    free(buffer as *mut core::ffi::c_void);

    if ret != 0 {
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
    }

    ret
}

unsafe extern "C" fn StartLinkProcessor(szLink: LPCOLESTR) -> BOOL {
    static szFormat: [u16; 12] = [
    0x0020u16, 0x002D, 0x0077, 0x0020, 0x002D, 0x0075, 0x0020, 0x0022, 0x0025, 0x0073,
    0x0022, 0x0000,
];
    let mut len: LONG;
    let mut buffer: LPWSTR;
    let mut ret: BOOL;

    len = (core::mem::size_of::<[u16; 12]>() as LONG)
        + (lstrlenW(szLink as LPCWSTR) as LONG) * (core::mem::size_of::<WCHAR>() as LONG);
    buffer = malloc(len as usize) as LPWSTR;
    if buffer.is_null() {
        return (FALSE) as BOOL;
    }

    swprintf(
        buffer as *mut WCHAR,
        (len as usize) / core::mem::size_of::<WCHAR>(),
        szFormat.as_ptr(),
        szLink,
    );
    ret = run_winemenubuilder(buffer as *const WCHAR);
    free(buffer as *mut core::ffi::c_void);
    ret
}

unsafe extern "C" fn Unknown_QueryInterface(
    This: *mut InternetShortcut,
    riid: *const IID,
    ppvObject: *mut PVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", This, debugstr_guid(riid), ppvObject);
    *ppvObject = core::ptr::null_mut();
    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppvObject = &raw mut (*This).IUniformResourceLocatorA_iface as PVOID;
    } else if IsEqualGUID!(&raw const IID_IUniformResourceLocatorA, riid) != false {
        *ppvObject = &raw mut (*This).IUniformResourceLocatorA_iface as PVOID;
    } else if IsEqualGUID!(&raw const IID_IUniformResourceLocatorW, riid) != false {
        *ppvObject = &raw mut (*This).IUniformResourceLocatorW_iface as PVOID;
    } else if IsEqualGUID!(&raw const IID_IPersistFile, riid) != false {
        *ppvObject = &raw mut (*This).IPersistFile_iface as PVOID;
    } else if IsEqualGUID!(&raw const IID_IPropertySetStorage, riid) != false {
        *ppvObject = &raw mut (*This).IPropertySetStorage_iface as PVOID;
    } else if IsEqualGUID!(&raw const IID_IShellLinkA, riid) != false {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IShellLinkW, riid) != false {
        return E_NOINTERFACE;
    } else {
        return E_NOINTERFACE;
    }
    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn Unknown_AddRef(This: *mut InternetShortcut) -> ULONG {
    TRACE!("(%p)\n", This);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refCount)) as ULONG;
}

unsafe extern "C" fn Unknown_Release(This: *mut InternetShortcut) -> ULONG {
    TRACE!("(%p)\n", This);
    let mut count: ULONG;
    count = InterlockedDecrement(&raw mut (*This).refCount as *mut ::core::ffi::c_long) as ULONG;
    if count == 0 {
        CoTaskMemFree((*This).url as LPVOID);
        CoTaskMemFree((*This).currentFile as LPVOID);
        IPropertySetStorage_Release((*This).property_set_storage);
        free(This as *mut ::core::ffi::c_void);
        unlock_module();
    }
    return count;
}

unsafe extern "system" fn UniformResourceLocatorW_QueryInterface(
    url: *mut IUniformResourceLocatorW,
    riid: *const IID,
    ppvObject: *mut PVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", url, debugstr_guid(riid), ppvObject);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);
    return Unknown_QueryInterface(This, riid, ppvObject);
}

unsafe extern "system" fn UniformResourceLocatorW_AddRef(url: *mut IUniformResourceLocatorW) -> ULONG {
    TRACE!("(%p)\n", url);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);
    return Unknown_AddRef(This);
}

unsafe extern "system" fn UniformResourceLocatorW_Release(url: *mut IUniformResourceLocatorW) -> ULONG {
    TRACE!("(%p)\n", url);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);
    return Unknown_Release(This);
}
unsafe extern "system" fn UniformResourceLocatorW_SetUrl(url: *mut IUniformResourceLocatorW, pcszURL: LPCWSTR, dwInFlags: DWORD) -> HRESULT {
    TRACE!("(%p, %s, 0x%lx)\n", url, debugstr_w(pcszURL), dwInFlags);
    let mut newURL: *mut WCHAR = core::ptr::null_mut();
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);
    if dwInFlags != 0 {
        FIXME!("ignoring unsupported flags 0x%lx\n", dwInFlags);
    }
    if !pcszURL.is_null() {
        newURL = co_strdupW(pcszURL) as *mut WCHAR;
        if newURL.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    CoTaskMemFree((*This).url as LPVOID);
    (*This).url = newURL;
    (*This).isDirty = (TRUE as u8);
    return S_OK;
}

unsafe extern "system" fn UniformResourceLocatorW_GetUrl(url: *mut IUniformResourceLocatorW, ppszURL: *mut LPWSTR) -> HRESULT {
    TRACE!("(%p, %p)\n", url, ppszURL);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);

    if (*This).url.is_null() {
        *ppszURL = core::ptr::null_mut();
        return S_FALSE;
    }

    *ppszURL = co_strdupW((*This).url as LPCWSTR);
    if (*ppszURL).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "system" fn UniformResourceLocatorW_InvokeCommand(url: *mut IUniformResourceLocatorW, pCommandInfo: PURLINVOKECOMMANDINFOW) -> HRESULT {
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorW(url);
    TRACE!("%p %p\n", This, pCommandInfo);
    let mut app: [WCHAR; 64] = [0; 64];
    let mut hkey: HKEY = core::ptr::null_mut();
    static wszURLProtocol: [u16; 13] = [
    0x0055u16, 0x0052, 0x004C, 0x0020, 0x0050, 0x0072, 0x006F, 0x0074, 0x006F, 0x0063,
    0x006F, 0x006C, 0x0000,
];
    let mut sei: SHELLEXECUTEINFOW = core::mem::zeroed();
    let mut res: DWORD;
    let mut type_: DWORD = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*pCommandInfo).dwcbSize < core::mem::size_of::<URLINVOKECOMMANDINFOW>() as DWORD {
        return E_INVALIDARG;
    }

    if (*pCommandInfo).dwFlags != IURL_INVOKECOMMAND_FL_USE_DEFAULT_VERB {
        return E_NOTIMPL;
    }

    hres = CoInternetParseUrl((*This).url as LPCWSTR, PARSE_SCHEMA, 0, app.as_mut_ptr() as LPWSTR, ARRAY_SIZE!(app) as DWORD, core::ptr::null_mut(), 0);
    if ((hres) < 0) {
        return E_FAIL;
    }

    res = RegOpenKeyW(HKEY_CLASSES_ROOT, app.as_ptr(), &mut hkey) as DWORD;
    if res != ERROR_SUCCESS {
        return E_FAIL;
    }

    res = RegQueryValueExW(hkey, wszURLProtocol.as_ptr(), core::ptr::null_mut(), &mut type_, core::ptr::null_mut(), core::ptr::null_mut()) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS || type_ != REG_SZ {
        return E_FAIL;
    }

    memset(&mut sei as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<SHELLEXECUTEINFOW>());
    sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
    sei.lpFile = (*This).url as LPCWSTR;
    sei.nShow = (SW_SHOW as i32);

    if ShellExecuteExW(&mut sei) != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn UniformResourceLocatorA_QueryInterface(url: *mut IUniformResourceLocatorA, riid: REFIID, ppvObject: *mut PVOID) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", url, debugstr_guid(riid), ppvObject);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);
    return Unknown_QueryInterface(This, riid, ppvObject);
}

unsafe extern "system" fn UniformResourceLocatorA_AddRef(url: *mut IUniformResourceLocatorA) -> ULONG {
    TRACE!("(%p)\n", url);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);
    return Unknown_AddRef(This);
}
unsafe extern "system" fn UniformResourceLocatorA_Release(url: *mut IUniformResourceLocatorA) -> ULONG {
    TRACE!("(%p)\n", url);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);
    return Unknown_Release(This);
}
unsafe extern "system" fn UniformResourceLocatorA_SetUrl(url: *mut IUniformResourceLocatorA, pcszURL: LPCSTR, dwInFlags: DWORD) -> HRESULT {
    TRACE!("(%p, %s, 0x%lx)\n", url, debugstr_a(pcszURL), dwInFlags);
    let mut newURL: *mut WCHAR = core::ptr::null_mut();
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);
    if dwInFlags != 0 {
        FIXME!("ignoring unsupported flags 0x%lx\n", dwInFlags);
    }
    if !pcszURL.is_null() {
        newURL = co_strdupAtoW(pcszURL);
        if newURL.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    CoTaskMemFree((*This).url as LPVOID);
    (*This).url = newURL;
    (*This).isDirty = (TRUE as u8);
    return S_OK;
}
unsafe extern "system" fn UniformResourceLocatorA_GetUrl(
    url: *mut IUniformResourceLocatorA,
    ppszURL: *mut LPSTR,
) -> HRESULT {
    TRACE!("(%p, %p)\n", url, ppszURL);
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);

    if (*This).url.is_null() {
        *ppszURL = core::ptr::null_mut();
        return S_FALSE;
    }

    *ppszURL = co_strdupWtoA((*This).url as LPCWSTR);
    if (*ppszURL).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
unsafe extern "system" fn UniformResourceLocatorA_InvokeCommand(url: *mut IUniformResourceLocatorA, pCommandInfo: PURLINVOKECOMMANDINFOA) -> HRESULT {
    let mut wideCommandInfo: URLINVOKECOMMANDINFOW = core::mem::zeroed();
    let mut len: i32;
    let mut wideVerb: *mut WCHAR;
    let mut res: HRESULT;
    let This: *mut InternetShortcut = impl_from_IUniformResourceLocatorA(url);

    wideCommandInfo.dwcbSize = core::mem::size_of::<URLINVOKECOMMANDINFOW>() as DWORD;
    wideCommandInfo.dwFlags = (*pCommandInfo).dwFlags;
    wideCommandInfo.hwndParent = (*pCommandInfo).hwndParent;

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*pCommandInfo).pcszVerb,
        -1 as i32,
        core::ptr::null_mut(),
        0 as i32,
    );
    wideVerb = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*pCommandInfo).pcszVerb,
        -1 as i32,
        wideVerb as LPWSTR,
        len,
    );

    wideCommandInfo.pcszVerb = wideVerb as LPCWSTR;

    res = UniformResourceLocatorW_InvokeCommand(
        core::ptr::addr_of_mut!((*This).IUniformResourceLocatorW_iface),
        core::ptr::addr_of_mut!(wideCommandInfo),
    );
    free(wideVerb as *mut core::ffi::c_void);

    res
}
unsafe extern "system" fn PersistFile_QueryInterface(
    pFile: *mut IPersistFile,
    riid: REFIID,
    ppvObject: *mut PVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", pFile, debugstr_guid(riid), ppvObject);
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    return Unknown_QueryInterface(This, riid, ppvObject);
}

unsafe extern "system" fn PersistFile_AddRef(pFile: *mut IPersistFile) -> ULONG {
    TRACE!("(%p)\n", pFile);
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    return Unknown_AddRef(This);
}
unsafe extern "system" fn PersistFile_Release(pFile: *mut IPersistFile) -> ULONG {
    TRACE!("(%p)\n", pFile);
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    return Unknown_Release(This);
}
unsafe extern "system" fn PersistFile_GetClassID(pFile: *mut IPersistFile, pClassID: *mut CLSID) -> HRESULT {
    TRACE!("(%p, %p)\n", pFile, pClassID);
    *pClassID = CLSID_InternetShortcut;
    return S_OK;
}

unsafe extern "system" fn PersistFile_IsDirty(pFile: *mut IPersistFile) -> HRESULT {
    TRACE!("(%p)\n", pFile);
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    return if (*This).isDirty != 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn get_profile_string(
    lpAppName: LPCWSTR,
    lpKeyName: LPCWSTR,
    lpFileName: LPCWSTR,
    rString: *mut *mut WCHAR,
) -> HRESULT {
    let mut r: DWORD = 0;
    let mut len: DWORD = 128;
    let mut buffer: *mut WCHAR;

    *rString = core::ptr::null_mut();
    buffer = CoTaskMemAlloc((len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
    if buffer.is_null() {
        return E_OUTOFMEMORY;
    }

    r = GetPrivateProfileStringW(lpAppName, lpKeyName, core::ptr::null(), buffer, len, lpFileName);
    while r == len.wrapping_sub(1) {
        let mut realloc_buf: *mut WCHAR;

        len = len.wrapping_mul(2);
        realloc_buf = CoTaskMemRealloc(buffer as LPVOID, (len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
        if realloc_buf.is_null() {
            CoTaskMemFree(buffer as LPVOID);
            return E_OUTOFMEMORY;
        }
        buffer = realloc_buf;

        r = GetPrivateProfileStringW(lpAppName, lpKeyName, core::ptr::null(), buffer, len, lpFileName);
    }

    *rString = buffer;
    if r != 0 { S_OK } else { E_FAIL }
}

unsafe extern "system" fn PersistFile_Load(pFile: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT {
    static mut str_header: [u16; 17] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0053, 0x0068,
    0x006F, 0x0072, 0x0074, 0x0063, 0x0075, 0x0074, 0x0000,
];
    static mut str_URL: [u16; 4] = [0x0055u16, 0x0052, 0x004C, 0x0000];
    static mut str_iconfile: [u16; 9] = [0x0069u16, 0x0063, 0x006F, 0x006E, 0x0066, 0x0069, 0x006C, 0x0065, 0x0000];
    static mut str_iconindex: [u16; 10] = [0x0069u16, 0x0063, 0x006F, 0x006E, 0x0069, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000];
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut pPropStg: *mut IPropertyStorage = core::ptr::null_mut();
    let mut iconfile: *mut WCHAR = core::ptr::null_mut();
    let mut iconindexstring: *mut WCHAR = core::ptr::null_mut();

    if dwMode != 0 {
        FIXME!("ignoring unimplemented mode 0x%lx\n", dwMode);
    }

    filename = co_strdupW(pszFileName);
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = get_profile_string(&raw const str_header as *const WCHAR, &raw const str_URL as *const WCHAR, pszFileName, &raw mut url);
    if hr < 0 {
        CoTaskMemFree((filename).cast());
        return hr;
    }

    hr = IPropertySetStorage_Open(
        (*This).property_set_storage,
        &raw const FMTID_Intshcut,
        STGM_READWRITE | STGM_SHARE_EXCLUSIVE,
        &raw mut pPropStg,
    );
    if hr < 0 {
        CoTaskMemFree((filename).cast());
        CoTaskMemFree((url).cast());
        return hr;
    }

    CoTaskMemFree(((*This).currentFile).cast());
    (*This).currentFile = filename;
    CoTaskMemFree(((*This).url).cast());
    (*This).url = url;
    (*This).isDirty = (FALSE as u8);

    // Read iconfile and iconindex; absence is not a failure.
    if get_profile_string(&raw const str_header as *const WCHAR, &raw const str_iconfile as *const WCHAR, pszFileName, &raw mut iconfile) == S_OK {
        let mut ps: PROPSPEC = core::mem::zeroed();
        let mut pv: PROPVARIANT = core::mem::zeroed();
        ps.ulKind = PRSPEC_PROPID;
        ps.__bindgen_anon_1.propid = PID_IS_ICONFILE;
        pv.vt = VT_LPWSTR;
        pv.__bindgen_anon_1.pwszVal = iconfile;
        hr = IPropertyStorage_WriteMultiple(pPropStg, 1, &raw mut ps, &raw mut pv, 0);
        if hr < 0 {
            TRACE!("Failed to store the iconfile to our property storage.  hr = 0x%lx\n", hr);
        }
    }
    CoTaskMemFree((iconfile).cast());

    if get_profile_string(&raw const str_header as *const WCHAR, &raw const str_iconindex as *const WCHAR, pszFileName, &raw mut iconindexstring) == S_OK {
        let mut iconindex: i32;
        let mut ps: PROPSPEC = core::mem::zeroed();
        let mut pv: PROPVARIANT = core::mem::zeroed();
        iconindex = wcstol(iconindexstring, core::ptr::null_mut(), 10) as i32;
        ps.ulKind = PRSPEC_PROPID;
        ps.__bindgen_anon_1.propid = PID_IS_ICONINDEX;
        pv.vt = (VT_I4 as u16);
        pv.__bindgen_anon_1.iVal = iconindex as i16;
        hr = IPropertyStorage_WriteMultiple(pPropStg, 1, &raw mut ps, &raw mut pv, 0);
        if hr < 0 {
            TRACE!("Failed to store the iconindex to our property storage.  hr = 0x%lx\n", hr);
        }
    }
    CoTaskMemFree((iconindexstring).cast());

    IPropertyStorage_Release(pPropStg);
    return hr;
}
unsafe extern "system" fn PersistFile_Save(
    pFile: *mut IPersistFile,
    pszFileName: LPCOLESTR,
    fRemember: BOOL,
) -> HRESULT {
    TRACE!("(%p, %s, %d)\n", pFile, debugstr_w(pszFileName), fRemember);
    let mut hr: HRESULT = S_OK;
    let mut len: INT;
    let mut url: *mut CHAR;
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);

    if !pszFileName.is_null() && fRemember != 0 {
        let oldFile: LPOLESTR = (*This).currentFile;
        (*This).currentFile = co_strdupW(pszFileName) as LPOLESTR;
        if (*This).currentFile.is_null() {
            (*This).currentFile = oldFile;
            return E_OUTOFMEMORY;
        }
        CoTaskMemFree(oldFile as LPVOID);
    }
    if (*This).url.is_null() {
        return E_FAIL;
    }

    len = WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        (*This).url as LPCWSTR,
        -1,
        ::core::ptr::null_mut::<CHAR>(),
        0,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as INT;
    url = malloc(len as size_t) as *mut CHAR;
    if !url.is_null() {
        let mut file: HANDLE;
        WideCharToMultiByte(
            CP_UTF8 as UINT,
            0 as DWORD,
            (*This).url as LPCWSTR,
            -1,
            url as LPSTR,
            len as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        file = CreateFileW(
            pszFileName as LPCWSTR,
            GENERIC_WRITE as DWORD,
            FILE_SHARE_READ as DWORD,
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            CREATE_ALWAYS as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            NULL,
        );
        if file != INVALID_HANDLE_VALUE {
            static str_header: [u8; 19] = *b"[InternetShortcut]\0";
            static str_URL: [u8; 5] = *b"URL=\0";
            static str_ICONFILE: [u8; 10] = *b"ICONFILE=\0";
            static str_eol: [u8; 3] = *b"\r\n\0";
            let mut bytesWritten: DWORD = 0;
            let mut iconfile: *mut ::core::ffi::c_char;
            let mut pPropStgRead: *mut IPropertyStorage = core::ptr::null_mut();
            let mut ps: [PROPSPEC; 2] = core::mem::zeroed();
            let mut pvread: [PROPVARIANT; 2] = core::mem::zeroed();
            ps[0 as usize].ulKind = PRSPEC_PROPID as ULONG;
            ps[0 as usize].__bindgen_anon_1.propid = PID_IS_ICONFILE as PROPID;
            ps[1 as usize].ulKind = PRSPEC_PROPID as ULONG;
            ps[1 as usize].__bindgen_anon_1.propid = PID_IS_ICONINDEX as PROPID;

            WriteFile(
                file,
                str_header.as_ptr() as LPCVOID,
                (str_header.len() - 1) as DWORD,
                &mut bytesWritten,
                ::core::ptr::null_mut::<_OVERLAPPED>(),
            );
            WriteFile(
                file,
                str_eol.as_ptr() as LPCVOID,
                (str_eol.len() - 1) as DWORD,
                &mut bytesWritten,
                ::core::ptr::null_mut::<_OVERLAPPED>(),
            );
            WriteFile(
                file,
                str_URL.as_ptr() as LPCVOID,
                (str_URL.len() - 1) as DWORD,
                &mut bytesWritten,
                ::core::ptr::null_mut::<_OVERLAPPED>(),
            );
            WriteFile(
                file,
                url as LPCVOID,
                lstrlenA(url as LPCSTR) as DWORD,
                &mut bytesWritten,
                ::core::ptr::null_mut::<_OVERLAPPED>(),
            );
            WriteFile(
                file,
                str_eol.as_ptr() as LPCVOID,
                (str_eol.len() - 1) as DWORD,
                &mut bytesWritten,
                ::core::ptr::null_mut::<_OVERLAPPED>(),
            );

            hr = IPropertySetStorage_Open(
                (*This).property_set_storage,
                &FMTID_Intshcut,
                (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
                &mut pPropStgRead,
            );
            if hr >= 0 {
                hr = IPropertyStorage_ReadMultiple(
                    pPropStgRead,
                    2 as ULONG,
                    ps.as_mut_ptr() as *const PROPSPEC,
                    pvread.as_mut_ptr(),
                );
                if hr == S_FALSE {
                    /* None of the properties are present, that's ok */
                    hr = S_OK;
                    IPropertyStorage_Release(pPropStgRead);
                } else if hr >= 0 {
                    let mut indexString: [::core::ffi::c_char; 50] = [0; 50];
                    len = WideCharToMultiByte(
                        CP_UTF8 as UINT,
                        0 as DWORD,
                        pvread[0 as usize].__bindgen_anon_1.pwszVal as LPCWSTR,
                        -1,
                        ::core::ptr::null_mut::<CHAR>(),
                        0,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as INT;
                    iconfile = malloc(len as size_t) as *mut ::core::ffi::c_char;
                    if !iconfile.is_null() {
                        WideCharToMultiByte(
                            CP_UTF8 as UINT,
                            0 as DWORD,
                            pvread[0 as usize].__bindgen_anon_1.pwszVal as LPCWSTR,
                            -1,
                            iconfile as LPSTR,
                            len as ::core::ffi::c_int,
                            ::core::ptr::null::<CHAR>(),
                            ::core::ptr::null_mut::<BOOL>(),
                        );
                        WriteFile(
                            file,
                            str_ICONFILE.as_ptr() as LPCVOID,
                            lstrlenA(str_ICONFILE.as_ptr() as LPCSTR) as DWORD,
                            &mut bytesWritten,
                            ::core::ptr::null_mut::<_OVERLAPPED>(),
                        );
                        WriteFile(
                            file,
                            iconfile as LPCVOID,
                            lstrlenA(iconfile as LPCSTR) as DWORD,
                            &mut bytesWritten,
                            ::core::ptr::null_mut::<_OVERLAPPED>(),
                        );
                        WriteFile(
                            file,
                            str_eol.as_ptr() as LPCVOID,
                            lstrlenA(str_eol.as_ptr() as LPCSTR) as DWORD,
                            &mut bytesWritten,
                            ::core::ptr::null_mut::<_OVERLAPPED>(),
                        );
                        free(iconfile as *mut ::core::ffi::c_void);
                    }

                    sprintf(
                        indexString.as_mut_ptr(),
                        b"ICONINDEX=%d\0".as_ptr() as *const ::core::ffi::c_char,
                        pvread[1 as usize].__bindgen_anon_1.iVal as ::core::ffi::c_int,
                    );
                    WriteFile(
                        file,
                        indexString.as_ptr() as LPCVOID,
                        lstrlenA(indexString.as_ptr() as LPCSTR) as DWORD,
                        &mut bytesWritten,
                        ::core::ptr::null_mut::<_OVERLAPPED>(),
                    );
                    WriteFile(
                        file,
                        str_eol.as_ptr() as LPCVOID,
                        lstrlenA(str_eol.as_ptr() as LPCSTR) as DWORD,
                        &mut bytesWritten,
                        ::core::ptr::null_mut::<_OVERLAPPED>(),
                    );

                    IPropertyStorage_Release(pPropStgRead);
                    PropVariantClear(&mut pvread[0 as usize]);
                    PropVariantClear(&mut pvread[1 as usize]);
                } else {
                    /* Unable to read properties. */
                }
            } else {
                /* Unable to get the IPropertyStorage. */
            }

            CloseHandle(file);
            if pszFileName.is_null() || fRemember != 0 {
                (*This).isDirty = FALSE as BOOLEAN;
            }
            StartLinkProcessor(pszFileName);
        } else {
            hr = E_FAIL;
        }
        free(url as *mut ::core::ffi::c_void);
    } else {
        hr = E_OUTOFMEMORY;
    }

    return hr;
}
unsafe extern "system" fn PersistFile_SaveCompleted(
    pFile: *mut IPersistFile,
    pszFileName: LPCOLESTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", pFile, pszFileName);
    E_NOTIMPL
}
unsafe extern "system" fn PersistFile_GetCurFile(pFile: *mut IPersistFile, ppszFileName: *mut LPOLESTR) -> HRESULT {
    TRACE!("(%p, %p)\n", pFile, ppszFileName);
    let mut hr: HRESULT = S_OK;
    let This: *mut InternetShortcut = impl_from_IPersistFile(pFile);
    if (*This).currentFile.is_null() {
        *ppszFileName = core::ptr::null_mut();
    } else {
        *ppszFileName = co_strdupW((*This).currentFile as LPCWSTR) as LPOLESTR;
        if (*ppszFileName).is_null() {
            hr = E_OUTOFMEMORY;
        }
    }
    hr
}

unsafe extern "system" fn PropertySetStorage_QueryInterface(iface: *mut IPropertySetStorage, riid: *const IID, ppvObject: *mut PVOID) -> HRESULT {
    TRACE!("(%p)\n", iface);
    let mut This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);
    return Unknown_QueryInterface(This, riid, ppvObject);
}
unsafe extern "system" fn PropertySetStorage_AddRef(iface: *mut IPropertySetStorage) -> ULONG {
    TRACE!("(%p)\n", iface);
    let This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);
    return Unknown_AddRef(This);
}

unsafe extern "system" fn PropertySetStorage_Release(iface: *mut IPropertySetStorage) -> ULONG {
    TRACE!("(%p)\n", iface);
    let This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);
    return Unknown_Release(This);
}
unsafe extern "system" fn PropertySetStorage_Create(
    iface: *mut IPropertySetStorage,
    rfmtid: *const FMTID,
    pclsid: *const CLSID,
    grfFlags: DWORD,
    grfMode: DWORD,
    ppprstg: *mut *mut IPropertyStorage,
) -> HRESULT {
    TRACE!("(%s, %p, 0x%lx, 0x%lx, %p)\n", debugstr_guid(rfmtid), pclsid, grfFlags, grfMode, ppprstg);
    let This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);

    return IPropertySetStorage_Create(
        (*This).property_set_storage,
        rfmtid,
        pclsid,
        grfFlags,
        grfMode,
        ppprstg,
    );
}
unsafe extern "system" fn PropertySetStorage_Open(
    iface: *mut IPropertySetStorage,
    rfmtid: *const FMTID,
    mut grfMode: DWORD,
    ppprstg: *mut *mut IPropertyStorage,
) -> HRESULT {
    TRACE!("(%s, 0x%lx, %p)\n", debugstr_guid(rfmtid), grfMode, ppprstg);
    const STGM_ACCESS_MASK: DWORD = 0x0000000f;
    let This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);

    /* ole32 doesn't like STGM_WRITE */
    if (grfMode & STGM_ACCESS_MASK) == STGM_WRITE {
        grfMode = (grfMode & !STGM_ACCESS_MASK) | STGM_READWRITE;
    }

    /* Note:  The |STGM_SHARE_EXCLUSIVE is to cope with a bug in the implementation.  Should be fixed in ole32. */
    return IPropertySetStorage_Open(
        (*This).property_set_storage,
        rfmtid,
        grfMode | STGM_SHARE_EXCLUSIVE,
        ppprstg,
    );
}
unsafe extern "system" fn PropertySetStorage_Delete(iface: *mut IPropertySetStorage, rfmtid: REFFMTID) -> HRESULT {
    TRACE!("(%s)\n", debugstr_guid(rfmtid));
    let This: *mut InternetShortcut = impl_from_IPropertySetStorage(iface);

    return IPropertySetStorage_Delete((*This).property_set_storage, rfmtid);
}
unsafe extern "system" fn PropertySetStorage_Enum(
    iface: *mut IPropertySetStorage,
    ppenum: *mut *mut IEnumSTATPROPSETSTG,
) -> HRESULT {
    FIXME!("(%p): stub\n", ppenum);
    E_NOTIMPL
}

unsafe extern "C" fn create_shortcut() -> *mut InternetShortcut {
    let mut newshortcut: *mut InternetShortcut = calloc(1, ::core::mem::size_of::<InternetShortcut>()) as *mut InternetShortcut;
    if !newshortcut.is_null() {
        let mut hr: HRESULT;
        let mut dummy: *mut IPropertyStorage = core::ptr::null_mut();

        (*newshortcut).IUniformResourceLocatorA_iface.lpVtbl = &uniformResourceLocatorAVtbl as *const _;
        (*newshortcut).IUniformResourceLocatorW_iface.lpVtbl = &uniformResourceLocatorWVtbl as *const _;
        (*newshortcut).IPersistFile_iface.lpVtbl = &persistFileVtbl as *const _;
        (*newshortcut).IPropertySetStorage_iface.lpVtbl = &propertySetStorageVtbl as *const _;
        (*newshortcut).refCount = 1;
        hr = StgCreateStorageEx(
            core::ptr::null(),
            STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE | STGM_DELETEONRELEASE,
            STGFMT_STORAGE,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &IID_IPropertySetStorage,
            &mut (*newshortcut).property_set_storage as *mut _ as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            free((newshortcut).cast());
            return core::ptr::null_mut();
        }

        hr = IPropertySetStorage_Create(
            (*newshortcut).property_set_storage,
            &FMTID_Intshcut,
            core::ptr::null(),
            PROPSETFLAG_DEFAULT,
            STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE,
            &mut dummy,
        );
        if hr < 0 {
            IPropertySetStorage_Release((*newshortcut).property_set_storage);
            free((newshortcut).cast());
            return core::ptr::null_mut();
        }
        IPropertyStorage_Release(dummy);
    }

    newshortcut
}
#[no_mangle]
pub unsafe extern "system" fn InternetShortcut_Create(iface: *mut IClassFactory, outer: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", outer, debugstr_guid(riid), ppv);
    let mut This: *mut InternetShortcut;
    let mut hres: HRESULT;

    *ppv = core::ptr::null_mut();

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    This = create_shortcut();
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = Unknown_QueryInterface(This, riid, ppv as *mut PVOID);
    Unknown_Release(This);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn OpenURL(
    hWnd: HWND,
    hInst: HINSTANCE,
    lpcstrUrl: LPCSTR,
    nShowCmd: i32,
) {
    let mut shortcut: *mut InternetShortcut = core::ptr::null_mut();
    let mut urlfilepath: *mut WCHAR = core::ptr::null_mut();
    let mut len: i32 = 0;

    shortcut = create_shortcut();

    if shortcut.is_null() {
        return;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        lpcstrUrl,
        -1,
        core::ptr::null_mut(),
        0,
    );
    urlfilepath = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP,
        0,
        lpcstrUrl,
        -1,
        urlfilepath,
        len,
    );

    if IPersistFile_Load(
        &raw mut (*shortcut).IPersistFile_iface,
        urlfilepath,
        0,
    ) >= 0
    {
        let mut ici: URLINVOKECOMMANDINFOW = core::mem::zeroed();

        memset(
            &raw mut ici as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<URLINVOKECOMMANDINFOW>(),
        );
        ici.dwcbSize = core::mem::size_of::<URLINVOKECOMMANDINFOW>() as DWORD;
        ici.dwFlags = IURL_INVOKECOMMAND_FL_USE_DEFAULT_VERB;
        ici.hwndParent = hWnd;

        if UniformResourceLocatorW_InvokeCommand(
            &raw mut (*shortcut).IUniformResourceLocatorW_iface,
            &raw mut ici as PURLINVOKECOMMANDINFOW,
        ) < 0
        {
            TRACE!(
                "failed to open URL: %s\n",
                debugstr_a(lpcstrUrl)
            );
        }
    }

    free(urlfilepath as *mut core::ffi::c_void);
    Unknown_Release(shortcut);
}

// COM vtable tables — generated from intshcut.c by vtbl_gen.py
/// intshcut.c:750 `static const IUniformResourceLocatorWVtbl uniformResourceLocatorWVtbl`  (slot order: rust:types_amd64.rs)
pub static uniformResourceLocatorWVtbl: IUniformResourceLocatorWVtbl = IUniformResourceLocatorWVtbl {
    QueryInterface: Some(UniformResourceLocatorW_QueryInterface),
    AddRef: Some(UniformResourceLocatorW_AddRef),
    Release: Some(UniformResourceLocatorW_Release),
    SetURL: Some(UniformResourceLocatorW_SetUrl),
    GetURL: Some(UniformResourceLocatorW_GetUrl),
    InvokeCommand: Some(UniformResourceLocatorW_InvokeCommand),
};

/// intshcut.c:759 `static const IUniformResourceLocatorAVtbl uniformResourceLocatorAVtbl`  (slot order: rust:types_amd64.rs)
pub static uniformResourceLocatorAVtbl: IUniformResourceLocatorAVtbl = IUniformResourceLocatorAVtbl {
    QueryInterface: Some(UniformResourceLocatorA_QueryInterface),
    AddRef: Some(UniformResourceLocatorA_AddRef),
    Release: Some(UniformResourceLocatorA_Release),
    SetURL: Some(UniformResourceLocatorA_SetUrl),
    GetURL: Some(UniformResourceLocatorA_GetUrl),
    InvokeCommand: Some(UniformResourceLocatorA_InvokeCommand),
};

/// intshcut.c:768 `static const IPersistFileVtbl persistFileVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persistFileVtbl: IPersistFileVtbl = IPersistFileVtbl {
    QueryInterface: Some(PersistFile_QueryInterface),
    AddRef: Some(PersistFile_AddRef),
    Release: Some(PersistFile_Release),
    GetClassID: Some(PersistFile_GetClassID),
    IsDirty: Some(PersistFile_IsDirty),
    Load: Some(PersistFile_Load),
    Save: Some(PersistFile_Save),
    SaveCompleted: Some(PersistFile_SaveCompleted),
    GetCurFile: Some(PersistFile_GetCurFile),
};

/// intshcut.c:780 `static const IPropertySetStorageVtbl propertySetStorageVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static propertySetStorageVtbl: IPropertySetStorageVtbl = IPropertySetStorageVtbl {
    QueryInterface: Some(PropertySetStorage_QueryInterface),
    AddRef: Some(PropertySetStorage_AddRef),
    Release: Some(PropertySetStorage_Release),
    Create: Some(PropertySetStorage_Create),
    Open: Some(PropertySetStorage_Open),
    Delete: Some(PropertySetStorage_Delete),
    Enum: Some(PropertySetStorage_Enum),
};
