use crate::atl::atl::AtlLoadTypeLib;
use crate::atl::atl::AtlRegisterClassCategoriesHelper;
use crate::atl::atl::AtlRegisterTypeLib;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B347648454D: [u16; 7] = [0x0041u16, 0x0054, 0x004C, 0x003A, 0x0025, 0x0070, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut RegistrarCF: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const IRegistrarCFVtbl,
    }
};

pub const ATLVer1Size: usize = core::mem::offset_of!(_ATL_MODULEW, dwAtlBuildVer);

#[no_mangle]
pub unsafe extern "system" fn AtlModuleInit(
    pM: *mut _ATL_MODULEW,
    p: *mut _ATL_OBJMAP_ENTRYW,
    h: HINSTANCE,
) -> HRESULT {
    let mut i: INT;
    let mut size: UINT;

    size = (*pM).cbSize;
    // `case sizeof(_ATL_MODULEW):` (+ `sizeof(void *)` under _WIN64) -- sizes, not the literals
    // one target measured: the translation baked 176/240/248, which on i386 also accepted the
    // 64-bit sizes and on amd64 made one arm unreachable.
    let size_ = size as usize;
    let known = size_ == ATLVer1Size
        || size_ == core::mem::size_of::<_ATL_MODULEW>()
        || (cfg!(target_pointer_width = "64")
            && size_ == core::mem::size_of::<_ATL_MODULEW>() + core::mem::size_of::<*mut c_void>());
    if !known {
        WARN!("Unknown structure version (size %i)\n", size);
        return E_INVALIDARG;
    }

    memset((pM).cast(), 0, ((*pM).cbSize) as _);
    (*pM).cbSize = size;
    (*pM).m_hInst = h;
    (*pM).m_hInstResource = h;
    (*pM).m_hInstTypeLib = h;
    (*pM).m_pObjMap = p;
    (*pM).m_hHeap = GetProcessHeap();

    InitializeCriticalSection(&raw mut (*pM).u.m_csTypeInfoHolder);
    InitializeCriticalSection(&raw mut (*pM).m_csWindowCreate);
    InitializeCriticalSection(&raw mut (*pM).m_csObjMap);

    /* call mains */
    i = 0;
    if !(*pM).m_pObjMap.is_null() && size as usize > ATLVer1Size as usize {
        while !(*(*pM).m_pObjMap.offset(i as isize)).pclsid.is_null() {
            if (*p.offset(i as isize)).pfnObjectMain.is_some() {
                (*p.offset(i as isize))
                    .pfnObjectMain
                    .unwrap_unchecked()((TRUE as i32));
            }
            i += 1;
        }
    }

    return S_OK;
}

unsafe extern "C" fn get_objmap_entry(
    mod_: *mut _ATL_MODULEW,
    index: u32,
) -> *mut _ATL_OBJMAP_ENTRYW_V1 {
    let mut ret: *mut _ATL_OBJMAP_ENTRYW_V1;

    if (*mod_).cbSize as u64 == ATLVer1Size as u64 {
        ret = ((*mod_).m_pObjMap as *mut _ATL_OBJMAP_ENTRYW_V1).add(index as usize);
    } else {
        ret = ((*mod_).m_pObjMap as *mut u8).add(index as usize) as *mut _ATL_OBJMAP_ENTRYW_V1;
    }

    if (*ret).pclsid.is_null() {
        ret = core::ptr::null_mut();
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleLoadTypeLib(
    pM: *mut _ATL_MODULEW,
    lpszIndex: LPCOLESTR,
    pbstrPath: *mut BSTR,
    ppTypeLib: *mut *mut ITypeLib,
) -> HRESULT {
    WINE_TRACE!("(%p, %s, %p, %p)\n", pM, debugstr_w(lpszIndex as *const WCHAR), pbstrPath, ppTypeLib);
    if pM.is_null() {
        return E_INVALIDARG;
    }
    return AtlLoadTypeLib((*pM).m_hInstTypeLib, lpszIndex, pbstrPath, ppTypeLib);
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleTerm(pM: *mut _ATL_MODULE) -> HRESULT {
    let mut iter: *mut _ATL_TERMFUNC_ELEM;
    let mut tmp: *mut _ATL_TERMFUNC_ELEM;

    if (*pM).cbSize as usize > ATLVer1Size {
        iter = (*pM).m_pTermFuncs;

        while !iter.is_null() {
            ((*iter).pFunc.unwrap_unchecked())((*iter).dw);
            tmp = iter;
            iter = (*iter).pNext;
            free(tmp as *mut core::ffi::c_void);
        }
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRegisterClassObjects(
    pM: *mut _ATL_MODULEW,
    dwClsContext: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut obj: *mut _ATL_OBJMAP_ENTRYW_V1;
    let mut i: ::core::ffi::c_int = 0;

    if pM.is_null() {
        return E_INVALIDARG;
    }

    loop {
        let fresh = i;
        i += 1;
        obj = get_objmap_entry(pM, fresh as ::core::ffi::c_uint);
        if obj.is_null() {
            break;
        }
        let mut pUnknown: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
        let mut rc: HRESULT;

        if (*obj).pfnGetClassObject.is_some() {
            rc = (*obj).pfnGetClassObject.unwrap_unchecked()(
                ::core::mem::transmute::<Option<_ATL_CREATORFUNC>, *mut ::core::ffi::c_void>(
                    (*obj).pfnCreateInstance,
                ),
                &raw const IID_IUnknown,
                &raw mut pUnknown as *mut LPVOID,
            );
            if rc >= 0 {
                rc = CoRegisterClassObject(
                    (*obj).pclsid,
                    pUnknown as LPUNKNOWN,
                    dwClsContext,
                    dwFlags,
                    &raw mut (*obj).dwRegister,
                );

                if rc < 0 {
                    WARN!("Failed to register object %i: 0x%08lx\n", i, rc);
                }

                if !pUnknown.is_null() {
                    (*(*pUnknown).lpVtbl)
                        .Release
                        .unwrap_unchecked()(pUnknown);
                }
            }
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleUnregisterServerEx(
    pM: *mut _ATL_MODULEW,
    bUnRegTypeLib: BOOL,
    pCLSID: *const CLSID,
) -> HRESULT {
    // FIXME("(%p, %i, %p) stub\n", pM, bUnRegTypeLib, pCLSID);
    S_OK
}

unsafe extern "system" fn AtlModuleRegisterServer_shim_unused() {}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRegisterServer(
    pM: *mut _ATL_MODULEW,
    bRegTypeLib: BOOL,
    clsid: *const CLSID,
) -> HRESULT {
    let mut obj: *const _ATL_OBJMAP_ENTRYW_V1;
    let mut i: i32;
    let mut hRes: HRESULT;

    if pM.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    loop {
        obj = get_objmap_entry(pM, i as u32);
        if obj.is_null() {
            break;
        }
        if clsid.is_null() || IsEqualCLSID!((*obj).pclsid, clsid) != 0 {
            hRes = ((*obj).pfnUpdateRegistry.unwrap_unchecked())((TRUE as i32));
            if hRes < 0 {
                return hRes;
            }

            if (*pM).cbSize as usize > ATLVer1Size {
                let catmap: *const _ATL_CATMAP_ENTRY;

                catmap = ((*(obj as *const _ATL_OBJMAP_ENTRYW))
                    .pfnGetCategoryMap
                    .unwrap_unchecked())() as *const _ATL_CATMAP_ENTRY;
                if !catmap.is_null() {
                    hRes = AtlRegisterClassCategoriesHelper((*obj).pclsid, catmap, (TRUE) as BOOL);
                    if hRes < 0 {
                        return hRes;
                    }
                }
            }
        }
        i += 1;
    }

    if bRegTypeLib != 0 {
        hRes = AtlRegisterTypeLib((*pM).m_hInstTypeLib, core::ptr::null());
        if hRes < 0 {
            return hRes;
        }
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleGetClassObject(
    pm: *mut _ATL_MODULEW,
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut obj: *mut _ATL_OBJMAP_ENTRYW_V1;
    let mut i: i32;
    let mut hres: HRESULT = CLASS_E_CLASSNOTAVAILABLE;

    if pm.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    loop {
        obj = get_objmap_entry(pm, i as u32);
        if obj.is_null() {
            break;
        }
        if IsEqualCLSID!((*obj).pclsid, rclsid) != 0 {
            if (*obj).pfnGetClassObject.is_some() {
                if (*obj).pCF.is_null() {
                    hres = (*obj).pfnGetClassObject.unwrap_unchecked()(
                        core::mem::transmute::<Option<_ATL_CREATORFUNC>, *mut core::ffi::c_void>(
                            (*obj).pfnCreateInstance,
                        ),
                        &raw const IID_IUnknown,
                        &raw mut (*obj).pCF as *mut LPVOID,
                    );
                }
                if !(*obj).pCF.is_null() {
                    hres = IUnknown_QueryInterface((*obj).pCF, riid, ppv);
                }
                return hres;
            }
        }
        i += 1;
    }

    WARN!(
        "no class object found for %s\n",
        debugstr_guid(rclsid)
    );

    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRegisterTypeLib(pm: *mut _ATL_MODULEW, lpszIndex: LPCOLESTR) -> HRESULT {
    if pm.is_null() {
        return E_INVALIDARG;
    }

    return AtlRegisterTypeLib((*pm).m_hInstTypeLib, lpszIndex);
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRevokeClassObjects(pm: *mut _ATL_MODULEW) -> HRESULT {
    // FIXME("%p\n", pm);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleUnregisterServer(
    pm: *mut _ATL_MODULEW,
    clsid: *const CLSID,
) -> HRESULT {
    // FIXME("%p %s\n", pm, debugstr_guid(clsid));
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRegisterWndClassInfoA(
    pm: *mut _ATL_MODULEA,
    wci: *mut _ATL_WNDCLASSINFOA,
    pProc: *mut WNDPROC,
) -> ATOM {
    let mut atom: ATOM;

    atom = (*wci).m_atom;
    if atom == 0 {
        let mut wc: WNDCLASSEXA = core::mem::zeroed();

        if !(*wci).m_lpszOrigName.is_null() {
            FIXME!(
                "subclassing %s not implemented\n",
                debugstr_a((*wci).m_lpszOrigName)
            );
        }

        if (*wci).m_wc.lpszClassName.is_null() {
            sprintf(
                (*wci).m_szAutoName.as_mut_ptr(),
                b"ATL:%p\0".as_ptr() as *const i8,
                wci,
            );
            (*wci).m_wc.lpszClassName = (*wci).m_szAutoName.as_ptr();
        }

        atom = GetClassInfoExA(
            (*pm).m_hInst,
            (*wci).m_wc.lpszClassName,
            &mut wc,
        ) as ATOM;
        if atom == 0 {
            (*wci).m_wc.hInstance = (*pm).m_hInst;
            (*wci).m_wc.hCursor = LoadCursorA(
                if (*wci).m_bSystemCursor != 0 {
                    core::ptr::null_mut()
                } else {
                    (*pm).m_hInst
                },
                (*wci).m_lpszCursorID,
            );
            atom = RegisterClassExA(&mut (*wci).m_wc);
        }
        (*wci).pWndProc = (*wci).m_wc.lpfnWndProc;
        (*wci).m_atom = atom;
    }

    if !(*wci).m_lpszOrigName.is_null() {
        *pProc = (*wci).pWndProc;
    }

    return atom;
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleRegisterWndClassInfoW(
    pm: *mut _ATL_MODULEW,
    wci: *mut _ATL_WNDCLASSINFOW,
    pProc: *mut WNDPROC,
) -> ATOM {
    let mut atom: ATOM;

    atom = (*wci).m_atom;
    if atom == 0 {
        let mut wc: WNDCLASSEXW = core::mem::zeroed();

        if !(*wci).m_lpszOrigName.is_null() {
            FIXME!("subclassing %s not implemented\n", debugstr_w((*wci).m_lpszOrigName));
        }

        if (*wci).m_wc.lpszClassName.is_null() {
            swprintf(
                &raw mut (*wci).m_szAutoName as *mut u16,
                (ARRAY_SIZE!((*wci).m_szAutoName)) as _,
                RUSTCONV_WSTR_1B347648454D.as_ptr(),
                wci,
            );
            (*wci).m_wc.lpszClassName = &raw mut (*wci).m_szAutoName as *mut u16;
        }

        atom = GetClassInfoExW((*pm).m_hInst, (*wci).m_wc.lpszClassName, &raw mut wc) as ATOM;
        if atom == 0 {
            (*wci).m_wc.hInstance = (*pm).m_hInst;
            (*wci).m_wc.hCursor = LoadCursorW(
                if (*wci).m_bSystemCursor != 0 {
                    core::ptr::null_mut()
                } else {
                    (*pm).m_hInst
                },
                (*wci).m_lpszCursorID,
            );
            atom = RegisterClassExW(&raw mut (*wci).m_wc);
        }
        (*wci).pWndProc = (*wci).m_wc.lpfnWndProc;
        (*wci).m_atom = atom;
    }

    if !(*wci).m_lpszOrigName.is_null() {
        *pProc = (*wci).pWndProc;
    }

    atom
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleAddCreateWndData(
    pM: *mut _ATL_MODULEW,
    pData: *mut _AtlCreateWndData,
    pvObject: *mut core::ffi::c_void,
) {
    (*pData).m_pThis = pvObject;
    (*pData).m_dwThreadID = GetCurrentThreadId();

    EnterCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));
    (*pData).m_pNext = (*pM).m_pCreateWndList;
    (*pM).m_pCreateWndList = pData;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleExtractCreateWndData(pM: *mut _ATL_MODULEW) -> *mut core::ffi::c_void {
    let mut ppData: *mut *mut _AtlCreateWndData;
    let mut ret: *mut core::ffi::c_void = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));

    ppData = core::ptr::addr_of_mut!((*pM).m_pCreateWndList);
    while !(*ppData).is_null() {
        if (**ppData).m_dwThreadID == GetCurrentThreadId() {
            let pData: *mut _AtlCreateWndData = *ppData;
            *ppData = (*pData).m_pNext;
            ret = (*pData).m_pThis;
            break;
        }
        ppData = core::ptr::addr_of_mut!((**ppData).m_pNext);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));
    ret
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleUpdateRegistryFromResourceD(
    pM: *mut _ATL_MODULEW,
    lpszRes: LPCOLESTR,
    bRegister: BOOL,
    pMapEntries: *mut _ATL_REGMAP_ENTRY,
    pReg: *mut IRegistrar,
) -> HRESULT {
    return AtlUpdateRegistryFromResourceD((*pM).m_hInst, lpszRes, bRegister, pMapEntries, pReg);
}

unsafe extern "system" fn RegistrarCF_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false || IsEqualGUID!(&raw const IID_IClassFactory, riid) != false {
        *ppvObject = iface as *mut core::ffi::c_void;
        IClassFactory_AddRef(iface);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn RegistrarCF_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn RegistrarCF_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn RegistrarCF_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: LPUNKNOWN,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut registrar: *mut IRegistrar = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !pUnkOuter.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    hres = AtlCreateRegistrar(&mut registrar);
    if ((hres) < 0) {
        return hres;
    }

    hres = IRegistrar_QueryInterface(registrar, riid, ppv);
    IRegistrar_Release(registrar);
    hres
}
unsafe extern "system" fn RegistrarCF_LockServer(
    iface: *mut IClassFactory,
    lock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, lock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(clsid: REFCLSID, riid: REFIID, ppvObject: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(&CLSID_Registrar, clsid) {
        return IClassFactory_QueryInterface(&mut RegistrarCF, riid, ppvObject);
    }
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from atl30.c by vtbl_gen.py
/// atl30.c:506 `static const IClassFactoryVtbl IRegistrarCFVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static IRegistrarCFVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(RegistrarCF_QueryInterface),
    AddRef: Some(RegistrarCF_AddRef),
    Release: Some(RegistrarCF_Release),
    CreateInstance: Some(RegistrarCF_CreateInstance),
    LockServer: Some(RegistrarCF_LockServer),
};
