use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(fusion)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _tagASMNAME {
    pub entry: list,
    pub name: *mut IAssemblyName,
}
pub type ASMNAME = _tagASMNAME;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IAssemblyEnumImpl {
    pub IAssemblyEnum_iface: IAssemblyEnum,
    pub assemblies: list,
    pub iter: *mut list,
    pub ref_: i32,
}

unsafe extern "C" fn impl_from_IAssemblyEnum(mut iface: *mut IAssemblyEnum) -> *mut IAssemblyEnumImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IAssemblyEnumImpl, IAssemblyEnum_iface))
        as *mut IAssemblyEnumImpl;
}

unsafe extern "system" fn IAssemblyEnumImpl_QueryInterface(
    iface: *mut IAssemblyEnum,
    riid: REFIID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut IAssemblyEnumImpl = impl_from_IAssemblyEnum(iface);

    *ppobj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IAssemblyEnum))) != 0)
    {
        IAssemblyEnum_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IAssemblyEnum_iface) as LPVOID;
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

unsafe extern "system" fn IAssemblyEnumImpl_AddRef(iface: *mut IAssemblyEnum) -> ULONG {
    let This: *mut IAssemblyEnumImpl = impl_from_IAssemblyEnum(iface);
    let refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_sub(1 as ULONG));

    return refCount;
}

unsafe extern "system" fn IAssemblyEnumImpl_Release(mut iface: *mut IAssemblyEnum) -> ULONG {
    let mut This: *mut IAssemblyEnumImpl = impl_from_IAssemblyEnum(iface);
    let mut refCount: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    let mut item: *mut list = core::ptr::null_mut::<list>();
    let mut cursor: *mut list = core::ptr::null_mut::<list>();
    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_add(1 as ULONG));
    if refCount == 0 {
        item = (*This).assemblies.next;
        cursor = (*item).next;
        while item != core::ptr::addr_of_mut!((*This).assemblies) {
            let mut asmname: *mut ASMNAME = (item as *mut u8).offset(
                -(core::mem::offset_of!(ASMNAME, entry) as isize),
            ) as *mut ASMNAME;
            list_remove(core::ptr::addr_of_mut!((*asmname).entry));
            IAssemblyName_Release((*asmname).name);
            free(asmname as *mut core::ffi::c_void);
            item = cursor;
            cursor = (*item).next;
        }
        free(This as *mut core::ffi::c_void);
    }
    return refCount;
}
unsafe extern "system" fn IAssemblyEnumImpl_GetNextAssembly(
    mut iface: *mut IAssemblyEnum,
    mut pvReserved: LPVOID,
    mut ppName: *mut *mut IAssemblyName,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut asmenum: *mut IAssemblyEnumImpl = impl_from_IAssemblyEnum(iface);
    let mut asmname: *mut ASMNAME = core::ptr::null_mut::<ASMNAME>();
    TRACE!("(%p, %p, %p, %ld)\n", iface, pvReserved, ppName, dwFlags);
    if ppName.is_null() {
        return E_INVALIDARG;
    }
    asmname = ((*asmenum).iter as *mut u8).offset(
        -(core::mem::offset_of!(ASMNAME, entry) as isize),
    ) as *mut ASMNAME;
    if asmname.is_null() {
        return S_FALSE;
    }
    *ppName = (*asmname).name;
    IAssemblyName_AddRef(*ppName);
    (*asmenum).iter = list_next(
        core::ptr::addr_of_mut!((*asmenum).assemblies),
        (*asmenum).iter,
    );
    return S_OK;
}

unsafe extern "system" fn IAssemblyEnumImpl_Reset(iface: *mut IAssemblyEnum) -> HRESULT {
    let mut asmenum: *mut IAssemblyEnumImpl = impl_from_IAssemblyEnum(iface);
    TRACE!("(%p)\n", iface);
    (*asmenum).iter = list_head(core::ptr::addr_of_mut!((*asmenum).assemblies));
    return S_OK;
}
unsafe extern "system" fn IAssemblyEnumImpl_Clone(
    iface: *mut IAssemblyEnum,
    ppEnum: *mut *mut IAssemblyEnum,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, ppEnum);
    E_NOTIMPL
}

unsafe extern "C" fn build_file_mask(
    mut name: *mut IAssemblyName,
    mut depth: ::core::ffi::c_int,
    mut path: *const WCHAR,
    mut prefix: *const WCHAR,
    mut buf: *mut WCHAR,
) {
    static star: [WCHAR; 2] = [0x002Au16, 0x0000];
    static ss_fmt: [WCHAR; 6] = [0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];
    static sss_fmt: [WCHAR; 10] = [0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005F, 0x005F, 0x0025, 0x0073, 0x0000];
    static ssss_fmt: [WCHAR; 12] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x0025, 0x0073, 0x005F, 0x005F, 0x0025,
    0x0073, 0x0000,
];
    static ver_fmt: [WCHAR; 12] = [
    0x0025u16, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025,
    0x0075, 0x0000,
];
    static star_fmt: [WCHAR; 5] = [0x0025u16, 0x0073, 0x005C, 0x002A, 0x0000];
    static star_prefix_fmt: [WCHAR; 7] = [0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x002A, 0x0000];
    let mut disp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version: [WCHAR; 24] = [0; 24];
    let mut verptr: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut pubkeyptr: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;
    let mut major_size: DWORD = 0;
    let mut minor_size: DWORD = 0;
    let mut build_size: DWORD = 0;
    let mut revision_size: DWORD = 0;
    let mut major: WORD = 0;
    let mut minor: WORD = 0;
    let mut build: WORD = 0;
    let mut revision: WORD = 0;
    let mut token_str: [WCHAR; (TOKEN_LENGTH + 1) as _] =
        [0; (TOKEN_LENGTH + 1) as _];
    let mut token: [BYTE; (BYTES_PER_TOKEN as _)] = [0; (BYTES_PER_TOKEN as _)];
    if name.is_null() {
        if !prefix.is_null() && depth == (1 as ::core::ffi::c_int) {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const star_prefix_fmt as *const wchar_t,
                path,
                prefix,
            );
        } else {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const star_fmt as *const wchar_t,
                path,
            );
        }
        return;
    }
    if depth == (0 as ::core::ffi::c_int) {
        size = (MAX_PATH) as DWORD;
        *(&raw mut disp as *mut WCHAR) = 0;
        hr = IAssemblyName_GetName(name, &raw mut size, &raw mut disp as *mut WCHAR);
        if hr >= (0 as HRESULT) {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const ss_fmt as *const wchar_t,
                path,
                &raw mut disp as *mut WCHAR,
            );
        } else {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const ss_fmt as *const wchar_t,
                path,
                &raw const star as *const WCHAR,
            );
        }
    } else if depth == (1 as ::core::ffi::c_int) {
        major_size = ::core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            name,
            (ASM_NAME_MAJOR_VERSION) as DWORD,
            &raw mut major as LPVOID,
            &raw mut major_size,
        );

        minor_size = ::core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            name,
            (ASM_NAME_MINOR_VERSION) as DWORD,
            &raw mut minor as LPVOID,
            &raw mut minor_size,
        );

        build_size = ::core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            name,
            (ASM_NAME_BUILD_NUMBER) as DWORD,
            &raw mut build as LPVOID,
            &raw mut build_size,
        );

        revision_size = ::core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            name,
            (ASM_NAME_REVISION_NUMBER) as DWORD,
            &raw mut revision as LPVOID,
            &raw mut revision_size,
        );

        if major_size == 0 || minor_size == 0 || build_size == 0 || revision_size == 0 {
            verptr = &raw const star as *const WCHAR as LPCWSTR;
        } else {
            swprintf(
                &raw mut version as *mut wchar_t,
                ARRAY_SIZE!(version) as size_t,
                &raw const ver_fmt as *const wchar_t,
                major as ::core::ffi::c_int,
                minor as ::core::ffi::c_int,
                build as ::core::ffi::c_int,
                revision as ::core::ffi::c_int,
            );
            verptr = &raw mut version as *mut WCHAR as LPCWSTR;
        }

        size = ::core::mem::size_of::<[BYTE; (BYTES_PER_TOKEN as _)]>() as DWORD;
        IAssemblyName_GetProperty(
            name,
            (ASM_NAME_PUBLIC_KEY_TOKEN) as DWORD,
            &raw mut token as *mut BYTE as LPVOID,
            &raw mut size,
        );

        if size == 0 {
            pubkeyptr = &raw const star as *const WCHAR as LPCWSTR;
        } else {
            token_to_str(
                &raw mut token as *mut BYTE,
                &raw mut token_str as LPWSTR,
            );
            pubkeyptr = &raw mut token_str as *mut WCHAR as LPCWSTR;
        }

        if !prefix.is_null() {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const ssss_fmt as *const wchar_t,
                path,
                prefix,
                verptr,
                pubkeyptr,
            );
        } else {
            swprintf(
                buf as *mut wchar_t,
                (MAX_PATH) as size_t,
                &raw const sss_fmt as *const wchar_t,
                path,
                verptr,
                pubkeyptr,
            );
        }
    }
}

unsafe extern "C" fn compare_assembly_names(asmname1: *mut ASMNAME, asmname2: *mut ASMNAME) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut version1: WORD = 0;
    let mut version2: WORD = 0;
    let mut name1: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut name2: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut token_str1: [WCHAR; (TOKEN_LENGTH + 1) as _] = [0; (TOKEN_LENGTH + 1) as _];
    let mut token_str2: [WCHAR; (TOKEN_LENGTH + 1) as _] = [0; (TOKEN_LENGTH + 1) as _];
    let mut token1: [BYTE; (BYTES_PER_TOKEN as _)] = [0; (BYTES_PER_TOKEN as _)];
    let mut token2: [BYTE; (BYTES_PER_TOKEN as _)] = [0; (BYTES_PER_TOKEN as _)];
    let mut size: DWORD = 0;
    let mut i: DWORD = 0;

    size = core::mem::size_of_val(&name1) as DWORD;
    IAssemblyName_GetProperty(
        (*asmname1).name,
        ASM_NAME_NAME as DWORD,
        core::ptr::addr_of_mut!(name1) as *mut WCHAR as LPVOID,
        core::ptr::addr_of_mut!(size),
    );
    size = core::mem::size_of_val(&name2) as DWORD;
    IAssemblyName_GetProperty(
        (*asmname2).name,
        ASM_NAME_NAME as DWORD,
        core::ptr::addr_of_mut!(name2) as *mut WCHAR as LPVOID,
        core::ptr::addr_of_mut!(size),
    );

    ret = wcsicmp(
        core::ptr::addr_of_mut!(name1) as *mut WCHAR,
        core::ptr::addr_of_mut!(name2) as *mut WCHAR,
    );
    if ret != 0 {
        return ret;
    }

    i = ASM_NAME_MAJOR_VERSION as DWORD;
    while i < (ASM_NAME_CULTURE as DWORD) {
        size = core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            (*asmname1).name,
            i,
            core::ptr::addr_of_mut!(version1) as LPVOID,
            core::ptr::addr_of_mut!(size),
        );
        size = core::mem::size_of::<WORD>() as DWORD;
        IAssemblyName_GetProperty(
            (*asmname2).name,
            i,
            core::ptr::addr_of_mut!(version2) as LPVOID,
            core::ptr::addr_of_mut!(size),
        );

        if (version1 as ::core::ffi::c_int) < (version2 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        if (version1 as ::core::ffi::c_int) > (version2 as ::core::ffi::c_int) {
            return 1 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }

    /* FIXME: compare cultures */

    size = core::mem::size_of_val(&token1) as DWORD;
    IAssemblyName_GetProperty(
        (*asmname1).name,
        ASM_NAME_PUBLIC_KEY_TOKEN as DWORD,
        core::ptr::addr_of_mut!(token1) as *mut BYTE as LPVOID,
        core::ptr::addr_of_mut!(size),
    );
    size = core::mem::size_of_val(&token2) as DWORD;
    IAssemblyName_GetProperty(
        (*asmname2).name,
        ASM_NAME_PUBLIC_KEY_TOKEN as DWORD,
        core::ptr::addr_of_mut!(token2) as *mut BYTE as LPVOID,
        core::ptr::addr_of_mut!(size),
    );

    token_to_str(
        core::ptr::addr_of_mut!(token1) as *mut BYTE,
        core::ptr::addr_of_mut!(token_str1) as *mut WCHAR as LPWSTR,
    );
    token_to_str(
        core::ptr::addr_of_mut!(token2) as *mut BYTE,
        core::ptr::addr_of_mut!(token_str2) as *mut WCHAR as LPWSTR,
    );

    ret = wcsicmp(
        core::ptr::addr_of_mut!(token_str1) as *mut WCHAR,
        core::ptr::addr_of_mut!(token_str2) as *mut WCHAR,
    );
    if ret != 0 {
        return ret;
    }

    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn insert_assembly(assemblies: *mut list, to_insert: *mut ASMNAME) {
    let mut item: *mut list = core::ptr::null_mut::<list>();
    item = (*assemblies).next;
    while item != assemblies {
        let name: *mut ASMNAME = (item as *mut u8).offset(
            -(core::mem::offset_of!(ASMNAME, entry) as isize),
        ) as *mut ASMNAME;
        if compare_assembly_names(name, to_insert) > 0 {
            list_add_before(
                core::ptr::addr_of_mut!((*name).entry),
                core::ptr::addr_of_mut!((*to_insert).entry),
            );
            return;
        }
        item = (*item).next;
    }
    list_add_tail(assemblies, core::ptr::addr_of_mut!((*to_insert).entry));
}

unsafe extern "C" fn enum_gac_assemblies(
    assemblies: *mut list,
    name: *mut IAssemblyName,
    depth: ::core::ffi::c_int,
    prefix: *const WCHAR,
    path: LPWSTR,
) -> HRESULT {
    static mut dot: [u16; 2] = [0x002Eu16, 0x0000];
    static mut dotdot: [u16; 3] = [0x002Eu16, 0x002E, 0x0000];
    static mut dblunder: [u16; 3] = [0x005Fu16, 0x005F, 0x0000];
    static mut path_fmt: [u16; 13] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
    static mut name_fmt: [u16; 51] = [
    0x0025u16, 0x0073, 0x002C, 0x0020, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x003D, 0x0025, 0x0073, 0x002C, 0x0020, 0x0043, 0x0075, 0x006C, 0x0074,
    0x0075, 0x0072, 0x0065, 0x003D, 0x006E, 0x0065, 0x0075, 0x0074, 0x0072, 0x0061,
    0x006C, 0x002C, 0x0020, 0x0050, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x004B,
    0x0065, 0x0079, 0x0054, 0x006F, 0x006B, 0x0065, 0x006E, 0x003D, 0x0025, 0x0073,
    0x0000,
];
    static mut ss_fmt: [u16; 6] = [0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];
    let mut ffd: WIN32_FIND_DATAW = ::core::mem::zeroed();
    let mut buf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut disp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut asmpath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ptr: *mut WCHAR = ::core::ptr::null_mut();
    static mut parent: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut asmname: *mut ASMNAME = ::core::ptr::null_mut();
    let mut hfind: HANDLE = ::core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    build_file_mask(
        name,
        depth,
        path as *const WCHAR,
        prefix,
        &raw mut buf as *mut WCHAR,
    );
    hfind = FindFirstFileW(&raw mut buf as *mut WCHAR as LPCWSTR, &raw mut ffd);
    if hfind == INVALID_HANDLE_VALUE {
        return S_OK;
    }

    {
        let mut rustconv_dw_brk_0: ::core::ffi::c_int = 0;
        loop {
            loop {
                if lstrcmpW(
                    &raw mut ffd.cFileName as *mut WCHAR as LPCWSTR,
                    &raw const dot as LPCWSTR,
                ) == 0
                    || lstrcmpW(
                        &raw mut ffd.cFileName as *mut WCHAR as LPCWSTR,
                        &raw const dotdot as LPCWSTR,
                    ) == 0
                {
                    break;
                }

                if depth == 0 {
                    if !name.is_null() {
                        ptr = (wcsrchr(
                            &raw mut buf as *mut WCHAR,
                            '\\' as i32 as WCHAR,
                        ) as *mut WCHAR)
                            .offset(1 as isize);
                    } else {
                        ptr = &raw mut ffd.cFileName as *mut WCHAR;
                    }

                    lstrcpyW(&raw mut parent as *mut WCHAR, ptr as *const WCHAR);
                } else if depth == 1 {
                    let mut token: *const WCHAR = ::core::ptr::null();
                    let mut version: *const WCHAR =
                        &raw mut ffd.cFileName as *mut WCHAR as *const WCHAR;

                    swprintf(
                        &raw mut asmpath as *mut WCHAR,
                        (ARRAY_SIZE!(asmpath)) as _,
                        &raw const path_fmt as *const WCHAR,
                        path,
                        &raw mut ffd.cFileName as *mut WCHAR,
                        &raw mut parent as *mut WCHAR,
                    );
                    ptr = wcsstr(
                        &raw mut ffd.cFileName as *mut WCHAR,
                        &raw const dblunder as *const WCHAR,
                    ) as *mut WCHAR;
                    *ptr = '\0' as WCHAR;
                    token = ptr.offset(2 as isize) as *const WCHAR;

                    if !prefix.is_null() {
                        let mut prefix_len: ::core::ffi::c_uint =
                            lstrlenW(prefix as LPCWSTR) as ::core::ffi::c_uint;
                        if lstrlenW(&raw mut ffd.cFileName as *mut WCHAR as LPCWSTR)
                            as ::core::ffi::c_uint
                            >= prefix_len
                            // C: `!wcsnicmp(ffd.cFileName, prefix, prefix_len)`: skip the prefix only
                            // when the name STARTS with it. The translation had `!= 0`.
                            && wcsnicmp(
                                &raw mut ffd.cFileName as *mut WCHAR,
                                prefix as *const WCHAR,
                                prefix_len as usize,
                            ) == 0
                        {
                            version = version.offset(prefix_len as isize);
                        }
                    }
                    swprintf(
                        &raw mut disp as *mut WCHAR,
                        (ARRAY_SIZE!(disp)) as _,
                        &raw const name_fmt as *const WCHAR,
                        &raw mut parent as *mut WCHAR,
                        version,
                        token,
                    );

                    asmname = malloc(::core::mem::size_of::<ASMNAME>() as usize)
                        as *mut ASMNAME;
                    if asmname.is_null() {
                        hr = E_OUTOFMEMORY;
                        rustconv_dw_brk_0 = 1;
                        break;
                    }

                    hr = CreateAssemblyNameObject(
                        &raw mut (*asmname).name,
                        &raw mut disp as *mut WCHAR as LPCWSTR,
                        CANOF_PARSE_DISPLAY_NAME as DWORD,
                        ::core::ptr::null_mut(),
                    );
                    if hr < (0) as HRESULT {
                        free(asmname as *mut ::core::ffi::c_void);
                        rustconv_dw_brk_0 = 1;
                        break;
                    }

                    hr = IAssemblyName_SetPath(
                        (*asmname).name,
                        &raw mut asmpath as *mut WCHAR as LPCWSTR,
                    );
                    if hr < (0) as HRESULT {
                        IAssemblyName_Release((*asmname).name);
                        free(asmname as *mut ::core::ffi::c_void);
                        rustconv_dw_brk_0 = 1;
                        break;
                    }

                    insert_assembly(assemblies, asmname);
                    break;
                }

                swprintf(
                    &raw mut buf as *mut WCHAR,
                    (ARRAY_SIZE!(buf)) as _,
                    &raw const ss_fmt as *const WCHAR,
                    path,
                    &raw mut ffd.cFileName as *mut WCHAR,
                );
                hr = enum_gac_assemblies(
                    assemblies,
                    name,
                    depth + 1,
                    prefix,
                    &raw mut buf as *mut WCHAR as LPWSTR,
                );
                if hr < (0) as HRESULT {
                    rustconv_dw_brk_0 = 1;
                    break;
                }

                if (0) == 0 {
                    break;
                }
            }
            if rustconv_dw_brk_0 != 0
                || !(FindNextFileW(hfind, &raw mut ffd) != 0)
            {
                break;
            }
        }
    }

    FindClose(hfind);
    return hr;
}

unsafe extern "C" fn enumerate_gac(
    mut asmenum: *mut IAssemblyEnumImpl,
    mut pName: *mut IAssemblyName,
) -> HRESULT {
    static gac: [u16; 5] = [0x005Cu16, 0x0047, 0x0041, 0x0043, 0x0000];
    static gac_32: [u16; 8] = [0x005Cu16, 0x0047, 0x0041, 0x0043, 0x005F, 0x0033, 0x0032, 0x0000];
    static gac_64: [u16; 8] = [0x005Cu16, 0x0047, 0x0041, 0x0043, 0x005F, 0x0036, 0x0034, 0x0000];
    static gac_msil: [u16; 10] = [0x005Cu16, 0x0047, 0x0041, 0x0043, 0x005F, 0x004D, 0x0053, 0x0049, 0x004C, 0x0000];
    static v40: [u16; 6] = [0x0076u16, 0x0034, 0x002E, 0x0030, 0x005F, 0x0000];
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut buf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut info: SYSTEM_INFO = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;

    size = MAX_PATH;
    hr = GetCachePath(
        ASM_CACHE_ROOT_EX,
        &raw mut buf as *mut WCHAR as LPWSTR,
        &raw mut size,
    );
    if hr < 0 {
        return hr;
    }

    lstrcpyW(
        &raw mut path as *mut WCHAR as LPWSTR,
        &raw mut buf as *mut WCHAR as LPCWSTR,
    );
    GetNativeSystemInfo(&raw mut info);
    if info.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture as i32 == (PROCESSOR_ARCHITECTURE_AMD64 as i32)
    {
        lstrcpyW(
            (&raw mut path as *mut WCHAR)
                .offset(size as isize)
                .offset(-(1 as isize)),
            &raw const gac_64 as LPCWSTR,
        );
        hr = enum_gac_assemblies(
            &raw mut (*asmenum).assemblies,
            pName,
            0,
            &raw const v40 as *const WCHAR,
            &raw mut path as *mut WCHAR as LPWSTR,
        );
        if hr < 0 {
            return hr;
        }
    }
    lstrcpyW(
        (&raw mut path as *mut WCHAR)
            .offset(size as isize)
            .offset(-(1 as isize)),
        &raw const gac_32 as LPCWSTR,
    );
    hr = enum_gac_assemblies(
        &raw mut (*asmenum).assemblies,
        pName,
        0,
        &raw const v40 as *const WCHAR,
        &raw mut path as *mut WCHAR as LPWSTR,
    );
    if hr < 0 {
        return hr;
    }

    lstrcpyW(
        (&raw mut path as *mut WCHAR)
            .offset(size as isize)
            .offset(-(1 as isize)),
        &raw const gac_msil as LPCWSTR,
    );
    hr = enum_gac_assemblies(
        &raw mut (*asmenum).assemblies,
        pName,
        0,
        &raw const v40 as *const WCHAR,
        &raw mut path as *mut WCHAR as LPWSTR,
    );
    if hr < 0 {
        return hr;
    }

    size = MAX_PATH;
    hr = GetCachePath(
        ASM_CACHE_ROOT,
        &raw mut buf as *mut WCHAR as LPWSTR,
        &raw mut size,
    );
    if hr < 0 {
        return hr;
    }

    lstrcpyW(
        &raw mut path as *mut WCHAR as LPWSTR,
        &raw mut buf as *mut WCHAR as LPCWSTR,
    );
    if info.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture as i32 == (PROCESSOR_ARCHITECTURE_AMD64 as i32)
    {
        lstrcpyW(
            (&raw mut path as *mut WCHAR)
                .offset(size as isize)
                .offset(-(1 as isize)),
            &raw const gac_64 as LPCWSTR,
        );
        hr = enum_gac_assemblies(
            &raw mut (*asmenum).assemblies,
            pName,
            0,
            core::ptr::null::<WCHAR>(),
            &raw mut path as *mut WCHAR as LPWSTR,
        );
        if hr < 0 {
            return hr;
        }
    }
    lstrcpyW(
        (&raw mut path as *mut WCHAR)
            .offset(size as isize)
            .offset(-(1 as isize)),
        &raw const gac_32 as LPCWSTR,
    );
    hr = enum_gac_assemblies(
        &raw mut (*asmenum).assemblies,
        pName,
        0,
        core::ptr::null::<WCHAR>(),
        &raw mut path as *mut WCHAR as LPWSTR,
    );
    if hr < 0 {
        return hr;
    }

    lstrcpyW(
        (&raw mut path as *mut WCHAR)
            .offset(size as isize)
            .offset(-(1 as isize)),
        &raw const gac_msil as LPCWSTR,
    );
    hr = enum_gac_assemblies(
        &raw mut (*asmenum).assemblies,
        pName,
        0,
        core::ptr::null::<WCHAR>(),
        &raw mut path as *mut WCHAR as LPWSTR,
    );
    if hr < 0 {
        return hr;
    }

    lstrcpyW(
        (&raw mut path as *mut WCHAR)
            .offset(size as isize)
            .offset(-(1 as isize)),
        &raw const gac as LPCWSTR,
    );
    hr = enum_gac_assemblies(
        &raw mut (*asmenum).assemblies,
        pName,
        0,
        core::ptr::null::<WCHAR>(),
        &raw mut path as *mut WCHAR as LPWSTR,
    );
    if hr < 0 {
        return hr;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateAssemblyEnum(
    pEnum: *mut *mut IAssemblyEnum,
    pUnkReserved: *mut IUnknown,
    pName: *mut IAssemblyName,
    dwFlags: DWORD,
    pvReserved: LPVOID,
) -> HRESULT {
    let mut asmenum: *mut IAssemblyEnumImpl = core::ptr::null_mut::<IAssemblyEnumImpl>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %p, %p, %08lx, %p)\n", pEnum, pUnkReserved, pName, dwFlags, pvReserved);
    if pEnum.is_null() {
        return E_INVALIDARG;
    }
    if dwFlags == 0 || dwFlags == ASM_CACHE_ROOT {
        return E_INVALIDARG;
    }
    asmenum = malloc(core::mem::size_of::<IAssemblyEnumImpl>() as usize)
        as *mut IAssemblyEnumImpl;
    if asmenum.is_null() {
        return E_OUTOFMEMORY;
    }
    (*asmenum).IAssemblyEnum_iface.lpVtbl = &raw const AssemblyEnumVtbl;
    (*asmenum).ref_ = 1;
    list_init(&raw mut (*asmenum).assemblies);
    if dwFlags & ASM_CACHE_GAC != 0 {
        hr = enumerate_gac(asmenum, pName);
        if hr < 0 {
            free(asmenum as *mut core::ffi::c_void);
            return hr;
        }
    }
    (*asmenum).iter = list_head(&raw mut (*asmenum).assemblies);
    *pEnum = &raw mut (*asmenum).IAssemblyEnum_iface;
    return S_OK;
}

// COM vtable tables — generated from asmenum.c by vtbl_gen.py
/// asmenum.c:162 `static const IAssemblyEnumVtbl AssemblyEnumVtbl`  (slot order: rust:types_amd64.rs)
pub static AssemblyEnumVtbl: IAssemblyEnumVtbl = IAssemblyEnumVtbl {
    QueryInterface: Some(IAssemblyEnumImpl_QueryInterface),
    AddRef: Some(IAssemblyEnumImpl_AddRef),
    Release: Some(IAssemblyEnumImpl_Release),
    GetNextAssembly: Some(IAssemblyEnumImpl_GetNextAssembly),
    Reset: Some(IAssemblyEnumImpl_Reset),
    Clone: Some(IAssemblyEnumImpl_Clone),
};
