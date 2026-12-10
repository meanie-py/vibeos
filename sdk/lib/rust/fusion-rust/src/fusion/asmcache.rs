use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut cache_mutex_nameW: [WCHAR; 28] = [
    '_' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'H' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IAssemblyCacheImpl {
    pub IAssemblyCache_iface: IAssemblyCache,
    pub ref_: LONG,
    pub lock: HANDLE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IAssemblyCacheItemImpl {
    pub IAssemblyCacheItem_iface: IAssemblyCacheItem,
    pub ref_: LONG,
}


unsafe extern "C" fn create_full_path(mut path: LPCWSTR) -> BOOL {
    let mut new_path: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = TRUE as BOOL;
    let mut len: ::core::ffi::c_int = 0;
    new_path = malloc(
        ((lstrlenW(path) + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if new_path.is_null() {
        return FALSE as BOOL;
    }
    lstrcpyW(new_path, path);
    loop {
        len = lstrlenW(new_path as LPCWSTR);
        if !(len != 0
            && *new_path.offset((len - 1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int
                == '\\' as i32)
        {
            break;
        }
        *new_path.offset((len - 1 as ::core::ffi::c_int) as isize) =
            0 as WCHAR;
    }
    while CreateDirectoryW(
        new_path as LPCWSTR,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
    ) == 0
    {
        let mut slash: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
        let mut last_error: DWORD = GetLastError();
        if last_error == ERROR_ALREADY_EXISTS as DWORD {
            break;
        }
        if last_error != ERROR_PATH_NOT_FOUND as DWORD {
            ret = FALSE as BOOL;
            break;
        } else {
            slash = wcsrchr(new_path as *const wchar_t, '\\' as i32 as wchar_t)
                as LPWSTR;
            if slash.is_null() {
                ret = FALSE as BOOL;
                break;
            } else {
                len = slash.offset_from(new_path) as ::core::ffi::c_longlong
                    as ::core::ffi::c_int;
                *new_path.offset(len as isize) = 0 as WCHAR;
                if create_full_path(new_path as LPCWSTR) == 0 {
                    ret = FALSE as BOOL;
                    break;
                } else {
                    *new_path.offset(len as isize) = '\\' as i32 as WCHAR;
                }
            }
        }
    }
    free(new_path as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn get_assembly_directory(
    dir: LPWSTR,
    size: DWORD,
    version: *const ::core::ffi::c_char,
    architecture: PEKIND,
) -> BOOL {
    static dotnet: [u16; 16] = [
    0x005Cu16, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074,
    0x002E, 0x004E, 0x0045, 0x0054, 0x005C, 0x0000,
];
    static gac: [u16; 14] = [
    0x005Cu16, 0x0061, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x005C,
    0x0047, 0x0041, 0x0043, 0x0000,
];
    static msil: [u16; 6] = [0x005Fu16, 0x004D, 0x0053, 0x0049, 0x004C, 0x0000];
    static x86: [u16; 4] = [0x005Fu16, 0x0033, 0x0032, 0x0000];
    static amd64: [u16; 4] = [0x005Fu16, 0x0036, 0x0034, 0x0000];
    let mut len: DWORD = GetWindowsDirectoryW(dir, size) as DWORD;

    // C: `if (!strcmp(version, "v4.0.30319"))`, i.e. EQUAL: the 4.0 GAC lives under
    // Microsoft.NET\assembly. The translation had `!(.. == 0)`, sending every other CLR
    // version there and 4.0 to the old windows\assembly GAC.
    if strcmp(version, b"v4.0.30319\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        lstrcpyW(dir.offset(len as isize), core::ptr::addr_of!(dotnet) as LPCWSTR);
        len += (ARRAY_SIZE!(dotnet) - 1) as DWORD;
        lstrcpyW(
            dir.offset(len as isize),
            (core::ptr::addr_of!(gac) as *const u16).offset(1 as isize),
        );
        len += (ARRAY_SIZE!(gac) - 2) as DWORD;
    } else {
        lstrcpyW(dir.offset(len as isize), core::ptr::addr_of!(gac) as LPCWSTR);
        len += (ARRAY_SIZE!(gac) - 1) as DWORD;
    }
    match architecture as ::core::ffi::c_uint {
        0 => {}
        1 => {
            lstrcpyW(dir.offset(len as isize), core::ptr::addr_of!(msil) as LPCWSTR);
        }
        2 => {
            lstrcpyW(dir.offset(len as isize), core::ptr::addr_of!(x86) as LPCWSTR);
        }
        4 => {
            lstrcpyW(dir.offset(len as isize), core::ptr::addr_of!(amd64) as LPCWSTR);
        }
        _ => {
            WARN!("unhandled architecture %u\n", architecture);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IAssemblyCache(iface: *mut IAssemblyCache) -> *mut IAssemblyCacheImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IAssemblyCacheImpl, IAssemblyCache_iface)) as *mut IAssemblyCacheImpl;
}

unsafe extern "system" fn IAssemblyCacheImpl_QueryInterface(
    iface: *mut IAssemblyCache,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);

    *ppobj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IAssemblyCache))) != 0)
    {
        IAssemblyCache_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IAssemblyCache_iface) as LPVOID;
        return S_OK;
    }

    WARN!(
        "(%p, %s, %p): not found\n",
        This,
        debugstr_guid(riid),
        ppobj
    );
    return E_NOINTERFACE;
}
unsafe extern "system" fn IAssemblyCacheImpl_AddRef(iface: *mut IAssemblyCache) -> ULONG {
    let mut This: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);
    let mut refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_sub(1 as ULONG));

    return refCount;
}

unsafe extern "system" fn IAssemblyCacheImpl_Release(iface: *mut IAssemblyCache) -> ULONG {
    let mut cache: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);
    let mut refCount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*cache).ref_)) as ULONG;

    TRACE!("(%p)->(ref before = %lu)\n", cache, refCount.wrapping_add(1 as ULONG));

    if refCount == 0 {
        CloseHandle((*cache).lock);
        free(cache as *mut core::ffi::c_void);
    }
    return refCount;
}

unsafe extern "C" fn cache_lock(cache: *mut IAssemblyCacheImpl) {
    WaitForSingleObject((*cache).lock, INFINITE as DWORD);
}

unsafe extern "C" fn cache_unlock(cache: *mut IAssemblyCacheImpl) {
    ReleaseMutex((*cache).lock);
}

unsafe extern "system" fn IAssemblyCacheImpl_UninstallAssembly(
    iface: *mut IAssemblyCache,
    dwFlags: DWORD,
    pszAssemblyName: LPCWSTR,
    pRefData: LPCFUSION_INSTALL_REFERENCE,
    pulDisposition: *mut ULONG,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let cache: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);
    let mut asmname: *mut IAssemblyName = core::ptr::null_mut();
    let mut next: *mut IAssemblyName = core::ptr::null_mut();
    let mut asmenum: *mut IAssemblyEnum = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut disp: ULONG = 0;
    let mut len: DWORD = 0;

    if !pRefData.is_null() {
        return E_NOTIMPL;
    }
    hr = CreateAssemblyNameObject(
        core::ptr::addr_of_mut!(asmname),
        pszAssemblyName,
        CANOF_PARSE_DISPLAY_NAME,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    cache_lock(cache);

    'done: {
        hr = CreateAssemblyEnum(
            core::ptr::addr_of_mut!(asmenum),
            core::ptr::null_mut(),
            asmname,
            ASM_CACHE_GAC,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'done;
        }

        hr = IAssemblyEnum_GetNextAssembly(
            asmenum,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(next),
            0,
        );
        if hr == S_FALSE {
            if !pulDisposition.is_null() {
                *pulDisposition = IASSEMBLYCACHE_UNINSTALL_DISPOSITION_ALREADY_UNINSTALLED;
            }
            break 'done;
        }
        hr = IAssemblyName_GetPath(
            next,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(len),
        );
        if hr != HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER) {
            break 'done;
        }

        path = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if path.is_null() {
            hr = E_OUTOFMEMORY;
            break 'done;
        }
        hr = IAssemblyName_GetPath(
            next,
            path,
            core::ptr::addr_of_mut!(len),
        );
        if hr < 0 {
            break 'done;
        }

        if DeleteFileW(path as LPCWSTR) != 0 {
            p = wcsrchr(path, '\\' as WCHAR) as *mut WCHAR;
            if !p.is_null() {
                *p = 0;
                RemoveDirectoryW(path as LPCWSTR);
                p = wcsrchr(path, '\\' as WCHAR) as *mut WCHAR;
                if !p.is_null() {
                    *p = 0;
                    RemoveDirectoryW(path as LPCWSTR);
                }
            }
            disp = IASSEMBLYCACHE_UNINSTALL_DISPOSITION_UNINSTALLED;
            hr = S_OK;
        } else {
            disp = IASSEMBLYCACHE_UNINSTALL_DISPOSITION_ALREADY_UNINSTALLED;
            hr = S_FALSE;
        }
        if !pulDisposition.is_null() {
            *pulDisposition = disp;
        }
    }

    IAssemblyName_Release(asmname);
    if !next.is_null() {
        IAssemblyName_Release(next);
    }
    if !asmenum.is_null() {
        IAssemblyEnum_Release(asmenum);
    }
    free(path as *mut core::ffi::c_void);
    cache_unlock(cache);
    return hr;
}

unsafe extern "system" fn IAssemblyCacheImpl_QueryAssemblyInfo(
    iface: *mut IAssemblyCache,
    dwFlags: DWORD,
    pszAssemblyName: LPCWSTR,
    pAsmInfo: *mut ASSEMBLY_INFO,
) -> HRESULT {
    let cache: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);
    let mut asmname: *mut IAssemblyName = core::ptr::null_mut();
    let mut next: *mut IAssemblyName = core::ptr::null_mut();
    let mut asmenum: *mut IAssemblyEnum = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p, %ld, %s, %p)\n",
        iface,
        dwFlags,
        debugstr_w(pszAssemblyName),
        pAsmInfo
    );

    if !pAsmInfo.is_null() {
        if (*pAsmInfo).cbAssemblyInfo == 0 {
            (*pAsmInfo).cbAssemblyInfo =
                core::mem::size_of::<ASSEMBLY_INFO>() as ULONG;
        } else if (*pAsmInfo).cbAssemblyInfo as usize
            != core::mem::size_of::<ASSEMBLY_INFO>() as usize
        {
            return E_INVALIDARG;
        }
    }

    hr = CreateAssemblyNameObject(
        core::ptr::addr_of_mut!(asmname),
        pszAssemblyName,
        CANOF_PARSE_DISPLAY_NAME as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    cache_lock(cache);

    hr = CreateAssemblyEnum(
        core::ptr::addr_of_mut!(asmenum),
        core::ptr::null_mut(),
        asmname,
        ASM_CACHE_GAC as DWORD,
        core::ptr::null_mut(),
    );

    'done: {
        if hr < 0 {
            break 'done;
        }

        loop {
            hr = IAssemblyEnum_GetNextAssembly(
                asmenum,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(next),
                0 as DWORD,
            );
            if hr != S_OK {
                hr = HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND as ULONG);
                break 'done;
            }
            hr = IAssemblyName_IsEqual(asmname, next, ASM_CMPF_IL_ALL as DWORD);
            if hr == S_OK {
                break;
            }
        }

        if pAsmInfo.is_null() {
            break 'done;
        }

        hr = IAssemblyName_GetPath(
            next,
            (*pAsmInfo).pszCurrentAssemblyPathBuf,
            core::ptr::addr_of_mut!((*pAsmInfo).cchBuf),
        );

        (*pAsmInfo).dwAssemblyFlags = ASSEMBLYINFO_FLAG_INSTALLED as DWORD;
    }

    IAssemblyName_Release(asmname);
    if !next.is_null() {
        IAssemblyName_Release(next);
    }
    if !asmenum.is_null() {
        IAssemblyEnum_Release(asmenum);
    }
    cache_unlock(cache);
    return hr;
}

unsafe extern "system" fn IAssemblyCacheImpl_CreateAssemblyCacheItem(
    iface: *mut IAssemblyCache,
    dwFlags: DWORD,
    pvReserved: PVOID,
    ppAsmItem: *mut *mut IAssemblyCacheItem,
    pszAssemblyName: LPCWSTR,
) -> HRESULT {
    let mut item: *mut IAssemblyCacheItemImpl = core::ptr::null_mut::<IAssemblyCacheItemImpl>();
    WINE_FIXME!("(%p, %ld, %p, %p, %s) semi-stub!\n", iface, dwFlags, pvReserved, ppAsmItem, debugstr_w(pszAssemblyName as *const WCHAR));
    if ppAsmItem.is_null() {
        return E_INVALIDARG;
    }
    *ppAsmItem = core::ptr::null_mut::<IAssemblyCacheItem>();
    item = malloc(core::mem::size_of::<IAssemblyCacheItemImpl>() as size_t)
        as *mut IAssemblyCacheItemImpl;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }
    (*item).IAssemblyCacheItem_iface.lpVtbl = &raw const AssemblyCacheItemVtbl;
    (*item).ref_ = 1;
    *ppAsmItem = &raw mut (*item).IAssemblyCacheItem_iface;
    return S_OK;
}
unsafe extern "system" fn IAssemblyCacheImpl_CreateAssemblyScavenger(
    iface: *mut IAssemblyCache,
    ppUnkReserved: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, ppUnkReserved);
    E_NOTIMPL
}

unsafe extern "C" fn copy_file(
    mut src_dir: *const WCHAR,
    mut src_len: DWORD,
    mut dst_dir: *const WCHAR,
    mut dst_len: DWORD,
    mut filename: *const WCHAR,
) -> HRESULT {
    let mut src_file: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut dst_file: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = lstrlenW(filename as LPCWSTR) as DWORD;
    let mut hr: HRESULT = S_OK;
    src_file = malloc(
        (src_len.wrapping_add(len).wrapping_add(1 as DWORD) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if src_file.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        src_file as *mut ::core::ffi::c_void,
        src_dir as *const ::core::ffi::c_void,
        (src_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    lstrcpyW(src_file.offset(src_len as isize), filename as LPCWSTR);
    dst_file = malloc(
        (dst_len.wrapping_add(len).wrapping_add(1 as DWORD) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if dst_file.is_null() {
        free(src_file as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    memcpy(
        dst_file as *mut ::core::ffi::c_void,
        dst_dir as *const ::core::ffi::c_void,
        (dst_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    lstrcpyW(dst_file.offset(dst_len as isize), filename as LPCWSTR);
    if CopyFileW(
        src_file as LPCWSTR,
        dst_file as LPCWSTR,
        (FALSE) as BOOL,
    ) == 0
    {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    }
    free(src_file as *mut ::core::ffi::c_void);
    free(dst_file as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn IAssemblyCacheImpl_InstallAssembly(
    iface: *mut IAssemblyCache,
    dwFlags: DWORD,
    pszManifestFilePath: LPCWSTR,
    pRefData: LPCFUSION_INSTALL_REFERENCE,
) -> HRESULT {
    static format: [u16; 14] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x005F, 0x005F,
    0x0025, 0x0073, 0x005C, 0x0000,
];
    static format_v40: [u16; 19] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0076, 0x0034, 0x002E, 0x0030,
    0x005F, 0x0025, 0x0073, 0x005F, 0x005F, 0x0025, 0x0073, 0x005C, 0x0000,
];
    static ext_exe: [u16; 5] = [0x002Eu16, 0x0065, 0x0078, 0x0065, 0x0000];
    static ext_dll: [u16; 5] = [0x002Eu16, 0x0064, 0x006C, 0x006C, 0x0000];
    let mut cache: *mut IAssemblyCacheImpl = impl_from_IAssemblyCache(iface);
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut();
    let mut extension: *const WCHAR;
    let mut filename: *const WCHAR;
    let mut src_dir: *const WCHAR;
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut token: *mut WCHAR = core::ptr::null_mut();
    let mut version: *mut WCHAR = core::ptr::null_mut();
    let mut asmpath: *mut WCHAR = core::ptr::null_mut();
    let mut asmdir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut p: *mut WCHAR;
    let mut external_files: *mut *mut WCHAR = core::ptr::null_mut();
    let mut dst_dir: *mut WCHAR = core::ptr::null_mut();
    let mut architecture: PEKIND;
    let mut clr_version: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut i: DWORD;
    let mut count: DWORD = 0;
    let mut src_len: DWORD;
    let mut dst_len: DWORD = ARRAY_SIZE!(format_v40) as DWORD;
    let mut hr: HRESULT;

    if pszManifestFilePath.is_null() || *pszManifestFilePath == 0 {
        return E_INVALIDARG;
    }

    extension = wcsrchr(pszManifestFilePath, '.' as u16) as *const WCHAR;
    if extension.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_INVALID_NAME);
    }

    if lstrcmpiW(extension as LPCWSTR, &raw const ext_exe as LPCWSTR) != 0
        && lstrcmpiW(extension as LPCWSTR, &raw const ext_dll as LPCWSTR) != 0
    {
        return HRESULT_FROM_WIN32!(ERROR_INVALID_NAME);
    }

    if GetFileAttributesW(pszManifestFilePath) == INVALID_FILE_ATTRIBUTES {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }

    hr = assembly_create(core::ptr::addr_of_mut!(assembly), pszManifestFilePath);
    if hr < 0 {
        hr = COR_E_ASSEMBLYEXPECTED;
    } else {
        'done: {
            hr = assembly_get_name(assembly, core::ptr::addr_of_mut!(name));
            if hr < 0 {
                break 'done;
            }

            hr = assembly_get_pubkey_token(assembly, core::ptr::addr_of_mut!(token));
            if hr < 0 {
                break 'done;
            }

            hr = assembly_get_version(assembly, core::ptr::addr_of_mut!(version));
            if hr < 0 {
                break 'done;
            }

            hr = assembly_get_runtime_version(assembly, core::ptr::addr_of_mut!(clr_version));
            if hr < 0 {
                break 'done;
            }

            hr = assembly_get_external_files(
                assembly,
                core::ptr::addr_of_mut!(external_files),
                core::ptr::addr_of_mut!(count),
            );
            if hr < 0 {
                break 'done;
            }

            cache_lock(cache);

            architecture = assembly_get_architecture(assembly);
            get_assembly_directory(
                asmdir.as_mut_ptr(),
                MAX_PATH,
                clr_version,
                architecture,
            );

            dst_len = dst_len.wrapping_add(
                (lstrlenW(asmdir.as_mut_ptr() as LPCWSTR)
                    + lstrlenW(name as LPCWSTR)
                    + lstrlenW(version as LPCWSTR)
                    + lstrlenW(token as LPCWSTR)) as DWORD,
            );
            dst_dir = malloc(
                (dst_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
            if dst_dir.is_null() {
                hr = E_OUTOFMEMORY;
                break 'done;
            }
            if strcmp(
                clr_version,
                b"v4.0.30319\0".as_ptr() as *const core::ffi::c_char,
            ) == 0
            {
                dst_len = swprintf(
                    dst_dir,
                    dst_len as usize,
                    &raw const format_v40 as LPCWSTR,
                    asmdir.as_mut_ptr(),
                    name,
                    version,
                    token,
                ) as DWORD;
            } else {
                dst_len = swprintf(
                    dst_dir,
                    dst_len as usize,
                    &raw const format as LPCWSTR,
                    asmdir.as_mut_ptr(),
                    name,
                    version,
                    token,
                ) as DWORD;
            }

            create_full_path(dst_dir);

            hr = assembly_get_path(assembly, core::ptr::addr_of_mut!(asmpath));
            if hr < 0 {
                break 'done;
            }

            p = wcsrchr(asmpath, '\\' as u16) as *mut WCHAR;
            if !p.is_null() {
                filename = p.offset(1 as isize) as *const WCHAR;
                src_dir = asmpath as *const WCHAR;
                src_len = filename.offset_from(asmpath as *const WCHAR) as DWORD;
            } else {
                filename = asmpath as *const WCHAR;
                src_dir = core::ptr::null();
                src_len = 0 as DWORD;
            }
            hr = copy_file(src_dir, src_len, dst_dir, dst_len, filename);
            if hr < 0 {
                break 'done;
            }

            i = 0;
            while i < count {
                hr = copy_file(
                    src_dir,
                    src_len,
                    dst_dir,
                    dst_len,
                    *external_files.offset(i as isize),
                );
                if hr < 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
    }
    free(name as *mut core::ffi::c_void);
    free(token as *mut core::ffi::c_void);
    free(version as *mut core::ffi::c_void);
    free(asmpath as *mut core::ffi::c_void);
    free(dst_dir as *mut core::ffi::c_void);
    i = 0;
    while i < count {
        free(*external_files.offset(i as isize) as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free(external_files as *mut core::ffi::c_void);
    assembly_release(assembly);
    cache_unlock(cache);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CreateAssemblyCache(
    ppAsmCache: *mut *mut IAssemblyCache,
    dwReserved: DWORD,
) -> HRESULT {
    let mut cache: *mut IAssemblyCacheImpl = core::ptr::null_mut();

    if ppAsmCache.is_null() {
        return E_INVALIDARG;
    }

    *ppAsmCache = core::ptr::null_mut();

    cache = malloc(core::mem::size_of::<IAssemblyCacheImpl>() as usize) as *mut IAssemblyCacheImpl;
    if cache.is_null() {
        return E_OUTOFMEMORY;
    }

    (*cache).IAssemblyCache_iface.lpVtbl = core::ptr::addr_of!(AssemblyCacheVtbl);
    (*cache).ref_ = 1;
    (*cache).lock = CreateMutexW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        core::ptr::addr_of!(cache_mutex_nameW) as LPCWSTR,
    );
    if (*cache).lock.is_null() {
        free(cache as *mut core::ffi::c_void);
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    *ppAsmCache = core::ptr::addr_of_mut!((*cache).IAssemblyCache_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IAssemblyCacheItem(
    iface: *mut IAssemblyCacheItem,
) -> *mut IAssemblyCacheItemImpl {
    return CONTAINING_RECORD!(iface, IAssemblyCacheItemImpl, IAssemblyCacheItem_iface);
}

unsafe extern "system" fn IAssemblyCacheItemImpl_QueryInterface(iface: *mut IAssemblyCacheItem, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut IAssemblyCacheItemImpl = impl_from_IAssemblyCacheItem(iface);

    *ppobj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IAssemblyCacheItem)) != 0
    {
        IAssemblyCacheItem_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IAssemblyCacheItem_iface) as LPVOID;
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", This, debugstr_guid(riid), ppobj);
    return E_NOINTERFACE;
}
unsafe extern "system" fn IAssemblyCacheItemImpl_AddRef(iface: *mut IAssemblyCacheItem) -> ULONG {
    let mut This: *mut IAssemblyCacheItemImpl = impl_from_IAssemblyCacheItem(iface);
    let mut refCount: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_sub(1 as ULONG));
    return refCount;
}

unsafe extern "system" fn IAssemblyCacheItemImpl_Release(iface: *mut IAssemblyCacheItem) -> ULONG {
    let This: *mut IAssemblyCacheItemImpl = impl_from_IAssemblyCacheItem(iface);
    let refCount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if refCount == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return refCount;
}
unsafe extern "system" fn IAssemblyCacheItemImpl_CreateStream(
    iface: *mut IAssemblyCacheItem,
    dwFlags: DWORD,
    pszStreamName: LPCWSTR,
    dwFormat: DWORD,
    dwFormatFlags: DWORD,
    ppIStream: *mut *mut IStream,
    puliMaxSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    // FIXME("(%p, %ld, %s, %ld, %ld, %p, %p) stub!\n", iface, dwFlags, debugstr_w(pszStreamName), dwFormat, dwFormatFlags, ppIStream, puliMaxSize);
    E_NOTIMPL
}
unsafe extern "system" fn IAssemblyCacheItemImpl_Commit(
    iface: *mut IAssemblyCacheItem,
    dwFlags: DWORD,
    pulDisposition: *mut ULONG,
) -> HRESULT {
    // FIXME("(%p, %ld, %p) stub!\n", iface, dwFlags, pulDisposition);
    E_NOTIMPL
}
unsafe extern "system" fn IAssemblyCacheItemImpl_AbortItem(
    iface: *mut IAssemblyCacheItem,
) -> HRESULT {
    // FIXME("(%p) stub!\n", iface);
    E_NOTIMPL
}

// COM vtable tables — generated from asmcache.c by vtbl_gen.py
/// asmcache.c:541 `static const IAssemblyCacheVtbl AssemblyCacheVtbl`  (slot order: rust:types_amd64.rs)
pub static AssemblyCacheVtbl: IAssemblyCacheVtbl = IAssemblyCacheVtbl {
    QueryInterface: Some(IAssemblyCacheImpl_QueryInterface),
    AddRef: Some(IAssemblyCacheImpl_AddRef),
    Release: Some(IAssemblyCacheImpl_Release),
    UninstallAssembly: Some(IAssemblyCacheImpl_UninstallAssembly),
    QueryAssemblyInfo: Some(IAssemblyCacheImpl_QueryAssemblyInfo),
    CreateAssemblyCacheItem: Some(IAssemblyCacheImpl_CreateAssemblyCacheItem),
    CreateAssemblyScavenger: Some(IAssemblyCacheImpl_CreateAssemblyScavenger),
    InstallAssembly: Some(IAssemblyCacheImpl_InstallAssembly),
};

/// asmcache.c:659 `static const IAssemblyCacheItemVtbl AssemblyCacheItemVtbl`  (slot order: rust:types_amd64.rs)
pub static AssemblyCacheItemVtbl: IAssemblyCacheItemVtbl = IAssemblyCacheItemVtbl {
    QueryInterface: Some(IAssemblyCacheItemImpl_QueryInterface),
    AddRef: Some(IAssemblyCacheItemImpl_AddRef),
    Release: Some(IAssemblyCacheItemImpl_Release),
    CreateStream: Some(IAssemblyCacheItemImpl_CreateStream),
    Commit: Some(IAssemblyCacheItemImpl_Commit),
    AbortItem: Some(IAssemblyCacheItemImpl_AbortItem),
};
