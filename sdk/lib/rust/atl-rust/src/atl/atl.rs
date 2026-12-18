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

    if _ATL_VER > (_ATL_VER_30 as i32) || (*pM).cbSize > (ATLVer1Size) as _ {
        termfunc_elem = malloc(core::mem::size_of::<_ATL_TERMFUNC_ELEM>())
            as *mut _ATL_TERMFUNC_ELEM;
        (*termfunc_elem).pFunc = pFunc;
        (*termfunc_elem).dw = dw;
        (*termfunc_elem).pNext = (*pM).m_pTermFuncs;

        (*pM).m_pTermFuncs = termfunc_elem;
    }

    S_OK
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
#[no_mangle]
pub unsafe extern "system" fn AtlRegisterTypeLib(inst: HINSTANCE, index: *const WCHAR) -> HRESULT {
    let mut typelib: *mut ITypeLib = core::ptr::null_mut();
    let mut path: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = AtlLoadTypeLib(inst, index, &mut path, &mut typelib);
    if (hres < 0) {
        return hres;
    }

    hres = RegisterTypeLib(typelib, path, core::ptr::null());
    ITypeLib_Release(typelib);
    SysFreeString(path);
    hres
}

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

#[no_mangle]
pub unsafe extern "system" fn AtlSetPerUserRegistration(bEnable: cpp_bool) -> HRESULT {
    // FIXME("stub: bEnable: %d\n", bEnable);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn AtlGetPerUserRegistration(pbEnabled: *mut cpp_bool) -> HRESULT {
    *pbEnabled = 0;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AtlGetVersion(pReserved: *mut core::ffi::c_void) -> DWORD {
    WINE_TRACE!("version %04x (%p)\n", 0x300i32, pReserved);
    _ATL_VER as DWORD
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
