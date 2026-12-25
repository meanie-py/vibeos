use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn IWinInetHttpInfo_QueryInfo_Proxy(
    This: *mut IWinInetHttpInfo,
    dwOption: DWORD,
    pBuffer: LPVOID,
    pcbBuf: *mut DWORD,
    pdwFlags: *mut DWORD,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    // TRACE("(%p %lx %p %p %p %p)\n", This, dwOption, pBuffer, pcbBuf, pdwFlags, pdwReserved);
    IWinInetHttpInfo_RemoteQueryInfo_Proxy(This, dwOption, (pBuffer).cast(), pcbBuf, pdwFlags, pdwReserved)
}

#[no_mangle]
pub unsafe extern "system" fn IWinInetHttpInfo_QueryInfo_Stub(
    This: *mut IWinInetHttpInfo,
    dwOption: DWORD,
    pBuffer: *mut BYTE,
    pcbBuf: *mut DWORD,
    pdwFlags: *mut DWORD,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    // TRACE("(%p %lx %p %p %p %p)\n", This, dwOption, pBuffer, pcbBuf, pdwFlags, pdwReserved);
    IWinInetHttpInfo_QueryInfo(This, dwOption, (pBuffer).cast(), pcbBuf, pdwFlags, pdwReserved)
}

#[no_mangle]
pub unsafe extern "system" fn IWinInetInfo_QueryOption_Proxy(
    This: *mut IWinInetInfo,
    dwOption: DWORD,
    pBuffer: LPVOID,
    pcbBuf: *mut DWORD,
) -> HRESULT {
    // TRACE("(%p %lx %p %p)\n", This, dwOption, pBuffer, pcbBuf);
    IWinInetInfo_RemoteQueryOption_Proxy(This, dwOption, (pBuffer).cast(), pcbBuf)
}

#[no_mangle]
pub unsafe extern "system" fn IWinInetInfo_QueryOption_Stub(
    This: *mut IWinInetInfo,
    dwOption: DWORD,
    pBuffer: *mut BYTE,
    pcbBuf: *mut DWORD,
) -> HRESULT {
    // TRACE("(%p %lx %p %p)\n", This, dwOption, pBuffer, pcbBuf);
    IWinInetInfo_QueryOption(This, dwOption, (pBuffer).cast(), pcbBuf)
}

#[no_mangle]
pub unsafe extern "system" fn IBindHost_MonikerBindToStorage_Proxy(
    This: *mut IBindHost,
    moniker: *mut IMoniker,
    bc: *mut IBindCtx,
    bsc: *mut IBindStatusCallback,
    riid: REFIID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    return IBindHost_RemoteMonikerBindToStorage_Proxy(This, moniker, bc, bsc, riid, obj as *mut *mut IUnknown);
}

#[no_mangle]
pub unsafe extern "system" fn IBindHost_MonikerBindToStorage_Stub(This: *mut IBindHost, moniker: *mut IMoniker, bc: *mut IBindCtx, bsc: *mut IBindStatusCallback, riid: REFIID, obj: *mut *mut IUnknown) -> HRESULT {
    return IBindHost_MonikerBindToStorage(This, moniker, bc, bsc, riid, obj as *mut *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "system" fn IBindHost_MonikerBindToObject_Proxy(
    This: *mut IBindHost,
    moniker: *mut IMoniker,
    bc: *mut IBindCtx,
    bsc: *mut IBindStatusCallback,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    return IBindHost_RemoteMonikerBindToObject_Proxy(This, moniker, bc, bsc, riid, obj as *mut *mut IUnknown);
}
#[no_mangle]
pub unsafe extern "system" fn IBindHost_MonikerBindToObject_Stub(
    This: *mut IBindHost,
    moniker: *mut IMoniker,
    bc: *mut IBindCtx,
    bsc: *mut IBindStatusCallback,
    riid: *const IID,
    obj: *mut *mut IUnknown,
) -> HRESULT {
    WINE_TRACE!("(%p %p %p %p %s %p)\n", This, moniker, bc, bsc, debugstr_guid(riid), obj);
    return IBindHost_MonikerBindToObject(
        This,
        moniker,
        bc,
        bsc,
        riid,
        obj as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "C" fn marshal_stgmed(stgmed: *mut STGMEDIUM, ret: *mut *mut RemSTGMEDIUM) -> HRESULT {
    let mut rem_stgmed: *mut RemSTGMEDIUM = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut size: ULONG = 0;
    let mut hres: HRESULT = S_OK;

    if ((*stgmed).tymed == TYMED_ISTREAM && !(*stgmed).__bindgen_anon_1.pstm.is_null())
        || !(*stgmed).pUnkForRelease.is_null()
    {
        hres = CreateStreamOnHGlobal(
            core::ptr::null_mut(),
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!(stream),
        );
        if hres < 0 {
            return hres;
        }
    }

    match (*stgmed).tymed {
        TYMED_NULL => {}
        TYMED_ISTREAM => {
            if !(*stgmed).__bindgen_anon_1.pstm.is_null() {
                hres = CoMarshalInterface(
                    stream as LPSTREAM,
                    core::ptr::addr_of!(IID_IStream),
                    (*stgmed).__bindgen_anon_1.pstm as LPUNKNOWN,
                    MSHCTX_LOCAL,
                    core::ptr::null_mut(),
                    MSHLFLAGS_NORMAL,
                );
            }
        }
        _ => {
            FIXME!("unsupported tymed %lu\n", (*stgmed).tymed);
        }
    }

    if hres >= 0 && !(*stgmed).pUnkForRelease.is_null() {
        hres = CoMarshalInterface(
            stream as LPSTREAM,
            core::ptr::addr_of!(IID_IUnknown),
            (*stgmed).pUnkForRelease as LPUNKNOWN,
            MSHCTX_LOCAL,
            core::ptr::null_mut(),
            MSHLFLAGS_NORMAL,
        );
    }

    if hres < 0 {
        if !stream.is_null() {
            IStream_Release(stream);
        }
        return hres;
    }

    if !stream.is_null() {
        let mut zero: LARGE_INTEGER = core::mem::zeroed();
        let mut off: ULARGE_INTEGER = core::mem::zeroed();

        zero.QuadPart = 0;
        IStream_Seek(
            stream,
            zero,
            STREAM_SEEK_CUR,
            core::ptr::addr_of_mut!(off),
        );
        size = off.QuadPart as ULONG;
        IStream_Seek(
            stream,
            zero,
            STREAM_SEEK_SET,
            core::ptr::addr_of_mut!(off),
        );
    }

    rem_stgmed = calloc(
        1,
        (FIELD_OFFSET!(RemSTGMEDIUM, data[size as usize]) as usize) as _,
    ) as *mut RemSTGMEDIUM;
    if rem_stgmed.is_null() {
        if !stream.is_null() {
            IStream_Release(stream);
        }
        return E_OUTOFMEMORY;
    }

    (*rem_stgmed).tymed = (*stgmed).tymed;
    (*rem_stgmed).dwHandleType = 0;
    (*rem_stgmed).pData = (((*stgmed).__bindgen_anon_1.pstm != core::ptr::null_mut()) as core::ffi::c_int) as ULONG;
    (*rem_stgmed).pUnkForRelease =
        (((*stgmed).pUnkForRelease != core::ptr::null_mut()) as core::ffi::c_int) as ULONG;
    (*rem_stgmed).cbData = size;
    if !stream.is_null() {
        IStream_Read(
            stream,
            core::ptr::addr_of_mut!((*rem_stgmed).data) as *mut core::ffi::c_void,
            size,
            core::ptr::addr_of_mut!(size),
        );
        IStream_Release(stream);
    }

    *ret = rem_stgmed;
    return S_OK;
}

unsafe extern "C" fn unmarshal_stgmed(
    rem_stgmed: *mut RemSTGMEDIUM,
    stgmed: *mut STGMEDIUM,
) -> HRESULT {
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    (*stgmed).tymed = (*rem_stgmed).tymed;

    if ((*stgmed).tymed == TYMED_ISTREAM && (*rem_stgmed).pData != 0)
        || (*rem_stgmed).pUnkForRelease != 0
    {
        let mut zero: LARGE_INTEGER = core::mem::zeroed();

        hres = CreateStreamOnHGlobal(
            core::ptr::null_mut(),
            (TRUE) as BOOL,
            &mut stream,
        );
        if hres < 0 {
            return hres;
        }

        hres = IStream_Write(
            stream,
            core::ptr::addr_of_mut!((*rem_stgmed).data) as *const core::ffi::c_void,
            (*rem_stgmed).cbData,
            core::ptr::null_mut(),
        );
        if hres < 0 {
            IStream_Release(stream);
            return hres;
        }

        zero.QuadPart = 0;
        IStream_Seek(stream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
    }

    match (*stgmed).tymed {
        TYMED_NULL => {}
        TYMED_ISTREAM => {
            if (*rem_stgmed).pData != 0 {
                hres = CoUnmarshalInterface(
                    stream,
                    core::ptr::addr_of!(IID_IStream),
                    core::ptr::addr_of_mut!((*stgmed).__bindgen_anon_1.pstm) as *mut *mut core::ffi::c_void,
                );
            }
        }
        _ => {
            FIXME!(
                b"unsupported tymed %lu\n\0".as_ptr() as *const core::ffi::c_char,
                (*stgmed).tymed,
            );
        }
    }

    if hres >= 0 && (*rem_stgmed).pUnkForRelease != 0 {
        hres = CoUnmarshalInterface(
            stream,
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!((*stgmed).pUnkForRelease) as *mut *mut core::ffi::c_void,
        );
    }

    if !stream.is_null() {
        IStream_Release(stream);
    }
    return hres;
}

unsafe extern "C" fn proxy_marshal_bindinfo(bindinfo: *mut BINDINFO, rem_bindinfo: *mut RemBINDINFO) {
    (*rem_bindinfo).szExtraInfo = (*bindinfo).szExtraInfo;
    (*rem_bindinfo).grfBindInfoF = (*bindinfo).grfBindInfoF;
    (*rem_bindinfo).dwBindVerb = (*bindinfo).dwBindVerb;
    (*rem_bindinfo).szCustomVerb = (*bindinfo).szCustomVerb;
    (*rem_bindinfo).cbstgmedData = (*bindinfo).cbstgmedData;
}

unsafe extern "C" fn proxy_unmarshal_bindinfo(
    mut rem_bindinfo: *mut RemBINDINFO,
    mut bindinfo: *mut BINDINFO,
) {
    (*bindinfo).szExtraInfo = (*rem_bindinfo).szExtraInfo;
    (*bindinfo).grfBindInfoF = (*rem_bindinfo).grfBindInfoF;
    (*bindinfo).dwBindVerb = (*rem_bindinfo).dwBindVerb;
    (*bindinfo).szCustomVerb = (*rem_bindinfo).szCustomVerb;
    (*bindinfo).cbstgmedData = (*rem_bindinfo).cbstgmedData;
    (*bindinfo).dwOptions = (*rem_bindinfo).dwOptions;
    (*bindinfo).dwOptionsFlags = (*rem_bindinfo).dwOptionsFlags;
    (*bindinfo).dwCodePage = (*rem_bindinfo).dwCodePage;
    (*bindinfo).iid = IID_NULL;
    (*bindinfo).pUnk = core::ptr::null_mut();
}

unsafe extern "C" fn stub_unmarshal_bindinfo(rem_bindinfo: *mut RemBINDINFO, bindinfo: *mut BINDINFO) {
    (*bindinfo).szExtraInfo = (*rem_bindinfo).szExtraInfo;
    (*bindinfo).grfBindInfoF = (*rem_bindinfo).grfBindInfoF;
    (*bindinfo).dwBindVerb = (*rem_bindinfo).dwBindVerb;
    (*bindinfo).szCustomVerb = (*rem_bindinfo).szCustomVerb;
    (*bindinfo).cbstgmedData = (*rem_bindinfo).cbstgmedData;

    if (*bindinfo).stgmedData.tymed != TYMED_NULL {
        WARN!("stgmed data (tymed %lu) will be lost!\n", (*bindinfo).stgmedData.tymed);
    }
}

unsafe extern "C" fn stub_marshal_bindinfo(bindinfo: *mut BINDINFO, rem_bindinfo: *mut RemBINDINFO) {
    (*rem_bindinfo).cbSize = core::mem::size_of::<RemBINDINFO>() as ULONG;
    (*rem_bindinfo).szExtraInfo = (*bindinfo).szExtraInfo;
    (*rem_bindinfo).grfBindInfoF = (*bindinfo).grfBindInfoF;
    (*rem_bindinfo).dwBindVerb = (*bindinfo).dwBindVerb;
    (*rem_bindinfo).szCustomVerb = (*bindinfo).szCustomVerb;
    (*rem_bindinfo).cbstgmedData = (*bindinfo).cbstgmedData;
    (*rem_bindinfo).dwOptions = (*bindinfo).dwOptions;
    (*rem_bindinfo).dwOptionsFlags = (*bindinfo).dwOptionsFlags;
    (*rem_bindinfo).dwCodePage = (*bindinfo).dwCodePage;
    (*rem_bindinfo).pUnk = core::ptr::null_mut::<IUnknown>();
    (*rem_bindinfo).dwReserved = (*bindinfo).dwReserved;
}
#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallbackEx_GetBindInfoEx_Proxy(
    This: *mut IBindStatusCallbackEx,
    grfBINDF: *mut DWORD,
    bindinfo: *mut BINDINFO,
    grfBINDF2: *mut DWORD,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    let mut rem_bindinfo: RemBINDINFO = _tagRemBINDINFO {
        cbSize: ::core::mem::size_of::<RemBINDINFO>() as ULONG,
        szExtraInfo: ::core::ptr::null_mut::<WCHAR>(),
        grfBindInfoF: 0,
        dwBindVerb: 0,
        szCustomVerb: ::core::ptr::null_mut::<WCHAR>(),
        cbstgmedData: 0,
        dwOptions: 0,
        dwOptionsFlags: 0,
        dwCodePage: 0,
        securityAttributes: _REMSECURITY_ATTRIBUTES {
            nLength: 0,
            lpSecurityDescriptor: 0,
            bInheritHandle: 0,
        },
        iid: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
        pUnk: ::core::ptr::null_mut::<IUnknown>(),
        dwReserved: 0,
    };
    let mut rem_stgmed: RemSTGMEDIUM = tagRemSTGMEDIUM {
        tymed: 0 as DWORD,
        dwHandleType: 0,
        pData: 0,
        pUnkForRelease: 0,
        cbData: 0,
        data: [0; 1],
    };
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %p %p %p)\n", This, grfBINDF, bindinfo, grfBINDF2, pdwReserved);
    proxy_marshal_bindinfo(bindinfo, core::ptr::addr_of_mut!(rem_bindinfo));
    hres = IBindStatusCallbackEx_RemoteGetBindInfoEx_Proxy(
        This,
        grfBINDF,
        core::ptr::addr_of_mut!(rem_bindinfo),
        core::ptr::addr_of_mut!(rem_stgmed),
        grfBINDF2,
        pdwReserved,
    );
    proxy_unmarshal_bindinfo(core::ptr::addr_of_mut!(rem_bindinfo), bindinfo);
    return hres;
}
#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallbackEx_GetBindInfoEx_Stub(
    mut This: *mut IBindStatusCallbackEx,
    mut grfBINDF: *mut DWORD,
    mut rem_bindinfo: *mut RemBINDINFO,
    mut rem_stgmed: *mut RemSTGMEDIUM,
    mut grfBINDF2: *mut DWORD,
    mut pdwReserved: *mut DWORD,
) -> HRESULT {
    let mut bindinfo: BINDINFO = _tagBINDINFO {
        cbSize: ::core::mem::size_of::<BINDINFO>() as ULONG,
        szExtraInfo: ::core::ptr::null_mut::<WCHAR>(),
        stgmedData: tagSTGMEDIUM {
            tymed: 0,
            __bindgen_anon_1: tagSTGMEDIUM__bindgen_ty_1 { hBitmap: ::core::ptr::null_mut::<HBITMAP__>(),
            },
            pUnkForRelease: ::core::ptr::null_mut::<IUnknown>(),
        },
        grfBindInfoF: 0,
        dwBindVerb: 0,
        szCustomVerb: ::core::ptr::null_mut::<WCHAR>(),
        cbstgmedData: 0,
        dwOptions: 0,
        dwOptionsFlags: 0,
        dwCodePage: 0,
        securityAttributes: _SECURITY_ATTRIBUTES {
            nLength: 0,
            lpSecurityDescriptor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            bInheritHandle: 0,
        },
        iid: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
        pUnk: ::core::ptr::null_mut::<IUnknown>(),
        dwReserved: 0,
    };
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %p %p %p %p)\n", This, grfBINDF, rem_bindinfo, rem_stgmed, grfBINDF2, pdwReserved);
    stub_unmarshal_bindinfo(rem_bindinfo, core::ptr::addr_of_mut!(bindinfo));
    hres = IBindStatusCallbackEx_GetBindInfoEx(
        This,
        grfBINDF,
        core::ptr::addr_of_mut!(bindinfo),
        grfBINDF2,
        pdwReserved,
    );
    stub_marshal_bindinfo(core::ptr::addr_of_mut!(bindinfo), rem_bindinfo);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallback_GetBindInfo_Proxy(
    This: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    bindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut rem_bindinfo: RemBINDINFO = core::mem::zeroed();
    rem_bindinfo.cbSize = core::mem::size_of::<RemBINDINFO>() as ULONG;
    let mut rem_stgmed: RemSTGMEDIUM = core::mem::zeroed();
    let mut hres: HRESULT;

    WINE_TRACE!("(%p)->(%p %p)\n", This, grfBINDF, bindinfo);

    proxy_marshal_bindinfo(bindinfo, &raw mut rem_bindinfo);
    hres = IBindStatusCallback_RemoteGetBindInfo_Proxy(This, grfBINDF, &raw mut rem_bindinfo, &raw mut rem_stgmed);
    proxy_unmarshal_bindinfo(&raw mut rem_bindinfo, bindinfo);
    return hres;
}
#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallback_GetBindInfo_Stub(
    This: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    rem_bindinfo: *mut RemBINDINFO,
    rem_stgmed: *mut RemSTGMEDIUM,
) -> HRESULT {
    let mut bindinfo: BINDINFO = core::mem::zeroed();
    bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %p %p)\n", This, grfBINDF, rem_bindinfo, rem_stgmed);
    stub_unmarshal_bindinfo(rem_bindinfo, core::ptr::addr_of_mut!(bindinfo));
    hres = IBindStatusCallback_GetBindInfo(This, grfBINDF, core::ptr::addr_of_mut!(bindinfo));
    stub_marshal_bindinfo(core::ptr::addr_of_mut!(bindinfo), rem_bindinfo);
    return hres;
}
#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallback_OnDataAvailable_Proxy(
    This: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    let mut rem_formatetc: RemFORMATETC = core::mem::zeroed();
    let mut rem_stgmed: *mut RemSTGMEDIUM = core::ptr::null_mut();
    let mut hres: HRESULT;

    WINE_TRACE!("(%p)->(%lx %lu %p %p)\n", This, grfBSCF, dwSize, pformatetc, pstgmed);

    hres = marshal_stgmed(pstgmed, &raw mut rem_stgmed);
    if hres < 0 {
        return hres;
    }

    rem_formatetc.cfFormat = (*pformatetc).cfFormat as DWORD;
    rem_formatetc.ptd = 0;
    rem_formatetc.dwAspect = (*pformatetc).dwAspect;
    rem_formatetc.lindex = (*pformatetc).lindex;
    rem_formatetc.tymed = (*pformatetc).tymed;

    hres = IBindStatusCallback_RemoteOnDataAvailable_Proxy(
        This,
        grfBSCF,
        dwSize,
        &raw mut rem_formatetc,
        rem_stgmed,
    );

    free(rem_stgmed as *mut core::ffi::c_void);
    return hres;
}
#[no_mangle]
pub unsafe extern "system" fn IBindStatusCallback_OnDataAvailable_Stub(
    This: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut RemFORMATETC,
    pstgmed: *mut RemSTGMEDIUM,
) -> HRESULT {
    let mut stgmed: STGMEDIUM = core::mem::zeroed();
    stgmed.tymed = TYMED_NULL as DWORD;
    let mut formatetc: FORMATETC = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    WINE_TRACE!("(%p)->(%lx %lu %p %p)\n", This, grfBSCF, dwSize, pformatetc, pstgmed);

    hres = unmarshal_stgmed(pstgmed, core::ptr::addr_of_mut!(stgmed));
    if hres < 0 {
        return hres;
    }

    formatetc.cfFormat = (*pformatetc).cfFormat as CLIPFORMAT;
    formatetc.ptd = core::ptr::null_mut::<DVTARGETDEVICE>();
    formatetc.dwAspect = (*pformatetc).dwAspect;
    formatetc.lindex = (*pformatetc).lindex;
    formatetc.tymed = (*pformatetc).tymed;

    hres = IBindStatusCallback_OnDataAvailable(
        This,
        grfBSCF,
        dwSize,
        core::ptr::addr_of_mut!(formatetc),
        core::ptr::addr_of_mut!(stgmed),
    );

    ReleaseStgMedium(core::ptr::addr_of_mut!(stgmed));
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn IBinding_GetBindResult_Proxy(
    This: *mut IBinding,
    pclsidProtocol: *mut CLSID,
    pdwResult: *mut DWORD,
    pszResult: *mut LPOLESTR,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    // FIXME("stub\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn IBinding_GetBindResult_Stub(
    This: *mut IBinding,
    pclsidProtocol: *mut CLSID,
    pdwResult: *mut DWORD,
    pszResult: *mut LPOLESTR,
    dwReserved: DWORD,
) -> HRESULT {
    // FIXME("stub\n");
    E_NOTIMPL
}
