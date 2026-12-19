// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_217338D5F9A4: [u16; 23] = [
    0x0049u16, 0x006D, 0x0070, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E, 0x0074, 0x0065,
    0x0064, 0x0020, 0x0043, 0x0061, 0x0074, 0x0065, 0x0067, 0x006F, 0x0072, 0x0069,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_592D54F83C06: [u16; 20] = [
    0x0052u16, 0x0065, 0x0071, 0x0075, 0x0069, 0x0072, 0x0065, 0x0064, 0x0020, 0x0043,
    0x0061, 0x0074, 0x0065, 0x0067, 0x006F, 0x0072, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_A2D22A626DA3: [u16; 5] = [0x002Eu16, 0x0074, 0x006C, 0x0062, 0x0000];
pub static RUSTCONV_WSTR_FD26C4BE1F8C: [u16; 8] = [0x0064u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut catreg: *mut ICatRegister = ::core::ptr::null::<ICatRegister>() as *mut ICatRegister;

// #define COBJMACROS  (flag only, no Rust declaration needed)

// WINE_DEFAULT_DEBUG_CHANNEL(atl): declares the default debug channel for this
// file. Debug output is handled by the crate's DPRINT*/WARN!/ERR! macros.

pub const ATLVer1Size: usize = core::mem::offset_of!(_ATL_MODULEW, dwAtlBuildVer);

pub type cpp_bool = u8;

#[no_mangle]
pub unsafe extern "system" fn AtlAdvise(
    pUnkCP: *mut IUnknown,
    pUnk: *mut IUnknown,
    iid: *const IID,
    pdw: *mut DWORD,
) -> HRESULT {
    let mut container: *mut IConnectionPointContainer = core::ptr::null_mut();
    let mut cp: *mut IConnectionPoint = core::ptr::null_mut();
    let mut hres: HRESULT;

    if pUnkCP.is_null() {
        return E_INVALIDARG;
    }

    hres = IUnknown_QueryInterface(
        pUnkCP,
        &raw const IID_IConnectionPointContainer,
        &raw mut container as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = IConnectionPointContainer_FindConnectionPoint(container, iid, &raw mut cp);
    IConnectionPointContainer_Release(container);
    if hres < 0 {
        return hres;
    }

    hres = IConnectionPoint_Advise(cp, pUnk, pdw);
    IConnectionPoint_Release(cp);
    hres
}

#[no_mangle]
pub unsafe extern "system" fn AtlUnadvise(pUnkCP: *mut IUnknown, iid: *const IID, dw: DWORD) -> HRESULT {
    let mut container: *mut IConnectionPointContainer = core::ptr::null_mut();
    let mut cp: *mut IConnectionPoint = core::ptr::null_mut();
    let mut hres: HRESULT;

    if pUnkCP.is_null() {
        return E_INVALIDARG;
    }

    hres = IUnknown_QueryInterface(pUnkCP, &IID_IConnectionPointContainer, &mut container as *mut _ as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    hres = IConnectionPointContainer_FindConnectionPoint(container, iid, &mut cp);
    IConnectionPointContainer_Release(container);
    if hres < 0 {
        return hres;
    }

    hres = IConnectionPoint_Unadvise(cp, dw);
    IConnectionPoint_Release(cp);
    hres
}

#[no_mangle]
pub unsafe extern "system" fn AtlFreeMarshalStream(stm: *mut IStream) -> HRESULT {
    // FIXME("%p\n", stm);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlMarshalPtrInProc(
    pUnk: *mut IUnknown,
    iid: *const IID,
    pstm: *mut *mut IStream,
) -> HRESULT {
    // FIXME("%p %p %p\n", pUnk, iid, pstm);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn AtlUnmarshalPtr(
    stm: *mut IStream,
    iid: *const IID,
    ppUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p %p %p\n", stm, iid, ppUnk);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn AtlCreateTargetDC(hdc: HDC, dv: *mut DVTARGETDEVICE) -> HDC {
    let mut driver: *const WCHAR = core::ptr::null();
    let mut device: *const WCHAR = core::ptr::null();
    let mut port: *const WCHAR = core::ptr::null();
    let mut devmode: *mut DEVMODEW = core::ptr::null_mut();

    if !dv.is_null() {
        if (*dv).tdDriverNameOffset != 0 {
            driver = (dv as *mut u8).offset((*dv).tdDriverNameOffset as isize) as *mut WCHAR;
        }
        if (*dv).tdDeviceNameOffset != 0 {
            device = (dv as *mut u8).offset((*dv).tdDeviceNameOffset as isize) as *mut WCHAR;
        }
        if (*dv).tdPortNameOffset != 0 {
            port = (dv as *mut u8).offset((*dv).tdPortNameOffset as isize) as *mut WCHAR;
        }
        if (*dv).tdExtDevmodeOffset != 0 {
            devmode = (dv as *mut u8).offset((*dv).tdExtDevmodeOffset as isize) as *mut DEVMODEW;
        }
    } else {
        if !hdc.is_null() {
            return hdc;
        }
        driver = RUSTCONV_WSTR_FD26C4BE1F8C.as_ptr();
    }
    CreateDCW(driver, device, port, devmode)
}
#[no_mangle]
pub unsafe extern "system" fn AtlHiMetricToPixel(lpHiMetric: *const SIZEL, lpPix: *mut SIZEL) {
    let dc: HDC = GetDC(core::ptr::null_mut::<HWND__>());
    (*lpPix).cx = (*lpHiMetric).cx * GetDeviceCaps(dc, (LOGPIXELSX as i32)) as LONG / 100 as LONG;
    (*lpPix).cy = (*lpHiMetric).cy * GetDeviceCaps(dc, (LOGPIXELSY as i32)) as LONG / 100 as LONG;
    ReleaseDC(core::ptr::null_mut::<HWND__>(), dc);
}

#[no_mangle]
pub unsafe extern "system" fn AtlPixelToHiMetric(lpPix: *const SIZEL, lpHiMetric: *mut SIZEL) {
    let dc: HDC = GetDC(core::ptr::null_mut());
    (*lpHiMetric).cx = 100 * (*lpPix).cx / GetDeviceCaps(dc, (LOGPIXELSX as i32)) as LONG;
    (*lpHiMetric).cy = 100 * (*lpPix).cy / GetDeviceCaps(dc, (LOGPIXELSY as i32)) as LONG;
    ReleaseDC(core::ptr::null_mut(), dc);
}

#[no_mangle]
pub unsafe extern "system" fn AtlComPtrAssign(pp: *mut *mut IUnknown, p: *mut IUnknown) -> *mut IUnknown {
    if !p.is_null() {
        IUnknown_AddRef(p);
    }
    if !(*pp).is_null() {
        IUnknown_Release(*pp);
    }
    *pp = p;
    return p;
}

#[no_mangle]
pub unsafe extern "system" fn AtlComQIPtrAssign(
    pp: *mut *mut IUnknown,
    p: *mut IUnknown,
    riid: *const IID,
) -> *mut IUnknown {
    let mut new_p: *mut IUnknown = core::ptr::null_mut();

    if !p.is_null() {
        (((*(*p).lpVtbl).QueryInterface).unwrap_unchecked())(p, riid, &mut new_p as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    }
    if !(*pp).is_null() {
        (((*(**pp).lpVtbl).Release).unwrap_unchecked())(*pp);
    }
    *pp = new_p;
    return new_p;
}

#[no_mangle]
pub unsafe extern "system" fn AtlInternalQueryInterface(
    this: *mut core::ffi::c_void,
    pEntries: *const _ATL_INTMAP_ENTRY,
    iid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut i: i32 = 0;
    let mut rc: HRESULT = E_NOINTERFACE;

    if IsEqualGUID!(iid, &IID_IUnknown) {
        *ppvObject = (this as LPSTR).offset((*pEntries.offset(0 as isize)).dw as isize)
            as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppvObject as *mut IUnknown);
        return S_OK;
    }

    while (*pEntries.offset(i as isize)).pFunc.is_some() {
        if (*pEntries.offset(i as isize)).piid.is_null()
            || IsEqualGUID!(iid, (*pEntries.offset(i as isize)).piid)
        {
            // `pFunc == (_ATL_CREATORARGFUNC *)1`: the _ATL_SIMPLEMAPENTRY marker, an address
            // compare, not a call target.
            if (*pEntries.offset(i as isize)).pFunc.map_or(0usize, |f| f as usize) == 1 {
                *ppvObject = (this as LPSTR).offset((*pEntries.offset(i as isize)).dw as isize)
                    as *mut core::ffi::c_void;
                IUnknown_AddRef(*ppvObject as *mut IUnknown);
                return S_OK;
            } else {
                rc = (*pEntries.offset(i as isize))
                    .pFunc
                    .unwrap_unchecked()(
                    this,
                    iid,
                    ppvObject as *mut LPVOID,
                    (*pEntries.offset(i as isize)).dw,
                );
                if rc == S_OK || !(*pEntries.offset(i as isize)).piid.is_null() {
                    return rc;
                }
            }
        }
        i += 1;
    }
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn AtlIPersistStreamInit_Load(
    pStm: LPSTREAM,
    pMap: *mut ATL_PROPMAP_ENTRY,
    pThis: *mut core::ffi::c_void,
    pUnk: *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p, %p, %p, %p)\n", pStm, pMap, pThis, pUnk);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlIPersistStreamInit_Save(
    pStm: LPSTREAM,
    fClearDirty: BOOL,
    pMap: *mut ATL_PROPMAP_ENTRY,
    pThis: *mut core::ffi::c_void,
    pUnk: *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p, %d, %p, %p, %p)\n", pStm, fClearDirty, pMap, pThis, pUnk);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlIPersistPropertyBag_Load(
    pPropBag: LPPROPERTYBAG,
    pErrorLog: LPERRORLOG,
    pMap: *mut ATL_PROPMAP_ENTRY,
    pThis: *mut core::ffi::c_void,
    pUnk: *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p, %p, %p, %p, %p)\n", pPropBag, pErrorLog, pMap, pThis, pUnk);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlIPersistPropertyBag_Save(
    pPropBag: LPPROPERTYBAG,
    fClearDirty: BOOL,
    fSaveAll: BOOL,
    pMap: *mut ATL_PROPMAP_ENTRY,
    pThis: *mut core::ffi::c_void,
    pUnk: *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p, %d, %d, %p, %p, %p)\n", pPropBag, fClearDirty, fSaveAll, pMap, pThis, pUnk);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlModuleAddTermFunc(
    pM: *mut _ATL_MODULE,
    pFunc: Option<_ATL_TERMFUNC>,
    dw: DWORD_PTR,
) -> HRESULT {
    let mut termfunc_elem: *mut _ATL_TERMFUNC_ELEM = core::ptr::null_mut();

    TRACE!("version %04x (%p %p %Id)\n", ATL_VER, pM, pFunc, dw);

    // `_ATL_VER > _ATL_VER_30 ||`: from 7.0 on every _ATL_MODULE has m_pTermFuncs; a 3.0
    // module has it only when its cbSize reaches past the version-1 layout.
    if ATL_VER > _ATL_VER_30 || (*pM).cbSize > (ATLVer1Size) as _ {
        termfunc_elem = malloc(core::mem::size_of::<_ATL_TERMFUNC_ELEM>())
            as *mut _ATL_TERMFUNC_ELEM;
        (*termfunc_elem).pFunc = pFunc;
        (*termfunc_elem).dw = dw;
        (*termfunc_elem).pNext = (*pM).m_pTermFuncs;

        (*pM).m_pTermFuncs = termfunc_elem;
    }

    S_OK
}

// `#if _ATL_VER > _ATL_VER_30` (atl80.spec / atl100.spec #64; atl.spec has no AtlCallTermFunc).
#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlCallTermFunc(pM: *mut _ATL_MODULE) {
    let mut iter: *mut _ATL_TERMFUNC_ELEM = (*pM).m_pTermFuncs;
    let mut tmp: *mut _ATL_TERMFUNC_ELEM;

    TRACE!("(%p)\n", pM);

    while !iter.is_null() {
        ((*iter).pFunc.unwrap_unchecked())((*iter).dw);
        tmp = iter;
        iter = (*iter).pNext;
        free(tmp as *mut core::ffi::c_void);
    }

    (*pM).m_pTermFuncs = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn AtlLoadTypeLib(
    inst: HINSTANCE,
    lpszIndex: LPCOLESTR,
    pbstrPath: *mut BSTR,
    ppTypeLib: *mut *mut ITypeLib,
) -> HRESULT {
    let mut path_len: size_t = 0;
    let mut index_len: size_t = 0;
    let mut typelib: *mut ITypeLib = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!(
        "(%p %s %p %p)\n",
        inst,
        debugstr_w(lpszIndex as *const WCHAR),
        pbstrPath,
        ppTypeLib
    );

    index_len = (if !lpszIndex.is_null() {
        lstrlenW(lpszIndex as LPCWSTR)
    } else {
        0
    }) as size_t;
    path = malloc(
        (MAX_PATH as size_t)
            .wrapping_add(index_len)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)
            .wrapping_add(core::mem::size_of_val(&[0x002Eu16, 0x0074, 0x006C, 0x0062, 0x0000]) as size_t),
    ) as *mut WCHAR;
    if path.is_null() {
        return E_OUTOFMEMORY;
    }

    path_len = GetModuleFileNameW(
        inst,
        path as LPWSTR,
        MAX_PATH as DWORD,
    ) as size_t;
    if path_len == 0 {
        free(path as *mut core::ffi::c_void);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if index_len != 0 {
        memcpy(
            path.offset(path_len as isize) as *mut core::ffi::c_void,
            lpszIndex as *const core::ffi::c_void,
            (index_len.wrapping_add(1 as size_t))
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
    }

    hres = LoadTypeLib(path, core::ptr::addr_of_mut!(typelib));
    if hres < 0 {
        let mut ptr: *mut WCHAR = core::ptr::null_mut();

        ptr = path
            .offset(path_len as isize)
            .offset(-(1 as isize));
        while ptr > path && *ptr != '\\' as u16 && *ptr != '.' as u16 {
            ptr = ptr.offset(-1);
        }
        if *ptr != '.' as u16 {
            ptr = path.offset(path_len as isize);
        }
        lstrcpyW(ptr, RUSTCONV_WSTR_A2D22A626DA3.as_ptr());
        hres = LoadTypeLib(path, core::ptr::addr_of_mut!(typelib));
    }

    if hres >= 0 {
        *pbstrPath = SysAllocString(path);
        if (*pbstrPath).is_null() {
            ITypeLib_Release(typelib);
            hres = E_OUTOFMEMORY;
        }
    }

    free(path as *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    *ppTypeLib = typelib;
    return S_OK;
}
// `#if _ATL_VER <= _ATL_VER_80`: atl.dll (atl30.c calls it) and atl80.spec #19; not atl100.
#[cfg(not(feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlRegisterTypeLib(inst: HINSTANCE, index: *const WCHAR) -> HRESULT {
    let mut typelib: *mut ITypeLib = core::ptr::null_mut();
    let mut path: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p %s)\n", inst, debugstr_w(index));

    hres = AtlLoadTypeLib(inst, index, &mut path, &mut typelib);
    if (hres < 0) {
        return hres;
    }

    hres = RegisterTypeLib(typelib, path, core::ptr::null());
    ITypeLib_Release(typelib);
    SysFreeString(path);
    hres
}

// ---- `#if _ATL_VER > _ATL_VER_30`: the 7.0+ _ATL_WIN_MODULE / _ATL_COM_MODULE API ----
// atl80.spec and atl100.spec export these; atl.dll's 3.0 API is atl30.c's AtlModule* instead.
// Each _ATL_COM_MODULE function has a `#else` arm for `_ATL_VER >= _ATL_VER_110` that walks
// _ATL_OBJMAP_ENTRY_EX and its pCache; no DLL here is built at 11.0, so only the pre-11.0
// arm exists (atl100 is 10.0: `_ATL_VER < _ATL_VER_110` holds for every feature).

#[cfg(any(feature = "atl80", feature = "atl100"))]
extern "system" {
    fn CoRevokeClassObject(dwRegister: DWORD) -> HRESULT;
    fn UnRegisterTypeLib(
        libID: *const GUID,
        wVerMajor: WORD,
        wVerMinor: WORD,
        lcid: LCID,
        syskind: SYSKIND,
    ) -> HRESULT;
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlWinModuleInit(winmod: *mut _ATL_WIN_MODULE) -> HRESULT {
    TRACE!("(%p)\n", winmod);

    if (*winmod).cbSize as usize != core::mem::size_of::<_ATL_WIN_MODULE>() {
        return E_INVALIDARG;
    }

    InitializeCriticalSection(core::ptr::addr_of_mut!((*winmod).m_csWindowCreate));
    (*winmod).m_pCreateWndList = core::ptr::null_mut();
    S_OK
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlWinModuleAddCreateWndData(
    pM: *mut _ATL_WIN_MODULE,
    pData: *mut _AtlCreateWndData,
    pvObject: *mut core::ffi::c_void,
) {
    TRACE!("(%p, %p, %p)\n", pM, pData, pvObject);

    (*pData).m_pThis = pvObject;
    (*pData).m_dwThreadID = GetCurrentThreadId();

    EnterCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));
    (*pData).m_pNext = (*pM).m_pCreateWndList;
    (*pM).m_pCreateWndList = pData;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*pM).m_csWindowCreate));
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlWinModuleExtractCreateWndData(
    winmod: *mut _ATL_WIN_MODULE,
) -> *mut core::ffi::c_void {
    let mut iter: *mut _AtlCreateWndData;
    let mut prev: *mut _AtlCreateWndData = core::ptr::null_mut();
    let thread_id: DWORD;

    TRACE!("(%p)\n", winmod);

    thread_id = GetCurrentThreadId();

    EnterCriticalSection(core::ptr::addr_of_mut!((*winmod).m_csWindowCreate));

    iter = (*winmod).m_pCreateWndList;
    while !iter.is_null() && (*iter).m_dwThreadID != thread_id {
        prev = iter;
        iter = (*iter).m_pNext;
    }
    if !iter.is_null() {
        if !prev.is_null() {
            (*prev).m_pNext = (*iter).m_pNext;
        } else {
            (*winmod).m_pCreateWndList = (*iter).m_pNext;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*winmod).m_csWindowCreate));

    if !iter.is_null() {
        (*iter).m_pThis
    } else {
        core::ptr::null_mut()
    }
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlComModuleGetClassObject(
    pm: *mut _ATL_COM_MODULE,
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut iter: *mut *mut _ATL_OBJMAP_ENTRY;
    // The C leaves hres unset when pfnGetClassObject is skipped and pCF stays NULL; that
    // path returns it, so start it where a caller can read the outcome.
    let mut hres: HRESULT = CLASS_E_CLASSNOTAVAILABLE;

    TRACE!(
        "(%p %s %s %p)\n",
        pm,
        debugstr_guid(rclsid),
        debugstr_guid(riid),
        ppv
    );

    if pm.is_null() {
        return E_INVALIDARG;
    }

    iter = (*pm).m_ppAutoObjMapFirst;
    while iter < (*pm).m_ppAutoObjMapLast {
        if !(*iter).is_null()
            && IsEqualCLSID!((**iter).pclsid, rclsid) != 0
            && (**iter).pfnGetClassObject.is_some()
        {
            if (**iter).pCF.is_null() {
                hres = ((**iter).pfnGetClassObject.unwrap_unchecked())(
                    core::mem::transmute::<Option<_ATL_CREATORFUNC>, *mut core::ffi::c_void>(
                        (**iter).pfnCreateInstance,
                    ),
                    core::ptr::addr_of!(IID_IUnknown),
                    core::ptr::addr_of_mut!((**iter).pCF) as *mut *mut core::ffi::c_void,
                );
            }
            if !(**iter).pCF.is_null() {
                hres = IUnknown_QueryInterface((**iter).pCF, riid, ppv);
            }
            TRACE!("returning %p (%08lx)\n", *ppv, hres);
            return hres;
        }
        iter = iter.add(1);
    }

    WARN!("Class %s not found\n", debugstr_guid(rclsid));
    CLASS_E_CLASSNOTAVAILABLE
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlComModuleRegisterClassObjects(
    module: *mut _ATL_COM_MODULE,
    context: DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut iter: *mut *mut _ATL_OBJMAP_ENTRY;
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p %lx %lx)\n", module, context, flags);

    if module.is_null() {
        return E_INVALIDARG;
    }

    iter = (*module).m_ppAutoObjMapFirst;
    while iter < (*module).m_ppAutoObjMapLast {
        if (*iter).is_null() || (**iter).pfnGetClassObject.is_none() {
            iter = iter.add(1);
            continue;
        }

        hres = ((**iter).pfnGetClassObject.unwrap_unchecked())(
            core::mem::transmute::<Option<_ATL_CREATORFUNC>, *mut core::ffi::c_void>(
                (**iter).pfnCreateInstance,
            ),
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            return hres;
        }

        hres = CoRegisterClassObject(
            (**iter).pclsid,
            unk,
            context,
            flags,
            core::ptr::addr_of_mut!((**iter).dwRegister),
        );
        IUnknown_Release(unk);
        if hres < 0 {
            return hres;
        }
        iter = iter.add(1);
    }

    S_OK
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlComModuleRevokeClassObjects(module: *mut _ATL_COM_MODULE) -> HRESULT {
    let mut iter: *mut *mut _ATL_OBJMAP_ENTRY;
    let mut hres: HRESULT;

    TRACE!("(%p)\n", module);

    if module.is_null() {
        return E_INVALIDARG;
    }

    iter = (*module).m_ppAutoObjMapFirst;
    while iter < (*module).m_ppAutoObjMapLast {
        if !(*iter).is_null() {
            hres = CoRevokeClassObject((**iter).dwRegister);
            if hres < 0 {
                return hres;
            }
        }
        iter = iter.add(1);
    }

    S_OK
}

#[cfg(any(feature = "atl80", feature = "atl100"))]
#[no_mangle]
pub unsafe extern "system" fn AtlComModuleUnregisterServer(
    mod_: *mut _ATL_COM_MODULE,
    bRegTypeLib: BOOL,
    clsid: *const CLSID,
) -> HRESULT {
    let mut catmap: *const _ATL_CATMAP_ENTRY;
    let mut iter: *mut *mut _ATL_OBJMAP_ENTRY;
    let mut hres: HRESULT;

    TRACE!("(%p %x %s)\n", mod_, bRegTypeLib, debugstr_guid(clsid));

    iter = (*mod_).m_ppAutoObjMapFirst;
    while iter < (*mod_).m_ppAutoObjMapLast {
        if (*iter).is_null() || (!clsid.is_null() && IsEqualCLSID!((**iter).pclsid, clsid) == 0) {
            iter = iter.add(1);
            continue;
        }

        TRACE!("Unregistering clsid %s\n", debugstr_guid((**iter).pclsid));

        catmap = ((**iter).pfnGetCategoryMap.unwrap_unchecked())() as *const _ATL_CATMAP_ENTRY;
        if !catmap.is_null() {
            hres = AtlRegisterClassCategoriesHelper((**iter).pclsid, catmap, FALSE as BOOL);
            if hres < 0 {
                return hres;
            }
        }

        hres = ((**iter).pfnUpdateRegistry.unwrap_unchecked())(FALSE as BOOL);
        if hres < 0 {
            return hres;
        }
        iter = iter.add(1);
    }

    if bRegTypeLib != 0 {
        let mut typelib: *mut ITypeLib = core::ptr::null_mut();
        let mut attr: *mut TLIBATTR = core::ptr::null_mut();
        let mut path: BSTR = core::ptr::null_mut();

        hres = AtlLoadTypeLib((*mod_).m_hInstTypeLib, core::ptr::null(), &mut path, &mut typelib);
        if hres < 0 {
            return hres;
        }

        SysFreeString(path);
        hres = ITypeLib_GetLibAttr(typelib, &mut attr);
        if hres >= 0 {
            hres = UnRegisterTypeLib(
                core::ptr::addr_of!((*attr).guid),
                (*attr).wMajorVerNum,
                (*attr).wMinorVerNum,
                (*attr).lcid,
                (*attr).syskind,
            );
            ITypeLib_ReleaseTLibAttr(typelib, attr);
        }
        ITypeLib_Release(typelib);
        if hres < 0 {
            return hres;
        }
    }

    S_OK
}
// ---- end `#if _ATL_VER > _ATL_VER_30` ----

#[no_mangle]
pub unsafe extern "system" fn AtlRegisterClassCategoriesHelper(
    clsid: *const CLSID,
    catmap: *const _ATL_CATMAP_ENTRY,
    reg: BOOL,
) -> HRESULT {
    let mut iter: *const _ATL_CATMAP_ENTRY;
    let mut hres: HRESULT;

    if catmap.is_null() {
        return S_OK;
    }

    if catreg.is_null() {
        let mut new_catreg: *mut ICatRegister = core::ptr::null_mut();

        hres = CoCreateInstance(
            &raw const CLSID_StdComponentCategoriesMgr,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &raw const IID_ICatRegister,
            &raw mut new_catreg as *mut LPVOID,
        );
        if hres < 0 {
            return hres;
        }

        if !InterlockedCompareExchangePointer(
            &raw mut catreg as *mut *mut core::ffi::c_void,
            new_catreg as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ICatRegister_Release(new_catreg);
        }
    }

    iter = catmap;
    while (*iter).iType != (_ATL_CATMAP_ENTRY_END as i32) {
        let mut catid: CATID = *(*iter).pcatid;

        if (*iter).iType == (_ATL_CATMAP_ENTRY_IMPLEMENTED as i32) {
            if reg != 0 {
                hres = ICatRegister_RegisterClassImplCategories(catreg, clsid, 1, &raw mut catid);
            } else {
                hres = ICatRegister_UnRegisterClassImplCategories(catreg, clsid, 1, &raw mut catid);
            }
        } else {
            if reg != 0 {
                hres = ICatRegister_RegisterClassReqCategories(catreg, clsid, 1, &raw mut catid);
            } else {
                hres = ICatRegister_UnRegisterClassReqCategories(catreg, clsid, 1, &raw mut catid);
            }
        }
        if hres < 0 {
            return hres;
        }
        iter = iter.offset(1);
    }

    if reg == 0 {
        // `WCHAR reg_path[256] = L"CLSID\\"`: the translation left the buffer zeroed (and
        // evaluated an unrelated literal in its place), so the keys deleted below were
        // `{clsid}\..` at the HKCR root instead of `CLSID\{clsid}\..`.
        let mut reg_path: [WCHAR; 256] = [0; 256];
        for (d, c) in reg_path.iter_mut().zip("CLSID\\".encode_utf16()) {
            *d = c;
        }
        let base: *mut WCHAR = reg_path.as_mut_ptr();
        let mut ptr: *mut WCHAR = base.offset(6);

        ptr = ptr.offset(
            (StringFromGUID2(clsid, ptr, 64) as isize)
                - 1,
        );
        *ptr = '\\' as WCHAR;
        ptr = ptr.offset(1);

        lstrcpyW(ptr, RUSTCONV_WSTR_217338D5F9A4.as_ptr());
        RegDeleteKeyW(HKEY_CLASSES_ROOT, reg_path.as_ptr());

        lstrcpyW(ptr, RUSTCONV_WSTR_592D54F83C06.as_ptr());
        RegDeleteKeyW(HKEY_CLASSES_ROOT, reg_path.as_ptr());
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn AtlWaitWithMessageLoop(mut handle: HANDLE) -> BOOL {
    let mut msg: MSG = core::mem::zeroed();
    let mut res: DWORD;

    while 1 != 0 {
        res = MsgWaitForMultipleObjects(1, &mut handle, (FALSE) as BOOL, INFINITE, QS_ALLINPUT);
        match res {
            WAIT_OBJECT_0 => {
                return (TRUE) as BOOL;
            }
            x if x == WAIT_OBJECT_0 + 1 => {
                if GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) < 0 {
                    return (FALSE) as BOOL;
                }

                TranslateMessage(&mut msg);
                DispatchMessageW(&mut msg);
            }
            _ => {
                return (FALSE) as BOOL;
            }
        }
    }
    0
}

unsafe extern "C" fn get_default_source(
    mut typelib: *mut ITypeLib,
    mut clsid: *const CLSID,
    mut iid: *mut IID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut src_typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut attr: *mut TYPEATTR = core::ptr::null_mut::<TYPEATTR>();
    let mut type_flags: core::ffi::c_int = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    hres = ITypeLib_GetTypeInfoOfGuid(typelib, clsid as *const GUID, &raw mut typeinfo);
    if ((hres) < 0) {
        return hres;
    }

    hres = ITypeInfo_GetTypeAttr(typeinfo, &raw mut attr);
    if ((hres) < 0) {
        ITypeInfo_Release(typeinfo);
        return hres;
    }

    i = 0 as core::ffi::c_uint;
    while i < (*attr).cImplTypes as core::ffi::c_uint {
        hres = ITypeInfo_GetImplTypeFlags(typeinfo, i as UINT, &raw mut type_flags);
        if ((hres) >= 0) && (type_flags) as u32 == (IMPLTYPEFLAG_FSOURCE | IMPLTYPEFLAG_FDEFAULT) {
            let mut ref_0: HREFTYPE = 0;

            hres = ITypeInfo_GetRefTypeOfImplType(typeinfo, i as UINT, &raw mut ref_0);
            if ((hres) >= 0) {
                hres = ITypeInfo_GetRefTypeInfo(typeinfo, ref_0, &raw mut src_typeinfo);
            }
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    ITypeInfo_ReleaseTypeAttr(typeinfo, attr);
    ITypeInfo_Release(typeinfo);
    if ((hres) < 0) {
        return hres;
    }

    if src_typeinfo.is_null() {
        *iid = IID_NULL;
        return S_OK;
    }

    hres = ITypeInfo_GetTypeAttr(src_typeinfo, &raw mut attr);
    if ((hres) >= 0) {
        *iid = (*attr).guid as IID;
        ITypeInfo_ReleaseTypeAttr(src_typeinfo, attr);
    }
    ITypeInfo_Release(src_typeinfo);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn AtlGetObjectSourceInterface(
    unk: *mut IUnknown,
    libid: *mut GUID,
    iid: *mut IID,
    major: *mut u16,
    minor: *mut u16,
) -> HRESULT {
    let mut classinfo: *mut IProvideClassInfo2 = core::ptr::null_mut();
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut typelib: *mut ITypeLib = core::ptr::null_mut();
    let mut persist: *mut IPersist = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(unk, core::ptr::addr_of!(IID_IDispatch), &mut disp as *mut *mut IDispatch as *mut LPVOID);
    if hres < 0 {
        return hres;
    }

    hres = IDispatch_GetTypeInfo(disp, 0, 0, &mut typeinfo);
    IDispatch_Release(disp);
    if hres < 0 {
        return hres;
    }

    hres = ITypeInfo_GetContainingTypeLib(typeinfo, &mut typelib, core::ptr::null_mut());
    ITypeInfo_Release(typeinfo);
    if hres >= 0 {
        let mut attr: *mut TLIBATTR = core::ptr::null_mut();

        hres = ITypeLib_GetLibAttr(typelib, &mut attr);
        if hres >= 0 {
            *libid = (*attr).guid;
            *major = (*attr).wMajorVerNum;
            *minor = (*attr).wMinorVerNum;
            ITypeLib_ReleaseTLibAttr(typelib, attr);
        } else {
            ITypeLib_Release(typelib);
        }
    }
    if hres < 0 {
        return hres;
    }

    hres = IUnknown_QueryInterface(unk, core::ptr::addr_of!(IID_IProvideClassInfo2), &mut classinfo as *mut *mut IProvideClassInfo2 as *mut LPVOID);
    if hres >= 0 {
        hres = IProvideClassInfo2_GetGUID(classinfo, GUIDKIND_DEFAULT_SOURCE_DISP_IID, iid);
        IProvideClassInfo2_Release(classinfo);
        ITypeLib_Release(typelib);
        return hres;
    }

    hres = IUnknown_QueryInterface(unk, core::ptr::addr_of!(IID_IPersist), &mut persist as *mut *mut IPersist as *mut LPVOID);
    if hres >= 0 {
        let mut clsid: CLSID = core::mem::zeroed();

        hres = IPersist_GetClassID(persist, &mut clsid);
        if hres >= 0 {
            hres = get_default_source(typelib, &mut clsid, iid);
        }
        IPersist_Release(persist);
    }

    hres
}

// The C guards these with `#if _ATL_VER >= _ATL_VER90`: a typo for `_ATL_VER_90`. An undefined
// identifier is 0 in #if, so the C compiled them into every version, but only atl100.spec
// (#67/#68) exports them; the intended 9.0+ guard is what is built here.
#[cfg(feature = "atl100")]
#[no_mangle]
pub unsafe extern "system" fn AtlSetPerUserRegistration(bEnable: cpp_bool) -> HRESULT {
    FIXME!("stub: bEnable: %d\n", bEnable as c_int);
    E_NOTIMPL
}
#[cfg(feature = "atl100")]
#[no_mangle]
pub unsafe extern "system" fn AtlGetPerUserRegistration(pbEnabled: *mut cpp_bool) -> HRESULT {
    FIXME!("stub: returning false\n");
    *pbEnabled = 0;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AtlGetVersion(pReserved: *mut core::ffi::c_void) -> DWORD {
    TRACE!("version %04x (%p)\n", ATL_VER, pReserved);
    ATL_VER as DWORD
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL);
        }
        DLL_PROCESS_DETACH => {
            if !lpvReserved.is_null() {
                // fall out of the switch
            } else if !catreg.is_null() {
                ICatRegister_Release(catreg);
            }
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
