use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut cs_dispex_static_data_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_dispex_static_data,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_dispex_static_data_dbg.ProcessLocksList,
            Blink: &raw mut cs_dispex_static_data_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cs_dispex_static_data: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cs_dispex_static_data_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut dispex_data_list: list = unsafe {
    list {
        next: &raw const dispex_data_list as *mut list,
        prev: &raw const dispex_data_list as *mut list,
    }
};

static mut typelib: [*mut ITypeLib; 2] = [::core::ptr::null::<ITypeLib>() as *mut ITypeLib; 2];

static mut typeinfos: [*mut ITypeInfo; 43] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 43];

static mut lib_ids: [lib_id_t; 2] = unsafe {
    [
        lib_id_t {
            iid: &raw const LIBID_MSXML,
            major: 2 as ::core::ffi::c_ushort,
        },
        lib_id_t {
            iid: &raw const LIBID_MSXML2,
            major: 3 as ::core::ffi::c_ushort,
        },
    ]
};

static mut tid_ids: [tid_id_t; 43] = unsafe {
    [
        tid_id_t {
            iid: &raw const GUID_NULL,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMAttribute,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMCDATASection,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMComment,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMDocument,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMDocument2,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMDocument3,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMDocumentFragment,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMDocumentType,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMElement,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMEntity,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMEntityReference,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMImplementation,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMNamedNodeMap,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMNode,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMNodeList,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMNotation,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMParseError2,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMProcessingInstruction,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMSchemaCollection,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMSchemaCollection2,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMSelection,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDOMText,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXMLElement2,
            lib: LibXml,
        },
        tid_id_t {
            iid: &raw const IID_IXMLDocument2,
            lib: LibXml,
        },
        tid_id_t {
            iid: &raw const IID_IXMLHTTPRequest,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXSLProcessor,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IXSLTemplate,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXAttributes,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXContentHandler,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXDeclHandler,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXDTDHandler,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXEntityResolver,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXErrorHandler,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXLexicalHandler,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXLocator,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXXMLFilter,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBSAXXMLReader,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IMXAttributes,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IMXReaderControl,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IMXWriter,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IVBMXNamespaceManager,
            lib: LibXml2,
        },
        tid_id_t {
            iid: &raw const IID_IServerXMLHTTPRequest,
            lib: LibXml2,
        },
    ]
};

pub type lib_version_t = i32;
pub const LibXml: lib_version_t = 0;
pub const LibXml2: lib_version_t = 1;
pub const LibXml_Last: lib_version_t = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tid_id_t {
    pub iid: REFIID,
    pub lib: lib_version_t,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct lib_id_t {
    pub iid: REFIID,
    pub major: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct func_info_t {
    pub id: DISPID,
    pub name: BSTR,
    pub tid: tid_t,
}


#[no_mangle]
pub unsafe extern "C" fn get_riid_from_tid(tid: tid_t) -> *const IID {
    return (*core::ptr::addr_of!(tid_ids))[tid as usize].iid;
}

unsafe extern "C" fn get_libid_from_tid(tid: tid_t) -> ::core::ffi::c_uint {
    return tid_ids[tid as usize].lib as ::core::ffi::c_uint;
}

unsafe extern "C" fn get_typelib(lib: ::core::ffi::c_uint, tl: *mut *mut ITypeLib) -> HRESULT {
    let mut hres: HRESULT = 0;

    if typelib[lib as usize].is_null() {
        hres = LoadRegTypeLib(
            lib_ids[lib as usize].iid as *const GUID,
            lib_ids[lib as usize].major as WORD,
            0 as WORD,
            LOCALE_SYSTEM_DEFAULT as LCID,
            tl,
        );
        if hres < 0 {
            ERR!("LoadRegTypeLib failed, hr %#lx.\n", hres);
            return hres;
        }

        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(typelib[lib as usize]) as *mut *mut ::core::ffi::c_void,
            *tl as *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(*tl);
        }
    }

    *tl = typelib[lib as usize];
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let lib: ::core::ffi::c_uint = get_libid_from_tid(tid);
    // C names this local `typelib`, shadowing the file-static array; Rust forbids that.
    let mut typelib_local: *mut ITypeLib = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_typelib(lib, core::ptr::addr_of_mut!(typelib_local));
    if hres < 0 {
        return hres;
    }

    if (*core::ptr::addr_of_mut!(typeinfos))[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut();

        hres = ITypeLib_GetTypeInfoOfGuid(
            typelib_local,
            get_riid_from_tid(tid) as *const GUID,
            core::ptr::addr_of_mut!(ti),
        );
        if hres < 0 {
            /* try harder with typelib from msxml.dll */
            hres = get_typelib(LibXml as ::core::ffi::c_uint, core::ptr::addr_of_mut!(typelib_local));
            if hres < 0 {
                return hres;
            }
            hres = ITypeLib_GetTypeInfoOfGuid(
                typelib_local,
                get_riid_from_tid(tid) as *const GUID,
                core::ptr::addr_of_mut!(ti),
            );
            if hres < 0 {
                ERR!("GetTypeInfoOfGuid failed, hr %#lx.\n", hres);
                return hres;
            }
        }

        if !InterlockedCompareExchangePointer(
            (core::ptr::addr_of_mut!(typeinfos) as *mut *mut ITypeInfo).offset(tid as isize)
                as *mut *mut ::core::ffi::c_void,
            ti as *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(ti);
        }
    }

    *typeinfo = (*core::ptr::addr_of_mut!(typeinfos))[tid as usize];

    ITypeInfo_AddRef((*core::ptr::addr_of_mut!(typeinfos))[tid as usize]);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn release_typelib() {
    let mut iter: *mut dispex_data_t = core::ptr::null_mut::<dispex_data_t>();
    let mut i: u32;
    while list_empty(&raw mut dispex_data_list) == 0 {
        iter = (list_head(&raw mut dispex_data_list) as *mut u8)
            .sub(core::mem::offset_of!(dispex_data_t, entry)) as *mut dispex_data_t;
        list_remove(&raw mut (*iter).entry);
        i = 0;
        while i < (*iter).func_cnt {
            SysFreeString((*(*iter).funcs.offset(i as isize)).name);
            i = i.wrapping_add(1);
        }
        free((*iter).funcs as *mut core::ffi::c_void);
        free((*iter).name_table as *mut core::ffi::c_void);
        free(iter as *mut core::ffi::c_void);
    }
    i = 0;
    while (i as usize)
        < (core::mem::size_of::<[*mut ITypeInfo; 41]>() / core::mem::size_of::<*mut ITypeInfo>())
    {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while (i as usize)
        < (core::mem::size_of::<[*mut ITypeLib; 2]>() / core::mem::size_of::<*mut ITypeLib>())
    {
        if !typelib[i as usize].is_null() {
            ITypeLib_Release(typelib[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    DeleteCriticalSection(&raw mut cs_dispex_static_data);
}

unsafe extern "C" fn add_func_info(
    data: *mut dispex_data_t,
    size: *mut DWORD,
    tid: tid_t,
    id: DISPID,
    dti: *mut ITypeInfo,
) {
    let mut hres: HRESULT;
    if (*data).func_cnt != 0
        && (*(*data)
            .funcs
            .offset((*data).func_cnt.wrapping_sub(1) as isize))
        .id == id
    {
        return;
    }
    if (*data).func_cnt == *size {
        *size <<= 1;
        (*data).funcs = realloc(
            (*data).funcs as *mut core::ffi::c_void,
            (*size as usize).wrapping_mul(core::mem::size_of::<func_info_t>()),
        ) as *mut func_info_t;
    }
    hres = ITypeInfo_GetDocumentation(
        dti,
        id as MEMBERID,
        core::ptr::addr_of_mut!((*(*data).funcs.offset((*data).func_cnt as isize)).name),
        core::ptr::null_mut::<BSTR>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<BSTR>(),
    );
    if hres < 0 {
        return;
    }
    (*(*data).funcs.offset((*data).func_cnt as isize)).id = id;
    (*(*data).funcs.offset((*data).func_cnt as isize)).tid = tid;
    (*data).func_cnt = (*data).func_cnt.wrapping_add(1);
}

unsafe extern "C" fn dispid_cmp(p1: *const core::ffi::c_void, p2: *const core::ffi::c_void) -> core::ffi::c_int {
    return (*(p1 as *const func_info_t)).id as core::ffi::c_int - (*(p2 as *const func_info_t)).id as core::ffi::c_int;
}

unsafe extern "C" fn func_name_cmp(p1: *const core::ffi::c_void, p2: *const core::ffi::c_void) -> core::ffi::c_int {
    return lstrcmpiW((**(p1 as *const *mut func_info_t)).name as LPCWSTR, (**(p2 as *const *mut func_info_t)).name as LPCWSTR);
}

unsafe extern "C" fn preprocess_dispex_data(This: *mut DispatchEx) -> *mut dispex_data_t {
    let mut tid: *const tid_t = (*(*This).data).iface_tids;
    let mut funcdesc: *mut FUNCDESC = core::ptr::null_mut::<FUNCDESC>();
    let mut data: *mut dispex_data_t = core::ptr::null_mut::<dispex_data_t>();
    let mut size: DWORD = 16;
    let mut i: DWORD;
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut dti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hres: HRESULT;

    hres = get_typeinfo((*(*This).data).disp_tid as tid_t, core::ptr::addr_of_mut!(dti));
    if hres < 0 {
        ERR!("Could not get disp type info, hr %#lx.\n", hres);
        return core::ptr::null_mut::<dispex_data_t>();
    }

    data = malloc(core::mem::size_of::<dispex_data_t>() as size_t) as *mut dispex_data_t;
    (*data).func_cnt = 0;
    (*data).funcs = malloc(
        (size as size_t).wrapping_mul(core::mem::size_of::<func_info_t>() as size_t),
    ) as *mut func_info_t;
    list_add_tail(
        core::ptr::addr_of_mut!(dispex_data_list),
        core::ptr::addr_of_mut!((*data).entry),
    );

    while *tid as u64 != 0 {
        hres = get_typeinfo(*tid, core::ptr::addr_of_mut!(ti));
        if hres < 0 {
            break;
        }

        i = 0;
        while (1 as u32) != 0 {
            let fresh15 = i;
            i = i.wrapping_add(1);
            hres = ITypeInfo_GetFuncDesc(ti, fresh15, core::ptr::addr_of_mut!(funcdesc));
            if hres < 0 {
                break;
            }

            add_func_info(
                data,
                core::ptr::addr_of_mut!(size),
                *tid,
                (*funcdesc).memid as DISPID,
                dti,
            );
            ITypeInfo_ReleaseFuncDesc(ti, funcdesc);
        }

        ITypeInfo_Release(ti);
        tid = tid.offset(1);
    }

    if (*data).func_cnt == 0 {
        free((*data).funcs as *mut core::ffi::c_void);
        (*data).funcs = core::ptr::null_mut::<func_info_t>();
    } else if (*data).func_cnt != size {
        (*data).funcs = realloc(
            (*data).funcs as *mut core::ffi::c_void,
            ((*data).func_cnt as size_t).wrapping_mul(core::mem::size_of::<func_info_t>() as size_t),
        ) as *mut func_info_t;
    }

    if !(*data).funcs.is_null() {
        qsort(
            (*data).funcs as *mut core::ffi::c_void,
            (*data).func_cnt as size_t,
            core::mem::size_of::<func_info_t>() as size_t,
            Some(
                dispid_cmp
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const core::ffi::c_void,
                    ) -> core::ffi::c_int,
            ),
        );

        (*data).name_table = malloc(
            ((*data).func_cnt as size_t).wrapping_mul(core::mem::size_of::<*mut func_info_t>() as size_t),
        ) as *mut *mut func_info_t;
        i = 0;
        while i < (*data).func_cnt {
            *(*data).name_table.offset(i as isize) = (*data).funcs.offset(i as isize);
            i = i.wrapping_add(1);
        }
        qsort(
            (*data).name_table as *mut core::ffi::c_void,
            (*data).func_cnt as size_t,
            core::mem::size_of::<*mut func_info_t>() as size_t,
            Some(
                func_name_cmp
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const core::ffi::c_void,
                    ) -> core::ffi::c_int,
            ),
        );
    } else {
        (*data).name_table = core::ptr::null_mut::<*mut func_info_t>();
    }

    ITypeInfo_Release(dti);
    return data;
}

unsafe extern "C" fn get_dispex_data(This: *mut DispatchEx) -> *mut dispex_data_t {
    if !(*(*This).data).data.is_null() {
        return (*(*This).data).data;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(cs_dispex_static_data));

    if (*(*This).data).data.is_null() {
        (*(*This).data).data = preprocess_dispex_data(This);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(cs_dispex_static_data));

    return (*(*This).data).data;
}

unsafe extern "C" fn impl_from_IDispatchEx(iface: *mut IDispatchEx) -> *mut DispatchEx {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(DispatchEx, IDispatchEx_iface)) as *mut DispatchEx;
}

unsafe extern "system" fn DispatchEx_QueryInterface(iface: *mut IDispatchEx, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn DispatchEx_AddRef(iface: *mut IDispatchEx) -> ULONG {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn DispatchEx_Release(iface: *mut IDispatchEx) -> ULONG {
    let mut This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn DispatchEx_GetTypeInfoCount(iface: *mut IDispatchEx, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    TRACE!("(%p)->(%p)\n", This, pctinfo);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetTypeInfo(iface: *mut IDispatchEx, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut dispex: *mut DispatchEx = impl_from_IDispatchEx(iface);
    TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo((*(*dispex).data).disp_tid as tid_t, ppTInfo);
}

unsafe extern "system" fn DispatchEx_GetIDsOfNames(iface: *mut IDispatchEx, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut i: UINT;
    let mut hres: HRESULT;

    i = 0;
    while i < cNames {
        hres = IDispatchEx_GetDispID(iface, *rgszNames.offset(i as isize) as BSTR, 0, rgDispId.offset(i as isize));
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn DispatchEx_Invoke(iface: *mut IDispatchEx, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    WINE_TRACE!("%p, %ld, %s, %lx, %x, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return IDispatchEx_InvokeEx(
        iface,
        dispIdMember,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        core::ptr::null_mut(),
    );
}

unsafe extern "system" fn DispatchEx_GetDispID(
    iface: *mut IDispatchEx,
    bstrName: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let mut This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut data: *mut dispex_data_t;
    let mut min: c_int;
    let mut max: c_int;
    let mut n: c_int;
    let mut c: c_int;

    if (*__wine_dbch___default).flags & (1 << __WINE_DBCL_TRACE) != 0 {
        TRACE!(
            "%p, %s, %lx, %p.\n",
            iface,
            debugstr_w(bstrName as *const WCHAR),
            grfdex,
            pid
        );
    }

    if (grfdex & (!(fdexNameCaseSensitive | fdexNameEnsure | fdexNameImplicit) as DWORD)) != 0 {
        FIXME!("Unsupported grfdex %lx.\n", grfdex);
    }

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    min = 0;
    max = (*data).func_cnt.wrapping_sub(1 as DWORD) as c_int;

    while min <= max {
        n = (min + max) / 2;

        c = lstrcmpiW(
            (**(*data).name_table.offset(n as isize)).name as LPCWSTR,
            bstrName as LPCWSTR,
        );
        if c == 0 {
            if (grfdex & (fdexNameCaseSensitive as DWORD)) != 0
                && wcscmp(
                    (**(*data).name_table.offset(n as isize)).name as *const u16,
                    bstrName as *const u16,
                ) != 0
            {
                break;
            }

            *pid = (**(*data).name_table.offset(n as isize)).id;
            return S_OK;
        }

        if c > 0 {
            max = n - 1;
        } else {
            min = n + 1;
        }
    }

    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).get_dispid.is_some() {
        let mut hres: HRESULT;

        hres = (*(*(*This).data).vtbl)
            .get_dispid
            .unwrap_unchecked()(
            (*This).outer,
            bstrName,
            grfdex,
            pid,
        );
        if hres != DISP_E_UNKNOWNNAME {
            return hres;
        }
    }

    if (*__wine_dbch___default).flags & (1 << __WINE_DBCL_TRACE) != 0 {
        TRACE!("not found %s\n", debugstr_w(bstrName as *const WCHAR));
    }

    return DISP_E_UNKNOWNNAME;
}

unsafe extern "C" fn is_propputref_id(mut id: DISPID) -> BOOL {
    match (id) as u32 {
        DISPID_DOM_DOCUMENT_DOCUMENTELEMENT
        | DISPID_XMLDOM_DOCUMENT2_SCHEMAS
        | DISPID_XMLDOM_SELECTION_CONTEXT
        | DISPID_XMLDOM_TEMPLATE_STYLESHEET
        | DISPID_SAX_CONTENTHANDLER_DOCUMENTLOCATOR
        | DISPID_SAX_XMLFILTER_PARENT
        | DISPID_SAX_XMLREADER_ENTITYRESOLVER
        | DISPID_SAX_XMLREADER_CONTENTHANDLER
        | DISPID_SAX_XMLREADER_DTDHANDLER
        | DISPID_SAX_XMLREADER_ERRORHANDLER
        | DISPID_MXXML_FILTER_ENTITYRESOLVER
        | DISPID_MXXML_FILTER_CONTENTHANDLER
        | DISPID_MXXML_FILTER_DTDHANDLER
        | DISPID_MXXML_FILTER_ERRORHANDLER => return (TRUE as i32),
        _ => return (FALSE as i32),
    };
}

unsafe extern "system" fn DispatchEx_InvokeEx(
    iface: *mut IDispatchEx,
    id: DISPID,
    lcid: LCID,
    mut wFlags: WORD,
    pdp: *mut DISPPARAMS,
    pvarRes: *mut VARIANT,
    pei: *mut EXCEPINFO,
    pspCaller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut data: *mut dispex_data_t = core::ptr::null_mut();
    let mut argerr: UINT = 0;
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    let mut n: i32 = 0;
    let mut hres: HRESULT = 0;

    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).invoke.is_some() {
        hres = (*(*(*This).data).vtbl).invoke.unwrap_unchecked()(
            (*This).outer,
            id,
            lcid,
            wFlags,
            pdp,
            pvarRes,
            pei,
        );
        if hres != DISP_E_UNKNOWNNAME {
            return hres;
        }
    }

    if wFlags == (DISPATCH_CONSTRUCT as WORD) {
        return E_NOTIMPL;
    }

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    min = 0;
    max = (*data).func_cnt.wrapping_sub(1 as DWORD) as i32;

    while min <= max {
        n = (min + max) / 2;

        if (*(*data).funcs.offset(n as isize)).id == id {
            break;
        }

        if (*(*data).funcs.offset(n as isize)).id < id {
            min = n + 1;
        } else {
            max = n - 1;
        }
    }

    if min > max {
        WARN!("invalid id %lx.\n", id);
        return DISP_E_UNKNOWNNAME;
    }

    hres = get_typeinfo((*(*data).funcs.offset(n as isize)).tid, core::ptr::addr_of_mut!(ti));
    if hres < 0 {
        ERR!("Could not get type info, hr %#lx.\n", hres);
        return hres;
    }

    hres = IUnknown_QueryInterface(
        (*This).outer,
        get_riid_from_tid((*(*data).funcs.offset(n as isize)).tid),
        core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        ERR!("Could not get interface, hr %#lx.\n", hres);
        ITypeInfo_Release(ti);
        return E_FAIL;
    }

    if is_propputref_id(id) != 0 && wFlags == (DISPATCH_PROPERTYPUT as WORD) {
        wFlags = (DISPATCH_PROPERTYPUTREF as u16);
    }
    hres = ITypeInfo_Invoke(
        ti,
        unk as PVOID,
        id as MEMBERID,
        wFlags,
        pdp,
        pvarRes,
        pei,
        core::ptr::addr_of_mut!(argerr),
    );

    ITypeInfo_Release(ti);
    IUnknown_Release(unk);
    return hres;
}
unsafe extern "system" fn DispatchEx_DeleteMemberByName(
    iface: *mut IDispatchEx,
    bstrName: BSTR,
    grfdex: DWORD,
) -> HRESULT {
    TRACE!("%p, %s, %lx.\n", iface, debugstr_w(bstrName), grfdex);
    E_NOTIMPL
}
unsafe extern "system" fn DispatchEx_DeleteMemberByDispID(
    iface: *mut IDispatchEx,
    id: DISPID,
) -> HRESULT {
    TRACE!("%p, %ld.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn DispatchEx_GetMemberProperties(
    iface: *mut IDispatchEx,
    id: DISPID,
    grfdexFetch: DWORD,
    pgrfdex: *mut DWORD,
) -> HRESULT {
    TRACE!("%p, %ld, %lx, %p.\n", iface, id, grfdexFetch, pgrfdex);
    E_NOTIMPL
}
unsafe extern "system" fn DispatchEx_GetMemberName(
    iface: *mut IDispatchEx,
    id: DISPID,
    pbstrName: *mut BSTR,
) -> HRESULT {
    TRACE!("%p, %ld, %p.\n", iface, id, pbstrName);
    E_NOTIMPL
}
unsafe extern "system" fn DispatchEx_GetNextDispID(
    iface: *mut IDispatchEx,
    grfdex: DWORD,
    id: DISPID,
    pid: *mut DISPID,
) -> HRESULT {
    TRACE!("%p, %lx, %ld, %p.\n", iface, grfdex, id, pid);
    E_NOTIMPL
}
unsafe extern "system" fn DispatchEx_GetNameSpaceParent(
    iface: *mut IDispatchEx,
    ppunk: *mut *mut IUnknown,
) -> HRESULT {
    TRACE!("%p, %p.\n", iface, ppunk);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn dispex_query_interface(mut This: *mut DispatchEx, riid: *const IID, mut ppv: *mut *mut ::core::ffi::c_void) -> BOOL {
    static mut IID_UndocumentedScriptIface: IID = IID {
        Data1: 0x719c3050 as ::core::ffi::c_uint,
        Data2: 0xf9d3 as ::core::ffi::c_ushort,
        Data3: 0x11cf as ::core::ffi::c_ushort,
        Data4: [
            0xa4 as ::core::ffi::c_uchar,
            0x93 as ::core::ffi::c_uchar,
            0x00 as ::core::ffi::c_uchar,
            0x40 as ::core::ffi::c_uchar,
            0x05 as ::core::ffi::c_uchar,
            0x23 as ::core::ffi::c_uchar,
            0xa8 as ::core::ffi::c_uchar,
            0xa0 as ::core::ffi::c_uchar,
        ],
    };
    static mut IID_IDispatchJS: IID = IID {
        Data1: 0x719c3050 as ::core::ffi::c_uint,
        Data2: 0xf9d3 as ::core::ffi::c_ushort,
        Data3: 0x11cf as ::core::ffi::c_ushort,
        Data4: [
            0xa4 as ::core::ffi::c_uchar,
            0x93 as ::core::ffi::c_uchar,
            0x00 as ::core::ffi::c_uchar,
            0x40 as ::core::ffi::c_uchar,
            0x05 as ::core::ffi::c_uchar,
            0x23 as ::core::ffi::c_uchar,
            0xa8 as ::core::ffi::c_uchar,
            0xa6 as ::core::ffi::c_uchar,
        ],
    };
    if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        WINE_TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = &raw mut (*This).IDispatchEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatchEx, riid) != false {
        WINE_TRACE!("(%p)->(IID_IDispatchEx %p)\n", This, ppv);
        *ppv = &raw mut (*This).IDispatchEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatchJS, riid) != false {
        WINE_TRACE!("(%p)->(IID_IDispatchJS %p) returning NULL\n", This, ppv);
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID!(&raw const IID_UndocumentedScriptIface, riid) != false {
        WINE_TRACE!("(%p)->(IID_UndocumentedScriptIface %p) returning NULL\n", This, ppv);
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID!(&raw const IID_IObjectIdentity, riid) != false {
        WINE_TRACE!("IID_IObjectIdentity not supported returning NULL\n");
        *ppv = core::ptr::null_mut();
    } else {
        return (FALSE) as BOOL;
    }
    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn init_dispex(dispex: *mut DispatchEx, outer: *mut IUnknown, data: *mut dispex_static_data_t) {
    (*dispex).IDispatchEx_iface.lpVtbl = core::ptr::addr_of!(DispatchExVtbl) as _;
    (*dispex).outer = outer;
    (*dispex).data = data;
}

// COM vtable tables — generated from dispex.c by vtbl_gen.py
/// dispex.c:583 `static const IDispatchExVtbl DispatchExVtbl`  (slot order: rust:types_amd64.rs)
pub static DispatchExVtbl: IDispatchExVtbl = IDispatchExVtbl {
    QueryInterface: Some(DispatchEx_QueryInterface),
    AddRef: Some(DispatchEx_AddRef),
    Release: Some(DispatchEx_Release),
    GetTypeInfoCount: Some(DispatchEx_GetTypeInfoCount),
    GetTypeInfo: Some(DispatchEx_GetTypeInfo),
    GetIDsOfNames: Some(DispatchEx_GetIDsOfNames),
    Invoke: Some(DispatchEx_Invoke),
    GetDispID: Some(DispatchEx_GetDispID),
    InvokeEx: Some(DispatchEx_InvokeEx),
    DeleteMemberByName: Some(DispatchEx_DeleteMemberByName),
    DeleteMemberByDispID: Some(DispatchEx_DeleteMemberByDispID),
    GetMemberProperties: Some(DispatchEx_GetMemberProperties),
    GetMemberName: Some(DispatchEx_GetMemberName),
    GetNextDispID: Some(DispatchEx_GetNextDispID),
    GetNameSpaceParent: Some(DispatchEx_GetNameSpaceParent),
};
