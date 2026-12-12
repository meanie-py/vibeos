use crate::urlmon::bindctx::CreateAsyncBindCtx;
use crate::urlmon::download::URLDownloadToFileW;
use crate::urlmon::binding::bind_to_object;
use crate::urlmon::binding::bind_to_storage;
use crate::urlmon::session::is_registered_protocol;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_82DB442E7A60: [u16; 5] = [0x006Fu16, 0x0070, 0x0065, 0x006E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut create_flags_map: [DWORD; 3] = [
    Uri_CREATE_FILE_USE_DOS_PATH as DWORD,
    0 as ::core::ffi::c_int as DWORD,
    Uri_CREATE_NO_CANONICALIZE as DWORD,
];

static mut combine_flags_map: [DWORD; 3] = [
    URL_FILE_USE_PATHURL as DWORD,
    0 as ::core::ffi::c_int as DWORD,
    URL_DONT_SIMPLIFY as DWORD,
];

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon): debug-channel plumbing is supplied by the crate's DPRINT/TRACE macros.

#[repr(C)]
pub struct URLMoniker {
    pub IMoniker_iface: IMoniker,
    pub IUriContainer_iface: IUriContainer,
    pub ref_: LONG,
    pub uri: *mut IUri,
    pub URLName: BSTR,
}

pub type PURLMoniker = *mut URLMoniker;

#[allow(non_upper_case_globals)]
unsafe extern "C" fn impl_from_IMoniker(iface: *mut IMoniker) -> *mut URLMoniker {
    return CONTAINING_RECORD!(iface, URLMoniker, IMoniker_iface);
}

unsafe extern "system" fn URLMoniker_QueryInterface(iface: *mut IMoniker, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IPersist, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IPersistStream, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IMoniker, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IAsyncMoniker, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IUriContainer, riid) != 0 {
        *ppv = &raw mut (*This).IUriContainer_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s,%p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn URLMoniker_AddRef(iface: *mut IMoniker) -> ULONG {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) ref=%lu\n", This, refCount);
    return refCount;
}

unsafe extern "system" fn URLMoniker_Release(iface: *mut IMoniker) -> ULONG {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut refCount: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;

    if refCount == 0 {
        if !(*This).uri.is_null() {
            IUri_Release((*This).uri);
        }
        SysFreeString((*This).URLName);
        free(This as *mut ::core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return refCount;
}

unsafe extern "system" fn URLMoniker_GetClassID(iface: *mut IMoniker, pClassID: *mut CLSID) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut URLMoniker = impl_from_IMoniker(iface);

    if pClassID.is_null() {
        return E_POINTER;
    }

    /* Windows always returns CLSID_StdURLMoniker */
    *pClassID = CLSID_StdURLMoniker;
    return S_OK;
}

unsafe extern "system" fn URLMoniker_IsDirty(iface: *mut IMoniker) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);

    return S_FALSE;
}

unsafe extern "system" fn URLMoniker_Load(iface: *mut IMoniker, pStm: *mut IStream) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut new_uri_str: *mut WCHAR = core::ptr::null_mut();
    let mut new_uri: *mut IUri = core::ptr::null_mut();
    let mut new_url: BSTR = core::ptr::null_mut();
    let mut size: ULONG = 0;
    let mut got: ULONG = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p,%p)\n", This, pStm);

    if pStm.is_null() {
        return E_INVALIDARG;
    }

    /*
     * NOTE
     *  Writes a ULONG containing length of unicode string, followed
     *  by that many unicode characters
     */
    hres = IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(size) as LPVOID,
        core::mem::size_of::<ULONG>() as ULONG,
        core::ptr::addr_of_mut!(got),
    );
    if hres < 0 {
        return hres;
    }
    if got as usize != core::mem::size_of::<ULONG>() as usize {
        return E_FAIL;
    }

    new_uri_str = malloc(
        (size as usize).wrapping_add(core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if new_uri_str.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = IStream_Read(
        pStm,
        new_uri_str as LPVOID,
        size,
        core::ptr::null_mut(),
    );
    *new_uri_str.add((size as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize)) =
        0 as WCHAR;
    if hres >= 0 {
        hres = CreateUri(
            new_uri_str as LPCWSTR,
            0 as DWORD,
            0 as DWORD_PTR,
            core::ptr::addr_of_mut!(new_uri),
        );
    }
    free(new_uri_str as LPVOID);
    if hres < 0 {
        return hres;
    }

    hres = IUri_GetDisplayUri(new_uri, core::ptr::addr_of_mut!(new_url));
    if hres < 0 {
        IUri_Release(new_uri);
        return hres;
    }

    SysFreeString((*This).URLName);
    if !(*This).uri.is_null() {
        IUri_Release((*This).uri);
    }

    (*This).uri = new_uri;
    (*This).URLName = new_url;
    return S_OK;
}

unsafe extern "system" fn URLMoniker_Save(iface: *mut IMoniker, pStm: *mut IStream, fClearDirty: BOOL) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut res: HRESULT;
    let mut size: ULONG;

    if pStm.is_null() {
        return E_INVALIDARG;
    }

    size = (SysStringLen((*This).URLName) + 1) * (core::mem::size_of::<WCHAR>() as ULONG);
    res = IStream_Write(pStm, &mut size as *mut ULONG as *const core::ffi::c_void, core::mem::size_of::<ULONG>() as ULONG, core::ptr::null_mut());
    if res >= 0 {
        res = IStream_Write(pStm, (*This).URLName as *const core::ffi::c_void, size, core::ptr::null_mut());
    }

    return res;
}
unsafe extern "system" fn URLMoniker_GetSizeMax(
    mut iface: *mut IMoniker,
    mut pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_TRACE!("(%p,%p)\n", This, pcbSize);
    if pcbSize.is_null() {
        return E_INVALIDARG;
    }
    (*pcbSize).QuadPart = (::core::mem::size_of::<ULONG>() as usize).wrapping_add(
        (SysStringLen((*This).URLName).wrapping_add(1 as UINT) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
    ) as ULONGLONG;
    return S_OK;
}
unsafe extern "system" fn URLMoniker_BindToObject(iface: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut obj_tbl: *mut IRunningObjectTable = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = IBindCtx_GetRunningObjectTable(pbc, core::ptr::addr_of_mut!(obj_tbl));
    if hres >= 0 {
        hres = IRunningObjectTable_IsRunning(obj_tbl, core::ptr::addr_of_mut!((*This).IMoniker_iface));
        if hres == S_OK {
            let mut unk: *mut IUnknown = core::ptr::null_mut();

            hres = IRunningObjectTable_GetObject(obj_tbl, core::ptr::addr_of_mut!((*This).IMoniker_iface), core::ptr::addr_of_mut!(unk));
            if hres >= 0 {
                hres = IUnknown_QueryInterface(unk, riid, ppv);
                IUnknown_Release(unk);
            }

            IRunningObjectTable_Release(obj_tbl);
            return hres;
        }

        IRunningObjectTable_Release(obj_tbl);
    }

    if (*This).uri.is_null() {
        *ppv = core::ptr::null_mut();
        return MK_E_SYNTAX;
    }

    return bind_to_object(core::ptr::addr_of_mut!((*This).IMoniker_iface), (*This).uri, pbc, riid, ppv);
}

unsafe extern "system" fn URLMoniker_BindToStorage(iface: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    TRACE!("(%p)->(%p %p %s %p)\n", This, pbc, pmkToLeft, debugstr_guid(riid), ppvObject);
    if !ppvObject.is_null() {
        *ppvObject = core::ptr::null_mut();
    }
    if pbc.is_null() || ppvObject.is_null() {
        return E_INVALIDARG;
    }
    if !pmkToLeft.is_null() {
        FIXME!("Unsupported pmkToLeft\n");
    }
    if (*This).uri.is_null() {
        return MK_E_SYNTAX;
    }
    return bind_to_storage((*This).uri, pbc, riid, ppvObject);
}

unsafe extern "system" fn URLMoniker_Reduce(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut dwReduceHowFar: DWORD,
    mut ppmkToLeft: *mut *mut IMoniker,
    mut ppmkReduced: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_TRACE!("(%p,%p,%ld,%p,%p)\n", This, pbc, dwReduceHowFar, ppmkToLeft, ppmkReduced);
    if ppmkReduced.is_null() {
        return E_INVALIDARG;
    }
    IMoniker_AddRef(iface);
    *ppmkReduced = iface;
    return MK_S_REDUCED_TO_SELF;
}
unsafe extern "system" fn URLMoniker_ComposeWith(
    mut iface: *mut IMoniker,
    mut right: *mut IMoniker,
    mut only_if_not_generic: BOOL,
    mut composite: *mut *mut IMoniker,
) -> HRESULT {
    let mut res: HRESULT = 0;
    let mut right_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut uri_container: *mut IUriContainer = ::core::ptr::null_mut::<IUriContainer>();
    WINE_TRACE!("(%p)->(%p,%d,%p)\n", iface, right, only_if_not_generic, composite);
    if right.is_null() || composite.is_null() {
        return E_INVALIDARG;
    }
    res = IMoniker_QueryInterface(
        right,
        &raw const IID_IUriContainer,
        &raw mut uri_container as *mut *mut ::core::ffi::c_void,
    );
    if res >= 0 {
        res = IUriContainer_GetIUri(uri_container, &raw mut right_uri);
        if res >= 0 {
            res = CreateURLMonikerEx2(iface, right_uri, composite, 0 as DWORD);
        }
        IUriContainer_Release(uri_container);
        return res;
    }
    if only_if_not_generic != 0 {
        return MK_E_NEEDGENERIC;
    }
    return CreateGenericComposite(
        iface as LPMONIKER,
        right as LPMONIKER,
        composite as *mut LPMONIKER,
    );
}

unsafe extern "system" fn URLMoniker_Enum(
    iface: *mut IMoniker,
    fForward: BOOL,
    ppenumMoniker: *mut *mut IEnumMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);

    TRACE!("(%p,%d,%p)\n", This, fForward, ppenumMoniker);

    if ppenumMoniker.is_null() {
        return E_INVALIDARG;
    }

    /* Does not support sub-monikers */
    *ppenumMoniker = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn URLMoniker_IsEqual(iface: *mut IMoniker, pmkOtherMoniker: *mut IMoniker) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut clsid: CLSID = core::mem::zeroed();
    let mut urlPath: LPOLESTR = core::ptr::null_mut::<OLECHAR>();
    let mut bind: *mut IBindCtx = core::ptr::null_mut::<IBindCtx>();
    let mut res: HRESULT = 0;
    WINE_TRACE!("(%p,%p)\n", This, pmkOtherMoniker);
    if pmkOtherMoniker.is_null() {
        return E_INVALIDARG;
    }

    IMoniker_GetClassID(pmkOtherMoniker, core::ptr::addr_of_mut!(clsid));

    if IsEqualCLSID!(core::ptr::addr_of_mut!(clsid), core::ptr::addr_of!(CLSID_StdURLMoniker)) == 0 {
        return S_FALSE;
    }

    res = CreateBindCtx(0, core::ptr::addr_of_mut!(bind));
    if res < 0 {
        return res;
    }

    res = S_FALSE;
    if IMoniker_GetDisplayName(
        pmkOtherMoniker,
        bind,
        core::ptr::null_mut::<IMoniker>(),
        core::ptr::addr_of_mut!(urlPath),
    ) >= 0
    {
        let mut result: i32 = lstrcmpiW(urlPath as LPCWSTR, (*This).URLName as LPCWSTR);
        CoTaskMemFree(urlPath as LPVOID);
        if result == 0 {
            res = S_OK;
        }
    }
    IBindCtx_Release(bind);
    return res;
}

unsafe extern "system" fn URLMoniker_Hash(iface: *mut IMoniker, pdwHash: *mut DWORD) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut h: i32 = 0;
    let mut i: i32;
    let mut skip: i32;
    let mut len: i32;
    let mut off: i32 = 0;
    let mut val: LPOLESTR;

    if pdwHash.is_null() {
        return E_INVALIDARG;
    }
    val = (*This).URLName as LPOLESTR;
    len = lstrlenW(val as LPCWSTR);

    if len < 16 {
        i = len;
        while i > 0 {
            let fresh = off;
            off = off.wrapping_add(1);
            h = h
                .wrapping_mul(37)
                .wrapping_add(*val.offset(fresh as isize) as i32);
            i -= 1;
        }
    } else {
        skip = len / 8;
        i = len;
        while i > 0 {
            h = h
                .wrapping_mul(39)
                .wrapping_add(*val.offset(off as isize) as i32);
            i -= skip;
            off += skip;
        }
    }
    *pdwHash = h as DWORD;
    return S_OK;
}

unsafe extern "system" fn URLMoniker_IsRunning(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut pmkToLeft: *mut IMoniker,
    mut pmkNewlyRunning: *mut IMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_FIXME!("(%p)->(%p,%p,%p): stub\n", This, pbc, pmkToLeft, pmkNewlyRunning);
    return E_NOTIMPL;
}
unsafe extern "system" fn URLMoniker_GetTimeOfLastChange(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut pmkToLeft: *mut IMoniker,
    mut pFileTime: *mut FILETIME,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_FIXME!("(%p)->(%p,%p,%p): stub\n", This, pbc, pmkToLeft, pFileTime);
    return E_NOTIMPL;
}

unsafe extern "system" fn URLMoniker_Inverse(iface: *mut IMoniker, ppmk: *mut *mut IMoniker) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    return MK_E_NOINVERSE;
}

unsafe extern "system" fn URLMoniker_CommonPrefixWith(
    mut iface: *mut IMoniker,
    mut pmkOther: *mut IMoniker,
    mut ppmkPrefix: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_FIXME!("(%p)->(%p,%p): stub\n", This, pmkOther, ppmkPrefix);
    return E_NOTIMPL;
}

unsafe extern "system" fn URLMoniker_RelativePathTo(
    mut iface: *mut IMoniker,
    mut pmOther: *mut IMoniker,
    mut ppmkRelPath: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    WINE_FIXME!("(%p)->(%p,%p): stub\n", This, pmOther, ppmkRelPath);
    return E_NOTIMPL;
}

unsafe extern "system" fn URLMoniker_GetDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    ppszDisplayName: *mut LPOLESTR,
) -> HRESULT {
    let This: *mut URLMoniker = impl_from_IMoniker(iface);
    let mut len: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p,%p,%p,%p)\n", This, pbc, pmkToLeft, ppszDisplayName);
    if ppszDisplayName.is_null() {
        return E_INVALIDARG;
    }
    if (*This).URLName.is_null() {
        return E_OUTOFMEMORY;
    }
    len = (SysStringLen((*This).URLName).wrapping_add(1 as UINT))
        as ::core::ffi::c_int;
    *ppszDisplayName = CoTaskMemAlloc(
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPOLESTR;
    if (*ppszDisplayName).is_null() {
        return E_OUTOFMEMORY;
    }
    lstrcpyW(*ppszDisplayName, (*This).URLName as LPCWSTR);
    return S_OK;
}

unsafe extern "system" fn URLMoniker_ParseDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pszDisplayName: LPOLESTR,
    pchEaten: *mut ULONG,
    ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);
    FIXME!(
        "(%p)->(%p,%p,%p,%p,%p): stub\n",
        This,
        pbc,
        pmkToLeft,
        pszDisplayName,
        pchEaten,
        ppmkOut
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn URLMoniker_IsSystemMoniker(iface: *mut IMoniker, pwdMksys: *mut DWORD) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IMoniker(iface);

    if pwdMksys.is_null() {
        return E_INVALIDARG;
    }

    *pwdMksys = (MKSYS_URLMONIKER) as DWORD;
    return S_OK;
}

unsafe extern "C" fn impl_from_IUriContainer(iface: *mut IUriContainer) -> *mut URLMoniker {
    return (iface as *mut u8).sub(core::mem::offset_of!(URLMoniker, IUriContainer_iface)) as *mut URLMoniker;
}

unsafe extern "system" fn UriContainer_QueryInterface(iface: *mut IUriContainer, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IUriContainer(iface);
    return IMoniker_QueryInterface(core::ptr::addr_of_mut!((*This).IMoniker_iface), riid, ppv);
}

unsafe extern "system" fn UriContainer_AddRef(iface: *mut IUriContainer) -> ULONG {
    let mut This: *mut URLMoniker = impl_from_IUriContainer(iface);
    return IMoniker_AddRef(core::ptr::addr_of_mut!((*This).IMoniker_iface));
}

unsafe extern "system" fn UriContainer_Release(iface: *mut IUriContainer) -> ULONG {
    let mut This: *mut URLMoniker = impl_from_IUriContainer(iface);
    return IMoniker_Release(core::ptr::addr_of_mut!((*This).IMoniker_iface));
}

unsafe extern "system" fn UriContainer_GetIUri(iface: *mut IUriContainer, ppIUri: *mut *mut IUri) -> HRESULT {
    let mut This: *mut URLMoniker = impl_from_IUriContainer(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ppIUri);
    if (*This).uri.is_null() {
        *ppIUri = ::core::ptr::null_mut::<IUri>();
        return S_FALSE;
    }
    IUri_AddRef((*This).uri);
    *ppIUri = (*This).uri;
    return S_OK;
}

unsafe extern "C" fn create_moniker(mut uri: *mut IUri, mut ret: *mut *mut URLMoniker) -> HRESULT {
    let mut mon: *mut URLMoniker = core::ptr::null_mut::<URLMoniker>();
    let mut hres: HRESULT = 0;
    mon = malloc(core::mem::size_of::<URLMoniker>() as size_t) as *mut URLMoniker;
    if mon.is_null() {
        return E_OUTOFMEMORY;
    }
    (*mon).IMoniker_iface.lpVtbl = &raw const URLMonikerVtbl;
    (*mon).IUriContainer_iface.lpVtbl = &raw const UriContainerVtbl;
    (*mon).ref_ = 1 as LONG;
    if !uri.is_null() {
        hres = IUri_GetDisplayUri(uri, &raw mut (*mon).URLName);
        if hres < 0 {
            free(mon as *mut core::ffi::c_void);
            return hres;
        }
        IUri_AddRef(uri);
        (*mon).uri = uri;
    } else {
        (*mon).URLName = core::ptr::null_mut::<OLECHAR>();
        (*mon).uri = core::ptr::null_mut::<IUri>();
    }
    URLMON_LockModule();
    *ret = mon;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn StdURLMoniker_Construct(outer: *mut IUnknown, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut mon: *mut URLMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_moniker(core::ptr::null_mut(), core::ptr::addr_of_mut!(mon));
    if hres < 0 {
        return hres;
    }

    *ppv = core::ptr::addr_of_mut!((*mon).IMoniker_iface) as *mut core::ffi::c_void;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateURLMonikerEx(
    mut pmkContext: *mut IMoniker,
    mut szURL: LPCWSTR,
    mut ppmk: *mut *mut IMoniker,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut base_uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut obj: *mut URLMoniker = core::ptr::null_mut::<URLMoniker>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p, %s, %p, %08lx)\n", pmkContext, debugstr_w(szURL as *const WCHAR), ppmk, dwFlags);
    if !ppmk.is_null() {
        *ppmk = core::ptr::null_mut::<IMoniker>();
    }
    if szURL.is_null() || ppmk.is_null() {
        return E_INVALIDARG;
    }
    if (dwFlags as usize) >= ARRAY_SIZE!(create_flags_map) as usize {
        WINE_FIXME!("Unsupported flags %lx\n", dwFlags);
        return E_INVALIDARG;
    }
    if !pmkContext.is_null() {
        let mut uri_container: *mut IUriContainer = core::ptr::null_mut::<IUriContainer>();
        hres = IMoniker_QueryInterface(
            pmkContext,
            &raw const IID_IUriContainer,
            &raw mut uri_container as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IUriContainer_GetIUri(uri_container, &raw mut base_uri);
            IUriContainer_Release(uri_container);
            if hres < 0 {
                return hres;
            }
        }
    }
    if !base_uri.is_null() {
        hres = CoInternetCombineUrlEx(
            base_uri,
            szURL,
            combine_flags_map[dwFlags as usize],
            &raw mut uri,
            0 as DWORD_PTR,
        );
        IUri_Release(base_uri);
    } else {
        hres = CreateUri(
            szURL,
            (Uri_CREATE_ALLOW_RELATIVE | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME) as DWORD
                | create_flags_map[dwFlags as usize],
            0 as DWORD_PTR,
            &raw mut uri,
        );
    }
    if hres < 0 {
        return hres;
    }
    hres = create_moniker(uri, &raw mut obj);
    IUri_Release(uri);
    if hres < 0 {
        return hres;
    }
    *ppmk = &raw mut (*obj).IMoniker_iface;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateURLMonikerEx2(
    pmkContext: *mut IMoniker,
    pUri: *mut IUri,
    ppmk: *mut *mut IMoniker,
    dwFlags: DWORD,
) -> HRESULT {
    let mut context_uri: *mut IUri = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut uri_container: *mut IUriContainer = core::ptr::null_mut();
    let mut ret: *mut URLMoniker = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!("(%p %p %p %lx)\n", pmkContext, pUri, ppmk, dwFlags);

    if !ppmk.is_null() {
        *ppmk = core::ptr::null_mut();
    }

    if pUri.is_null() || ppmk.is_null() {
        return E_INVALIDARG;
    }

    if dwFlags as usize >= ARRAY_SIZE!(create_flags_map) as usize {
        FIXME!("Unsupported flags %lx\n", dwFlags);
        return E_INVALIDARG;
    }

    if !pmkContext.is_null() {
        hres = IMoniker_QueryInterface(
            pmkContext,
            core::ptr::addr_of!(IID_IUriContainer),
            core::ptr::addr_of_mut!(uri_container) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IUriContainer_GetIUri(uri_container, core::ptr::addr_of_mut!(context_uri));
            if hres < 0 {
                context_uri = core::ptr::null_mut();
            }
            IUriContainer_Release(uri_container);
        }
    }

    if !context_uri.is_null() {
        hres = CoInternetCombineIUri(
            context_uri,
            pUri,
            combine_flags_map[dwFlags as usize],
            core::ptr::addr_of_mut!(uri),
            0,
        );
        IUri_Release(context_uri);
        if hres < 0 {
            return hres;
        }
    } else {
        uri = pUri;
        IUri_AddRef(uri);
    }

    hres = create_moniker(uri, core::ptr::addr_of_mut!(ret));
    IUri_Release(uri);
    if hres < 0 {
        return hres;
    }

    *ppmk = core::ptr::addr_of_mut!((*ret).IMoniker_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateURLMoniker(pmkContext: *mut IMoniker, szURL: LPCWSTR, ppmk: *mut *mut IMoniker) -> HRESULT {
    return CreateURLMonikerEx(pmkContext, szURL, ppmk, URL_MK_LEGACY);
}

#[no_mangle]
pub unsafe extern "system" fn IsAsyncMoniker(mut pmk: *mut IMoniker) -> HRESULT {
    let mut am: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
    WINE_TRACE!("(%p)\n", pmk);
    if pmk.is_null() {
        return E_INVALIDARG;
    }
    if (IMoniker_QueryInterface(
        pmk,
        &raw const IID_IAsyncMoniker,
        &raw mut am as *mut *mut ::core::ffi::c_void,
    )) >= 0
    {
        IUnknown_Release(am);
        return S_OK;
    }
    return S_FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn BindAsyncMoniker(pmk: *mut IMoniker, grfOpt: DWORD, pbsc: *mut IBindStatusCallback, iidResult: REFIID, ppvResult: *mut LPVOID) -> HRESULT {
    let mut pbc: LPBC = core::ptr::null_mut();
    let mut hr: HRESULT = E_INVALIDARG;

    if !pmk.is_null() && !ppvResult.is_null() {
        *ppvResult = core::ptr::null_mut();

        hr = CreateAsyncBindCtx(0, pbsc, core::ptr::null_mut(), core::ptr::addr_of_mut!(pbc));
        if hr == NOERROR {
            hr = IMoniker_BindToObject(pmk, pbc, core::ptr::null_mut(), iidResult, ppvResult);
            IBindCtx_Release(pbc);
        }
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn MkParseDisplayNameEx(
    mut pbc: *mut IBindCtx,
    mut szDisplayName: LPCWSTR,
    mut pchEaten: *mut ULONG,
    mut ppmk: *mut LPMONIKER,
) -> HRESULT {
    WINE_TRACE!("(%p %s %p %p)\n", pbc, debugstr_w(szDisplayName as *const WCHAR), pchEaten, ppmk);

    if pbc.is_null()
        || szDisplayName.is_null()
        || *szDisplayName == 0
        || pchEaten.is_null()
        || ppmk.is_null()
    {
        return E_INVALIDARG;
    }

    if is_registered_protocol(szDisplayName) != 0 {
        let mut hres: HRESULT = 0;

        hres = CreateURLMoniker(
            core::ptr::null_mut::<IMoniker>(),
            szDisplayName,
            ppmk as *mut *mut IMoniker,
        );
        if hres >= 0 {
            *pchEaten = lstrlenW(szDisplayName) as ULONG;
            return hres;
        }
    }

    return MkParseDisplayName(pbc as LPBC, szDisplayName as LPCOLESTR, pchEaten, ppmk);
}

#[no_mangle]
pub unsafe extern "system" fn URLDownloadToCacheFileA(
    mut lpUnkCaller: LPUNKNOWN,
    mut szURL: LPCSTR,
    mut szFileName: LPSTR,
    mut dwBufLength: DWORD,
    mut dwReserved: DWORD,
    mut pBSC: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut url: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut file_name: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: core::ffi::c_int = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p %s %p %ld %ld %p)\n", lpUnkCaller, debugstr_a(szURL as *const core::ffi::c_char), szFileName, dwBufLength, dwReserved, pBSC);
    if !szURL.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            szURL,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as core::ffi::c_int,
        );
        url = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            szURL,
            -(1 as core::ffi::c_int),
            url,
            len,
        );
    }
    if !szFileName.is_null() {
        file_name = malloc(
            (dwBufLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
    }
    hres = URLDownloadToCacheFileW(
        lpUnkCaller,
        url as LPCWSTR,
        file_name,
        (dwBufLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        dwReserved,
        pBSC,
    );
    if hres >= 0 as HRESULT && !file_name.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            file_name as LPCWSTR,
            -(1 as core::ffi::c_int),
            szFileName,
            dwBufLength as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    free(url as *mut core::ffi::c_void);
    free(file_name as *mut core::ffi::c_void);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn URLDownloadToCacheFileW(
    lpUnkCaller: LPUNKNOWN,
    szURL: LPCWSTR,
    szFileName: LPWSTR,
    dwBufLength: DWORD,
    dwReserved: DWORD,
    pBSC: LPBINDSTATUSCALLBACK,
) -> HRESULT {
    let mut cache_path: [WCHAR; (MAX_PATH + 1) as _] =
        [0; (MAX_PATH + 1) as _];
    let mut expire: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut modified: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut hr: HRESULT = 0;
    let mut ext: LPWSTR = core::ptr::null_mut();

    static mut header: [u16; 24] = [
    0x0048u16, 0x0054, 0x0054, 0x0050, 0x002F, 0x0031, 0x002E, 0x0030, 0x0020, 0x0032,
    0x0030, 0x0030, 0x0020, 0x004F, 0x004B, 0x005C, 0x0072, 0x005C, 0x006E, 0x005C,
    0x0072, 0x005C, 0x006E, 0x0000,
];

    if szURL.is_null() || szFileName.is_null() {
        return E_INVALIDARG;
    }

    ext = PathFindExtensionW(szURL);

    if CreateUrlCacheEntryW(
        szURL,
        0,
        ext as LPCWSTR,
        core::ptr::addr_of_mut!(cache_path) as *mut WCHAR as LPWSTR,
        0,
    ) == 0
    {
        return E_FAIL;
    }

    hr = URLDownloadToFileW(
        lpUnkCaller,
        szURL,
        core::ptr::addr_of_mut!(cache_path) as *mut WCHAR as LPCWSTR,
        0,
        pBSC,
    );
    if hr < 0 {
        return hr;
    }

    expire.dwHighDateTime = 0;
    expire.dwLowDateTime = 0;
    modified.dwHighDateTime = 0;
    modified.dwLowDateTime = 0;

    if CommitUrlCacheEntryW(
        szURL,
        core::ptr::addr_of_mut!(cache_path) as *mut WCHAR as LPCWSTR,
        expire,
        modified,
        NORMAL_CACHE_ENTRY as DWORD,
        core::ptr::addr_of_mut!(header) as *mut u16 as LPWSTR,
        core::mem::size_of::<[u16; 24]>() as DWORD,
        core::ptr::null::<WCHAR>(),
        core::ptr::null::<WCHAR>(),
    ) == 0
    {
        return E_FAIL;
    }

    if lstrlenW(core::ptr::addr_of_mut!(cache_path) as *mut WCHAR as LPCWSTR) as DWORD
        > dwBufLength
    {
        return E_OUTOFMEMORY;
    }

    lstrcpyW(szFileName, core::ptr::addr_of_mut!(cache_path) as *mut WCHAR as LPCWSTR);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn HlinkSimpleNavigateToMoniker(
    pmkTarget: *mut IMoniker,
    szLocation: LPCWSTR,
    szTargetFrameName: LPCWSTR,
    pUnk: *mut IUnknown,
    pbc: *mut IBindCtx,
    pbsc: *mut IBindStatusCallback,
    grfHLNF: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    let mut target: LPWSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = IMoniker_GetDisplayName(pmkTarget, pbc, core::ptr::null_mut(), core::ptr::addr_of_mut!(target));
    if hres == S_OK {
        hres = HlinkSimpleNavigateToString(
            target as LPCWSTR,
            szLocation,
            szTargetFrameName,
            pUnk,
            pbc,
            pbsc,
            grfHLNF,
            dwReserved,
        );
    }
    CoTaskMemFree(target as LPVOID);

    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn HlinkSimpleNavigateToString(
    szTarget: LPCWSTR,
    szLocation: LPCWSTR,
    szTargetFrameName: LPCWSTR,
    pUnk: *mut IUnknown,
    pbc: *mut IBindCtx,
    pbsc: *mut IBindStatusCallback,
    mut grfHLNF: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    /* undocumented: 0 means HLNF_OPENINNEWWINDOW*/
    if grfHLNF == 0 {
        grfHLNF = HLNF_OPENINNEWWINDOW;
    }

    if grfHLNF == HLNF_OPENINNEWWINDOW {
        let mut sei: SHELLEXECUTEINFOW = core::mem::zeroed();

        memset(
            core::ptr::addr_of_mut!(sei) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<SHELLEXECUTEINFOW>() as size_t,
        );
        sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
        sei.lpVerb = RUSTCONV_WSTR_82DB442E7A60.as_ptr();
        sei.nShow = (SW_SHOWNORMAL as i32);
        sei.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_NO_CONSOLE;
        sei.lpFile = szTarget;

        if ShellExecuteExW(core::ptr::addr_of_mut!(sei)) != 0 {
            return S_OK;
        }
    }

    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn HlinkNavigateString(pUnk: *mut IUnknown, szTarget: LPCWSTR) -> HRESULT {
    return HlinkSimpleNavigateToString(
        szTarget,
        core::ptr::null(),
        core::ptr::null(),
        pUnk,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        0,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GetSoftwareUpdateInfo(
    szDistUnit: LPCWSTR,
    psdi: LPSOFTDISTINFO,
) -> HRESULT {
    // FIXME("%s %p\n", debugstr_w(szDistUnit), psdi );
    E_FAIL
}

// COM vtable tables — generated from umon.c by vtbl_gen.py
/// umon.c:482 `static const IMonikerVtbl URLMonikerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static URLMonikerVtbl: IMonikerVtbl = IMonikerVtbl {
    QueryInterface: Some(URLMoniker_QueryInterface),
    AddRef: Some(URLMoniker_AddRef),
    Release: Some(URLMoniker_Release),
    GetClassID: Some(URLMoniker_GetClassID),
    IsDirty: Some(URLMoniker_IsDirty),
    Load: Some(URLMoniker_Load),
    Save: Some(URLMoniker_Save),
    GetSizeMax: Some(URLMoniker_GetSizeMax),
    BindToObject: Some(URLMoniker_BindToObject),
    BindToStorage: Some(URLMoniker_BindToStorage),
    Reduce: Some(URLMoniker_Reduce),
    ComposeWith: Some(URLMoniker_ComposeWith),
    Enum: Some(URLMoniker_Enum),
    IsEqual: Some(URLMoniker_IsEqual),
    Hash: Some(URLMoniker_Hash),
    IsRunning: Some(URLMoniker_IsRunning),
    GetTimeOfLastChange: Some(URLMoniker_GetTimeOfLastChange),
    Inverse: Some(URLMoniker_Inverse),
    CommonPrefixWith: Some(URLMoniker_CommonPrefixWith),
    RelativePathTo: Some(URLMoniker_RelativePathTo),
    GetDisplayName: Some(URLMoniker_GetDisplayName),
    ParseDisplayName: Some(URLMoniker_ParseDisplayName),
    IsSystemMoniker: Some(URLMoniker_IsSystemMoniker),
};

/// umon.c:548 `static const IUriContainerVtbl UriContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static UriContainerVtbl: IUriContainerVtbl = IUriContainerVtbl {
    QueryInterface: Some(UriContainer_QueryInterface),
    AddRef: Some(UriContainer_AddRef),
    Release: Some(UriContainer_Release),
    GetIUri: Some(UriContainer_GetIUri),
};
