use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut global_internat: *mut internat_impl =
    ::core::ptr::null::<internat_impl>() as *mut internat_impl;

// WINE_DEFAULT_DEBUG_CHANNEL(inetcomm)
// (the channel storage is the prelude's __wine_dbch___default static)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct charset_entry {
    pub entry: list,
    pub cs_info: INETCSETINFO,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct internat_impl {
    pub IMimeInternational_iface: IMimeInternational,
    pub refs: LONG,
    pub cs: CRITICAL_SECTION,

    pub charsets: list,
    pub next_charset_handle: LONG,
    pub default_charset: HCHARSET,
}

// static IMimeInternationalVtbl mime_internat_vtbl = { ... };
// SKIPPED: COM vtable table, generated from the bindgen struct (vtbl_gen.py).

unsafe extern "C" fn impl_from_IMimeInternational(iface: *mut IMimeInternational) -> *mut internat_impl {
    return CONTAINING_RECORD!(iface, internat_impl, IMimeInternational_iface);
}

unsafe extern "C" fn get_mlang(ml: *mut *mut IMultiLanguage) -> HRESULT {
    return CoCreateInstance(
        &raw const CLSID_CMultiLanguage,
        ::core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER | CLSCTX_INPROC_HANDLER,
        &raw const IID_IMultiLanguage,
        ml as *mut LPVOID,
    );
}
unsafe extern "system" fn MimeInternat_QueryInterface(iface: *mut IMimeInternational, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false ||
        IsEqualGUID!(riid, &raw const IID_IMimeInternational) != false
    {
        IMimeInternational_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn MimeInternat_AddRef(iface: *mut IMimeInternational) -> ULONG {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs)) as ULONG;
}

unsafe extern "system" fn MimeInternat_Release(iface: *mut IMimeInternational) -> ULONG {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);
    let mut refs: ULONG;

    refs = (InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs))) as ULONG;
    if refs == 0 {
        let mut charset: *mut charset_entry;
        let mut cursor2: *mut charset_entry;

        charset = ((*This).charsets.next as *mut u8).offset(
            -(core::mem::offset_of!(charset_entry, entry) as isize),
        ) as *mut charset_entry;
        cursor2 = ((*charset).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(charset_entry, entry) as isize),
        ) as *mut charset_entry;
        while core::ptr::addr_of_mut!((*charset).entry) != core::ptr::addr_of_mut!((*This).charsets) {
            list_remove(core::ptr::addr_of_mut!((*charset).entry));
            HeapFree(GetProcessHeap(), 0, charset as LPVOID);
            charset = cursor2;
            cursor2 = ((*charset).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(charset_entry, entry) as isize),
            ) as *mut charset_entry;
        }
        (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).cs));
        HeapFree(GetProcessHeap(), 0, This as LPVOID);
    }

    refs
}

unsafe extern "system" fn MimeInternat_SetDefaultCharset(iface: *mut IMimeInternational, hCharset: HCHARSET) -> HRESULT {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);

    if hCharset.is_null() { return E_INVALIDARG; }
    // FIXME check hCharset is valid

    InterlockedExchangePointer(&raw mut (*This).default_charset as *mut *mut ::core::ffi::c_void, hCharset as *mut ::core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn MimeInternat_GetDefaultCharset(iface: *mut IMimeInternational, phCharset: LPHCHARSET) -> HRESULT {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);
    let mut hr: HRESULT = S_OK;

    if (*This).default_charset.is_null() {
        let mut hcs: HCHARSET = core::ptr::null_mut();
        hr = IMimeInternational_GetCodePageCharset(iface, GetACP() as CODEPAGEID, CHARSET_BODY, &mut hcs);
        if 0 <= hr {
            InterlockedCompareExchangePointer(&mut (*This).default_charset, hcs, core::ptr::null_mut());
        }
    }
    *phCharset = (*This).default_charset;

    return hr;
}

unsafe extern "C" fn mlang_getcodepageinfo(cp: UINT, mlang_cp_info: *mut MIMECPINFO) -> HRESULT {
    let mut hr: HRESULT;
    let mut ml: *mut IMultiLanguage = core::ptr::null_mut();

    hr = get_mlang(&raw mut ml);

    if 0 <= hr {
        hr = IMultiLanguage_GetCodePageInfo(ml, cp, mlang_cp_info);
        IMultiLanguage_Release(ml);
    }
    return hr;
}
unsafe extern "system" fn MimeInternat_GetCodePageCharset(
    iface: *mut IMimeInternational,
    cpiCodePage: CODEPAGEID,
    ctCsetType: CHARSETTYPE,
    phCharset: LPHCHARSET,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %d, %p)\n", iface, cpiCodePage, ctCsetType, phCharset);
    let mut hr: HRESULT;
    let mut mlang_cp_info: MIMECPINFO = core::mem::zeroed();

    *phCharset = core::ptr::null_mut();

    hr = mlang_getcodepageinfo(cpiCodePage, &mut mlang_cp_info);
    if hr >= 0 {
        let mut charset_nameW: *const WCHAR = core::ptr::null();
        let mut charset_name: *mut i8;
        let mut len: DWORD;

        match ctCsetType {
            CHARSET_BODY => {
                charset_nameW = mlang_cp_info.wszBodyCharset.as_ptr();
            }
            CHARSET_HEADER => {
                charset_nameW = mlang_cp_info.wszHeaderCharset.as_ptr();
            }
            CHARSET_WEB => {
                charset_nameW = mlang_cp_info.wszWebCharset.as_ptr();
            }
            _ => return (MIME_E_INVALID_CHARSET_TYPE) as i32,
        }
        len = WideCharToMultiByte(
            CP_ACP,
            0,
            charset_nameW,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as DWORD;
        charset_name = HeapAlloc(
            GetProcessHeap(),
            0,
            len as SIZE_T,
        ) as *mut i8;
        WideCharToMultiByte(
            CP_ACP,
            0,
            charset_nameW,
            -1,
            charset_name as LPSTR,
            len as i32,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        hr = IMimeInternational_FindCharset(iface, charset_name as LPCSTR, phCharset);
        HeapFree(
            GetProcessHeap(),
            0,
            charset_name as LPVOID,
        );
    }
    return hr;
}

unsafe extern "C" fn mlang_getcsetinfo(
    charset: *const core::ffi::c_char,
    mlang_info: *mut MIMECSETINFO,
) -> HRESULT {
    let len: DWORD = MultiByteToWideChar(
        CP_ACP,
        0,
        charset as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    ) as DWORD;
    let bstr: BSTR = SysAllocStringLen(
        core::ptr::null::<OLECHAR>(),
        len.wrapping_sub(1 as DWORD) as UINT,
    );
    let mut hr: HRESULT;
    let mut ml: *mut IMultiLanguage = core::ptr::null_mut::<IMultiLanguage>();

    MultiByteToWideChar(
        CP_ACP,
        0,
        charset as LPCSTR,
        -(1 as core::ffi::c_int),
        bstr as LPWSTR,
        len as core::ffi::c_int,
    );

    hr = get_mlang(&raw mut ml);

    if hr >= 0 as HRESULT {
        hr = IMultiLanguage_GetCharsetInfo(ml, bstr, mlang_info as PMIMECSETINFO);
        IMultiLanguage_Release(ml);
    }
    SysFreeString(bstr);
    if hr < 0 as HRESULT {
        hr = MIME_E_NOT_FOUND as HRESULT;
    }
    return hr;
}

unsafe extern "C" fn add_charset(
    list: *mut list,
    mlang_info: *mut MIMECSETINFO,
    handle: HCHARSET,
) -> HCHARSET {
    let charset: *mut charset_entry = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<charset_entry>()) as SIZE_T,
    ) as *mut charset_entry;

    WideCharToMultiByte(
        CP_ACP,
        0,
        (*mlang_info).wszCharset.as_ptr(),
        -1,
        (*charset).cs_info.szName.as_mut_ptr(),
        core::mem::size_of::<[CHAR; 128]>() as i32,
        core::ptr::null(),
        core::ptr::null_mut(),
    );
    (*charset).cs_info.cpiWindows = (*mlang_info).uiCodePage;
    (*charset).cs_info.cpiInternet = (*mlang_info).uiInternetEncoding;
    (*charset).cs_info.hCharset = handle;
    (*charset).cs_info.dwReserved1 = 0;
    list_add_head(list, core::ptr::addr_of_mut!((*charset).entry));

    (*charset).cs_info.hCharset
}

unsafe extern "system" fn MimeInternat_FindCharset(
    iface: *mut IMimeInternational,
    pszCharset: LPCSTR,
    phCharset: LPHCHARSET,
) -> HRESULT {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);
    let mut hr: HRESULT = (MIME_E_NOT_FOUND) as HRESULT;
    let mut charset: *mut charset_entry;

    *phCharset = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    charset = ((*This).charsets.next as *mut u8).offset(
        -(core::mem::offset_of!(charset_entry, entry) as isize),
    ) as *mut charset_entry;
    while core::ptr::addr_of_mut!((*charset).entry) != core::ptr::addr_of_mut!((*This).charsets) {
        if lstrcmpiA((*charset).cs_info.szName.as_ptr() as LPCSTR, pszCharset) == 0 {
            *phCharset = (*charset).cs_info.hCharset;
            hr = S_OK;
            break;
        }
        charset = ((*charset).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(charset_entry, entry) as isize),
        ) as *mut charset_entry;
    }

    if (hr) as u32 == MIME_E_NOT_FOUND {
        let mut mlang_info: MIMECSETINFO = core::mem::zeroed();

        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
        hr = mlang_getcsetinfo(pszCharset, core::ptr::addr_of_mut!(mlang_info));
        EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

        if (hr) >= 0 {
            *phCharset = add_charset(
                core::ptr::addr_of_mut!((*This).charsets),
                core::ptr::addr_of_mut!(mlang_info),
                UlongToHandle!(InterlockedIncrement(core::ptr::addr_of_mut!((*This).next_charset_handle))),
            );
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}
unsafe extern "system" fn MimeInternat_GetCharsetInfo(
    iface: *mut IMimeInternational,
    hCharset: HCHARSET,
    pCsetInfo: LPINETCSETINFO,
) -> HRESULT {
    let This: *mut internat_impl = impl_from_IMimeInternational(iface);
    let mut hr: HRESULT = (MIME_E_INVALID_HANDLE) as HRESULT;
    let mut charset: *mut charset_entry = core::ptr::null_mut::<charset_entry>();

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    // LIST_FOR_EACH_ENTRY(charset, &This->charsets, charset_entry, entry)
    charset = ((*This).charsets.next as *mut u8).offset(
        -(core::mem::offset_of!(charset_entry, entry) as isize),
    ) as *mut charset_entry;
    while core::ptr::addr_of_mut!((*charset).entry) != core::ptr::addr_of_mut!((*This).charsets) {
        if (*charset).cs_info.hCharset == hCharset {
            *pCsetInfo = (*charset).cs_info;
            hr = S_OK;
            break;
        } else {
            charset = ((*charset).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(charset_entry, entry) as isize),
            ) as *mut charset_entry;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr
}
unsafe extern "system" fn MimeInternat_GetCodePageInfo(
    iface: *mut IMimeInternational,
    cpiCodePage: CODEPAGEID,
    pCodePageInfo: LPCODEPAGEINFO,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn MimeInternat_CanConvertCodePages(
    iface: *mut IMimeInternational,
    cpiSource: CODEPAGEID,
    cpiDest: CODEPAGEID,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %ld)\n", iface, cpiSource, cpiDest);
    let mut hr: HRESULT;
    let mut ml: *mut IMultiLanguage = core::ptr::null_mut();

    hr = get_mlang(&raw mut ml);
    if 0 <= hr {
        hr = IMultiLanguage_IsConvertible(ml, cpiSource, cpiDest);
        IMultiLanguage_Release(ml);
    }

    hr
}
unsafe extern "system" fn MimeInternat_DecodeHeader(
    iface: *mut IMimeInternational,
    hCharset: HCHARSET,
    pszData: LPCSTR,
    pDecoded: LPPROPVARIANT,
    pRfc1522Info: LPRFC1522INFO,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeInternat_EncodeHeader(
    iface: *mut IMimeInternational,
    hCharset: HCHARSET,
    pData: LPPROPVARIANT,
    ppszEncoded: *mut LPSTR,
    pRfc1522Info: LPRFC1522INFO,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn MimeInternat_ConvertBuffer(iface: *mut IMimeInternational, cpiSource: CODEPAGEID, cpiDest: CODEPAGEID, pIn: LPBLOB, pOut: LPBLOB, pcbRead: *mut ULONG) -> HRESULT {
    TRACE!("(%p)->(%ld, %ld, %p, %p, %p)\n", iface, cpiSource, cpiDest, pIn, pOut, pcbRead);
    let mut hr: HRESULT;
    let mut ml: *mut IMultiLanguage = core::ptr::null_mut();

    *pcbRead = 0;
    (*pOut).cbSize = 0;

    hr = get_mlang(&mut ml);
    if (hr >= 0) {
        let mut mode: DWORD = 0;
        let mut in_size: UINT = (*pIn).cbSize as UINT;
        let mut out_size: UINT = 0;

        hr = IMultiLanguage_ConvertString(ml, &mut mode, cpiSource as DWORD, cpiDest as DWORD, (*pIn).pBlobData, &mut in_size, core::ptr::null_mut(), &mut out_size);
        if hr == S_OK {
            (*pOut).pBlobData = CoTaskMemAlloc(out_size as SIZE_T) as *mut BYTE;
            if (*pOut).pBlobData.is_null() {
                hr = E_OUTOFMEMORY;
            } else {
                mode = 0;
                in_size = (*pIn).cbSize as UINT;
                hr = IMultiLanguage_ConvertString(ml, &mut mode, cpiSource as DWORD, cpiDest as DWORD, (*pIn).pBlobData, &mut in_size, (*pOut).pBlobData, &mut out_size);

                if hr == S_OK {
                    *pcbRead = in_size as ULONG;
                    (*pOut).cbSize = out_size as ULONG;
                } else {
                    CoTaskMemFree((*pOut).pBlobData as LPVOID);
                }
            }
        }
        IMultiLanguage_Release(ml);
    }

    return hr;
}

unsafe extern "system" fn MimeInternat_ConvertString(
    iface: *mut IMimeInternational,
    mut cpiSource: CODEPAGEID,
    cpiDest: CODEPAGEID,
    pIn: LPPROPVARIANT,
    pOut: LPPROPVARIANT,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %ld, %p %p)\n", iface, cpiSource, cpiDest, pIn, pOut);
    let mut hr: HRESULT;
    let mut src_len: i32;
    let mut ml: *mut IMultiLanguage = core::ptr::null_mut();

    match (*pIn).vt as i32 {
        VT_LPSTR => {
            if cpiSource == CP_UNICODE {
                cpiSource = GetACP() as CODEPAGEID;
            }
            src_len = strlen((*pIn).__bindgen_anon_1.pszVal as *const i8) as i32;
        }
        VT_LPWSTR => {
            cpiSource = CP_UNICODE;
            src_len = (lstrlenW((*pIn).__bindgen_anon_1.pwszVal as LPCWSTR) as usize
                * core::mem::size_of::<WCHAR>()) as i32;
        }
        _ => return E_INVALIDARG,
    }

    hr = get_mlang(&mut ml);
    if hr >= 0 {
        let mut mode: DWORD = 0;
        let mut in_size: UINT = src_len as UINT;
        let mut out_size: UINT = 0;

        hr = IMultiLanguage_ConvertString(
            ml,
            &mut mode,
            cpiSource as DWORD,
            cpiDest as DWORD,
            (*pIn).__bindgen_anon_1.pszVal as *mut BYTE,
            &mut in_size,
            core::ptr::null_mut(),
            &mut out_size,
        );
        if hr == S_OK {
            out_size += if cpiDest == CP_UNICODE {
                core::mem::size_of::<WCHAR>() as UINT
            } else {
                core::mem::size_of::<i8>() as UINT
            };

            (*pOut).__bindgen_anon_1.pszVal = CoTaskMemAlloc(out_size as SIZE_T) as LPSTR;
            if (*pOut).__bindgen_anon_1.pszVal.is_null() {
                hr = E_OUTOFMEMORY;
            } else {
                mode = 0;
                in_size = src_len as UINT;
                hr = IMultiLanguage_ConvertString(
                    ml,
                    &mut mode,
                    cpiSource as DWORD,
                    cpiDest as DWORD,
                    (*pIn).__bindgen_anon_1.pszVal as *mut BYTE,
                    &mut in_size,
                    (*pOut).__bindgen_anon_1.pszVal as *mut BYTE,
                    &mut out_size,
                );

                if hr == S_OK {
                    if cpiDest == CP_UNICODE {
                        *(*pOut)
                            .__bindgen_anon_1.pwszVal
                            .offset((out_size as usize / core::mem::size_of::<WCHAR>()) as isize) =
                            0;
                        (*pOut).vt = (VT_LPWSTR as u16);
                    } else {
                        *(*pOut).__bindgen_anon_1.pszVal.offset(out_size as isize) = 0;
                        (*pOut).vt = (VT_LPSTR as u16);
                    }
                } else {
                    CoTaskMemFree((*pOut).__bindgen_anon_1.pszVal as LPVOID);
                }
            }
        }
        IMultiLanguage_Release(ml);
    }
    hr
}
unsafe extern "system" fn MimeInternat_MLANG_ConvertInetReset(
    iface: *mut IMimeInternational,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeInternat_MLANG_ConvertInetString(
    iface: *mut IMimeInternational,
    cpiSource: CODEPAGEID,
    cpiDest: CODEPAGEID,
    pSource: LPCSTR,
    pnSizeOfSource: *mut i32,
    pDestination: LPSTR,
    pnDstSize: *mut i32,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeInternat_Rfc1522Decode(
    iface: *mut IMimeInternational,
    pszValue: LPCSTR,
    pszCharset: LPSTR,
    cchmax: ULONG,
    ppszDecoded: *mut LPSTR,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeInternat_Rfc1522Encode(
    iface: *mut IMimeInternational,
    pszValue: LPCSTR,
    hCharset: HCHARSET,
    ppszEncoded: *mut LPSTR,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MimeInternational_Construct(internat: *mut *mut IMimeInternational) -> HRESULT {
    global_internat = HeapAlloc(GetProcessHeap(), 0, (core::mem::size_of::<internat_impl>()) as SIZE_T) as *mut internat_impl;
    (*global_internat).IMimeInternational_iface.lpVtbl = core::ptr::addr_of!(mime_internat_vtbl) as _;
    (*global_internat).refs = 0;
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*global_internat).cs), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*global_internat).cs.DebugInfo).__bindgen_anon_1.Spare[0] = (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);

    list_init(core::ptr::addr_of_mut!((*global_internat).charsets));
    (*global_internat).next_charset_handle = 0;
    (*global_internat).default_charset = core::ptr::null_mut();

    *internat = core::ptr::addr_of_mut!((*global_internat).IMimeInternational_iface);

    IMimeInternational_AddRef(*internat);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleGetInternat(internat: *mut *mut IMimeInternational) -> HRESULT {
    TRACE!("(%p)\n", internat);
    *internat = core::ptr::addr_of_mut!((*global_internat).IMimeInternational_iface);
    IMimeInternational_AddRef(*internat);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleFindCharset(name: LPCSTR, charset: LPHCHARSET) -> HRESULT {
    TRACE!("(%s, %p)\n", debugstr_a(name), charset);
    let mut internat: *mut IMimeInternational = ::core::ptr::null_mut::<IMimeInternational>();
    let mut hr: HRESULT = 0;

    hr = MimeOleGetInternat(&mut internat);
    if ((hr) >= 0) {
        hr = IMimeInternational_FindCharset(internat, name, charset);
        IMimeInternational_Release(internat);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleGetCharsetInfo(hCharset: HCHARSET, pCsetInfo: LPINETCSETINFO) -> HRESULT {
    TRACE!("(%p, %p)\n", hCharset, pCsetInfo);
    let mut internat: *mut IMimeInternational = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = MimeOleGetInternat(&mut internat);
    if hr >= 0 {
        hr = IMimeInternational_GetCharsetInfo(internat, hCharset, pCsetInfo);
        IMimeInternational_Release(internat);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleGetDefaultCharset(charset: LPHCHARSET) -> HRESULT {
    TRACE!("(%p)\n", charset);
    let mut internat: *mut IMimeInternational = core::ptr::null_mut::<IMimeInternational>();
    let mut hr: HRESULT;

    hr = MimeOleGetInternat(&raw mut internat);
    if 0 <= hr {
        hr = IMimeInternational_GetDefaultCharset(internat, charset);
        IMimeInternational_Release(internat);
    }
    return hr;
}

// COM vtable tables — generated from mimeintl.c by vtbl_gen.py
/// mimeintl.c:500 `static const IMimeInternationalVtbl mime_internat_vtbl`  (slot order: rust:types_amd64.rs)
pub static mime_internat_vtbl: IMimeInternationalVtbl = IMimeInternationalVtbl {
    QueryInterface: Some(MimeInternat_QueryInterface),
    AddRef: Some(MimeInternat_AddRef),
    Release: Some(MimeInternat_Release),
    SetDefaultCharset: Some(MimeInternat_SetDefaultCharset),
    GetDefaultCharset: Some(MimeInternat_GetDefaultCharset),
    GetCodePageCharset: Some(MimeInternat_GetCodePageCharset),
    FindCharset: Some(MimeInternat_FindCharset),
    GetCharsetInfo: Some(MimeInternat_GetCharsetInfo),
    GetCodePageInfo: Some(MimeInternat_GetCodePageInfo),
    CanConvertCodePages: Some(MimeInternat_CanConvertCodePages),
    DecodeHeader: Some(MimeInternat_DecodeHeader),
    EncodeHeader: Some(MimeInternat_EncodeHeader),
    ConvertBuffer: Some(MimeInternat_ConvertBuffer),
    ConvertString: Some(MimeInternat_ConvertString),
    MLANG_ConvertInetReset: Some(MimeInternat_MLANG_ConvertInetReset),
    MLANG_ConvertInetString: Some(MimeInternat_MLANG_ConvertInetString),
    Rfc1522Decode: Some(MimeInternat_Rfc1522Decode),
    Rfc1522Encode: Some(MimeInternat_Rfc1522Encode),
};
