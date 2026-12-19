use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut cfRTF: UINT = 0 as UINT;

#[repr(C)]
pub struct DataObjectImpl {
    pub IDataObject_iface: IDataObject,
    pub ref_: LONG,
    pub fmtetc: *mut FORMATETC,
    pub fmtetc_cnt: UINT,
    pub unicode: HANDLE,
    pub rtf: HANDLE,
}

#[repr(C)]
pub struct EnumFormatImpl {
    pub IEnumFORMATETC_iface: IEnumFORMATETC,
    pub ref_: LONG,
    pub fmtetc: *mut FORMATETC,
    pub fmtetc_cnt: UINT,
    pub cur: UINT,
}

pub type ME_GlobalDestStruct = tagME_GlobalDestStruct;

unsafe extern "C" fn impl_from_IDataObject(iface: *mut IDataObject) -> *mut DataObjectImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(DataObjectImpl, IDataObject_iface)) as *mut DataObjectImpl;
}

unsafe extern "C" fn impl_from_IEnumFORMATETC(iface: *mut IEnumFORMATETC) -> *mut EnumFormatImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(EnumFormatImpl, IEnumFORMATETC_iface))
        as *mut EnumFormatImpl;
}

unsafe extern "system" fn EnumFormatImpl_QueryInterface(iface: *mut IEnumFORMATETC, riid: REFIID, ppvObj: *mut LPVOID) -> HRESULT {
    let mut This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    TRACE!("%p %s\n", This, debugstr_guid(riid));

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false || IsEqualGUID!(riid, &raw const IID_IEnumFORMATETC) != false {
        IEnumFORMATETC_AddRef(iface);
        *ppvObj = &raw mut (*This).IEnumFORMATETC_iface as LPVOID;
        return S_OK;
    }
    *ppvObj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn EnumFormatImpl_AddRef(mut iface: *mut IEnumFORMATETC) -> ULONG {
    let mut This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn EnumFormatImpl_Release(iface: *mut IEnumFORMATETC) -> ULONG {
    let This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        GlobalFree((*This).fmtetc as HGLOBAL);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn EnumFormatImpl_Next(
    iface: *mut IEnumFORMATETC,
    celt: ULONG,
    rgelt: *mut FORMATETC,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    let mut count: ULONG = 0;

    TRACE!(
        "(%p)->(%ld %p %p)\n",
        This,
        celt,
        rgelt,
        pceltFetched
    );

    if rgelt.is_null() {
        return E_INVALIDARG;
    }

    count = min!(celt, (*This).fmtetc_cnt.wrapping_sub((*This).cur) as ULONG);
    if count > 0 {
        memcpy(
            rgelt as *mut core::ffi::c_void,
            (*This).fmtetc.offset((*This).cur as isize) as *const core::ffi::c_void,
            (count as usize).wrapping_mul(core::mem::size_of::<FORMATETC>()),
        );
        (*This).cur = ((*This).cur as ULONG).wrapping_add(count) as UINT;
    }
    if !pceltFetched.is_null() {
        *pceltFetched = count;
    }
    return if count == celt {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn EnumFormatImpl_Skip(iface: *mut IEnumFORMATETC, celt: ULONG) -> HRESULT {
    let mut This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    let mut count: ULONG = 0;
    count = min!(
        celt,
        (*This).fmtetc_cnt.wrapping_sub((*This).cur) as ULONG,
    );
    (*This).cur = ((*This).cur as ULONG).wrapping_add(count) as UINT;
    return if count == celt { S_OK } else { S_FALSE };
}
unsafe extern "system" fn EnumFormatImpl_Reset(iface: *mut IEnumFORMATETC) -> HRESULT {
    let mut This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    WINE_TRACE!("(%p)\n", This);
    (*This).cur = 0;
    return S_OK;
}

unsafe extern "system" fn EnumFormatImpl_Clone(iface: *mut IEnumFORMATETC, ppenum: *mut *mut IEnumFORMATETC) -> HRESULT {
    let mut This: *mut EnumFormatImpl = impl_from_IEnumFORMATETC(iface);
    let mut hr: HRESULT;

    if ppenum.is_null() {
        return E_INVALIDARG;
    }
    hr = EnumFormatImpl_Create((*This).fmtetc, (*This).fmtetc_cnt, ppenum);
    if hr >= 0 {
        hr = IEnumFORMATETC_Skip(*ppenum, (*This).cur);
    }
    return hr;
}

unsafe extern "C" fn EnumFormatImpl_Create(
    fmtetc: *const FORMATETC,
    fmtetc_cnt: UINT,
    formatetc: *mut *mut IEnumFORMATETC,
) -> HRESULT {
    let mut ret: *mut EnumFormatImpl = core::ptr::null_mut::<EnumFormatImpl>();
    WINE_TRACE!("\n");
    ret = malloc(core::mem::size_of::<EnumFormatImpl>() as size_t) as *mut EnumFormatImpl;
    (*ret).IEnumFORMATETC_iface.lpVtbl = core::ptr::addr_of!(VT_EnumFormatImpl);
    (*ret).ref_ = 1 as LONG;
    (*ret).cur = 0 as UINT;
    (*ret).fmtetc_cnt = fmtetc_cnt;
    (*ret).fmtetc = GlobalAlloc(
        GMEM_ZEROINIT as UINT,
        (fmtetc_cnt as SIZE_T).wrapping_mul(core::mem::size_of::<FORMATETC>() as SIZE_T),
    ) as *mut FORMATETC;
    memcpy(
        (*ret).fmtetc as *mut core::ffi::c_void,
        fmtetc as *const core::ffi::c_void,
        (fmtetc_cnt as size_t).wrapping_mul(core::mem::size_of::<FORMATETC>() as size_t),
    );
    *formatetc = core::ptr::addr_of_mut!((*ret).IEnumFORMATETC_iface);
    return S_OK;
}

unsafe extern "system" fn DataObjectImpl_QueryInterface(
    iface: *mut IDataObject,
    riid: REFIID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let This: *mut DataObjectImpl = impl_from_IDataObject(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDataObject)) != false
    {
        IDataObject_AddRef(iface);
        *ppvObj = core::ptr::addr_of_mut!((*This).IDataObject_iface) as LPVOID;
        return S_OK;
    }
    *ppvObj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn DataObjectImpl_AddRef(mut iface: *mut IDataObject) -> ULONG {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn DataObjectImpl_Release(iface: *mut IDataObject) -> ULONG {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).unicode.is_null() {
            GlobalFree((*This).unicode as HGLOBAL);
        }
        if !(*This).rtf.is_null() {
            GlobalFree((*This).rtf as HGLOBAL);
        }
        if !(*This).fmtetc.is_null() {
            GlobalFree((*This).fmtetc as HGLOBAL);
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn DataObjectImpl_GetData(iface: *mut IDataObject, pformatetc: *mut FORMATETC, pmedium: *mut STGMEDIUM) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    TRACE!("(%p)->(fmt=0x%08x tym=0x%08lx)\n", This, (*pformatetc).cfFormat as ::core::ffi::c_int, (*pformatetc).tymed);
    if (*pformatetc).lindex != -(1 as LONG) {
        return DV_E_LINDEX as HRESULT;
    }
    if (*pformatetc).tymed & (TYMED_HGLOBAL as DWORD) == 0 {
        return DV_E_TYMED as HRESULT;
    }
    if !(*This).unicode.is_null() && (*pformatetc).cfFormat as ::core::ffi::c_int == (CF_UNICODETEXT as ::core::ffi::c_int) {
        (*pmedium).__bindgen_anon_1.hGlobal = (*This).unicode as HGLOBAL;
    } else if !(*This).rtf.is_null() && (*pformatetc).cfFormat as UINT == cfRTF {
        (*pmedium).__bindgen_anon_1.hGlobal = (*This).rtf as HGLOBAL;
    } else {
        return DV_E_FORMATETC as HRESULT;
    }
    (*pmedium).tymed = (TYMED_HGLOBAL as DWORD);
    (*pmedium).pUnkForRelease = iface as LPUNKNOWN as *mut IUnknown;
    IUnknown_AddRef((*pmedium).pUnkForRelease);
    return S_OK as HRESULT;
}

unsafe extern "system" fn DataObjectImpl_GetDataHere(iface: *mut IDataObject, pformatetc: *mut FORMATETC, pmedium: *mut STGMEDIUM) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObjectImpl_QueryGetData(
    iface: *mut IDataObject,
    pformatetc: *mut FORMATETC,
) -> HRESULT {
    let This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    let mut i: UINT = 0;
    let mut foundFormat: BOOL = (FALSE as i32);
    WINE_TRACE!("(%p)->(fmt=0x%08x tym=0x%08lx)\n", This, (*pformatetc).cfFormat as ::core::ffi::c_int, (*pformatetc).tymed);
    if (*pformatetc).lindex != -(1 as LONG) {
        return DV_E_LINDEX;
    }
    i = 0;
    while i < (*This).fmtetc_cnt {
        if (*(*This).fmtetc.offset(i as isize)).cfFormat as ::core::ffi::c_int
            == (*pformatetc).cfFormat as ::core::ffi::c_int
        {
            foundFormat = (TRUE as i32);
            if (*(*This).fmtetc.offset(i as isize)).tymed == (*pformatetc).tymed {
                return S_OK;
            }
        }
        i = i.wrapping_add(1);
    }
    return if foundFormat != 0 {
        DV_E_FORMATETC
    } else {
        DV_E_TYMED
    };
}

unsafe extern "system" fn DataObjectImpl_GetCanonicalFormatEtc(iface: *mut IDataObject, pformatetcIn: *mut FORMATETC, pformatetcOut: *mut FORMATETC) -> HRESULT {
    let This: *mut DataObjectImpl = impl_from_IDataObject(iface);

    if !pformatetcOut.is_null() {
        *pformatetcOut = *pformatetcIn;
        (*pformatetcOut).ptd = core::ptr::null_mut();
    }
    return DATA_S_SAMEFORMATETC;
}

unsafe extern "system" fn DataObjectImpl_SetData(iface: *mut IDataObject, pformatetc: *mut FORMATETC, pmedium: *mut STGMEDIUM, fRelease: BOOL) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObjectImpl_EnumFormatEtc(iface: *mut IDataObject, dwDirection: DWORD, ppenumFormatEtc: *mut *mut IEnumFORMATETC) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    TRACE!("(%p)->(%ld)\n", This, dwDirection);

    if dwDirection != DATADIR_GET {
        /* WinXP riched20 also returns E_NOTIMPL in this case */
        FIXME!("Unsupported direction: %ld\n", dwDirection);
        *ppenumFormatEtc = core::ptr::null_mut::<IEnumFORMATETC>();
        return E_NOTIMPL;
    }
    return EnumFormatImpl_Create((*This).fmtetc, (*This).fmtetc_cnt, ppenumFormatEtc);
}

unsafe extern "system" fn DataObjectImpl_DAdvise(iface: *mut IDataObject, pformatetc: *mut FORMATETC, advf: DWORD, pAdvSink: *mut IAdviseSink, pdwConnection: *mut DWORD) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn DataObjectImpl_DUnadvise(iface: *mut IDataObject, dwConnection: DWORD) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn DataObjectImpl_EnumDAdvise(iface: *mut IDataObject, ppenumAdvise: *mut *mut IEnumSTATDATA) -> HRESULT {
    let mut This: *mut DataObjectImpl = impl_from_IDataObject(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn get_unicode_text(
    mut editor: *mut ME_TextEditor,
    mut start: *const ME_Cursor,
    mut nChars: ::core::ffi::c_int,
) -> HGLOBAL {
    let mut pars: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut data: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut para: *mut ME_Paragraph = ::core::ptr::null_mut::<ME_Paragraph>();
    let mut nEnd: ::core::ffi::c_int = ME_GetCursorOfs(start) + nChars;
    para = (*start).para;
    loop {
        para = para_next(para);
        if !(!para.is_null() && (*para).nCharOfs <= nEnd) {
            break;
        }
        pars += 1;
    }
    ret = GlobalAlloc(
        GMEM_MOVEABLE as UINT,
        (::core::mem::size_of::<WCHAR>() as SIZE_T)
            .wrapping_mul((nChars + pars + 1 as ::core::ffi::c_int) as SIZE_T),
    ) as HANDLE;
    data = GlobalLock(ret as HGLOBAL) as *mut WCHAR;
    ME_GetTextW(
        editor,
        data,
        nChars + pars,
        start,
        nChars,
        TRUE as BOOL,
        FALSE as BOOL,
    );
    GlobalUnlock(ret as HGLOBAL);
    return ret as HGLOBAL;
}

unsafe extern "system" fn ME_AppendToHGLOBAL(mut dwCookie: DWORD_PTR, mut lpBuff: LPBYTE, mut cb: i32, mut pcb: *mut i32) -> DWORD {
    let mut pData: *mut ME_GlobalDestStruct = dwCookie as *mut ME_GlobalDestStruct;
    let mut nMaxSize: i32;
    let mut pDest: *mut u8;
    nMaxSize = GlobalSize((*pData).hData) as i32;
    if (*pData).nLength + cb + 1 >= nMaxSize {
        /* round up to 2^17 */
        let nNewSize: i32 = ((((nMaxSize + cb + 1) | 0x1FFFF) + 1) as u32 & 0xFFFE0000) as i32;
        (*pData).hData = GlobalReAlloc((*pData).hData, (nNewSize) as SIZE_T, GMEM_MOVEABLE as u32);
    }
    pDest = GlobalLock((*pData).hData) as *mut u8;
    memcpy(pDest.offset((*pData).nLength as isize) as *mut core::ffi::c_void, lpBuff as *const core::ffi::c_void, cb as usize);
    (*pData).nLength += cb;
    *pDest.offset((*pData).nLength as isize) = 0u8;
    GlobalUnlock((*pData).hData);
    *pcb = cb;

    return 0 as DWORD;
}

unsafe extern "C" fn get_rtf_text(
    mut editor: *mut ME_TextEditor,
    mut start: *const ME_Cursor,
    mut nChars: ::core::ffi::c_int,
) -> HGLOBAL {
    let mut es: EDITSTREAM = _editstream {
        dwCookie: 0,
        dwError: 0,
        pfnCallback: None,
    };
    let mut gds: ME_GlobalDestStruct = tagME_GlobalDestStruct {
        hData: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        nLength: 0,
    };
    gds.hData = GlobalAlloc(GMEM_MOVEABLE as UINT, 0 as SIZE_T);
    gds.nLength = 0 as ::core::ffi::c_int;
    es.dwCookie = &raw mut gds as DWORD_PTR;
    es.pfnCallback = Some(ME_AppendToHGLOBAL);
    ME_StreamOutRange(
        editor,
        SF_RTF as DWORD,
        start,
        nChars,
        &raw mut es,
    );
    GlobalReAlloc(
        gds.hData,
        (gds.nLength + 1 as ::core::ffi::c_int) as SIZE_T,
        GMEM_MOVEABLE as UINT,
    );
    return gds.hData;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetDataObject(editor: *mut ME_TextEditor, start: *const ME_Cursor, nChars: ::core::ffi::c_int, dataobj: *mut LPDATAOBJECT) -> HRESULT {
    let mut obj: *mut DataObjectImpl;

    obj = malloc(::core::mem::size_of::<DataObjectImpl>() as size_t) as *mut DataObjectImpl;
    if cfRTF == 0 {
        cfRTF = RegisterClipboardFormatA(b"Rich Text Format\0".as_ptr() as LPCSTR);
    }

    (*obj).IDataObject_iface.lpVtbl = &raw const VT_DataObjectImpl;
    (*obj).ref_ = 1 as LONG;
    (*obj).unicode = get_unicode_text(editor, start, nChars) as HANDLE;
    (*obj).rtf = core::ptr::null_mut();

    (*obj).fmtetc_cnt = 1;
    if (*editor).mode & (TM_RICHTEXT as i32) != 0 {
        (*obj).fmtetc_cnt += 1;
    }
    (*obj).fmtetc = GlobalAlloc(
        GMEM_ZEROINIT,
        ((*obj).fmtetc_cnt as SIZE_T) * (core::mem::size_of::<FORMATETC>() as SIZE_T),
    ) as *mut FORMATETC;
    InitFormatEtc!(
        (*obj).fmtetc.offset(0 as isize),
        CF_UNICODETEXT,
        TYMED_HGLOBAL,
    );
    if (*editor).mode & (TM_RICHTEXT as i32) != 0 {
        (*obj).rtf = get_rtf_text(editor, start, nChars) as HANDLE;
        InitFormatEtc!(
            (*obj).fmtetc.offset(1 as isize),
            cfRTF,
            TYMED_HGLOBAL,
        );
    }

    *dataobj = &raw mut (*obj).IDataObject_iface;
    return S_OK;
}

// COM vtable tables — generated from clipboard.c by vtbl_gen.py
/// clipboard.c:150 `static const IEnumFORMATETCVtbl VT_EnumFormatImpl`  (slot order: com-sys/bindgen_i386.rs)
pub static VT_EnumFormatImpl: IEnumFORMATETCVtbl = IEnumFORMATETCVtbl {
    QueryInterface: Some(EnumFormatImpl_QueryInterface),
    AddRef: Some(EnumFormatImpl_AddRef),
    Release: Some(EnumFormatImpl_Release),
    Next: Some(EnumFormatImpl_Next),
    Skip: Some(EnumFormatImpl_Skip),
    Reset: Some(EnumFormatImpl_Reset),
    Clone: Some(EnumFormatImpl_Clone),
};

/// clipboard.c:324 `static const IDataObjectVtbl VT_DataObjectImpl`  (slot order: com-sys/bindgen_i386.rs)
pub static VT_DataObjectImpl: IDataObjectVtbl = IDataObjectVtbl {
    QueryInterface: Some(DataObjectImpl_QueryInterface),
    AddRef: Some(DataObjectImpl_AddRef),
    Release: Some(DataObjectImpl_Release),
    GetData: Some(DataObjectImpl_GetData),
    GetDataHere: Some(DataObjectImpl_GetDataHere),
    QueryGetData: Some(DataObjectImpl_QueryGetData),
    GetCanonicalFormatEtc: Some(DataObjectImpl_GetCanonicalFormatEtc),
    SetData: Some(DataObjectImpl_SetData),
    EnumFormatEtc: Some(DataObjectImpl_EnumFormatEtc),
    DAdvise: Some(DataObjectImpl_DAdvise),
    DUnadvise: Some(DataObjectImpl_DUnadvise),
    EnumDAdvise: Some(DataObjectImpl_EnumDAdvise),
};
