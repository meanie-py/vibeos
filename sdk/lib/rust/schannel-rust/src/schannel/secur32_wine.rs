use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

static mut cs_debug: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_debug.ProcessLocksList,
            Blink: &raw mut cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        c2rust_unnamed: C2RustUnnamed {
            WineDebugString: b"dll/win32/schannel/secur32_wine.c: cs\0"
                as *const u8 as *const ::core::ffi::c_char as DWORD_PTR,
        },
    };

static mut cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut packageTable: *mut SecurePackageTable =
    ::core::ptr::null::<SecurePackageTable>() as *mut SecurePackageTable;

static mut providerTable: *mut SecureProviderTable =
    ::core::ptr::null::<SecureProviderTable>() as *mut SecureProviderTable;

#[repr(C)]
pub struct _SecurePackageTable {
    pub numPackages: DWORD,
    pub numAllocated: DWORD,
    pub table: _LIST_ENTRY,
}
pub type SecurePackageTable = _SecurePackageTable;
pub type PSecurePackageTable = *mut _SecurePackageTable;

#[repr(C)]
pub struct _SecureProviderTable {
    pub numProviders: DWORD,
    pub numAllocated: DWORD,
    pub table: _LIST_ENTRY,
}
pub type SecureProviderTable = _SecureProviderTable;
pub type PSecureProviderTable = *mut _SecureProviderTable;

// WINE_DEFAULT_DEBUG_CHANNEL(schannel) expansion
pub static __wine_dbch___default: [u8; 9] = *b"schannel\0";

#[no_mangle]
pub unsafe extern "system" fn schan_EnumerateSecurityPackagesW(
    pcPackages: PULONG,
    ppPackageInfo: *mut PSecPkgInfoW,
) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS = SEC_E_OK;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/secur32_wine.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"schan_EnumerateSecurityPackagesW\0" as *const u8 as *const ::core::ffi::c_char,
            63 as ::core::ffi::c_int,
            b"(%p, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            pcPackages,
            ppPackageInfo,
        );
    }

    /* windows just crashes if pcPackages or ppPackageInfo is NULL, so will I */
    *pcPackages = 0;
    EnterCriticalSection(&raw mut cs);
    if !packageTable.is_null() {
        let mut package: *mut SecurePackage = ::core::ptr::null_mut::<SecurePackage>();
        let mut bytesNeeded: size_t = 0;

        bytesNeeded = ((*packageTable).numPackages as usize)
            .wrapping_mul(::core::mem::size_of::<SecPkgInfoW>() as usize)
            as size_t;
        package = ((*packageTable).table.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(SecurePackage, entry) as isize),
        ) as *mut SecurePackage;
        while &raw mut (*package).entry != &raw mut (*packageTable).table {
            if !(*package).infoW.Name.is_null() {
                bytesNeeded = bytesNeeded.wrapping_add(
                    ((lstrlenW((*package).infoW.Name as LPCWSTR)
                        + 1) as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
                ) as size_t;
            }
            if !(*package).infoW.Comment.is_null() {
                bytesNeeded = bytesNeeded.wrapping_add(
                    ((lstrlenW((*package).infoW.Comment as LPCWSTR)
                        + 1) as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
                ) as size_t;
            }
            package = ((*package).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(SecurePackage, entry) as isize),
            ) as *mut SecurePackage;
        }

        if bytesNeeded != 0 {
            *ppPackageInfo = HeapAlloc(
                GetProcessHeap(),
                0,
                bytesNeeded as SIZE_T,
            ) as PSecPkgInfoW;
            if !(*ppPackageInfo).is_null() {
                let mut i: ULONG = 0;
                let mut nextString: PWSTR = ::core::ptr::null_mut::<WCHAR>();

                *pcPackages = (*packageTable).numPackages as ULONG;
                nextString = (*ppPackageInfo as PBYTE).offset(
                    ((*packageTable).numPackages as usize)
                        .wrapping_mul(::core::mem::size_of::<SecPkgInfoW>() as usize)
                        as isize,
                ) as PWSTR;

                package = ((*packageTable).table.next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(SecurePackage, entry) as isize),
                ) as *mut SecurePackage;
                while &raw mut (*package).entry != &raw mut (*packageTable).table {
                    let mut pkgInfo: PSecPkgInfoW = (*ppPackageInfo).offset(i as isize);
                    i = i.wrapping_add(1);

                    *pkgInfo = (*package).infoW as _SecPkgInfoW;
                    if !(*package).infoW.Name.is_null() {
                        if (*__wine_dbch___default).flags as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                            != 0
                        {
                            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                            ros_dbg_log(
                                __dbcl_0,
                                __dbch_0,
                                b"dll/win32/schannel/secur32_wine.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"schan_EnumerateSecurityPackagesW\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                99 as ::core::ffi::c_int,
                                b"Name[%d] = %S\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i.wrapping_sub(1 as ULONG),
                                (*package).infoW.Name,
                            );
                        }
                        (*pkgInfo).Name = nextString as *mut SEC_WCHAR;
                        lstrcpyW(nextString as LPWSTR, (*package).infoW.Name as LPCWSTR);
                        nextString = nextString.offset(
                            (lstrlenW(nextString as LPCWSTR)
                                + 1) as isize,
                        );
                    } else {
                        (*pkgInfo).Name = ::core::ptr::null_mut::<SEC_WCHAR>();
                    }
                    if !(*package).infoW.Comment.is_null() {
                        if (*__wine_dbch___default).flags as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                            != 0
                        {
                            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                            ros_dbg_log(
                                __dbcl_1,
                                __dbch_1,
                                b"dll/win32/schannel/secur32_wine.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                b"schan_EnumerateSecurityPackagesW\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                108 as ::core::ffi::c_int,
                                b"Comment[%d] = %S\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i.wrapping_sub(1 as ULONG),
                                (*package).infoW.Comment,
                            );
                        }
                        (*pkgInfo).Comment = nextString as *mut SEC_WCHAR;
                        lstrcpyW(
                            nextString as LPWSTR,
                            (*package).infoW.Comment as LPCWSTR,
                        );
                        nextString = nextString.offset(
                            (lstrlenW(nextString as LPCWSTR)
                                + 1) as isize,
                        );
                    } else {
                        (*pkgInfo).Comment = ::core::ptr::null_mut::<SEC_WCHAR>();
                    }

                    package = ((*package).entry.next as *mut ::core::ffi::c_char).offset(
                        -(core::mem::offset_of!(SecurePackage, entry) as isize),
                    ) as *mut SecurePackage;
                }
            } else {
                ret = SEC_E_INSUFFICIENT_MEMORY;
            }
        }
    }
    LeaveCriticalSection(&raw mut cs);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_2,
            __dbch_2,
            b"dll/win32/schannel/secur32_wine.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"schan_EnumerateSecurityPackagesW\0" as *const u8 as *const ::core::ffi::c_char,
            122 as ::core::ffi::c_int,
            b"<-- 0x%08x\n\0" as *const u8 as *const ::core::ffi::c_char,
            ret,
        );
    }
    return ret;
}

unsafe extern "C" fn thunk_PSecPkgInfoWToA(cPackages: ULONG, info: *const SecPkgInfoW) -> PSecPkgInfoA {
    let mut ret: PSecPkgInfoA = core::ptr::null_mut::<_SecPkgInfoA>();
    if !info.is_null() {
        let mut bytesNeeded: size_t =
            (cPackages as size_t).wrapping_mul(core::mem::size_of::<SecPkgInfoA>() as size_t);
        let mut i: ULONG;
        i = 0 as ULONG;
        while i < cPackages {
            if !(*info.offset(i as isize)).Name.is_null() {
                bytesNeeded = bytesNeeded.wrapping_add(WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*info.offset(i as isize)).Name as LPCWSTR,
                    -1 as c_int,
                    core::ptr::null_mut::<CHAR>(),
                    0 as c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                ) as size_t);
            }
            if !(*info.offset(i as isize)).Comment.is_null() {
                bytesNeeded = bytesNeeded.wrapping_add(WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*info.offset(i as isize)).Comment as LPCWSTR,
                    -1 as c_int,
                    core::ptr::null_mut::<CHAR>(),
                    0 as c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                ) as size_t);
            }
            i = i.wrapping_add(1);
        }
        ret = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            bytesNeeded as SIZE_T,
        ) as PSecPkgInfoA;
        if !ret.is_null() {
            let mut nextString: PSTR = core::ptr::null_mut::<CHAR>();

            nextString = (ret as PBYTE).offset(
                (cPackages as usize).wrapping_mul(core::mem::size_of::<SecPkgInfoA>() as usize)
                    as isize,
            ) as PSTR;
            i = 0 as ULONG;
            while i < cPackages {
                let mut pkgInfo: PSecPkgInfoA = ret.offset(i as isize);
                let mut bytes: c_int = 0;

                memcpy(
                    pkgInfo as *mut c_void,
                    info.offset(i as isize) as *const c_void,
                    core::mem::size_of::<SecPkgInfoA>() as size_t,
                );
                if !(*info.offset(i as isize)).Name.is_null() {
                    (*pkgInfo).Name = nextString as *mut SEC_CHAR;
                    bytes = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*info.offset(i as isize)).Name as LPCWSTR,
                        -1 as c_int,
                        core::ptr::null_mut::<CHAR>(),
                        0 as c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*info.offset(i as isize)).Name as LPCWSTR,
                        -1 as c_int,
                        (*pkgInfo).Name as LPSTR,
                        bytes,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    nextString = nextString.offset(
                        (lstrlenA(nextString as LPCSTR) + 1 as c_int)
                            as isize,
                    );
                } else {
                    (*pkgInfo).Name = core::ptr::null_mut::<SEC_CHAR>();
                }
                if !(*info.offset(i as isize)).Comment.is_null() {
                    (*pkgInfo).Comment = nextString as *mut SEC_CHAR;
                    bytes = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*info.offset(i as isize)).Comment as LPCWSTR,
                        -1 as c_int,
                        core::ptr::null_mut::<CHAR>(),
                        0 as c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*info.offset(i as isize)).Comment as LPCWSTR,
                        -1 as c_int,
                        (*pkgInfo).Comment as LPSTR,
                        bytes,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    nextString = nextString.offset(
                        (lstrlenA(nextString as LPCSTR) + 1 as c_int)
                            as isize,
                    );
                } else {
                    (*pkgInfo).Comment = core::ptr::null_mut::<SEC_CHAR>();
                }
                i = i.wrapping_add(1);
            }
        }
    } else {
        ret = core::ptr::null_mut::<_SecPkgInfoA>();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn schan_EnumerateSecurityPackagesA(
    mut pcPackages: PULONG,
    mut ppPackageInfo: *mut PSecPkgInfoA,
) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS = 0;
    let mut info: PSecPkgInfoW = core::ptr::null_mut();
    ret = schan_EnumerateSecurityPackagesW(pcPackages, core::ptr::addr_of_mut!(info));
    if ret == SEC_E_OK && *pcPackages != 0 && !info.is_null() {
        *ppPackageInfo = thunk_PSecPkgInfoWToA(*pcPackages, info as *const SecPkgInfoW);
        if *pcPackages != 0 && (*ppPackageInfo).is_null() {
            *pcPackages = 0 as ULONG;
            ret = SEC_E_INSUFFICIENT_MEMORY as SECURITY_STATUS;
        }
        schan_FreeContextBuffer(info as PVOID);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn schan_FreeContextBuffer(pvoid: PVOID) -> SECURITY_STATUS {
    HeapFree(GetProcessHeap(), 0, pvoid);
    return SEC_E_OK;
}

unsafe extern "C" fn SECUR32_strdupW(str: PCWSTR) -> PWSTR {
    let mut ret: PWSTR = core::ptr::null_mut::<WCHAR>();
    if !str.is_null() {
        ret = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((lstrlenW(str as LPCWSTR) + 1 as core::ffi::c_int) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as PWSTR;
        if !ret.is_null() {
            lstrcpyW(ret as LPWSTR, str as LPCWSTR);
        }
    } else {
        ret = core::ptr::null_mut::<WCHAR>();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn SECUR32_AllocWideFromMultiByte(str: PCSTR) -> PWSTR {
    let mut ret: PWSTR = core::ptr::null_mut::<WCHAR>();
    if !str.is_null() {
        let charsNeeded: core::ffi::c_int = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as core::ffi::c_int,
        );
        if charsNeeded != 0 {
            ret = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (charsNeeded as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as PWSTR;
            if !ret.is_null() {
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    str as LPCSTR,
                    -(1 as core::ffi::c_int),
                    ret as LPWSTR,
                    charsNeeded,
                );
            }
        } else {
            ret = core::ptr::null_mut::<WCHAR>();
        }
    } else {
        ret = core::ptr::null_mut::<WCHAR>();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn SECUR32_AllocMultiByteFromWide(str: PCWSTR) -> PSTR {
    let mut ret: PSTR = core::ptr::null_mut();

    if !str.is_null() {
        let charsNeeded: c_int = WideCharToMultiByte(
            CP_ACP,
            0,
            str,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        );

        if charsNeeded != 0 {
            ret = HeapAlloc(
                GetProcessHeap(),
                0,
                charsNeeded as SIZE_T,
            ) as PSTR;
            if !ret.is_null() {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    str,
                    -1,
                    ret,
                    charsNeeded,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
            }
        } else {
            ret = core::ptr::null_mut();
        }
    } else {
        ret = core::ptr::null_mut();
    }
    return ret;
}

unsafe extern "C" fn _copyPackageInfo(
    info: PSecPkgInfoW,
    inInfoA: *const SecPkgInfoA,
    inInfoW: *const SecPkgInfoW,
) {
    if !info.is_null() && (!inInfoA.is_null() || !inInfoW.is_null()) {
        memcpy(
            info as *mut core::ffi::c_void,
            (if !inInfoW.is_null() {
                inInfoW
            } else {
                inInfoA as *const SecPkgInfoW
            }) as *const core::ffi::c_void,
            core::mem::size_of::<SecPkgInfoW>(),
        );
        if !inInfoW.is_null() {
            (*info).Name = SECUR32_strdupW((*inInfoW).Name as PCWSTR) as *mut SEC_WCHAR;
            (*info).Comment = SECUR32_strdupW((*inInfoW).Comment as PCWSTR) as *mut SEC_WCHAR;
        } else {
            (*info).Name =
                SECUR32_AllocWideFromMultiByte((*inInfoA).Name as PCSTR) as *mut SEC_WCHAR;
            (*info).Comment =
                SECUR32_AllocWideFromMultiByte((*inInfoA).Comment as PCSTR) as *mut SEC_WCHAR;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn SECUR32_addProvider(
    fnTableA: *const SecurityFunctionTableA,
    fnTableW: *const SecurityFunctionTableW,
    moduleName: PCWSTR,
) -> *mut SecureProvider {
    let mut ret: *mut SecureProvider;

    EnterCriticalSection(core::ptr::addr_of_mut!(cs));

    if providerTable.is_null() {
        providerTable = HeapAlloc(
            GetProcessHeap(),
            0,
            core::mem::size_of::<SecureProviderTable>() as SIZE_T,
        ) as *mut SecureProviderTable;
        if providerTable.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!(cs));
            return core::ptr::null_mut();
        }

        list_init(core::ptr::addr_of_mut!((*providerTable).table));
    }

    ret = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<SecureProvider>() as SIZE_T,
    ) as *mut SecureProvider;
    if ret.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cs));
        return core::ptr::null_mut();
    }

    list_add_tail(
        core::ptr::addr_of_mut!((*providerTable).table),
        core::ptr::addr_of_mut!((*ret).entry),
    );
    (*ret).lib = core::ptr::null_mut();

    if !fnTableA.is_null() || !fnTableW.is_null() {
        (*ret).moduleName = if !moduleName.is_null() {
            SECUR32_strdupW(moduleName)
        } else {
            core::ptr::null_mut()
        };
        _makeFnTableA(
            core::ptr::addr_of_mut!((*ret).fnTableA),
            fnTableA,
            fnTableW,
        );
        _makeFnTableW(
            core::ptr::addr_of_mut!((*ret).fnTableW),
            fnTableA,
            fnTableW,
        );
        (*ret).loaded = moduleName.is_null() as BOOL;
    } else {
        (*ret).moduleName = SECUR32_strdupW(moduleName);
        (*ret).loaded = FALSE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(cs));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn SECUR32_addPackages(
    provider: *mut SecureProvider,
    toAdd: ULONG,
    infoA: *const SecPkgInfoA,
    infoW: *const SecPkgInfoW,
) {
    let mut i: ULONG;

    assert!(!provider.is_null());
    assert!(!infoA.is_null() || !infoW.is_null());

    EnterCriticalSection(core::ptr::addr_of_mut!(cs));

    if packageTable.is_null() {
        packageTable = HeapAlloc(
            GetProcessHeap(),
            0,
            core::mem::size_of::<SecurePackageTable>() as SIZE_T,
        ) as *mut SecurePackageTable;
        if packageTable.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!(cs));
            return;
        }

        (*packageTable).numPackages = 0;
        list_init(core::ptr::addr_of_mut!((*packageTable).table));
    }

    i = 0;
    while i < toAdd {
        let package: *mut SecurePackage = HeapAlloc(
            GetProcessHeap(),
            0,
            core::mem::size_of::<SecurePackage>() as SIZE_T,
        ) as *mut SecurePackage;
        if package.is_null() {
            i = i.wrapping_add(1);
            continue;
        }

        list_add_tail(
            core::ptr::addr_of_mut!((*packageTable).table),
            core::ptr::addr_of_mut!((*package).entry),
        );

        (*package).provider = provider;
        _copyPackageInfo(
            core::ptr::addr_of_mut!((*package).infoW),
            if !infoA.is_null() {
                infoA.add(i as usize)
            } else {
                core::ptr::null()
            },
            if !infoW.is_null() {
                infoW.add(i as usize)
            } else {
                core::ptr::null()
            },
        );

        i = i.wrapping_add(1);
    }
    (*packageTable).numPackages = (*packageTable).numPackages.wrapping_add(toAdd);

    LeaveCriticalSection(core::ptr::addr_of_mut!(cs));
}
