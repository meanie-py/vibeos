use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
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

static mut cs_dispex_static_data_dbg: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_dispex_static_data,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_dispex_static_data_dbg.ProcessLocksList,
            Blink: &raw mut cs_dispex_static_data_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        c2rust_unnamed: C2RustUnnamed_3 {
            WineDebugString: b"dll/win32/mshtml/dispex.c: dispex_static_data\0"
                as *const u8 as *const ::core::ffi::c_char as DWORD_PTR,
        },
    };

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

static mut objectW: [WCHAR; 9] = [
    '[' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'j' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ']' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfos: [*mut ITypeInfo; 140] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 140];

static mut dispex_data_list: list = unsafe {
    list {
        next: &raw const dispex_data_list as *mut list,
        prev: &raw const dispex_data_list as *mut list,
    }
};

static mut tid_ids: [*const IID; 140] = unsafe {
    [
        &raw const GUID_NULL,
        &raw const DIID_DispCEventObj,
        &raw const DIID_DispCPlugins,
        &raw const DIID_DispDOMChildrenCollection,
        &raw const DIID_DispHTMLAnchorElement,
        &raw const DIID_DispHTMLAreaElement,
        &raw const DIID_DispHTMLAttributeCollection,
        &raw const DIID_DispHTMLBody,
        &raw const DIID_DispHTMLButtonElement,
        &raw const DIID_DispHTMLCommentElement,
        &raw const DIID_DispHTMLCurrentStyle,
        &raw const DIID_DispHTMLDocument,
        &raw const DIID_DispHTMLDOMAttribute,
        &raw const DIID_DispHTMLDOMTextNode,
        &raw const DIID_DispHTMLElementCollection,
        &raw const DIID_DispHTMLEmbed,
        &raw const DIID_DispHTMLFormElement,
        &raw const DIID_DispHTMLGenericElement,
        &raw const DIID_DispHTMLFrameElement,
        &raw const DIID_DispHTMLHeadElement,
        &raw const DIID_DispHTMLHistory,
        &raw const DIID_DispHTMLIFrame,
        &raw const DIID_DispHTMLImg,
        &raw const DIID_DispHTMLInputElement,
        &raw const DIID_DispHTMLLabelElement,
        &raw const DIID_DispHTMLLinkElement,
        &raw const DIID_DispHTMLLocation,
        &raw const DIID_DispHTMLMetaElement,
        &raw const DIID_DispHTMLNavigator,
        &raw const DIID_DispHTMLObjectElement,
        &raw const DIID_DispHTMLOptionElement,
        &raw const DIID_DispHTMLScreen,
        &raw const DIID_DispHTMLScriptElement,
        &raw const DIID_DispHTMLSelectElement,
        &raw const DIID_DispHTMLStyle,
        &raw const DIID_DispHTMLStyleElement,
        &raw const DIID_DispHTMLStyleSheet,
        &raw const DIID_DispHTMLStyleSheetRulesCollection,
        &raw const DIID_DispHTMLStyleSheetsCollection,
        &raw const DIID_DispHTMLTable,
        &raw const DIID_DispHTMLTableCell,
        &raw const DIID_DispHTMLTableRow,
        &raw const DIID_DispHTMLTextAreaElement,
        &raw const DIID_DispHTMLTitleElement,
        &raw const DIID_DispHTMLUnknownElement,
        &raw const DIID_DispHTMLWindow2,
        &raw const DIID_DispHTMLXMLHttpRequest,
        &raw const DIID_HTMLDocumentEvents,
        &raw const DIID_HTMLElementEvents2,
        &raw const IID_IHTMLAnchorElement,
        &raw const IID_IHTMLAreaElement,
        &raw const IID_IHTMLAttributeCollection,
        &raw const IID_IHTMLAttributeCollection2,
        &raw const IID_IHTMLAttributeCollection3,
        &raw const IID_IHTMLBodyElement,
        &raw const IID_IHTMLBodyElement2,
        &raw const IID_IHTMLButtonElement,
        &raw const IID_IHTMLCommentElement,
        &raw const IID_IHTMLCurrentStyle,
        &raw const IID_IHTMLCurrentStyle2,
        &raw const IID_IHTMLCurrentStyle3,
        &raw const IID_IHTMLCurrentStyle4,
        &raw const IID_IHTMLDocument2,
        &raw const IID_IHTMLDocument3,
        &raw const IID_IHTMLDocument4,
        &raw const IID_IHTMLDocument5,
        &raw const IID_IHTMLDOMAttribute,
        &raw const IID_IHTMLDOMAttribute2,
        &raw const IID_IHTMLDOMChildrenCollection,
        &raw const IID_IHTMLDOMImplementation,
        &raw const IID_IHTMLDOMNode,
        &raw const IID_IHTMLDOMNode2,
        &raw const IID_IHTMLDOMTextNode,
        &raw const IID_IHTMLDOMTextNode2,
        &raw const IID_IHTMLElement,
        &raw const IID_IHTMLElement2,
        &raw const IID_IHTMLElement3,
        &raw const IID_IHTMLElement4,
        &raw const IID_IHTMLElementCollection,
        &raw const IID_IHTMLEmbedElement,
        &raw const IID_IHTMLEventObj,
        &raw const IID_IHTMLFiltersCollection,
        &raw const IID_IHTMLFormElement,
        &raw const IID_IHTMLFrameBase,
        &raw const IID_IHTMLFrameBase2,
        &raw const IID_IHTMLFrameElement3,
        &raw const IID_IHTMLGenericElement,
        &raw const IID_IHTMLHeadElement,
        &raw const IID_IHTMLIFrameElement,
        &raw const IID_IHTMLIFrameElement2,
        &raw const IID_IHTMLIFrameElement3,
        &raw const IID_IHTMLImageElementFactory,
        &raw const IID_IHTMLImgElement,
        &raw const IID_IHTMLInputElement,
        &raw const IID_IHTMLLabelElement,
        &raw const IID_IHTMLLinkElement,
        &raw const IID_IHTMLLocation,
        &raw const IID_IHTMLMetaElement,
        &raw const IID_IHTMLMimeTypesCollection,
        &raw const IID_IHTMLObjectElement,
        &raw const IID_IHTMLObjectElement2,
        &raw const IID_IHTMLOptionElement,
        &raw const IID_IHTMLOptionElementFactory,
        &raw const IID_IHTMLPluginsCollection,
        &raw const IID_IHTMLRect,
        &raw const IID_IHTMLScreen,
        &raw const IID_IHTMLScriptElement,
        &raw const IID_IHTMLSelectElement,
        &raw const IID_IHTMLSelectionObject,
        &raw const IID_IHTMLSelectionObject2,
        &raw const IID_IHTMLStorage,
        &raw const IID_IHTMLStyle,
        &raw const IID_IHTMLStyle2,
        &raw const IID_IHTMLStyle3,
        &raw const IID_IHTMLStyle4,
        &raw const IID_IHTMLStyle5,
        &raw const IID_IHTMLStyle6,
        &raw const IID_IHTMLStyleElement,
        &raw const IID_IHTMLStyleSheet,
        &raw const IID_IHTMLStyleSheetRulesCollection,
        &raw const IID_IHTMLStyleSheetsCollection,
        &raw const IID_IHTMLTable,
        &raw const IID_IHTMLTable2,
        &raw const IID_IHTMLTable3,
        &raw const IID_IHTMLTableCell,
        &raw const IID_IHTMLTableRow,
        &raw const IID_IHTMLTextAreaElement,
        &raw const IID_IHTMLTextContainer,
        &raw const IID_IHTMLTitleElement,
        &raw const IID_IHTMLTxtRange,
        &raw const IID_IHTMLUniqueName,
        &raw const IID_IHTMLWindow2,
        &raw const IID_IHTMLWindow3,
        &raw const IID_IHTMLWindow4,
        &raw const IID_IHTMLWindow5,
        &raw const IID_IHTMLWindow6,
        &raw const IID_IHTMLXMLHttpRequest,
        &raw const IID_IHTMLXMLHttpRequestFactory,
        &raw const IID_IOmHistory,
        &raw const IID_IOmNavigator,
    ]
};

static mut function_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: Some(
            function_value
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        get_dispid: None,
        invoke: None,
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut function_iface_tids: [tid_t; 1] = [NULL_tid];

static mut function_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const function_dispex_vtbl,
        disp_tid: NULL_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const function_iface_tids as *const tid_t,
    }
};

pub const MAX_ARGS: i32 = 16;

#[repr(C)]
pub struct func_info_t {
    pub id: DISPID,
    pub name: BSTR,
    pub tid: tid_t,
    pub call_vtbl_off: SHORT,
    pub put_vtbl_off: SHORT,
    pub get_vtbl_off: SHORT,
    pub func_disp_idx: SHORT,
    pub argc: USHORT,
    pub prop_vt: VARTYPE,
    pub arg_types: *mut VARTYPE,
}

#[repr(C)]
pub struct dispex_data_t {
    pub func_cnt: DWORD,
    pub funcs: *mut func_info_t,
    pub name_table: *mut *mut func_info_t,
    pub func_disp_cnt: DWORD,
    pub entry: _LIST_ENTRY,
}

#[repr(C)]
pub struct dynamic_prop_t {
    pub var: VARIANT,
    pub name: LPWSTR,
    pub flags: DWORD,
}

pub const DYNPROP_DELETED: u32 = 0x01;

#[repr(C)]
pub struct func_disp_t {
    pub dispex: DispatchEx,
    pub IUnknown_iface: IUnknown,
    pub ref_: LONG,
    pub obj: *mut DispatchEx,
    pub info: *mut func_info_t,
}

#[repr(C)]
pub struct func_obj_entry_t {
    pub func_obj: *mut func_disp_t,
    pub val: VARIANT,
}

#[repr(C)]
pub struct dispex_dynamic_data_t {
    pub buf_size: DWORD,
    pub prop_cnt: DWORD,
    pub props: *mut dynamic_prop_t,
    pub func_disps: *mut func_obj_entry_t,
}

pub const DISPID_DYNPROP_0: i32 = 0x50000000;

pub const DISPID_DYNPROP_MAX: i32 = 0x5fffffff;

pub const FDEX_VERSION_MASK: u32 = 0xf0000000;
unsafe extern "C" fn load_typelib() -> HRESULT {
    let mut hres: HRESULT;
    let mut tl: *mut ITypeLib = core::ptr::null_mut();

    hres = LoadRegTypeLib(&LIBID_MSHTML, 4, 0, LOCALE_SYSTEM_DEFAULT, &raw mut tl);
    if hres < 0 {
        ERR!(b"LoadRegTypeLib failed: %08x\n\0".as_ptr() as PCHAR, hres);
        return hres;
    }

    if !InterlockedCompareExchangePointer(&raw mut typelib as *mut *mut core::ffi::c_void, tl as *mut core::ffi::c_void, core::ptr::null_mut()).is_null() {
        ITypeLib_Release(tl);
    }
    hres
}
unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hres: HRESULT = 0;

    if typelib.is_null() {
        hres = load_typelib();
    }
    if typelib.is_null() {
        return hres;
    }

    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut();

        hres = ITypeLib_GetTypeInfoOfGuid(typelib, tid_ids[tid as usize], &mut ti);
        if hres < 0 {
            ERR!(
                b"GetTypeInfoOfGuid(%s) failed: %08x\n\0".as_ptr() as PCHAR,
                debugstr_mshtml_guid(tid_ids[tid as usize]),
                hres,
            );
            return hres;
        }

        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(typeinfos[tid as usize]) as *mut *mut core::ffi::c_void,
            ti as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(ti);
        }
    }

    *typeinfo = typeinfos[tid as usize];
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn release_typelib() {
    let mut iter: *mut dispex_data_t;
    let mut i: u32;
    while list_empty(&raw mut dispex_data_list) == 0 {
        iter = (list_head(&raw mut dispex_data_list) as *mut u8)
            .sub(core::mem::offset_of!(dispex_data_t, entry)) as *mut dispex_data_t;
        list_remove(&raw mut (*iter).entry);

        i = 0;
        while i < (*iter).func_cnt {
            SysFreeString((*(*iter).funcs.add(i as usize)).name);
            i = i.wrapping_add(1);
        }

        heap_free((*iter).funcs as *mut core::ffi::c_void);
        heap_free((*iter).name_table as *mut core::ffi::c_void);
        heap_free(iter as *mut core::ffi::c_void);
    }

    if typelib.is_null() {
        return;
    }

    i = 0;
    while (i as usize)
        < core::mem::size_of::<[*mut ITypeInfo; 140]>() / core::mem::size_of::<*mut ITypeInfo>()
    {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    ITypeLib_Release(typelib);
    DeleteCriticalSection(&raw mut cs_dispex_static_data);
}
#[no_mangle]
pub unsafe extern "C" fn get_htmldoc_classinfo(typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hres: HRESULT;
    if typelib.is_null() {
        hres = load_typelib();
    }
    if typelib.is_null() {
        return hres;
    }

    hres = ITypeLib_GetTypeInfoOfGuid(typelib, core::ptr::addr_of!(CLSID_HTMLDocument), typeinfo);
    if hres < 0 {
        ERR!(b"GetTypeInfoOfGuid failed: %08x\n\0".as_ptr() as PCHAR, hres);
    }
    return hres;
}
unsafe extern "C" fn is_arg_type_supported(vt: VARTYPE) -> BOOL {
    match vt as ::core::ffi::c_int {
        BUILTIN_ARG_TYPES_SWITCH => return TRUE,
        _ => {}
    }
    return FALSE;
}
unsafe extern "C" fn add_func_info(
    data: *mut dispex_data_t,
    size: *mut DWORD,
    tid: tid_t,
    desc: *const FUNCDESC,
    dti: *mut ITypeInfo,
) {
    let mut info: *mut func_info_t = (*data).funcs;
    while info < (*data).funcs.add((*data).func_cnt as usize) {
        if (*info).id == (*desc).memid {
            if (*info).tid != tid {
                return;
            }
            break;
        }
        info = info.add(1);
    }

    if info == (*data).funcs.add((*data).func_cnt as usize) {
        if (*data).func_cnt == *size {
            *size <<= 1;
            (*data).funcs = heap_realloc_zero(
                (*data).funcs as *mut core::ffi::c_void,
                (*size as usize) * core::mem::size_of::<func_info_t>(),
            ) as *mut func_info_t;
        }

        info = (*data).funcs.add((*data).func_cnt as usize);
        let hres: HRESULT = ITypeInfo_GetDocumentation(
            dti,
            (*desc).memid,
            core::ptr::addr_of_mut!((*info).name),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if hres < 0 {
            return;
        }

        (*data).func_cnt += 1;

        (*info).id = (*desc).memid;
        (*info).tid = tid;
        (*info).func_disp_idx = -(1) as SHORT;
        (*info).prop_vt = VT_EMPTY as VARTYPE;
    }

    if ((*desc).invkind as u32 & DISPATCH_METHOD) != 0 {
        let mut i: u32;

        info_set_func_disp(data, info);
        (*info).argc = (*desc).cParams as USHORT;

        assert(((*info).argc as u32) < MAX_ARGS);
        assert((*desc).funckind as u32 == FUNC_DISPATCH);

        (*info).arg_types = heap_alloc(
            core::mem::size_of::<VARTYPE>() * (*info).argc as usize,
        ) as *mut VARTYPE;
        if (*info).arg_types.is_null() {
            return;
        }

        i = 0;
        while i < (*info).argc as u32 {
            *(*info).arg_types.add(i as usize) =
                (*(*desc).lprgelemdescParam.add(i as usize)).tdesc.vt;
            i += 1;
        }

        (*info).prop_vt = (*desc).elemdescFunc.tdesc.vt;
        if (*info).prop_vt != VT_VOID
            && is_arg_type_supported((*info).prop_vt) == 0
        {
            return;
        }

        if (*desc).cParamsOpt != 0 {
            return;
        }

        i = 0;
        while i < (*info).argc as u32 {
            if is_arg_type_supported(*(*info).arg_types.add(i as usize)) == 0 {
                return;
            }

            if ((*(*desc).lprgelemdescParam.add(i as usize))
                .u
                .paramdesc
                .wParamFlags as u32
                & PARAMFLAG_FHASDEFAULT)
                != 0
            {
                return;
            }
            i += 1;
        }

        assert(((*info).argc as u32) <= MAX_ARGS);
        assert((*desc).callconv as u32 == CC_STDCALL);

        (*info).call_vtbl_off =
            ((*desc).oVft as usize / core::mem::size_of::<*mut core::ffi::c_void>()) as SHORT;
    } else if ((*desc).invkind as u32 & (DISPATCH_PROPERTYPUT | DISPATCH_PROPERTYGET)) != 0 {
        let mut vt: VARTYPE = VT_EMPTY as VARTYPE;

        if ((*desc).invkind as u32 & DISPATCH_PROPERTYGET) != 0 {
            vt = (*desc).elemdescFunc.tdesc.vt;
            (*info).get_vtbl_off =
                ((*desc).oVft as usize / core::mem::size_of::<*mut core::ffi::c_void>()) as SHORT;
        }
        if ((*desc).invkind as u32 & DISPATCH_PROPERTYPUT) != 0 {
            assert((*desc).cParams as i32 == 1);
            vt = (*(*desc).lprgelemdescParam).tdesc.vt;
            (*info).put_vtbl_off =
                ((*desc).oVft as usize / core::mem::size_of::<*mut core::ffi::c_void>()) as SHORT;
        }

        assert((*info).prop_vt as i32 == VT_EMPTY || vt == (*info).prop_vt);
        (*info).prop_vt = vt;
    }
}
unsafe extern "C" fn dispid_cmp(p1: *const core::ffi::c_void, p2: *const core::ffi::c_void) -> core::ffi::c_int {
    (*(p1 as *const func_info_t)).id as core::ffi::c_int - (*(p2 as *const func_info_t)).id as core::ffi::c_int
}

unsafe extern "C" fn func_name_cmp(p1: *const core::ffi::c_void, p2: *const core::ffi::c_void) -> core::ffi::c_int {
    strcmpiW((**(p1 as *const *mut func_info_t)).name, (**(p2 as *const *mut func_info_t)).name)
}
unsafe extern "C" fn preprocess_dispex_data(This: *mut DispatchEx) -> *mut dispex_data_t {
    let mut tid: *const tid_t = (*(*This).data).iface_tids;
    let mut funcdesc: *mut FUNCDESC = core::ptr::null_mut();
    let mut data: *mut dispex_data_t = core::ptr::null_mut();
    let mut size: DWORD = 16;
    let mut i: DWORD = 0;
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut dti: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if (*(*This).data).disp_tid != 0 {
        hres = get_typeinfo((*(*This).data).disp_tid, core::ptr::addr_of_mut!(dti));
        if hres < 0 {
            ERR!(b"Could not get disp type info: %08x\n\0".as_ptr() as PCHAR, hres);
            return core::ptr::null_mut();
        }
    }

    data = heap_alloc(core::mem::size_of::<dispex_data_t>() as usize) as *mut dispex_data_t;
    if data.is_null() {
        ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }
    (*data).func_cnt = 0;
    (*data).func_disp_cnt = 0;
    (*data).funcs = heap_alloc_zero(
        (size as usize).wrapping_mul(core::mem::size_of::<func_info_t>()),
    ) as *mut func_info_t;
    if (*data).funcs.is_null() {
        heap_free(data as *mut core::ffi::c_void);
        ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }
    list_add_tail(core::ptr::addr_of_mut!(dispex_data_list), core::ptr::addr_of_mut!((*data).entry));

    while *tid != 0 {
        hres = get_typeinfo(*tid, core::ptr::addr_of_mut!(ti));
        if hres < 0 {
            break;
        }

        i = 7;
        while 1 != 0 {
            let idx = i;
            i = i.wrapping_add(1);
            hres = ITypeInfo_GetFuncDesc(ti, idx, core::ptr::addr_of_mut!(funcdesc));
            if hres < 0 {
                break;
            }

            add_func_info(data, core::ptr::addr_of_mut!(size), *tid, funcdesc, dti);
            ITypeInfo_ReleaseFuncDesc(ti, funcdesc);
        }

        tid = tid.add(1);
    }

    if (*data).func_cnt == 0 {
        heap_free((*data).funcs as *mut core::ffi::c_void);
        (*data).name_table = core::ptr::null_mut();
        (*data).funcs = core::ptr::null_mut();
        return data;
    }

    (*data).funcs = heap_realloc(
        (*data).funcs as *mut core::ffi::c_void,
        ((*data).func_cnt as usize).wrapping_mul(core::mem::size_of::<func_info_t>()),
    ) as *mut func_info_t;
    qsort(
        (*data).funcs as *mut core::ffi::c_void,
        (*data).func_cnt as usize,
        core::mem::size_of::<func_info_t>(),
        Some(dispid_cmp),
    );

    (*data).name_table = heap_alloc(
        ((*data).func_cnt as usize).wrapping_mul(core::mem::size_of::<*mut func_info_t>()),
    ) as *mut *mut func_info_t;
    i = 0;
    while i < (*data).func_cnt {
        *(*data).name_table.add(i as usize) = (*data).funcs.add(i as usize);
        i = i.wrapping_add(1);
    }
    qsort(
        (*data).name_table as *mut core::ffi::c_void,
        (*data).func_cnt as usize,
        core::mem::size_of::<*mut func_info_t>(),
        Some(func_name_cmp),
    );

    return data;
}

unsafe extern "C" fn id_cmp(p1: *const ::core::ffi::c_void, p2: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    *(p1 as *const DISPID) - *(p2 as *const DISPID)
}
#[no_mangle]
pub unsafe extern "C" fn get_dispids(tid: tid_t, ret_size: *mut DWORD, ret: *mut *mut DISPID) -> HRESULT {
    let mut i: core::ffi::c_uint;
    let mut func_cnt: core::ffi::c_uint;
    let mut funcdesc: *mut FUNCDESC = core::ptr::null_mut();
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut attr: *mut TYPEATTR = core::ptr::null_mut();
    let mut ids: *mut DISPID;
    let mut hres: HRESULT;

    hres = get_typeinfo(tid, core::ptr::addr_of_mut!(ti));
    if hres < 0 {
        return hres;
    }

    hres = ITypeInfo_GetTypeAttr(ti, core::ptr::addr_of_mut!(attr));
    if hres < 0 {
        ITypeInfo_Release(ti);
        return hres;
    }

    func_cnt = (*attr).cFuncs as core::ffi::c_uint;
    ITypeInfo_ReleaseTypeAttr(ti, attr);

    ids = heap_alloc(
        (func_cnt as usize).wrapping_mul(core::mem::size_of::<DISPID>() as usize),
    ) as *mut DISPID;
    if ids.is_null() {
        ITypeInfo_Release(ti);
        return E_OUTOFMEMORY;
    }

    i = 0 as core::ffi::c_uint;
    while i < func_cnt {
        hres = ITypeInfo_GetFuncDesc(ti, i as UINT, core::ptr::addr_of_mut!(funcdesc));
        if hres < 0 {
            break;
        }

        *ids.offset(i as isize) = (*funcdesc).memid as DISPID;
        ITypeInfo_ReleaseFuncDesc(ti, funcdesc);
        i = i.wrapping_add(1);
    }

    ITypeInfo_Release(ti);
    if hres < 0 {
        heap_free(ids as *mut core::ffi::c_void);
        return hres;
    }

    qsort(
        ids as *mut core::ffi::c_void,
        func_cnt as usize,
        core::mem::size_of::<DISPID>() as usize,
        Some(
            id_cmp
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    );

    *ret_size = func_cnt as DWORD;
    *ret = ids;
    return S_OK;
}
unsafe extern "C" fn get_dispex_data(This: *mut DispatchEx) -> *mut dispex_data_t {
    if !(*(*This).data).data.is_null() {
        return (*(*This).data).data;
    }

    EnterCriticalSection(&raw mut cs_dispex_static_data);

    if (*(*This).data).data.is_null() {
        (*(*This).data).data = preprocess_dispex_data(This);
    }

    LeaveCriticalSection(&raw mut cs_dispex_static_data);

    (*(*This).data).data
}
unsafe extern "C" fn is_custom_dispid(id: DISPID) -> BOOL {
    (MSHTML_DISPID_CUSTOM_MIN <= id && id <= MSHTML_DISPID_CUSTOM_MAX) as BOOL
}
unsafe extern "C" fn is_dynamic_dispid(id: DISPID) -> BOOL {
    (DISPID_DYNPROP_0 <= id && id <= DISPID_DYNPROP_MAX) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn get_dispid_type(id: DISPID) -> dispex_prop_type_t {
    if is_dynamic_dispid(id) != 0 {
        return DISPEXPROP_DYNAMIC;
    }
    if is_custom_dispid(id) != 0 {
        return DISPEXPROP_CUSTOM;
    }
    return DISPEXPROP_BUILTIN;
}
unsafe extern "C" fn variant_copy(dest: *mut VARIANT, src: *mut VARIANT) -> HRESULT {
    if V_VT(src) == VT_BSTR && V_BSTR(src).is_null() {
        (*dest).n1.n2.vt = VT_BSTR as VARTYPE;
        (*dest).n1.n2.n3.bstrVal = core::ptr::null_mut();
        return S_OK;
    }

    VariantCopy(dest as *mut VARIANTARG, src)
}
unsafe extern "C" fn get_dynamic_data(This: *mut DispatchEx) -> *mut dispex_dynamic_data_t {
    if !(*This).dynamic_data.is_null() {
        return (*This).dynamic_data;
    }
    (*This).dynamic_data = heap_alloc_zero(::core::mem::size_of::<dispex_dynamic_data_t>() as size_t)
        as *mut dispex_dynamic_data_t;
    if (*This).dynamic_data.is_null() {
        return core::ptr::null_mut();
    }
    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).populate_props.is_some() {
        (*(*(*This).data).vtbl).populate_props.expect("non-null function pointer")(This);
    }
    (*This).dynamic_data
}
unsafe extern "C" fn get_dynamic_prop(This: *mut DispatchEx, name: *const WCHAR, flags: DWORD, ret: *mut *mut dynamic_prop_t) -> HRESULT {
    let alloc: bool = (flags & fdexNameEnsure) != 0;
    let mut data: *mut dispex_dynamic_data_t;
    let mut prop: *mut dynamic_prop_t;

    data = get_dynamic_data(This);
    if data.is_null() {
        return E_OUTOFMEMORY;
    }

    prop = (*data).props;
    while prop < (*data).props.add((*data).prop_cnt as usize) {
        let matched: bool = if (flags & fdexNameCaseInsensitive) != 0 {
            strcmpiW((*prop).name, name) == 0
        } else {
            strcmpW((*prop).name, name) == 0
        };
        if matched {
            if (*prop).flags & DYNPROP_DELETED != 0 {
                if !alloc {
                    return DISP_E_UNKNOWNNAME;
                }
                (*prop).flags &= !DYNPROP_DELETED;
            }
            *ret = prop;
            return S_OK;
        }
        prop = prop.add(1);
    }

    if !alloc {
        return DISP_E_UNKNOWNNAME;
    }

    if (*data).buf_size == 0 {
        (*data).props = heap_alloc(core::mem::size_of::<dynamic_prop_t>() * (4 as usize)) as *mut dynamic_prop_t;
        if (*data).props.is_null() {
            return E_OUTOFMEMORY;
        }
        (*data).buf_size = 4;
    } else if (*data).buf_size == (*data).prop_cnt {
        let mut new_props: *mut dynamic_prop_t;

        new_props = heap_realloc(
            (*data).props as *mut core::ffi::c_void,
            core::mem::size_of::<dynamic_prop_t>() * ((*data).buf_size << 1) as usize,
        ) as *mut dynamic_prop_t;
        if new_props.is_null() {
            return E_OUTOFMEMORY;
        }

        (*data).props = new_props;
        (*data).buf_size <<= 1;
    }

    prop = (*data).props.add((*data).prop_cnt as usize);

    (*prop).name = heap_strdupW(name);
    if (*prop).name.is_null() {
        return E_OUTOFMEMORY;
    }

    VariantInit(core::ptr::addr_of_mut!((*prop).var));
    (*prop).flags = 0;
    (*data).prop_cnt += 1;
    *ret = prop;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dispex_get_dprop_ref(This: *mut DispatchEx, name: *const WCHAR, alloc: BOOL, ret: *mut *mut VARIANT) -> HRESULT {
    let mut prop: *mut dynamic_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = get_dynamic_prop(This, name, (if alloc != 0 { fdexNameEnsure } else { 0 }) as DWORD, &mut prop);
    if hres < 0 {
        return hres;
    }
    *ret = &mut (*prop).var;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dispex_get_dynid(This: *mut DispatchEx, name: *const WCHAR, id: *mut DISPID) -> HRESULT {
    let mut prop: *mut dynamic_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_dynamic_prop(This, name, fdexNameEnsure as DWORD, core::ptr::addr_of_mut!(prop));
    if hres < 0 {
        return hres;
    }

    *id = DISPID_DYNPROP_0 as DISPID + ((prop.offset_from((*This).dynamic_data.props)) as DISPID);
    return S_OK;
}
unsafe extern "C" fn dispex_value(
    This: *mut DispatchEx,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).value.is_some() {
        return (*(*(*This).data).vtbl)
            .value
            .expect("non-null function pointer")(
            This, lcid, flags, params, res, ei, caller
        );
    }
    match flags as core::ffi::c_int {
        DISPATCH_PROPERTYGET => {
            *V_VT(res) = VT_BSTR as VARTYPE;
            *V_BSTR(res) = SysAllocString(&raw const objectW as *const OLECHAR);
            if (*V_BSTR(res)).is_null() {
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/dispex.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"dispex_value\0" as *const u8 as *const core::ffi::c_char,
                    595 as core::ffi::c_int,
                    b"Unimplemented flags %x\n\0" as *const u8 as *const core::ffi::c_char,
                    flags as core::ffi::c_int,
                );
            }
            return E_NOTIMPL;
        }
    }
    return S_OK;
}
unsafe extern "C" fn typeinfo_invoke(This: *mut DispatchEx, func: *mut func_info_t, flags: WORD, dp: *mut DISPPARAMS, res: *mut VARIANT, ei: *mut EXCEPINFO) -> HRESULT {
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut argerr: UINT = 0;
    let mut hres: HRESULT;

    hres = get_typeinfo((*func).tid, &mut ti);
    if hres < 0 {
        ERR!(b"Could not get type info: %08x\n\0".as_ptr() as PCHAR, hres);
        return hres;
    }

    hres = IUnknown_QueryInterface((*This).outer, tid_ids[(*func).tid as usize], &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if hres < 0 {
        ERR!(b"Could not get iface %s: %08x\n\0".as_ptr() as PCHAR, debugstr_mshtml_guid(tid_ids[(*func).tid as usize]), hres);
        return E_FAIL;
    }

    hres = ITypeInfo_Invoke(ti, unk as PVOID, (*func).id as MEMBERID, flags, dp, res, ei, core::ptr::addr_of_mut!(argerr));

    IUnknown_Release(unk);
    hres
}
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut func_disp_t {
    (iface as usize).wrapping_sub(
        core::ptr::addr_of_mut!((*core::ptr::null_mut::<func_disp_t>()).IUnknown_iface) as usize,
    ) as *mut func_disp_t
}
unsafe extern "system" fn Function_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut func_disp_t = impl_from_IUnknown(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IUnknown_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn Function_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut func_disp_t = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG);

    return ref_0 as ULONG;
}

unsafe extern "system" fn Function_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut func_disp_t = impl_from_IUnknown(iface);
    let ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG);

    if ref_ == 0 {
        assert((*This).obj.is_null());
        release_dispex(&raw mut (*This).dispex);
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}
unsafe extern "C" fn impl_from_DispatchEx(iface: *mut DispatchEx) -> *mut func_disp_t {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(func_disp_t, dispex)) as *mut func_disp_t
}
unsafe extern "C" fn function_value(dispex: *mut DispatchEx, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, res: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT {
    let This: *mut func_disp_t = impl_from_DispatchEx(dispex);
    let mut hres: HRESULT = 0;
    let mut fall_to_invoke = false;
    match flags as ::core::ffi::c_int {
        v if v == (DISPATCH_METHOD | DISPATCH_PROPERTYGET) => {
            if res.is_null() {
                return E_INVALIDARG;
            }
            fall_to_invoke = true;
        }
        v if v == DISPATCH_METHOD => {
            fall_to_invoke = true;
        }
        v if v == DISPATCH_PROPERTYGET => {
            let mut name_len: ::core::ffi::c_uint = 0;
            let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
            let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
            static func_prefixW: [WCHAR; 10] = [0x000Au16, 0x0066, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0020];
            static func_suffixW: [WCHAR; 25] = [
    0x0028u16, 0x0029, 0x0020, 0x007B, 0x000A, 0x0020, 0x0020, 0x0020, 0x0020, 0x005B,
    0x006E, 0x0061, 0x0074, 0x0069, 0x0076, 0x0065, 0x0020, 0x0063, 0x006F, 0x0064,
    0x0065, 0x005D, 0x000A, 0x007D, 0x000A,
];

            if caller.is_null() {
                return E_ACCESSDENIED;
            }

            name_len = SysStringLen((*(*This).info).name) as ::core::ffi::c_uint;
            str = SysAllocStringLen(
                ::core::ptr::null::<OLECHAR>(),
                (name_len as usize
                    + core::mem::size_of::<[WCHAR; 10]>() / core::mem::size_of::<WCHAR>()
                    + core::mem::size_of::<[WCHAR; 25]>() / core::mem::size_of::<WCHAR>()) as UINT,
            );
            ptr = str as *mut WCHAR;
            if str.is_null() {
                return E_OUTOFMEMORY;
            }

            memcpy(
                ptr as *mut ::core::ffi::c_void,
                func_prefixW.as_ptr() as *const ::core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 10]>() as size_t,
            );
            ptr = ptr.offset((core::mem::size_of::<[WCHAR; 10]>() / core::mem::size_of::<WCHAR>()) as isize);

            memcpy(
                ptr as *mut ::core::ffi::c_void,
                (*(*This).info).name as *const ::core::ffi::c_void,
                (name_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            );
            ptr = ptr.offset(name_len as isize);

            memcpy(
                ptr as *mut ::core::ffi::c_void,
                func_suffixW.as_ptr() as *const ::core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 25]>() as size_t,
            );

            (*res).n1.n2.vt = VT_BSTR as VARTYPE;
            (*res).n1.n2.n3.bstrVal = str;
            return S_OK;
        }
        _ => {
            FIXME!(
                b"Unimplemented flags %x\n\0".as_ptr() as *const ::core::ffi::c_char,
                flags as ::core::ffi::c_int,
            );
            hres = E_NOTIMPL;
            fall_to_invoke = false;
        }
    }
    if fall_to_invoke {
        if (*This).obj.is_null() {
            return E_UNEXPECTED;
        }
        hres = typeinfo_invoke((*This).obj, (*This).info, flags, params, res, ei);
    }
    return hres;
}
unsafe extern "C" fn create_func_disp(obj: *mut DispatchEx, info: *mut func_info_t) -> *mut func_disp_t {
    let ret: *mut func_disp_t = heap_alloc_zero(::core::mem::size_of::<func_disp_t>() as size_t) as *mut func_disp_t;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*ret).IUnknown_iface.lpVtbl = &raw const FunctionUnkVtbl;
    init_dispex(
        &raw mut (*ret).dispex,
        &raw mut (*ret).IUnknown_iface,
        &raw mut function_dispex,
    );
    (*ret).ref_ = 1 as LONG;
    (*ret).obj = obj;
    (*ret).info = info;
    ret
}
unsafe extern "C" fn invoke_disp_value(
    This: *mut DispatchEx,
    func_disp: *mut IDispatch,
    lcid: LCID,
    flags: WORD,
    dp: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut named_arg: DISPID = DISPID_THIS;
    let mut new_dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::addr_of_mut!(named_arg),
        cArgs: 0,
        cNamedArgs: 1,
    };
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*dp).cNamedArgs != 0 {
        return E_NOTIMPL;
    }

    new_dp.rgvarg = heap_alloc(
        (((*dp).cArgs + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<VARIANTARG>() as size_t),
    ) as *mut VARIANTARG;
    if new_dp.rgvarg.is_null() {
        return E_OUTOFMEMORY;
    }

    new_dp.cArgs = (*dp).cArgs + 1;
    memcpy(
        new_dp.rgvarg.offset(1 as isize) as *mut core::ffi::c_void,
        (*dp).rgvarg as *const core::ffi::c_void,
        ((*dp).cArgs as size_t)
            .wrapping_mul(::core::mem::size_of::<VARIANTARG>() as size_t),
    );

    (*new_dp.rgvarg).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*new_dp.rgvarg).n1.n2.n3.pdispVal = core::ptr::addr_of_mut!((*This).IDispatchEx_iface) as *mut IDispatch;

    hres = IDispatch_QueryInterface(
        func_disp,
        core::ptr::addr_of!(IID_IDispatchEx),
        core::ptr::addr_of_mut!(dispex) as *mut *mut core::ffi::c_void,
    );

    if hres >= 0 {
        hres = IDispatchEx_InvokeEx(
            dispex,
            DISPID_VALUE,
            lcid,
            flags,
            core::ptr::addr_of_mut!(new_dp),
            res,
            ei,
            caller,
        );
        IDispatchEx_Release(dispex);
    } else {
        let mut err: ULONG = 0;
        hres = IDispatch_Invoke(
            func_disp,
            DISPID_VALUE,
            core::ptr::addr_of!(IID_NULL),
            lcid,
            flags,
            core::ptr::addr_of_mut!(new_dp),
            res,
            ei,
            core::ptr::addr_of_mut!(err),
        );
    }

    if hres >= 0 {
        TRACE!(
            b"<<< %s\n\0".as_ptr() as *const core::ffi::c_char,
            debugstr_variant(res),
        );
    } else {
        WARN!(
            b"<<< %08x\n\0".as_ptr() as *const core::ffi::c_char,
            hres,
        );
    }

    heap_free(new_dp.rgvarg as *mut core::ffi::c_void);
    return hres;
}
unsafe extern "C" fn get_func_obj_entry(This: *mut DispatchEx, func: *mut func_info_t, ret: *mut *mut func_obj_entry_t) -> HRESULT {
    let mut dynamic_data: *mut dispex_dynamic_data_t = core::ptr::null_mut();
    let mut entry: *mut func_obj_entry_t = core::ptr::null_mut();

    dynamic_data = get_dynamic_data(This);
    if dynamic_data.is_null() {
        return E_OUTOFMEMORY;
    }

    if (*dynamic_data).func_disps.is_null() {
        (*dynamic_data).func_disps = heap_alloc_zero(
            ((*(*(*This).data).data).func_disp_cnt as usize)
                .wrapping_mul(core::mem::size_of::<func_obj_entry_t>()),
        ) as *mut func_obj_entry_t;
        if (*dynamic_data).func_disps.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    entry = (*dynamic_data).func_disps.offset((*func).func_disp_idx as isize);
    if (*entry).func_obj.is_null() {
        (*entry).func_obj = create_func_disp(This, func);
        if (*entry).func_obj.is_null() {
            return E_OUTOFMEMORY;
        }

        IDispatchEx_AddRef(&raw mut (*(*entry).func_obj).dispex.IDispatchEx_iface);
        V_VT(&raw mut (*entry).val) = VT_DISPATCH;
        V_DISPATCH(&raw mut (*entry).val) = &raw mut (*(*entry).func_obj).dispex.IDispatchEx_iface as *mut IDispatch;
    }

    *ret = entry;
    return S_OK;
}
unsafe extern "C" fn get_builtin_func(data: *mut dispex_data_t, id: DISPID, ret: *mut *mut func_info_t) -> HRESULT {
    let mut min: ::core::ffi::c_int = 0;
    let mut max: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    min = 0 as ::core::ffi::c_int;
    max = (*data).func_cnt.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;
    while min <= max {
        n = (min + max) / 2 as ::core::ffi::c_int;
        if (*(*data).funcs.offset(n as isize)).id == id {
            *ret = (*data).funcs.offset(n as isize);
            return S_OK;
        }
        if (*(*data).funcs.offset(n as isize)).id < id {
            min = n + 1 as ::core::ffi::c_int;
        } else {
            max = n - 1 as ::core::ffi::c_int;
        }
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/dispex.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"get_builtin_func\0" as *const u8 as *const ::core::ffi::c_char,
            869 as ::core::ffi::c_int,
            b"invalid id %x\n\0" as *const u8 as *const ::core::ffi::c_char,
            id,
        );
    }
    return DISP_E_UNKNOWNNAME;
}
unsafe extern "C" fn get_builtin_id(This: *mut DispatchEx, name: BSTR, grfdex: DWORD, ret: *mut DISPID) -> HRESULT {
    let mut data: *mut dispex_data_t;
    let mut min: ::core::ffi::c_int;
    let mut max: ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int;
    let mut c: ::core::ffi::c_int;

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    min = 0;
    max = (*data).func_cnt.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;

    while min <= max {
        n = (min + max) / 2;

        c = strcmpiW((**(*data).name_table.offset(n as isize)).name, name);
        if c == 0 {
            if (grfdex & fdexNameCaseSensitive) != 0
                && strcmpW((**(*data).name_table.offset(n as isize)).name, name) != 0
            {
                break;
            }

            *ret = (**(*data).name_table.offset(n as isize)).id;
            return S_OK;
        }

        if c > 0 {
            max = n - 1;
        } else {
            min = n + 1;
        }
    }

    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).get_dispid.is_some() {
        let hres: HRESULT;

        hres = (*(*(*This).data).vtbl)
            .get_dispid
            .expect("non-null function pointer")(This, name, grfdex, ret);
        if hres != DISP_E_UNKNOWNNAME {
            return hres;
        }
    }

    return DISP_E_UNKNOWNNAME;
}
unsafe extern "C" fn change_type(
    dst: *mut VARIANT,
    src: *mut VARIANT,
    vt: VARTYPE,
    caller: *mut IServiceProvider,
) -> HRESULT {
    (*dst).n1.n2.vt = VT_EMPTY as VARTYPE;

    if !caller.is_null() {
        let mut change_type_0: *mut IVariantChangeType = core::ptr::null_mut();
        let mut hres: HRESULT = 0;

        hres = IServiceProvider_QueryService(
            caller,
            &raw const SID_VariantConversion,
            &raw const IID_IVariantChangeType,
            &raw mut change_type_0 as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 as HRESULT {
            hres = IVariantChangeType_ChangeType(
                change_type_0,
                dst,
                src,
                LOCALE_NEUTRAL as LCID,
                vt,
            );
            IVariantChangeType_Release(change_type_0);
            return hres;
        }
    }

    if vt as core::ffi::c_int == VT_BOOL as core::ffi::c_int {
        if (*src).n1.n2.vt as core::ffi::c_int == VT_BSTR as core::ffi::c_int {
            (*dst).n1.n2.vt = VT_BOOL as VARTYPE;
            (*dst).n1.n2.n3.boolVal = (if !(*src).n1.n2.n3.bstrVal.is_null()
                && *(*src).n1.n2.n3.bstrVal != 0
            {
                VARIANT_TRUE
            } else {
                VARIANT_FALSE
            }) as VARIANT_BOOL;
            return S_OK as HRESULT;
        }
    }

    return VariantChangeType(
        dst as *mut VARIANTARG,
        src,
        0 as USHORT,
        vt,
    );
}
unsafe extern "C" fn builtin_propget(
    This: *mut DispatchEx,
    func: *mut func_info_t,
    dp: *mut DISPPARAMS,
    res: *mut VARIANT,
) -> HRESULT {
    let mut iface: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hres: HRESULT = 0;

    if !dp.is_null() && (*dp).cArgs != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/dispex.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"builtin_propget\0" as *const u8 as *const core::ffi::c_char,
                949 as core::ffi::c_int,
                b"cArgs %d\n\0" as *const u8 as *const core::ffi::c_char,
                (*dp).cArgs,
            );
        }
        return E_NOTIMPL;
    }

    assert((*func).get_vtbl_off != 0);

    hres = IUnknown_QueryInterface(
        (*This).outer,
        tid_ids[(*func).tid as usize],
        &raw mut iface as *mut *mut core::ffi::c_void,
    );

    if hres >= 0 {
        let _ = BUILTIN_TYPES_SWITCH;
        match (*func).prop_vt as core::ffi::c_int {
            2 => {
                let mut val: INT16 = 0;
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut INT16) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.iVal = val as SHORT;
                }
            }
            3 => {
                let mut val_0: INT32 = 0;
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut INT32) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_0);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.lVal = val_0 as LONG;
                }
            }
            4 => {
                let mut val_1: core::ffi::c_float = 0.;
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<
                        unsafe extern "C" fn(*mut IUnknown, *mut core::ffi::c_float) -> HRESULT,
                    >,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_1);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.fltVal = val_1 as FLOAT;
                }
            }
            8 => {
                let mut val_2: BSTR = core::ptr::null_mut::<OLECHAR>();
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut BSTR) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_2);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.bstrVal = val_2;
                }
            }
            11 => {
                let mut val_3: VARIANT_BOOL = 0;
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut VARIANT_BOOL) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_3);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.boolVal = val_3;
                }
            }
            12 => {
                let mut val_4: VARIANT = tagVARIANT {
                    n1: C2RustUnnamed_13 {
                        n2: __tagVARIANT {
                            vt: 0,
                            wReserved1: 0,
                            wReserved2: 0,
                            wReserved3: 0,
                            n3: C2RustUnnamed_14 { cVal: 0 },
                        },
                    },
                };
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut VARIANT) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_4);
                if hres >= 0 as core::ffi::c_int {
                    *res = val_4;
                }
            }
            26 => {
                let mut val_5: *mut core::ffi::c_void =
                    core::ptr::null_mut::<core::ffi::c_void>();
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<
                        unsafe extern "C" fn(
                            *mut IUnknown,
                            *mut *mut core::ffi::c_void,
                        ) -> HRESULT,
                    >,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_5);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.byref = val_5 as PVOID;
                }
            }
            13 => {
                let mut val_6: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_6);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.punkVal = val_6;
                }
            }
            9 => {
                let mut val_7: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
                hres = core::mem::transmute::<
                    *mut core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut *mut IDispatch) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut core::ffi::c_void)
                        .offset((*func).get_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, &raw mut val_7);
                if hres >= 0 as core::ffi::c_int {
                    (*res).n1.n2.n3.pdispVal = val_7;
                }
            }
            _ => {
                if (*__wine_dbch___default).flags as core::ffi::c_int
                    & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
                    != 0
                {
                    let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_0,
                        __dbch_0,
                        b"dll/win32/mshtml/dispex.c\0"
                            as *const u8 as *const core::ffi::c_char,
                        b"builtin_propget\0" as *const u8 as *const core::ffi::c_char,
                        969 as core::ffi::c_int,
                        b"Unhandled vt %d\n\0" as *const u8 as *const core::ffi::c_char,
                        (*func).prop_vt as core::ffi::c_int,
                    );
                }
                hres = E_NOTIMPL;
            }
        }
        IUnknown_Release(iface);
    }

    if hres < 0 {
        return hres;
    }

    if (*func).prop_vt as core::ffi::c_int != VT_VARIANT as core::ffi::c_int {
        (*res).n1.n2.vt = (if (*func).prop_vt as core::ffi::c_int
            == VT_PTR as core::ffi::c_int
        {
            VT_DISPATCH as core::ffi::c_int
        } else {
            (*func).prop_vt as core::ffi::c_int
        }) as VARTYPE;
    }
    return S_OK;
}
unsafe extern "C" fn builtin_propput(
    This: *mut DispatchEx,
    func: *mut func_info_t,
    dp: *mut DISPPARAMS,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut v: *mut VARIANT = core::ptr::null_mut();
    let mut tmpv: VARIANT = core::mem::zeroed();
    let mut iface: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*dp).cArgs != 1
        || ((*dp).cNamedArgs == 1 && *(*dp).rgdispidNamedArgs != DISPID_PROPERTYPUT)
        || (*dp).cNamedArgs > 1
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/dispex.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"builtin_propput\0" as *const u8 as *const ::core::ffi::c_char,
                991 as ::core::ffi::c_int,
                b"invalid args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_INVALIDARG;
    }

    if (*func).put_vtbl_off == 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/dispex.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"builtin_propput\0" as *const u8 as *const ::core::ffi::c_char,
                996 as ::core::ffi::c_int,
                b"No setter\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_FAIL;
    }

    v = (*dp).rgvarg as *mut VARIANT;
    if (*func).prop_vt != VT_VARIANT && V_VT(v) != (*func).prop_vt {
        hres = change_type(core::ptr::addr_of_mut!(tmpv), v, (*func).prop_vt, caller);
        if hres < 0 {
            return hres;
        }
        v = core::ptr::addr_of_mut!(tmpv);
    }

    hres = IUnknown_QueryInterface(
        (*This).outer,
        tid_ids[(*func).tid as usize],
        core::ptr::addr_of_mut!(iface) as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        let _ = BUILTIN_TYPES_SWITCH;
        match (*func).prop_vt as ::core::ffi::c_int {
            2 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, INT16) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.iVal as INT16);
            }
            3 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, INT32) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.lVal as INT32);
            }
            4 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, ::core::ffi::c_float) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(
                    iface,
                    (*v).n1.n2.n3.fltVal as ::core::ffi::c_float,
                );
            }
            8 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, BSTR) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.bstrVal);
            }
            11 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, VARIANT_BOOL) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.boolVal);
            }
            12 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, VARIANT) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, *v);
            }
            26 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<
                        unsafe extern "C" fn(*mut IUnknown, *mut ::core::ffi::c_void) -> HRESULT,
                    >,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(
                    iface,
                    (*v).n1.n2.n3.byref as *mut ::core::ffi::c_void,
                );
            }
            13 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut IUnknown) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.punkVal);
            }
            9 => {
                hres = ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    Option<unsafe extern "C" fn(*mut IUnknown, *mut IDispatch) -> HRESULT>,
                >(
                    *((*iface).lpVtbl as *mut *mut ::core::ffi::c_void)
                        .offset((*func).put_vtbl_off as isize),
                )
                .expect("non-null function pointer")(iface, (*v).n1.n2.n3.pdispVal);
            }
            _ => {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_1,
                        __dbch_1,
                        b"dll/win32/mshtml/dispex.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"builtin_propput\0" as *const u8 as *const ::core::ffi::c_char,
                        1018 as ::core::ffi::c_int,
                        b"Unimplemented vt %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*func).prop_vt as ::core::ffi::c_int,
                    );
                }
                hres = E_NOTIMPL;
            }
        }

        IUnknown_Release(iface);
    }

    if v == core::ptr::addr_of_mut!(tmpv) {
        VariantClear(v);
    }
    hres
}
unsafe extern "C" fn invoke_builtin_function(
    This: *mut DispatchEx,
    func: *mut func_info_t,
    dp: *mut DISPPARAMS,
    res: *mut VARIANT,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut arg_buf: [VARIANT; MAX_ARGS] = core::mem::zeroed();
    let mut arg_ptrs: [*mut VARIANT; MAX_ARGS] = [core::ptr::null_mut::<VARIANT>(); MAX_ARGS];
    let mut arg: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
    let mut retv: VARIANT = core::mem::zeroed();
    let mut ret_ref: VARIANT = core::mem::zeroed();
    let mut vhres: VARIANT = core::mem::zeroed();
    let mut i: core::ffi::c_uint = 0;
    let mut nconv: core::ffi::c_uint = 0;
    let mut iface: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hres: HRESULT = 0;

    if (*dp).cNamedArgs != 0 {
        return E_NOTIMPL;
    }

    if (*dp).cArgs != (*func).argc as UINT {
        return E_INVALIDARG;
    }

    hres = IUnknown_QueryInterface(
        (*This).outer,
        tid_ids[(*func).tid as usize],
        &raw mut iface as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    i = 0;
    while i < (*func).argc as core::ffi::c_uint {
        arg = (*dp)
            .rgvarg
            .offset((*dp).cArgs as isize - i as isize - 1 as isize);
        if *(*func).arg_types.add(i as usize) == V_VT(arg) {
            arg_ptrs[i as usize] = arg;
        } else {
            hres = change_type(
                (arg_buf.as_mut_ptr()).add(nconv as usize),
                arg,
                *(*func).arg_types.add(i as usize),
                caller,
            );
            if hres < 0 {
                break;
            }
            let fresh = nconv;
            nconv = nconv.wrapping_add(1);
            arg_ptrs[i as usize] = (arg_buf.as_mut_ptr()).add(fresh as usize);
        }
        i = i.wrapping_add(1);
    }

    if hres >= 0 {
        if (*func).prop_vt == VT_VOID {
            retv.n1.n2.vt = VT_EMPTY as VARTYPE;
        } else {
            retv.n1.n2.vt = (*func).prop_vt;
            arg_ptrs[(*func).argc as usize] = &raw mut ret_ref;
            ret_ref.n1.n2.vt =
                (VT_BYREF as core::ffi::c_int | (*func).prop_vt as core::ffi::c_int) as VARTYPE;

            BUILTIN_TYPES_SWITCH;
            match (*func).prop_vt as core::ffi::c_int {
                2 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.iVal as PVOID;
                }
                3 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.lVal as PVOID;
                }
                4 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.fltVal as PVOID;
                }
                8 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.bstrVal as PVOID;
                }
                11 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.boolVal as PVOID;
                }
                12 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv as PVOID;
                }
                26 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.byref as PVOID;
                }
                13 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.punkVal as PVOID;
                }
                9 => {
                    ret_ref.n1.n2.n3.byref = &raw mut retv.n1.n2.n3.pdispVal as PVOID;
                }
                _ => {
                    assert(0);
                }
            }
        }

        vhres.n1.n2.vt = VT_ERROR as VARTYPE;
        hres = DispCallFunc(
            iface as *mut core::ffi::c_void,
            ((*func).call_vtbl_off as ULONG_PTR)
                .wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as ULONG_PTR),
            CC_STDCALL,
            VT_ERROR,
            (*func).argc as UINT
                + if (*func).prop_vt == VT_VOID {
                    0
                } else {
                    1
                },
            (*func).arg_types,
            &raw mut arg_ptrs as *mut *mut VARIANTARG,
            &raw mut vhres,
        );
    }

    while nconv != 0 {
        nconv -= 1;
        VariantClear((arg_buf.as_mut_ptr()).add(nconv as usize));
    }
    IUnknown_Release(iface);
    if hres < 0 {
        return hres;
    }
    if V_ERROR(&raw mut vhres) < 0 {
        return V_ERROR(&raw mut vhres);
    }

    if !res.is_null() {
        *res = retv;
    } else {
        VariantClear(&raw mut retv);
    }
    return V_ERROR(&raw mut vhres);
}
unsafe extern "C" fn function_invoke(
    This: *mut DispatchEx,
    func: *mut func_info_t,
    flags: WORD,
    dp: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut block: u8 = 0;
    match flags as ::core::ffi::c_int {
        x if x == DISPATCH_METHOD | DISPATCH_PROPERTYGET => {
            if res.is_null() {
                return E_INVALIDARG;
            }
            block = 1;
        }
        x if x == DISPATCH_METHOD => {
            block = 1;
        }
        x if x == DISPATCH_PROPERTYGET => {
            let mut entry_0: *mut func_obj_entry_t = ::core::ptr::null_mut::<func_obj_entry_t>();
            if (*func).id == DISPID_VALUE {
                let mut ret: BSTR = ::core::ptr::null_mut::<OLECHAR>();
                ret = SysAllocString(&raw const objectW as *const OLECHAR);
                if ret.is_null() {
                    return E_OUTOFMEMORY;
                }
                (*res).n1.n2.vt = VT_BSTR as VARTYPE;
                (*res).n1.n2.n3.bstrVal = ret;
                return S_OK;
            }
            hres = get_func_obj_entry(This, func, &raw mut entry_0);
            if hres < 0 {
                return hres;
            }
            (*res).n1.n2.vt = VT_EMPTY as VARTYPE;
            return VariantCopy(res as *mut VARIANTARG, &raw mut (*entry_0).val);
        }
        x if x == DISPATCH_PROPERTYPUT => {
            let mut entry_1: *mut func_obj_entry_t = ::core::ptr::null_mut::<func_obj_entry_t>();
            if (*dp).cArgs != 1 as UINT
                || (*dp).cNamedArgs == 1 as UINT
                    && *(*dp).rgdispidNamedArgs != DISPID_PROPERTYPUT
                || (*dp).cNamedArgs > 1 as UINT
            {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_1,
                        __dbch_1,
                        b"dll/win32/mshtml/dispex.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"function_invoke\0" as *const u8 as *const ::core::ffi::c_char,
                        1166 as ::core::ffi::c_int,
                        b"invalid args\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return E_INVALIDARG;
            }
            hres = get_func_obj_entry(This, func, &raw mut entry_1);
            if hres < 0 {
                return hres;
            }
            return VariantCopy(&raw mut (*entry_1).val, (*dp).rgvarg);
        }
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_2: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_2,
                    __dbch_2,
                    b"dll/win32/mshtml/dispex.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"function_invoke\0" as *const u8 as *const ::core::ffi::c_char,
                    1183 as ::core::ffi::c_int,
                    b"Unimplemented flags %x\n\0" as *const u8 as *const ::core::ffi::c_char,
                    flags as ::core::ffi::c_int,
                );
            }
            hres = E_NOTIMPL;
            block = 2;
        }
    }
    if block == 1 {
        let mut skip: bool = false;
        if !(*This).dynamic_data.is_null()
            && !(*(*This).dynamic_data).func_disps.is_null()
            && !(*(*(*This).dynamic_data)
                .func_disps
                .offset((*func).func_disp_idx as isize))
            .func_obj
            .is_null()
        {
            let mut entry: *mut func_obj_entry_t = (*(*This).dynamic_data)
                .func_disps
                .offset((*func).func_disp_idx as ::core::ffi::c_int as isize);
            if (*entry).val.n1.n2.vt as ::core::ffi::c_int != VT_DISPATCH {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/win32/mshtml/dispex.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"function_invoke\0" as *const u8 as *const ::core::ffi::c_char,
                        1119 as ::core::ffi::c_int,
                        b"calling %s not supported\n\0" as *const u8 as *const ::core::ffi::c_char,
                        debugstr_variant(&raw mut (*entry).val),
                    );
                }
                return E_NOTIMPL;
            }
            if &raw mut (*(*entry).func_obj).dispex.IDispatchEx_iface as *mut IDispatch
                != (*entry).val.n1.n2.n3.pdispVal
            {
                if (*entry).val.n1.n2.n3.pdispVal.is_null() {
                    if (*__wine_dbch___default).flags as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                        != 0
                    {
                        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                        let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                        ros_dbg_log(
                            __dbcl_0,
                            __dbch_0,
                            b"dll/win32/mshtml/dispex.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            b"function_invoke\0" as *const u8 as *const ::core::ffi::c_char,
                            1125 as ::core::ffi::c_int,
                            b"Calling null\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    return E_FAIL;
                }
                hres = invoke_disp_value(
                    This,
                    (*entry).val.n1.n2.n3.pdispVal,
                    0,
                    flags,
                    dp,
                    res,
                    ei,
                    ::core::ptr::null_mut::<IServiceProvider>(),
                );
                skip = true;
            }
        }
        if !skip {
            if (*func).call_vtbl_off != 0 {
                hres = invoke_builtin_function(This, func, dp, res, caller);
            } else {
                hres = typeinfo_invoke(This, func, flags, dp, res, ei);
            }
        }
    }
    return hres;
}
unsafe extern "C" fn invoke_builtin_prop(
    This: *mut DispatchEx,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    dp: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut data: *mut dispex_data_t = core::ptr::null_mut();
    let mut func: *mut func_info_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    hres = get_builtin_func(data, id, &raw mut func);
    if id == DISPID_VALUE && hres == DISP_E_UNKNOWNNAME {
        return dispex_value(This, lcid, flags, dp, res, ei, caller);
    }
    if hres < 0 {
        return hres;
    }

    if (*func).func_disp_idx as core::ffi::c_int != -(1) {
        return function_invoke(This, func, flags, dp, res, ei, caller);
    }

    match flags as core::ffi::c_int {
        DISPATCH_PROPERTYPUT => {
            if !res.is_null() {
                (*res).n1.n2.vt = VT_EMPTY as VARTYPE;
            }
            hres = builtin_propput(This, func, dp, caller);
        }
        DISPATCH_PROPERTYGET => {
            hres = builtin_propget(This, func, dp, res);
        }
        _ => {
            if (*func).get_vtbl_off == 0 {
                hres = typeinfo_invoke(This, func, flags, dp, res, ei);
            } else {
                let mut v: VARIANT = core::mem::zeroed();

                hres = builtin_propget(This, func, core::ptr::null_mut(), &raw mut v);
                if hres < 0 {
                    return hres;
                }

                if flags as core::ffi::c_int != (DISPATCH_PROPERTYGET | DISPATCH_METHOD)
                    || (*dp).cArgs != 0
                {
                    if v.n1.n2.vt as core::ffi::c_int != VT_DISPATCH {
                        VariantClear(&raw mut v);
                        return E_FAIL;
                    }

                    hres = invoke_disp_value(
                        This,
                        V_DISPATCH(&raw mut v),
                        lcid,
                        flags,
                        dp,
                        res,
                        ei,
                        caller,
                    );
                    IDispatch_Release(V_DISPATCH(&raw mut v));
                } else if !res.is_null() {
                    *res = v;
                } else {
                    VariantClear(&raw mut v);
                }
            }
        }
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn remove_attribute(This: *mut DispatchEx, id: DISPID, success: *mut VARIANT_BOOL) -> HRESULT {
    match get_dispid_type(id) {
        DISPEXPROP_CUSTOM => {
            FIXME!(b"DISPEXPROP_CUSTOM not supported\n\0".as_ptr() as *const core::ffi::c_char);
            return E_NOTIMPL;
        }
        DISPEXPROP_DYNAMIC => {
            let idx: DWORD = (id - DISPID_DYNPROP_0) as DWORD;
            let mut prop: *mut dynamic_prop_t = core::ptr::null_mut();

            prop = (*(*This).dynamic_data).props.offset(idx as isize);
            VariantClear(&raw mut (*prop).var);
            (*prop).flags |= DYNPROP_DELETED as DWORD;
            *success = VARIANT_TRUE;
            return S_OK;
        }
        DISPEXPROP_BUILTIN => {
            let mut var: VARIANT = core::mem::zeroed();
            let mut dp: DISPPARAMS = DISPPARAMS {
                rgvarg: &raw mut var,
                rgdispidNamedArgs: core::ptr::null_mut(),
                cArgs: 1,
                cNamedArgs: 0,
            };
            let mut data: *mut dispex_data_t = core::ptr::null_mut();
            let mut func: *mut func_info_t = core::ptr::null_mut();
            let mut hres: HRESULT = 0;

            data = get_dispex_data(This);
            if data.is_null() {
                return E_FAIL;
            }

            hres = get_builtin_func(data, id, &raw mut func);
            if hres < 0 {
                return hres;
            }

            /* For builtin functions, we set their value to the original function. */
            if (*func).func_disp_idx as core::ffi::c_int != -1 {
                let mut entry: *mut func_obj_entry_t = core::ptr::null_mut();

                if (*This).dynamic_data.is_null()
                    || (*(*This).dynamic_data).func_disps.is_null()
                    || (*(*(*This).dynamic_data)
                        .func_disps
                        .offset((*func).func_disp_idx as isize))
                    .func_obj
                    .is_null()
                {
                    *success = VARIANT_FALSE;
                    return S_OK;
                }

                entry = (*(*This).dynamic_data)
                    .func_disps
                    .offset((*func).func_disp_idx as isize);
                if V_VT(&raw mut (*entry).val) as core::ffi::c_int == VT_DISPATCH
                    && V_DISPATCH(&raw mut (*entry).val)
                        == &raw mut (*(*entry).func_obj).dispex.IDispatchEx_iface as *mut IDispatch
                {
                    *success = VARIANT_FALSE;
                    return S_OK;
                }

                VariantClear(&raw mut (*entry).val);
                (*entry).val.n1.n2.vt = VT_DISPATCH as VARTYPE;
                (*entry).val.n1.n2.n3.pdispVal =
                    &raw mut (*(*entry).func_obj).dispex.IDispatchEx_iface as *mut IDispatch;
                IDispatch_AddRef(V_DISPATCH(&raw mut (*entry).val));
                *success = VARIANT_TRUE;
                return S_OK;
            }

            var.n1.n2.vt = VT_EMPTY as VARTYPE;
            hres = builtin_propput(This, func, &raw mut dp, core::ptr::null_mut());
            if hres < 0 {
                return hres;
            }

            *success = VARIANT_TRUE;
            return S_OK;
        }
        _ => {
            assert(0);
            return E_FAIL;
        }
    }
}
unsafe extern "C" fn impl_from_IDispatchEx(iface: *mut IDispatchEx) -> *mut DispatchEx {
    (iface as *mut u8).sub(core::mem::offset_of!(DispatchEx, IDispatchEx_iface)) as *mut DispatchEx
}

unsafe extern "system" fn DispatchEx_QueryInterface(iface: *mut IDispatchEx, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}
unsafe extern "system" fn DispatchEx_AddRef(iface: *mut IDispatchEx) -> ULONG {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn DispatchEx_Release(iface: *mut IDispatchEx) -> ULONG {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn DispatchEx_GetTypeInfoCount(iface: *mut IDispatchEx, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetTypeInfo(
    iface: *mut IDispatchEx,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut hres: HRESULT;

    hres = get_typeinfo((*(*This).data).disp_tid, ppTInfo);
    if hres < 0 {
        return hres;
    }

    ITypeInfo_AddRef(*ppTInfo);
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetIDsOfNames(iface: *mut IDispatchEx, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut i: UINT;
    let mut hres: HRESULT;
    i = 0;
    while i < cNames {
        hres = IDispatchEx_GetDispID(&raw mut (*This).IDispatchEx_iface, *rgszNames.add(i as usize), 0, rgDispId.add(i as usize));
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }
    S_OK
}

unsafe extern "system" fn DispatchEx_Invoke(iface: *mut IDispatchEx, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    return IDispatchEx_InvokeEx(&raw mut (*This).IDispatchEx_iface, dispIdMember, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, core::ptr::null_mut::<IServiceProvider>());
}
unsafe extern "system" fn DispatchEx_GetDispID(iface: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD, pid: *mut DISPID) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut dprop: *mut dynamic_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if grfdex & !((fdexNameCaseSensitive | fdexNameCaseInsensitive | fdexNameEnsure | fdexNameImplicit) | FDEX_VERSION_MASK) != 0 {
        if (*__wine_dbch___default).flags & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME) as _ != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/dispex.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"DispatchEx_GetDispID\0" as *const u8 as *const ::core::ffi::c_char,
                1414 as ::core::ffi::c_int,
                b"Unsupported grfdex %x\n\0" as *const u8 as *const ::core::ffi::c_char,
                grfdex,
            );
        }
    }

    hres = get_builtin_id(This, bstrName, grfdex, pid);
    if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    hres = get_dynamic_prop(This, bstrName as *const WCHAR, grfdex, &raw mut dprop);
    if hres < 0 {
        return hres;
    }

    *pid = (DISPID_DYNPROP_0 as core::ffi::c_longlong
        + dprop.offset_from((*(*This).dynamic_data).props) as core::ffi::c_longlong) as DISPID;
    return S_OK;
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
    let mut hres: HRESULT = 0;

    if wFlags as ::core::ffi::c_int == (DISPATCH_PROPERTYPUT | DISPATCH_PROPERTYPUTREF) {
        wFlags = DISPATCH_PROPERTYPUT as WORD;
    }

    match get_dispid_type(id) as ::core::ffi::c_uint {
        DISPEXPROP_CUSTOM => {
            if (*(*This).data).vtbl.is_null() || (*(*(*This).data).vtbl).invoke.is_none() {
                return DISP_E_UNKNOWNNAME;
            }
            return (*(*(*This).data).vtbl)
                .invoke
                .expect("non-null function pointer")(
                This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller,
            );
        }
        DISPEXPROP_DYNAMIC => {
            let idx: DWORD = (id as ::core::ffi::c_int - DISPID_DYNPROP_0) as DWORD;
            let mut prop: *mut dynamic_prop_t = ::core::ptr::null_mut::<dynamic_prop_t>();

            if get_dynamic_data(This).is_null()
                || (*(*This).dynamic_data).prop_cnt <= idx
            {
                return DISP_E_UNKNOWNNAME;
            }

            prop = (*(*This).dynamic_data).props.offset(idx as isize);

            match wFlags as ::core::ffi::c_int {
                x if x == (DISPATCH_METHOD | DISPATCH_PROPERTYGET) => {
                    if pvarRes.is_null() {
                        return E_INVALIDARG;
                    }
                }
                x if x == DISPATCH_METHOD => {}
                x if x == DISPATCH_PROPERTYGET => {
                    if ((*prop).flags & DYNPROP_DELETED) != 0 {
                        return DISP_E_UNKNOWNNAME;
                    }
                    (*pvarRes).n1.n2.vt = VT_EMPTY as VARTYPE;
                    return variant_copy(pvarRes, &raw mut (*prop).var);
                }
                x if x == DISPATCH_PROPERTYPUT => {
                    if (*pdp).cArgs != 1
                        || ((*pdp).cNamedArgs == 1
                            && *(*pdp).rgdispidNamedArgs != DISPID_PROPERTYPUT)
                        || (*pdp).cNamedArgs > 1
                    {
                        return E_INVALIDARG;
                    }

                    VariantClear(&raw mut (*prop).var);
                    hres = variant_copy(
                        &raw mut (*prop).var,
                        (*pdp).rgvarg as *mut VARIANT,
                    );
                    if hres < 0 {
                        return hres;
                    }

                    (*prop).flags &= !DYNPROP_DELETED;
                    return S_OK;
                }
                _ => {
                    return E_NOTIMPL;
                }
            }

            if V_VT(&raw mut (*prop).var) != VT_DISPATCH as VARTYPE {
                return E_NOTIMPL;
            }

            return invoke_disp_value(
                This,
                V_DISPATCH(&raw mut (*prop).var) as *mut IDispatch,
                lcid,
                wFlags,
                pdp,
                pvarRes,
                pei,
                pspCaller,
            );
        }
        DISPEXPROP_BUILTIN => {
            if wFlags as ::core::ffi::c_int == DISPATCH_CONSTRUCT {
                if id == DISPID_VALUE {
                    if !(*(*This).data).vtbl.is_null() && (*(*(*This).data).vtbl).value.is_some() {
                        return (*(*(*This).data).vtbl)
                            .value
                            .expect("non-null function pointer")(
                            This, lcid, wFlags, pdp, pvarRes, pei, pspCaller,
                        );
                    }
                    return E_FAIL;
                }
                return E_FAIL;
            }

            return invoke_builtin_prop(This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller);
        }
        _ => {
            assert(0);
            return E_FAIL;
        }
    }
}

unsafe extern "system" fn DispatchEx_DeleteMemberByName(iface: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);

    /* Not implemented by IE */
    return E_NOTIMPL;
}

unsafe extern "system" fn DispatchEx_DeleteMemberByDispID(iface: *mut IDispatchEx, id: DISPID) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let _ = id;
    return E_NOTIMPL;
}

unsafe extern "system" fn DispatchEx_GetMemberProperties(iface: *mut IDispatchEx, id: DISPID, grfdexFetch: DWORD, pgrfdex: *mut DWORD) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let _ = (id, grfdexFetch, pgrfdex, This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DispatchEx_GetMemberName(iface: *mut IDispatchEx, id: DISPID, pbstrName: *mut BSTR) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut data: *mut dispex_data_t;
    let mut func: *mut func_info_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if is_dynamic_dispid(id) != 0 {
        let idx: DWORD = (id as core::ffi::c_int - DISPID_DYNPROP_0 as core::ffi::c_int) as DWORD;

        if get_dynamic_data(This).is_null() || (*(*This).dynamic_data).prop_cnt <= idx {
            return DISP_E_UNKNOWNNAME;
        }

        *pbstrName = SysAllocString(
            (*(*(*This).dynamic_data).props.add(idx as usize)).name as *const OLECHAR,
        );
        if (*pbstrName).is_null() {
            return E_OUTOFMEMORY;
        }

        return S_OK;
    }

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    hres = get_builtin_func(data, id, &raw mut func);
    if hres < 0 {
        return hres;
    }

    *pbstrName = SysAllocString((*func).name as *const OLECHAR);
    if (*pbstrName).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetNextDispID(iface: *mut IDispatchEx, grfdex: DWORD, id: DISPID, pid: *mut DISPID) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let mut data: *mut dispex_data_t = core::ptr::null_mut();
    let mut func: *mut func_info_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if is_dynamic_dispid(id) != 0 {
        let mut idx: DWORD = (id as DWORD).wrapping_sub(DISPID_DYNPROP_0 as DWORD);

        if get_dynamic_data(This).is_null() || (*(*This).dynamic_data).prop_cnt <= idx {
            return DISP_E_UNKNOWNNAME;
        }

        loop {
            idx = idx.wrapping_add(1);
            if !(idx < (*(*This).dynamic_data).prop_cnt
                && ((*(*(*This).dynamic_data).props.offset(idx as isize)).flags
                    & (DYNPROP_DELETED as DWORD))
                    != 0)
            {
                break;
            }
        }

        if idx == (*(*This).dynamic_data).prop_cnt {
            *pid = DISPID_STARTENUM as DISPID;
            return S_FALSE;
        }

        *pid = (DISPID_DYNPROP_0 as DWORD).wrapping_add(idx) as DISPID;
        return S_OK;
    }

    data = get_dispex_data(This);
    if data.is_null() {
        return E_FAIL;
    }

    if id == DISPID_STARTENUM as DISPID {
        func = (*data).funcs;
    } else {
        hres = get_builtin_func(data, id, core::ptr::addr_of_mut!(func));
        if hres < 0 {
            return hres;
        }
        func = func.offset(1);
    }

    while func < (*data).funcs.offset((*data).func_cnt as isize) {
        if (*func).func_disp_idx == -(1 as SHORT) {
            *pid = (*func).id;
            return S_OK;
        }
        func = func.offset(1);
    }

    if !get_dynamic_data(This).is_null() && (*(*This).dynamic_data).prop_cnt != 0 {
        *pid = DISPID_DYNPROP_0 as DISPID;
        return S_OK;
    }

    *pid = DISPID_STARTENUM as DISPID;
    return S_FALSE;
}

unsafe extern "system" fn DispatchEx_GetNameSpaceParent(iface: *mut IDispatchEx, ppunk: *mut *mut IUnknown) -> HRESULT {
    let This: *mut DispatchEx = impl_from_IDispatchEx(iface);
    let _ = (This, ppunk);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn dispex_query_interface(This: *mut DispatchEx, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> BOOL {
    if IsEqualGUID(&IID_IDispatch, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatchEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IDispatchEx, riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatchEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IDispatchJS, riid) != 0 {
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&IID_UndocumentedScriptIface, riid) != 0 {
        *ppv = core::ptr::null_mut();
    } else {
        return FALSE;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn dispex_traverse(This: *mut DispatchEx, cb: *mut nsCycleCollectionTraversalCallback) {
    let mut prop: *mut dynamic_prop_t;
    if (*This).dynamic_data.is_null() {
        return;
    }
    prop = (*(*This).dynamic_data).props;
    while prop < (*(*This).dynamic_data).props.add((*(*This).dynamic_data).prop_cnt as usize) {
        if V_VT(core::ptr::addr_of_mut!((*prop).var)) == VT_DISPATCH {
            note_cc_edge(
                V_DISPATCH(core::ptr::addr_of_mut!((*prop).var)) as *mut nsISupports,
                b"dispex_data\0".as_ptr() as *const core::ffi::c_char,
                cb,
            );
        }
        prop = prop.add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn dispex_unlink(This: *mut DispatchEx) {
    let mut prop: *mut dynamic_prop_t;
    if (*This).dynamic_data.is_null() {
        return;
    }
    prop = (*(*This).dynamic_data).props;
    while prop < (*(*This).dynamic_data).props.offset((*(*This).dynamic_data).prop_cnt as isize) {
        if V_VT(core::ptr::addr_of_mut!((*prop).var)) == VT_DISPATCH as VARTYPE {
            (*prop).var.n1.n2.vt = VT_EMPTY as VARTYPE;
            IDispatch_Release(V_DISPATCH(core::ptr::addr_of_mut!((*prop).var)));
        } else {
            VariantClear(core::ptr::addr_of_mut!((*prop).var));
        }
        prop = prop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn release_dispex(This: *mut DispatchEx) {
    let mut prop: *mut dynamic_prop_t;

    if (*This).dynamic_data.is_null() {
        return;
    }

    prop = (*(*This).dynamic_data).props;
    while prop < (*(*This).dynamic_data).props.offset((*(*This).dynamic_data).prop_cnt as isize) {
        VariantClear(core::ptr::addr_of_mut!((*prop).var));
        heap_free((*prop).name as *mut core::ffi::c_void);
        prop = prop.offset(1);
    }

    heap_free((*(*This).dynamic_data).props as *mut core::ffi::c_void);

    if !(*(*This).dynamic_data).func_disps.is_null() {
        let mut iter: *mut func_obj_entry_t;

        iter = (*(*This).dynamic_data).func_disps;
        while iter < (*(*This).dynamic_data).func_disps.offset((*(*(*This).data).data).func_disp_cnt as isize) {
            if !(*iter).func_obj.is_null() {
                (*(*iter).func_obj).obj = core::ptr::null_mut::<DispatchEx>();
                IDispatchEx_Release(core::ptr::addr_of_mut!((*(*iter).func_obj).dispex.IDispatchEx_iface));
            }
            VariantClear(core::ptr::addr_of_mut!((*iter).val));
            iter = iter.offset(1);
        }

        heap_free((*(*This).dynamic_data).func_disps as *mut core::ffi::c_void);
    }

    heap_free((*This).dynamic_data as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn init_dispex(dispex: *mut DispatchEx, outer: *mut IUnknown, data: *mut dispex_static_data_t) {
    (*dispex).IDispatchEx_iface.lpVtbl = &raw mut DispatchExVtbl;
    (*dispex).outer = outer;
    (*dispex).data = data;
    (*dispex).dynamic_data = core::ptr::null_mut();
}

// COM vtable tables — generated from dispex.c by vtbl_gen.py
/// dispex.c:678 `static const IUnknownVtbl FunctionUnkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static FunctionUnkVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(Function_QueryInterface),
    AddRef: Some(Function_AddRef),
    Release: Some(Function_Release),
};

/// dispex.c:1638 `static const IDispatchExVtbl DispatchExVtbl`  (slot order: rust:types_amd64.rs)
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
