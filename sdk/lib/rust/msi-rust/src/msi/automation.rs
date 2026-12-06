// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_735FCF7BF2FC: [u16; 12] = [
    0x0025u16, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_8578B883E9D2: [u16; 13] = [
    0x0028u16, 0x0052, 0x0045, 0x0047, 0x005F, 0x0042, 0x0049, 0x004E, 0x0041, 0x0052,
    0x0059, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_8AC7D479BEBF: [u16; 14] = [
    0x004Du16, 0x0073, 0x0069, 0x0020, 0x0041, 0x0050, 0x0049, 0x0020, 0x0045, 0x0072,
    0x0072, 0x006F, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_C3A68D55E973: [u16; 14] = [
    0x006Du16, 0x0073, 0x0069, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0072, 0x002E,
    0x0074, 0x006C, 0x0062, 0x0000,
];
pub static RUSTCONV_WSTR_C723D1060B6C: [u16; 9] = [0x0028u16, 0x0052, 0x0045, 0x0047, 0x005F, 0x003F, 0x003F, 0x0029, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut tid_ids: [tid_id; 7] = unsafe {
    [
        tid_id {
            riid: &raw const DIID_Database,
            fn_invoke:                 database_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
        tid_id {
            riid: &raw const DIID_Installer,
            fn_invoke:                 installer_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
        tid_id {
            riid: &raw const DIID_Record,
            fn_invoke:                 record_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
        tid_id {
            riid: &raw const DIID_Session,
            fn_invoke:                 session_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
        tid_id {
            riid: &raw const DIID_StringList,
            fn_invoke:                 list_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: Some(list_free as unsafe extern "C" fn(*mut automation_object) -> ()),
        },
        tid_id {
            riid: &raw const DIID_SummaryInfo,
            fn_invoke:                 summaryinfo_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
        tid_id {
            riid: &raw const DIID_View,
            fn_invoke:                 view_invoke
                    as unsafe extern "C" fn(
                        *mut automation_object,
                        DISPID,
                        *const IID,
                        LCID,
                        WORD,
                        *mut DISPPARAMS,
                        *mut VARIANT,
                        *mut EXCEPINFO,
                        *mut UINT,
                    ) -> HRESULT,
            fn_free: None,
        },
    ]
};

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfos: [*mut ITypeInfo; 7] = [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 7];

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct automation_object {
    pub IDispatch_iface: IDispatch,
    pub IProvideMultipleClassInfo_iface: IProvideMultipleClassInfo,
    pub ref_: LONG,

    /* type id for this class */
    pub tid: tid_t,

    /* The MSI handle of the current object */
    pub msiHandle: MSIHANDLE,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct tid_id {
    pub riid: REFIID,
    /* function that is called from AutomationObject::Invoke, specific to this type of object */
    pub fn_invoke: unsafe extern "C" fn(
        *mut automation_object,
        DISPID,
        REFIID,
        LCID,
        WORD,
        *mut DISPPARAMS,
        *mut VARIANT,
        *mut EXCEPINFO,
        *mut UINT,
    ) -> HRESULT,
    /* function that is called from AutomationObject::Release when the object is being freed
       to free any private data structures (or NULL) */
    pub fn_free: Option<unsafe extern "C" fn(*mut automation_object)>,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct list_object {
    pub autoobj: automation_object,
    pub count: i32,
    pub data: *mut VARIANT,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct list_enumerator {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,

    /* Current position and pointer to struct automation_object that stores actual data */
    pub pos: ULONG,
    pub list: *mut list_object,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct session_object {
    pub autoobj: automation_object,
    pub installer: *mut IDispatch,
}

pub const REG_INDEX_CLASSES_ROOT: i32 = 0;
pub const REG_INDEX_DYN_DATA: i32 = 6;
pub const MAX_FUNC_PARAMS: i32 = 20;

/* tid_ids: defined exactly by c2rust's file-scope data -- do not emit it */

/* Omitted (declarations only, no definitions emitted here):
 *   database_invoke, installer_invoke, record_invoke, session_invoke,
 *   list_invoke, list_free, summaryinfo_invoke, view_invoke,
 *   create_database, create_list_enumerator, create_summaryinfo, create_view
 * Omitted (COM vtable tables, generated by vtbl_gen.py):
 *   AutomationObjectVtbl, ProvideMultipleClassInfoVtbl, ListEnumerator_Vtbl
 * Omitted (macro, not a declaration): COBJMACROS, WINE_DEFAULT_DEBUG_CHANNEL(msi)
 */

unsafe extern "C" fn get_riid_from_tid(tid: tid_t) -> *const IID {
    return tid_ids[tid as usize].riid;
}
#[no_mangle]
pub unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT = 0;
    if typelib.is_null() {
        let mut lib: *mut ITypeLib = core::ptr::null_mut::<ITypeLib>();
        hr = LoadRegTypeLib(
            &raw const LIBID_WindowsInstaller,
            1,
            0,
            LOCALE_NEUTRAL,
            &raw mut lib,
        );
        if hr < 0 {
            hr = LoadTypeLib(RUSTCONV_WSTR_C3A68D55E973.as_ptr(), &raw mut lib);
            if hr < 0 {
                ERR!("Could not load msiserver.tlb\n");
                return hr;
            }
        }

        if !InterlockedCompareExchangePointer(
            &raw mut typelib as *mut *mut core::ffi::c_void,
            lib as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(lib);
        }
    }

    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
        hr = ITypeLib_GetTypeInfoOfGuid(
            typelib,
            get_riid_from_tid(tid) as *const GUID,
            &raw mut ti,
        );
        if hr < 0 {
            ERR!(
                "Could not load ITypeInfo for %s\n",
                debugstr_guid(get_riid_from_tid(tid) as *const GUID)
            );
            return hr;
        }

        if !InterlockedCompareExchangePointer(
            (&raw mut typeinfos as *mut *mut ITypeInfo).offset(tid as isize)
                as *mut *mut core::ffi::c_void,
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
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(typeinfos) as usize {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if !typelib.is_null() {
        ITypeLib_Release(typelib);
    }
}

unsafe extern "C" fn impl_from_IProvideMultipleClassInfo(
    iface: *mut IProvideMultipleClassInfo,
) -> *mut automation_object {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(automation_object, IProvideMultipleClassInfo_iface),
    ) as *mut automation_object;
}

unsafe extern "C" fn impl_from_IDispatch(iface: *mut IDispatch) -> *mut automation_object {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(automation_object, IDispatch_iface) as ULONG_PTR,
    ) as *mut automation_object;
}

unsafe extern "system" fn AutomationObject_QueryInterface(iface: *mut IDispatch, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut automation_object = impl_from_IDispatch(iface);

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, get_riid_from_tid((*This).tid))
    {
        *ppvObject = &raw mut (*This).IDispatch_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IProvideClassInfo)
        || IsEqualGUID!(riid, &raw const IID_IProvideClassInfo2)
        || IsEqualGUID!(riid, &raw const IID_IProvideMultipleClassInfo)
    {
        *ppvObject = &raw mut (*This).IProvideMultipleClassInfo_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IDispatch_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn AutomationObject_AddRef(iface: *mut IDispatch) -> ULONG {
    let This: *mut automation_object = impl_from_IDispatch(iface);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn AutomationObject_Release(iface: *mut IDispatch) -> ULONG {
    let This: *mut automation_object = impl_from_IDispatch(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if let Some(fn_free) = tid_ids[(*This).tid as usize].fn_free {
            fn_free(This);
        }
        MsiCloseHandle((*This).msiHandle);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn AutomationObject_GetTypeInfoCount(
    iface: *mut IDispatch,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut automation_object = impl_from_IDispatch(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn AutomationObject_GetTypeInfo(
    iface: *mut IDispatch,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut automation_object = impl_from_IDispatch(iface);
    let mut hr: HRESULT = 0;

    hr = get_typeinfo((*This).tid, ppTInfo);
    if hr < 0 as HRESULT {
        return hr;
    }

    ITypeInfo_AddRef(*ppTInfo);
    return hr;
}

unsafe extern "system" fn AutomationObject_GetIDsOfNames(
    iface: *mut IDispatch,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut automation_object = impl_from_IDispatch(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if IsEqualGUID!(riid, &raw const IID_NULL) == false {
        return E_INVALIDARG;
    }

    hr = get_typeinfo((*This).tid, &raw mut ti);
    if hr < 0 {
        return hr;
    }

    hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId);
    if hr == DISP_E_UNKNOWNNAME {
        let mut idx: UINT;
        idx = 0 as UINT;
        while idx < cNames {
            if *rgDispId.add(idx as usize) == DISPID_UNKNOWN {
                FIXME!(
                    b"Unknown member %s, clsid %s\n\0" as *const u8 as *const core::ffi::c_char,
                    debugstr_w(*rgszNames.add(idx as usize)),
                    debugstr_guid(get_riid_from_tid((*This).tid))
                );
            }
            idx += 1;
        }
    }
    return hr;
}

unsafe extern "system" fn AutomationObject_Invoke(
    iface: *mut IDispatch,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut automation_object = impl_from_IDispatch(iface);
    let mut hr: HRESULT = 0;
    let mut uArgErr: ::core::ffi::c_uint = 0;
    let mut varResultDummy: VARIANT = core::mem::zeroed();
    let mut bstrName: BSTR = ::core::ptr::null_mut();
    let mut ti: *mut ITypeInfo = ::core::ptr::null_mut();

    TRACE!(
        "(%p/%p)->(%ld, %s, %ld, %d, %p, %p, %p, %p)\n",
        iface,
        This,
        dispIdMember,
        debugstr_guid(riid),
        lcid,
        wFlags as ::core::ffi::c_int,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr
    );

    if ((IsEqualIID!(riid, &raw const IID_NULL)) == 0) {
        ERR!("riid was %s instead of IID_NULL\n", debugstr_guid(riid));
        return DISP_E_UNKNOWNNAME;
    }

    if (wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32)) != 0 && pVarResult.is_null() {
        ERR!("NULL pVarResult not allowed when DISPATCH_PROPERTYGET specified\n");
        return DISP_E_PARAMNOTOPTIONAL;
    }

    /* This simplifies our individual object invocation functions */
    if puArgErr.is_null() {
        puArgErr = &raw mut uArgErr as *mut UINT;
    }
    if pVarResult.is_null() {
        pVarResult = &raw mut varResultDummy;
    }

    hr = get_typeinfo((*This).tid, &raw mut ti);
    if hr < 0 {
        return hr;
    }

    /* Assume return type is void unless determined otherwise */
    VariantInit(pVarResult);

    /* If we are tracing, we want to see the name of the member we are invoking */
    if TRACE_ON!(__wine_dbch_msi) != 0 {
        ITypeInfo_GetDocumentation(
            ti,
            dispIdMember as MEMBERID,
            &raw mut bstrName,
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
        TRACE!(
            "method %ld, %s\n",
            dispIdMember,
            debugstr_w(bstrName as *const WCHAR)
        );
    }

    hr = (tid_ids[(*This).tid as usize].fn_invoke)(
        This,
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );

    if hr == DISP_E_MEMBERNOTFOUND {
        if bstrName.is_null() {
            ITypeInfo_GetDocumentation(
                ti,
                dispIdMember as MEMBERID,
                &raw mut bstrName,
                ::core::ptr::null_mut(),
                ::core::ptr::null_mut(),
                ::core::ptr::null_mut(),
            );
        }
        FIXME!(
            "method %ld, %s wflags %d not implemented, clsid %s\n",
            dispIdMember,
            debugstr_w(bstrName as *const WCHAR),
            wFlags as ::core::ffi::c_int,
            debugstr_guid(get_riid_from_tid((*This).tid) as *const _GUID)
        );
    } else if !pExcepInfo.is_null()
        && (hr == DISP_E_PARAMNOTFOUND || hr == DISP_E_EXCEPTION)
    {
        let mut szExceptionDescription: [WCHAR; (MAX_PATH) as _] =
            [0; (MAX_PATH) as _];
        let mut bstrParamNames: [BSTR; (MAX_FUNC_PARAMS as _)] =
            [::core::ptr::null_mut(); (MAX_FUNC_PARAMS as _)];
        let mut namesNo: ::core::ffi::c_uint = 0;
        let mut i: ::core::ffi::c_uint = 0;
        let mut bFirst: BOOL = (TRUE) as BOOL;

        if ITypeInfo_GetNames(
            ti,
            dispIdMember as MEMBERID,
            bstrParamNames.as_mut_ptr(),
            MAX_FUNC_PARAMS as UINT,
            &raw mut namesNo,
        ) < 0 as HRESULT
        {
            TRACE!(
                "failed to retrieve names for dispIdMember %ld\n",
                dispIdMember
            );
        } else {
            memset(
                &raw mut szExceptionDescription as *mut WCHAR as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>(),
            );
            i = 0 as ::core::ffi::c_uint;
            while i < namesNo {
                if bFirst != 0 {
                    bFirst = FALSE as BOOL;
                } else {
                    lstrcpyW(
                        (&raw mut szExceptionDescription as *mut WCHAR).offset(
                            lstrlenW(
                                &raw mut szExceptionDescription as *mut WCHAR as LPCWSTR,
                            ) as isize,
                        ) as LPWSTR,
                        RUSTCONV_WSTR_32434DC5B0F7.as_ptr(),
                    );
                }
                lstrcpyW(
                    (&raw mut szExceptionDescription as *mut WCHAR).offset(
                        lstrlenW(
                            &raw mut szExceptionDescription as *mut WCHAR as LPCWSTR,
                        ) as isize,
                    ) as LPWSTR,
                    bstrParamNames[i as usize] as LPCWSTR,
                );
                SysFreeString(bstrParamNames[i as usize]);
                i = i.wrapping_add(1);
            }

            memset(
                pExcepInfo as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<EXCEPINFO>(),
            );
            (*pExcepInfo).wCode = 1000 as WORD;
            (*pExcepInfo).bstrSource = SysAllocString(RUSTCONV_WSTR_8AC7D479BEBF.as_ptr());
            (*pExcepInfo).bstrDescription =
                SysAllocString(&raw mut szExceptionDescription as *mut WCHAR);
            hr = DISP_E_EXCEPTION as HRESULT;
        }
    }

    /* Make sure we free the return variant if it is our dummy variant */
    if pVarResult == &raw mut varResultDummy {
        VariantClear(pVarResult);
    }

    /* Free function name if we retrieved it */
    SysFreeString(bstrName);

    TRACE!(
        "returning %#lx, %s\n",
        hr,
        if hr >= 0 {
            b"ok\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"not ok\0".as_ptr() as *const ::core::ffi::c_char
        }
    );

    return hr;
}

unsafe extern "system" fn ProvideMultipleClassInfo_QueryInterface(iface: *mut IProvideMultipleClassInfo, riid: *const IID, ppvoid: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);
    return IDispatch_QueryInterface(core::ptr::addr_of_mut!((*This).IDispatch_iface), riid, ppvoid);
}

unsafe extern "system" fn ProvideMultipleClassInfo_AddRef(iface: *mut IProvideMultipleClassInfo) -> ULONG {
    let mut This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);
    return IDispatch_AddRef(core::ptr::addr_of_mut!((*This).IDispatch_iface));
}

unsafe extern "system" fn ProvideMultipleClassInfo_Release(iface: *mut IProvideMultipleClassInfo) -> ULONG {
    let mut This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);
    return IDispatch_Release(core::ptr::addr_of_mut!((*This).IDispatch_iface));
}

unsafe extern "system" fn ProvideMultipleClassInfo_GetClassInfo(iface: *mut IProvideMultipleClassInfo, ppTI: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);
    let mut hr: HRESULT;

    hr = get_typeinfo((*This).tid, ppTI);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTI);
    }

    return hr;
}

unsafe extern "system" fn ProvideMultipleClassInfo_GetGUID(iface: *mut IProvideMultipleClassInfo, dwGuidKind: DWORD, pGUID: *mut GUID) -> HRESULT {
    let This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);
    WINE_TRACE!("(%p/%p)->(%lu, %s)\n", iface, This, dwGuidKind, debugstr_guid(pGUID));
    if dwGuidKind != GUIDKIND_DEFAULT_SOURCE_DISP_IID as DWORD {
        return E_INVALIDARG;
    } else {
        *pGUID = *get_riid_from_tid((*This).tid) as GUID;
        return S_OK;
    }
}

unsafe extern "system" fn ProvideMultipleClassInfo_GetMultiTypeInfoCount(iface: *mut IProvideMultipleClassInfo, pcti: *mut ULONG) -> HRESULT {
    let mut This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);

    *pcti = 1;
    return S_OK;
}

unsafe extern "system" fn ProvideMultipleClassInfo_GetInfoOfIndex(
    iface: *mut IProvideMultipleClassInfo,
    iti: ULONG,
    dwFlags: DWORD,
    ti: *mut *mut ITypeInfo,
    pdwTIFlags: *mut DWORD,
    pcdispidReserved: *mut ULONG,
    piidPrimary: *mut IID,
    piidSource: *mut IID,
) -> HRESULT {
    let mut This: *mut automation_object = impl_from_IProvideMultipleClassInfo(iface);

    if iti != 0 {
        return E_INVALIDARG;
    }

    if dwFlags & MULTICLASSINFO_GETTYPEINFO != 0 {
        let mut hr: HRESULT = get_typeinfo((*This).tid, ti);
        if hr < 0 {
            return hr;
        }

        ITypeInfo_AddRef(*ti);
    }

    if dwFlags & MULTICLASSINFO_GETNUMRESERVEDDISPIDS != 0 {
        *pdwTIFlags = 0;
        *pcdispidReserved = 0;
    }

    if dwFlags & MULTICLASSINFO_GETIIDPRIMARY != 0 {
        *piidPrimary = *get_riid_from_tid((*This).tid);
    }

    if dwFlags & MULTICLASSINFO_GETIIDSOURCE != 0 {
        *piidSource = *get_riid_from_tid((*This).tid);
    }

    return S_OK;
}

unsafe extern "C" fn init_automation_object(This: *mut automation_object, msiHandle: MSIHANDLE, tid: tid_t) {
    WINE_TRACE!("%p, %lu, %s\n", This, msiHandle, debugstr_guid(get_riid_from_tid(tid) as *const _GUID));
    (*This).IDispatch_iface.lpVtbl = core::ptr::addr_of!(AutomationObjectVtbl) as *const IDispatchVtbl;
    (*This).IProvideMultipleClassInfo_iface.lpVtbl = core::ptr::addr_of!(ProvideMultipleClassInfoVtbl);
    (*This).ref_ = 1;
    (*This).msiHandle = msiHandle;
    (*This).tid = tid;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut list_enumerator {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(list_enumerator, IEnumVARIANT_iface))) as *mut list_enumerator;
}

unsafe extern "system" fn ListEnumerator_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);

    TRACE!(
        "(%p/%p)->(%s,%p)\n",
        iface,
        This,
        debugstr_guid(riid as *const GUID),
        ppvObject
    );

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT))
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else {
        TRACE!(
            "() : asking for unsupported interface %s\n",
            debugstr_guid(riid as *const GUID)
        );
        return E_NOINTERFACE;
    }

    IEnumVARIANT_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn ListEnumerator_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);

    TRACE!("(%p/%p)\n", iface, This);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
}

unsafe extern "system" fn ListEnumerator_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p/%p)\n", iface, This);
    if ref_0 == 0 {
        if !(*This).list.is_null() {
            IDispatch_Release(core::ptr::addr_of_mut!((*(*This).list).autoobj.IDispatch_iface));
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ListEnumerator_Next(iface: *mut IEnumVARIANT, celt: ULONG, rgVar: *mut VARIANT, fetched: *mut ULONG) -> HRESULT {
    let mut This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);
    let mut i: ULONG = 0;
    let mut local: ULONG = 0;

    TRACE!("%p, %lu, %p, %p\n", iface, celt, rgVar, fetched);

    if !fetched.is_null() {
        *fetched = 0;
    }

    if rgVar.is_null() {
        return S_FALSE;
    }

    local = 0;
    while local < celt {
        VariantInit(rgVar.offset(local as isize) as *mut VARIANT);
        local = local.wrapping_add(1);
    }

    i = (*This).pos;
    local = 0;
    while i < (*(*This).list).count as ULONG && local < celt {
        VariantCopy(
            rgVar.offset(local as isize) as *mut VARIANTARG,
            (*(*This).list).data.offset(i as isize) as *mut VARIANT,
        );
        i = i.wrapping_add(1);
        local = local.wrapping_add(1);
    }

    if !fetched.is_null() {
        *fetched = local;
    }
    (*This).pos = i;

    return if local < celt { S_FALSE } else { S_OK };
}

unsafe extern "system" fn ListEnumerator_Skip(mut iface: *mut IEnumVARIANT, mut celt: ULONG) -> HRESULT {
    let mut This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);

    (*This).pos = (*This).pos.wrapping_add(celt);
    if (*This).pos >= (*(*This).list).count as ULONG {
        (*This).pos = (*(*This).list).count as ULONG;
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn ListEnumerator_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);

    (*This).pos = 0;
    return S_OK;
}

unsafe extern "system" fn ListEnumerator_Clone(
    iface: *mut IEnumVARIANT,
    ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let This: *mut list_enumerator = impl_from_IEnumVARIANT(iface);
    let mut hr: HRESULT;

    if ppEnum.is_null() {
        return S_FALSE;
    }

    *ppEnum = core::ptr::null_mut::<IEnumVARIANT>();
    hr = create_list_enumerator((*This).list, ppEnum as *mut LPVOID);
    if hr < 0 {
        if !(*ppEnum).is_null() {
            IEnumVARIANT_Release(*ppEnum);
        }
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn create_list_enumerator(
    mut list: *mut list_object,
    mut ppObj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut list_enumerator = ::core::ptr::null_mut::<list_enumerator>();
    WINE_TRACE!("(%p, %p)\n", list, ppObj);
    object = malloc(::core::mem::size_of::<list_enumerator>() as size_t)
        as *mut list_enumerator;

    /* Set all the VTable references */
    (*object).IEnumVARIANT_iface.lpVtbl = &raw const ListEnumerator_Vtbl as *const IEnumVARIANTVtbl;
    (*object).ref_ = 1;

    /* Store data that was passed */
    (*object).pos = 0;
    (*object).list = list;
    if !list.is_null() {
        IDispatch_AddRef(core::ptr::addr_of_mut!((*list).autoobj.IDispatch_iface));
    }

    *ppObj = object as *mut ::core::ffi::c_void;
    return S_OK;
}

unsafe extern "C" fn DispGetParam_CopyOnly(
    pdispparams: *mut DISPPARAMS,
    position: *mut UINT,
    pvarResult: *mut VARIANT,
) -> HRESULT {
    let mut pos: UINT;
    if *position < (*pdispparams).cArgs {
        /* positional arg? */
        pos = (*pdispparams).cArgs - *position - 1;
    } else {
        /* FIXME: is this how to handle named args? */
        pos = 0;
        while pos < (*pdispparams).cNamedArgs {
            if *(*pdispparams).rgdispidNamedArgs.add(pos as usize) as ::core::ffi::c_ulong
                == *position as ::core::ffi::c_ulong
            {
                break;
            }
            pos += 1;
        }

        if pos == (*pdispparams).cNamedArgs {
            return DISP_E_PARAMNOTFOUND;
        }
    }
    *position = pos;
    return VariantCopyInd(
        pvarResult,
        (*pdispparams).rgvarg.add(pos as usize) as *mut VARIANTARG,
    );
}

unsafe extern "C" fn summaryinfo_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();
    let mut ft: FILETIME = core::mem::zeroed();
    let mut ftlocal: FILETIME = core::mem::zeroed();
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    VariantInit(core::ptr::addr_of_mut!(varg0));
    VariantInit(core::ptr::addr_of_mut!(varg1));

    match dispIdMember {
        DISPID_SUMMARYINFO_PROPERTY => {
            if (wFlags as UINT & DISPATCH_PROPERTYGET as UINT) != 0 {
                let mut type_0: UINT = 0;
                let mut value: INT = 0;
                let mut size: DWORD = 0 as DWORD;
                let mut date: DATE = 0.;
                let mut str: LPWSTR = core::ptr::null_mut::<WCHAR>();

                static mut szEmpty: [WCHAR; 1] = [0x0000u16];

                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < 0 as HRESULT {
                    return hr;
                }
                ret = MsiSummaryInfoGetPropertyW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.lVal as UINT,
                    core::ptr::addr_of_mut!(type_0),
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of_mut!(ft),
                    core::ptr::addr_of_mut!(szEmpty) as LPWSTR,
                    core::ptr::addr_of_mut!(size),
                );
                if ret != ERROR_SUCCESS as UINT && ret != ERROR_MORE_DATA as UINT {
                    ERR!("MsiSummaryInfoGetProperty returned %d\n", ret);
                    return DISP_E_EXCEPTION as HRESULT;
                }

                match type_0 {
                    VT_EMPTY => {}
                    VT_I2 | VT_I4 => {
                        (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                        (*pVarResult).n1.n2.n3.lVal = value as LONG;
                    }
                    VT_LPSTR => {
                        str = {
                            size = size.wrapping_add(1);
                            malloc(
                                (size as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                            ) as LPWSTR
                        };
                        if str.is_null() {
                            ERR!("Out of memory\n");
                        } else if {
                            ret = MsiSummaryInfoGetPropertyW(
                                (*This).msiHandle,
                                varg0.n1.n2.n3.lVal as UINT,
                                core::ptr::addr_of_mut!(type_0),
                                core::ptr::null_mut::<::core::ffi::c_int>(),
                                core::ptr::null_mut::<FILETIME>(),
                                str,
                                core::ptr::addr_of_mut!(size),
                            );
                            ret
                        } != ERROR_SUCCESS as UINT
                        {
                            ERR!("MsiSummaryInfoGetProperty returned %d\n", ret);
                        } else {
                            (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
                            (*pVarResult).n1.n2.n3.bstrVal =
                                SysAllocString(str as *const OLECHAR);
                        }
                        free(str as *mut ::core::ffi::c_void);
                    }
                    VT_FILETIME => {
                        FileTimeToLocalFileTime(
                            core::ptr::addr_of_mut!(ft),
                            core::ptr::addr_of_mut!(ftlocal),
                        );
                        FileTimeToSystemTime(
                            core::ptr::addr_of_mut!(ftlocal),
                            core::ptr::addr_of_mut!(st),
                        );
                        SystemTimeToVariantTime(
                            core::ptr::addr_of_mut!(st),
                            core::ptr::addr_of_mut!(date),
                        );

                        (*pVarResult).n1.n2.vt = VT_DATE as VARTYPE;
                        (*pVarResult).n1.n2.n3.date = date;
                    }
                    _ => {
                        ERR!("Unhandled variant type %d\n", type_0);
                    }
                }
            } else if (wFlags as UINT & DISPATCH_PROPERTYPUT as UINT) != 0 {
                let mut posValue: UINT = DISPID_PROPERTYPUT as UINT;

                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < 0 as HRESULT {
                    return hr;
                }
                hr = DispGetParam_CopyOnly(
                    pDispParams,
                    core::ptr::addr_of_mut!(posValue),
                    core::ptr::addr_of_mut!(varg1),
                );
                if hr < 0 as HRESULT {
                    *puArgErr = posValue;
                    return hr;
                }

                match (varg1.n1.n2.vt as ::core::ffi::c_int) as u32 {
                    VT_I2 | VT_I4 => {
                        ret = MsiSummaryInfoSetPropertyW(
                            (*This).msiHandle,
                            varg0.n1.n2.n3.lVal as UINT,
                            varg1.n1.n2.vt as UINT,
                            varg1.n1.n2.n3.lVal as INT,
                            core::ptr::null_mut::<FILETIME>(),
                            core::ptr::null::<WCHAR>(),
                        );
                    }
                    VT_DATE => {
                        VariantTimeToSystemTime(
                            varg1.n1.n2.n3.date as DOUBLE,
                            core::ptr::addr_of_mut!(st),
                        );
                        SystemTimeToFileTime(
                            core::ptr::addr_of_mut!(st),
                            core::ptr::addr_of_mut!(ftlocal),
                        );
                        LocalFileTimeToFileTime(
                            core::ptr::addr_of_mut!(ftlocal),
                            core::ptr::addr_of_mut!(ft),
                        );
                        ret = MsiSummaryInfoSetPropertyW(
                            (*This).msiHandle,
                            varg0.n1.n2.n3.lVal as UINT,
                            VT_FILETIME as UINT,
                            0 as INT,
                            core::ptr::addr_of_mut!(ft),
                            core::ptr::null::<WCHAR>(),
                        );
                    }
                    VT_BSTR => {
                        ret = MsiSummaryInfoSetPropertyW(
                            (*This).msiHandle,
                            varg0.n1.n2.n3.lVal as UINT,
                            VT_LPSTR as UINT,
                            0 as INT,
                            core::ptr::null_mut::<FILETIME>(),
                            varg1.n1.n2.n3.bstrVal as LPCWSTR,
                        );
                    }
                    _ => {
                        FIXME!("Unhandled variant type %d\n", varg1.n1.n2.vt as ::core::ffi::c_int);
                        VariantClear(core::ptr::addr_of_mut!(varg1));
                        return DISP_E_EXCEPTION as HRESULT;
                    }
                }

                if ret != ERROR_SUCCESS as UINT {
                    ERR!("MsiSummaryInfoSetPropertyW returned %d\n", ret);
                    return DISP_E_EXCEPTION as HRESULT;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND as HRESULT;
            }
        }

        DISPID_SUMMARYINFO_PROPERTYCOUNT => {
            if (wFlags as UINT & DISPATCH_PROPERTYGET as UINT) != 0 {
                let mut count: UINT = 0;
                ret = MsiSummaryInfoGetPropertyCount((*This).msiHandle, core::ptr::addr_of_mut!(count));
                if ret != ERROR_SUCCESS as UINT {
                    ERR!("MsiSummaryInfoGetPropertyCount returned %d\n", ret);
                } else {
                    (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                    (*pVarResult).n1.n2.n3.lVal = count as LONG;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND as HRESULT;
            }
        }

        _ => {
            return DISP_E_MEMBERNOTFOUND as HRESULT;
        }
    }

    VariantClear(core::ptr::addr_of_mut!(varg1));
    VariantClear(core::ptr::addr_of_mut!(varg0));

    return S_OK as HRESULT;
}

unsafe extern "C" fn record_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut szString: *mut WCHAR = core::ptr::null_mut();
    let mut dwLen: DWORD = 0;
    let mut ret: UINT;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT;

    VariantInit(core::ptr::addr_of_mut!(varg0));
    VariantInit(core::ptr::addr_of_mut!(varg1));

    if dispIdMember == DISPID_RECORD_FIELDCOUNT {
        if (wFlags as u32 & DISPATCH_PROPERTYGET) != 0 {
            (*pVarResult).n1.n2.vt = (VT_I4) as u16;
            (*pVarResult).n1.n2.n3.lVal = MsiRecordGetFieldCount((*This).msiHandle) as LONG;
        } else {
            return DISP_E_MEMBERNOTFOUND;
        }
    } else if dispIdMember == DISPID_RECORD_STRINGDATA {
        if (wFlags as u32 & DISPATCH_PROPERTYGET) != 0 {
            hr = DispGetParam(
                pDispParams,
                0,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg0),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            (*pVarResult).n1.n2.vt = (VT_BSTR) as u16;
            (*pVarResult).n1.n2.n3.bstrVal = core::ptr::null_mut();
            ret = MsiRecordGetStringW(
                (*This).msiHandle,
                varg0.n1.n2.n3.lVal as UINT,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(dwLen),
            );
            if ret == ERROR_SUCCESS {
                dwLen = dwLen.wrapping_add(1);
                szString = malloc(
                    (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                ) as *mut WCHAR;
                if szString.is_null() {
                    ERR!("Out of memory\n");
                } else {
                    ret = MsiRecordGetStringW(
                        (*This).msiHandle,
                        varg0.n1.n2.n3.lVal as UINT,
                        szString as LPWSTR,
                        core::ptr::addr_of_mut!(dwLen),
                    );
                    if ret == ERROR_SUCCESS {
                        (*pVarResult).n1.n2.n3.bstrVal = SysAllocString(szString);
                    }
                }
                free(szString as *mut core::ffi::c_void);
            }
            if ret != ERROR_SUCCESS {
                ERR!("MsiRecordGetString returned %d\n", ret);
            }
        } else if (wFlags as u32 & DISPATCH_PROPERTYPUT) != 0 {
            hr = DispGetParam(
                pDispParams,
                0,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg0),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            hr = DispGetParam(
                pDispParams,
                1,
                (VT_BSTR) as u16,
                core::ptr::addr_of_mut!(varg1),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            ret = MsiRecordSetStringW(
                (*This).msiHandle,
                varg0.n1.n2.n3.lVal as UINT,
                varg1.n1.n2.n3.bstrVal as LPCWSTR,
            );
            if ret != ERROR_SUCCESS {
                VariantClear(core::ptr::addr_of_mut!(varg1));
                ERR!("MsiRecordSetString returned %d\n", ret);
                return DISP_E_EXCEPTION;
            }
        } else {
            return DISP_E_MEMBERNOTFOUND;
        }
    } else if dispIdMember == DISPID_RECORD_INTEGERDATA {
        if (wFlags as u32 & DISPATCH_PROPERTYGET) != 0 {
            hr = DispGetParam(
                pDispParams,
                0,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg0),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            (*pVarResult).n1.n2.vt = (VT_I4) as u16;
            (*pVarResult).n1.n2.n3.lVal =
                MsiRecordGetInteger((*This).msiHandle, varg0.n1.n2.n3.lVal as UINT) as LONG;
        } else if (wFlags as u32 & DISPATCH_PROPERTYPUT) != 0 {
            hr = DispGetParam(
                pDispParams,
                0,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg0),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            hr = DispGetParam(
                pDispParams,
                1,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg1),
                puArgErr,
            );
            if hr < 0 {
                return hr;
            }
            ret = MsiRecordSetInteger(
                (*This).msiHandle,
                varg0.n1.n2.n3.lVal as UINT,
                varg1.n1.n2.n3.lVal as i32,
            );
            if ret != ERROR_SUCCESS {
                ERR!("MsiRecordSetInteger returned %d\n", ret);
                return DISP_E_EXCEPTION;
            }
        } else {
            return DISP_E_MEMBERNOTFOUND;
        }
    } else {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantClear(core::ptr::addr_of_mut!(varg1));
    VariantClear(core::ptr::addr_of_mut!(varg0));

    return S_OK;
}

unsafe extern "C" fn create_record(msiHandle: MSIHANDLE, disp: *mut *mut IDispatch) -> HRESULT {
    let mut record: *mut automation_object;

    record = malloc(core::mem::size_of::<automation_object>() as size_t) as *mut automation_object;
    if record.is_null() { return E_OUTOFMEMORY; }

    init_automation_object(record, msiHandle, Record_tid);

    *disp = core::ptr::addr_of_mut!((*record).IDispatch_iface);

    return S_OK;
}

unsafe extern "C" fn list_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut list: *mut list_object = (This as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(list_object, autoobj) as ULONG_PTR)
        as *mut list_object;
    let mut pUnk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;
    match dispIdMember {
        DISPID_LIST__NEWENUM => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0 {
                (*pVarResult).n1.n2.vt = VT_UNKNOWN as ::core::ffi::c_int as VARTYPE;
                hr = create_list_enumerator(list, &raw mut pUnk as *mut *mut ::core::ffi::c_void);
                if hr >= 0 {
                    (*pVarResult).n1.n2.n3.punkVal = pUnk;
                } else {
                    ERR!("failed to create IEnumVARIANT object, hresult %#lx\n", hr);
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        DISPID_LIST_ITEM => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32) != 0 {
                let mut index: VARIANTARG = core::mem::zeroed();

                VariantInit(&raw mut index);
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as ::core::ffi::c_int as VARTYPE,
                    &raw mut index,
                    puArgErr,
                );
                if hr < 0 {
                    return hr;
                }
                if index.n1.n2.n3.lVal < 0 as LONG
                    || index.n1.n2.n3.lVal >= (*list).count as LONG
                {
                    return DISP_E_BADINDEX;
                }
                VariantCopy(
                    pVarResult as *mut VARIANTARG,
                    (*list).data.offset(index.n1.n2.n3.lVal as isize) as *mut VARIANT,
                );
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        DISPID_LIST_COUNT => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32) != 0 {
                (*pVarResult).n1.n2.vt = VT_I4 as ::core::ffi::c_int as VARTYPE;
                (*pVarResult).n1.n2.n3.lVal = (*list).count as LONG;
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        _ => return DISP_E_MEMBERNOTFOUND,
    }
    return S_OK;
}

unsafe extern "C" fn list_free(This: *mut automation_object) {
    let list: *mut list_object = CONTAINING_RECORD!(This, list_object, autoobj);
    let mut i: core::ffi::c_int;
    i = 0 as core::ffi::c_int;
    while i < (*list).count {
        VariantClear((*list).data.offset(i as isize) as *mut VARIANT);
        i += 1;
    }
    free((*list).data as *mut core::ffi::c_void);
}

unsafe extern "C" fn get_products_count(product: *const WCHAR, len: *mut i32) -> HRESULT {
    let mut i: i32 = 0 as i32;

    while 1 != 0 {
        let mut dataW: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
        let mut ret: UINT;

        /* all or related only */
        if !product.is_null() {
            ret = MsiEnumRelatedProductsW(
                product as LPCWSTR,
                0 as DWORD,
                i as DWORD,
                core::ptr::addr_of_mut!(dataW) as LPWSTR,
            );
        } else {
            ret = MsiEnumProductsW(i as DWORD, core::ptr::addr_of_mut!(dataW) as LPWSTR);
        }

        if ret == (ERROR_NO_MORE_ITEMS) as UINT {
            break;
        }

        if ret != (ERROR_SUCCESS) as UINT {
            return DISP_E_EXCEPTION as HRESULT;
        }

        i += 1;
    }

    *len = i;

    return S_OK as HRESULT;
}

unsafe extern "C" fn create_list(product: *const WCHAR, dispatch: *mut *mut IDispatch) -> HRESULT {
    let mut list: *mut list_object = core::ptr::null_mut::<list_object>();
    let mut hr: HRESULT = 0;
    let mut i: core::ffi::c_int = 0;

    list = calloc(1, (core::mem::size_of::<list_object>()) as _) as *mut list_object;
    if list.is_null() {
        return E_OUTOFMEMORY;
    }

    init_automation_object(core::ptr::addr_of_mut!((*list).autoobj), 0, StringList_tid);

    *dispatch = core::ptr::addr_of_mut!((*list).autoobj.IDispatch_iface);

    hr = get_products_count(product, core::ptr::addr_of_mut!((*list).count));
    if hr != S_OK {
        IDispatch_Release(*dispatch);
        return hr;
    }

    (*list).data = malloc(
        ((*list).count as usize).wrapping_mul(core::mem::size_of::<VARIANT>()),
    ) as *mut VARIANT;
    if (*list).data.is_null() {
        IDispatch_Release(*dispatch);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*list).count {
        let mut dataW: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
        let mut ret: UINT = 0;

        /* all or related only */
        if !product.is_null() {
            ret = MsiEnumRelatedProductsW(
                product,
                0,
                i as DWORD,
                core::ptr::addr_of_mut!(dataW) as LPWSTR,
            );
        } else {
            ret = MsiEnumProductsW(i as DWORD, core::ptr::addr_of_mut!(dataW) as LPWSTR);
        }

        if ret == ERROR_NO_MORE_ITEMS as UINT {
            break;
        }

        (*(*list).data.offset(i as isize)).n1.n2.vt = VT_BSTR as core::ffi::c_int as VARTYPE;
        (*(*list).data.offset(i as isize)).n1.n2.n3.bstrVal =
            SysAllocString(core::ptr::addr_of_mut!(dataW) as *mut WCHAR);

        i += 1;
    }

    return S_OK;
}

unsafe extern "C" fn view_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut msiHandle: MSIHANDLE = 0;
    let mut ret: UINT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    VariantInit(&raw mut varg0);
    VariantInit(&raw mut varg1);

    match dispIdMember {
        DISPID_VIEW_EXECUTE => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0 {
                hr = DispGetParam(pDispParams, 0, (VT_DISPATCH) as u16, &raw mut varg0, puArgErr);
                if hr >= 0 && !varg0.n1.n2.n3.pdispVal.is_null() {
                    MsiViewExecute((*This).msiHandle, (*(varg0.n1.n2.n3.pdispVal as *mut automation_object)).msiHandle);
                } else {
                    MsiViewExecute((*This).msiHandle, 0);
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        DISPID_VIEW_FETCH => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0 {
                (*pVarResult).n1.n2.vt = (VT_DISPATCH) as u16;
                ret = MsiViewFetch((*This).msiHandle, &raw mut msiHandle);
                if ret == ERROR_SUCCESS {
                    hr = create_record(msiHandle, &raw mut (*pVarResult).n1.n2.n3.pdispVal);
                    if hr < 0 {
                        ERR!("failed to create Record object, hresult %#lx\n", hr);
                    }
                } else if ret == ERROR_NO_MORE_ITEMS {
                    (*pVarResult).n1.n2.n3.pdispVal = core::ptr::null_mut::<IDispatch>();
                } else {
                    ERR!("MsiViewFetch returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        DISPID_VIEW_MODIFY => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0 {
                hr = DispGetParam(pDispParams, 0, (VT_I4) as u16, &raw mut varg0, puArgErr);
                if hr < 0 {
                    return hr;
                }
                hr = DispGetParam(pDispParams, 1, (VT_DISPATCH) as u16, &raw mut varg1, puArgErr);
                if hr < 0 {
                    return hr;
                }
                if varg1.n1.n2.n3.pdispVal.is_null() {
                    return DISP_E_EXCEPTION;
                }
                ret = MsiViewModify(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.lVal as MSIMODIFY,
                    (*(varg1.n1.n2.n3.pdispVal as *mut automation_object)).msiHandle,
                );
                if ret != ERROR_SUCCESS {
                    VariantClear(&raw mut varg1);
                    ERR!("MsiViewModify returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        DISPID_VIEW_CLOSE => {
            if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0 {
                MsiViewClose((*This).msiHandle);
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }
        _ => {
            return DISP_E_MEMBERNOTFOUND;
        }
    }

    VariantClear(&raw mut varg1);
    VariantClear(&raw mut varg0);

    return S_OK;
}

unsafe extern "C" fn DatabaseImpl_LastErrorRecord(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    if !((wFlags as i32 & (DISPATCH_METHOD as i32)) != 0) {
        return DISP_E_MEMBERNOTFOUND;
    }
    WINE_FIXME!("\n");
    VariantInit(pVarResult);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn database_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut dispatch: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut msiHandle: MSIHANDLE = 0;
    let mut ret: UINT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    VariantInit(&raw mut varg0);
    VariantInit(&raw mut varg1);
    match dispIdMember {
        DISPID_DATABASE_SUMMARYINFORMATION => {
            if (wFlags as i32) & (DISPATCH_PROPERTYGET as i32) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    &raw mut varg0,
                    puArgErr,
                );
                if hr < 0 as HRESULT {
                    varg0.n1.n2.n3.lVal = 0 as LONG;
                }
                (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
                ret = MsiGetSummaryInformationW(
                    (*This).msiHandle,
                    core::ptr::null::<WCHAR>(),
                    varg0.n1.n2.n3.lVal as UINT,
                    &raw mut msiHandle,
                );
                if ret == ERROR_SUCCESS as UINT {
                    hr = create_summaryinfo(msiHandle, &raw mut dispatch);
                    if hr >= 0 as HRESULT {
                        (*pVarResult).n1.n2.n3.pdispVal = dispatch;
                    } else {
                        ERR!("failed to create SummaryInfo object: %#lx\n", hr);
                    }
                } else {
                    ERR!("MsiGetSummaryInformation returned %d\n", ret);
                    return DISP_E_EXCEPTION as HRESULT;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND as HRESULT;
            }
        }
        DISPID_DATABASE_OPENVIEW => {
            if (wFlags as i32) & (DISPATCH_METHOD as i32) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    &raw mut varg0,
                    puArgErr,
                );
                if hr < 0 as HRESULT {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
                ret = MsiDatabaseOpenViewW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    &raw mut msiHandle,
                );
                if ret == ERROR_SUCCESS as UINT {
                    hr = create_view(msiHandle, &raw mut dispatch);
                    if hr >= 0 as HRESULT {
                        (*pVarResult).n1.n2.n3.pdispVal = dispatch;
                    } else {
                        ERR!("failed to create View object, hresult %#lx\n", hr);
                    }
                } else {
                    VariantClear(&raw mut varg0);
                    ERR!("MsiDatabaseOpenView returned %d\n", ret);
                    return DISP_E_EXCEPTION as HRESULT;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND as HRESULT;
            }
        }
        DISPID_INSTALLER_LASTERRORRECORD => {
            return DatabaseImpl_LastErrorRecord(
                wFlags,
                pDispParams,
                pVarResult,
                pExcepInfo,
                puArgErr,
            );
        }
        _ => {
            return DISP_E_MEMBERNOTFOUND as HRESULT;
        }
    }
    VariantClear(&raw mut varg1);
    VariantClear(&raw mut varg0);
    return S_OK as HRESULT;
}

unsafe extern "C" fn session_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let session: *mut session_object = (This as UINT_PTR)
        .wrapping_sub(core::mem::offset_of!(session_object, autoobj) as UINT_PTR)
        as *mut session_object;
    let mut szString: *mut WCHAR = core::ptr::null_mut();
    let mut dwLen: DWORD = 0 as DWORD;
    let mut msiHandle: MSIHANDLE = 0;
    let mut langId: LANGID = 0;
    let mut ret: UINT = 0;
    let mut iInstalled: INSTALLSTATE = -6;
    let mut iAction: INSTALLSTATE = -6;
    let mut varg0: VARIANTARG = core::mem::zeroed::<VARIANTARG>();
    let mut varg1: VARIANTARG = core::mem::zeroed::<VARIANTARG>();
    let mut hr: HRESULT = 0;

    VariantInit(core::ptr::addr_of_mut!(varg0));
    VariantInit(core::ptr::addr_of_mut!(varg1));

    match dispIdMember {
        DISPID_SESSION_INSTALLER => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
                IDispatch_AddRef((*session).installer);
                (*pVarResult).n1.n2.n3.pdispVal = (*session).installer;
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_PROPERTY => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
                (*pVarResult).n1.n2.n3.bstrVal = core::ptr::null_mut();
                ret = MsiGetPropertyW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(dwLen),
                );
                if ret == ERROR_SUCCESS {
                    dwLen = dwLen.wrapping_add(1);
                    szString = malloc(
                        (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    ) as *mut WCHAR;
                    if szString.is_null() {
                        ERR!("Out of memory\n");
                    } else {
                        ret = MsiGetPropertyW(
                            (*This).msiHandle,
                            varg0.n1.n2.n3.bstrVal as LPCWSTR,
                            szString as LPWSTR,
                            core::ptr::addr_of_mut!(dwLen),
                        );
                        if ret == ERROR_SUCCESS {
                            (*pVarResult).n1.n2.n3.bstrVal = SysAllocString(szString);
                        }
                    }
                    free(szString as *mut core::ffi::c_void);
                }
                if ret != ERROR_SUCCESS {
                    ERR!("MsiGetProperty returned %d\n", ret);
                }
            } else if ((wFlags as u32) & (DISPATCH_PROPERTYPUT)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                hr = DispGetParam(
                    pDispParams,
                    1 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg1),
                    puArgErr,
                );
                if hr < (0) {
                    VariantClear(core::ptr::addr_of_mut!(varg0));
                    return hr;
                }
                ret = MsiSetPropertyW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    varg1.n1.n2.n3.bstrVal as LPCWSTR,
                );
                if ret != ERROR_SUCCESS {
                    VariantClear(core::ptr::addr_of_mut!(varg0));
                    VariantClear(core::ptr::addr_of_mut!(varg1));
                    ERR!("MsiSetProperty returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_LANGUAGE => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                langId = MsiGetLanguage((*This).msiHandle);
                (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                (*pVarResult).n1.n2.n3.lVal = langId as LONG;
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_MODE => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_BOOL as VARTYPE;
                (*pVarResult).n1.n2.n3.boolVal = (if MsiGetMode(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.lVal as MSIRUNMODE_T,
                ) != 0
                {
                    VARIANT_TRUE
                } else {
                    VARIANT_FALSE
                }) as VARIANT_BOOL;
            } else if ((wFlags as u32) & (DISPATCH_PROPERTYPUT)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                hr = DispGetParam(
                    pDispParams,
                    1 as UINT,
                    VT_BOOL as VARTYPE,
                    core::ptr::addr_of_mut!(varg1),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                ret = MsiSetMode(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.lVal as MSIRUNMODE_T,
                    varg1.n1.n2.n3.boolVal as BOOL,
                );
                if ret != ERROR_SUCCESS {
                    ERR!("MsiSetMode returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_DATABASE => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
                msiHandle = MsiGetActiveDatabase((*This).msiHandle);
                if msiHandle != 0 {
                    let mut dispatch: *mut IDispatch = core::ptr::null_mut();

                    hr = create_database(msiHandle, core::ptr::addr_of_mut!(dispatch));
                    if hr >= (0) {
                        (*pVarResult).n1.n2.n3.pdispVal = dispatch;
                    } else {
                        ERR!("failed to create Database object, hresult %#lx\n", hr);
                    }
                } else {
                    ERR!("MsiGetActiveDatabase failed\n");
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_DOACTION => {
            if ((wFlags as u32) & (DISPATCH_METHOD)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                ret = MsiDoActionW((*This).msiHandle, varg0.n1.n2.n3.bstrVal as LPCWSTR);
                (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                match ret {
                    ERROR_FUNCTION_NOT_CALLED => {
                        (*pVarResult).n1.n2.n3.lVal = 0 as LONG; // msiDoActionStatusNoAction
                    }
                    ERROR_SUCCESS => {
                        (*pVarResult).n1.n2.n3.lVal = 1 as LONG; // msiDoActionStatusSuccess
                    }
                    ERROR_INSTALL_USEREXIT => {
                        (*pVarResult).n1.n2.n3.lVal = 2 as LONG; // msiDoActionStatusUserExit
                    }
                    ERROR_INSTALL_FAILURE => {
                        (*pVarResult).n1.n2.n3.lVal = 3 as LONG; // msiDoActionStatusFailure
                    }
                    ERROR_INSTALL_SUSPEND => {
                        (*pVarResult).n1.n2.n3.lVal = 4 as LONG; // msiDoActionStatusSuspend
                    }
                    ERROR_MORE_DATA => {
                        (*pVarResult).n1.n2.n3.lVal = 5 as LONG; // msiDoActionStatusFinished
                    }
                    ERROR_INVALID_HANDLE_STATE => {
                        (*pVarResult).n1.n2.n3.lVal = 6 as LONG; // msiDoActionStatusWrongState
                    }
                    ERROR_INVALID_DATA => {
                        (*pVarResult).n1.n2.n3.lVal = 7 as LONG; // msiDoActionStatusBadActionData
                    }
                    _ => {
                        VariantClear(core::ptr::addr_of_mut!(varg0));
                        return DISP_E_EXCEPTION;
                    }
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_EVALUATECONDITION => {
            if ((wFlags as u32) & (DISPATCH_METHOD)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                (*pVarResult).n1.n2.n3.lVal =
                    MsiEvaluateConditionW((*This).msiHandle, varg0.n1.n2.n3.bstrVal as LPCWSTR) as LONG;
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_MESSAGE => {
            if ((wFlags as u32) & (DISPATCH_METHOD)) == 0 {
                return DISP_E_MEMBERNOTFOUND;
            }

            hr = DispGetParam(
                pDispParams,
                0 as UINT,
                VT_I4 as VARTYPE,
                core::ptr::addr_of_mut!(varg0),
                puArgErr,
            );
            if hr < (0) {
                return hr;
            }
            hr = DispGetParam(
                pDispParams,
                1 as UINT,
                VT_DISPATCH as VARTYPE,
                core::ptr::addr_of_mut!(varg1),
                puArgErr,
            );
            if hr < (0) {
                return hr;
            }

            (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
            (*pVarResult).n1.n2.n3.lVal = MsiProcessMessage(
                (*This).msiHandle,
                varg0.n1.n2.n3.lVal as INSTALLMESSAGE,
                (*(varg1.n1.n2.n3.pdispVal as *mut automation_object)).msiHandle,
            ) as LONG;
        }

        DISPID_SESSION_SETINSTALLLEVEL => {
            if ((wFlags as u32) & (DISPATCH_METHOD)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                ret = MsiSetInstallLevel((*This).msiHandle, varg0.n1.n2.n3.lVal as i32);
                if ret != ERROR_SUCCESS {
                    ERR!("MsiSetInstallLevel returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_FEATURECURRENTSTATE => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                ret = MsiGetFeatureStateW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    core::ptr::addr_of_mut!(iInstalled),
                    core::ptr::addr_of_mut!(iAction),
                );
                if ret == ERROR_SUCCESS {
                    (*pVarResult).n1.n2.n3.lVal = iInstalled as LONG;
                } else {
                    ERR!("MsiGetFeatureState returned %d\n", ret);
                    (*pVarResult).n1.n2.n3.lVal = -1 as LONG; // msiInstallStateUnknown
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        DISPID_SESSION_FEATUREREQUESTSTATE => {
            if ((wFlags as u32) & (DISPATCH_PROPERTYGET)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
                ret = MsiGetFeatureStateW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    core::ptr::addr_of_mut!(iInstalled),
                    core::ptr::addr_of_mut!(iAction),
                );
                if ret == ERROR_SUCCESS {
                    (*pVarResult).n1.n2.n3.lVal = iAction as LONG;
                } else {
                    ERR!("MsiGetFeatureState returned %d\n", ret);
                    (*pVarResult).n1.n2.n3.lVal = -1 as LONG; // msiInstallStateUnknown
                }
            } else if ((wFlags as u32) & (DISPATCH_PROPERTYPUT)) != 0 {
                hr = DispGetParam(
                    pDispParams,
                    0 as UINT,
                    VT_BSTR as VARTYPE,
                    core::ptr::addr_of_mut!(varg0),
                    puArgErr,
                );
                if hr < (0) {
                    return hr;
                }
                hr = DispGetParam(
                    pDispParams,
                    1 as UINT,
                    VT_I4 as VARTYPE,
                    core::ptr::addr_of_mut!(varg1),
                    puArgErr,
                );
                if hr < (0) {
                    VariantClear(core::ptr::addr_of_mut!(varg0));
                    return hr;
                }
                ret = MsiSetFeatureStateW(
                    (*This).msiHandle,
                    varg0.n1.n2.n3.bstrVal as LPCWSTR,
                    varg1.n1.n2.n3.lVal as INSTALLSTATE,
                );
                if ret != ERROR_SUCCESS {
                    VariantClear(core::ptr::addr_of_mut!(varg0));
                    ERR!("MsiSetFeatureState returned %d\n", ret);
                    return DISP_E_EXCEPTION;
                }
            } else {
                return DISP_E_MEMBERNOTFOUND;
            }
        }

        _ => {
            return DISP_E_MEMBERNOTFOUND;
        }
    }

    VariantClear(core::ptr::addr_of_mut!(varg1));
    VariantClear(core::ptr::addr_of_mut!(varg0));

    return S_OK;
}

unsafe extern "C" fn variant_from_registry_value(
    pVarResult: *mut VARIANT,
    dwType: DWORD,
    lpData: LPBYTE,
    dwSize: DWORD,
) {
    let szString: *mut WCHAR = lpData as *mut WCHAR;
    let mut szNewString: LPWSTR = core::ptr::null_mut();
    let mut dwNewSize: DWORD = 0;
    let mut idx: ::core::ffi::c_int;
    let mut at_tail: bool = false;

    match dwType {
        REG_MULTI_SZ => {
            /* Multi SZ change internal null characters to newlines */
            idx = ((dwSize as usize / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int)
                - 1;
            while idx >= 0 && *szString.offset(idx as isize) == 0 {
                idx -= 1;
            }
            while idx >= 0 {
                if *szString.offset(idx as isize) == 0 {
                    *szString.offset(idx as isize) = '\n' as u16;
                }
                idx -= 1;
            }
            /* fall through */
            at_tail = true;
        }
        REG_SZ => {
            at_tail = true;
        }
        REG_EXPAND_SZ => {
            dwNewSize = ExpandEnvironmentStringsW(szString as LPCWSTR, szNewString, dwNewSize);
            if dwNewSize == 0 {
                ERR!(
                    "ExpandEnvironmentStrings returned error %lu\n",
                    GetLastError()
                );
            } else {
                szNewString = malloc(
                    (dwNewSize as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                ) as LPWSTR;
                if szNewString.is_null() {
                    ERR!("Out of memory\n");
                } else {
                    dwNewSize =
                        ExpandEnvironmentStringsW(szString as LPCWSTR, szNewString, dwNewSize);
                    if dwNewSize == 0 {
                        ERR!(
                            "ExpandEnvironmentStrings returned error %lu\n",
                            GetLastError()
                        );
                    } else {
                        (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
                        (*pVarResult).n1.n2.n3.bstrVal =
                            SysAllocStringLen(szNewString, dwNewSize);
                    }
                }
            }
            free(szNewString as *mut ::core::ffi::c_void);
        }
        REG_DWORD => {
            (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
            (*pVarResult).n1.n2.n3.lVal = *(lpData as *mut DWORD) as LONG;
        }
        REG_QWORD => {
            (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
            (*pVarResult).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_C723D1060B6C.as_ptr());
            /* Weird string, don't know why native returns it */
        }
        REG_BINARY => {
            (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
            (*pVarResult).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_8578B883E9D2.as_ptr());
        }
        REG_NONE => {
            (*pVarResult).n1.n2.vt = VT_EMPTY as VARTYPE;
        }
        _ => {
            FIXME!("Unhandled registry value type %lu\n", dwType);
        }
    }

    if at_tail {
        (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
        (*pVarResult).n1.n2.n3.bstrVal =
            SysAllocStringByteLen(szString as LPCSTR, dwSize);
    }
}

unsafe extern "C" fn InstallerImpl_CreateRecord(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut hrec: MSIHANDLE;

    if (wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(&raw mut varg0);
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_I4 as VARTYPE,
        &raw mut varg0,
        puArgErr,
    );
    if hr < 0 {
        return hr;
    }

    (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;

    hrec = MsiCreateRecord(V_I4!(&raw mut varg0) as UINT);
    if hrec == 0 {
        return DISP_E_EXCEPTION;
    }

    return create_record(hrec, &raw mut (*pVarResult).n1.n2.n3.pdispVal);
}

unsafe extern "C" fn InstallerImpl_OpenPackage(
    mut This: *mut automation_object,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut hpkg: MSIHANDLE = 0;
    let mut dispatch: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut varg0: VARIANTARG = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut varg1: VARIANTARG = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };

    'done: {
        if (wFlags as ::core::ffi::c_int) & (DISPATCH_METHOD as i32) == 0 {
            return DISP_E_MEMBERNOTFOUND;
        }

        if (*pDispParams).cArgs == 0 {
            return DISP_E_TYPEMISMATCH;
        }

        if (*(*pDispParams)
            .rgvarg
            .offset(((*pDispParams).cArgs.wrapping_sub(1)) as isize))
        .n1
        .n2
        .vt as ::core::ffi::c_int
            != VT_BSTR as ::core::ffi::c_int
        {
            return DISP_E_TYPEMISMATCH;
        }

        VariantInit(core::ptr::addr_of_mut!(varg0));
        hr = DispGetParam(
            pDispParams,
            0,
            (VT_BSTR) as u16,
            core::ptr::addr_of_mut!(varg0),
            puArgErr,
        );
        if hr < 0 {
            return hr;
        }

        VariantInit(core::ptr::addr_of_mut!(varg1));
        if (*pDispParams).cArgs == 2 {
            hr = DispGetParam(
                pDispParams,
                1,
                (VT_I4) as u16,
                core::ptr::addr_of_mut!(varg1),
                puArgErr,
            );
            if hr < 0 {
                break 'done;
            }
        } else {
            varg1.n1.n2.vt = VT_I4 as VARTYPE;
            varg1.n1.n2.n3.lVal = 0 as LONG;
        }

        (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;

        ret = MsiOpenPackageExW(
            varg0.n1.n2.n3.bstrVal as LPCWSTR,
            varg1.n1.n2.n3.lVal as DWORD,
            core::ptr::addr_of_mut!(hpkg),
        );
        if ret != ERROR_SUCCESS {
            hr = DISP_E_EXCEPTION;
            break 'done;
        }

        hr = create_session(
            hpkg,
            core::ptr::addr_of_mut!((*This).IDispatch_iface),
            core::ptr::addr_of_mut!(dispatch),
        );
        if hr >= 0 {
            (*pVarResult).n1.n2.n3.pdispVal = dispatch;
        }
    }

    VariantClear(core::ptr::addr_of_mut!(varg0));
    VariantClear(core::ptr::addr_of_mut!(varg1));
    return hr;
}

unsafe extern "C" fn InstallerImpl_OpenProduct(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }
    VariantInit(core::ptr::addr_of_mut!(varg0));
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_BSTR as VARTYPE,
        core::ptr::addr_of_mut!(varg0),
        puArgErr,
    );
    if hr < 0 {
        return hr;
    }
    WINE_FIXME!("%s\n", debugstr_w(varg0.n1.n2.n3.bstrVal as *const WCHAR));
    VariantInit(pVarResult);
    VariantClear(core::ptr::addr_of_mut!(varg0));
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_OpenDatabase(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut hdb: MSIHANDLE = 0;
    let mut dispatch: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut varg0: VARIANTARG = core::mem::zeroed::<VARIANTARG>();
    let mut varg1: VARIANTARG = core::mem::zeroed::<VARIANTARG>();

    if (wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    'done: {
        VariantInit(&raw mut varg0);
        hr = DispGetParam(
            pDispParams,
            0 as UINT,
            VT_BSTR as VARTYPE,
            &raw mut varg0,
            puArgErr,
        );
        if hr < 0 {
            return hr;
        }

        VariantInit(&raw mut varg1);
        hr = DispGetParam(
            pDispParams,
            1 as UINT,
            VT_BSTR as VARTYPE,
            &raw mut varg1,
            puArgErr,
        );
        if hr < 0 {
            break 'done;
        }

        V_VT!(pVarResult) = VT_DISPATCH as VARTYPE;

        ret = MsiOpenDatabaseW(
            V_BSTR!(&raw mut varg0) as LPCWSTR,
            V_BSTR!(&raw mut varg1) as LPCWSTR,
            &raw mut hdb,
        );
        if ret != ERROR_SUCCESS as UINT {
            hr = DISP_E_EXCEPTION;
            break 'done;
        }

        hr = create_database(hdb, &raw mut dispatch);
        if hr >= 0 {
            V_DISPATCH!(pVarResult) = dispatch;
        }
    }

    // done:
    VariantClear(&raw mut varg0);
    VariantClear(&raw mut varg1);
    return hr;
}

unsafe extern "C" fn InstallerImpl_SummaryInformation(
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT;
    let mut hr: HRESULT;
    let mut hsuminfo: MSIHANDLE = core::mem::zeroed();
    let mut dispatch: *mut IDispatch = core::mem::zeroed();
    let mut varg0: VARIANTARG = core::mem::zeroed::<VARIANTARG>();
    let mut varg1: VARIANTARG = core::mem::zeroed::<VARIANTARG>();

    if !((wFlags as ::core::ffi::c_int) & (DISPATCH_PROPERTYGET as i32) != 0) {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(core::ptr::addr_of_mut!(varg1));
    hr = DispGetParam(
        pDispParams,
        1 as UINT,
        VT_I4 as VARTYPE,
        core::ptr::addr_of_mut!(varg1),
        puArgErr,
    );
    if hr < 0 {
        return hr;
    }

    VariantInit(core::ptr::addr_of_mut!(varg0));
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_BSTR as VARTYPE,
        core::ptr::addr_of_mut!(varg0),
        puArgErr,
    );
    if hr < 0 {
        return hr;
    }

    ret = MsiGetSummaryInformationW(
        0 as MSIHANDLE,
        V_BSTR!(core::ptr::addr_of_mut!(varg0)),
        V_I4!(core::ptr::addr_of_mut!(varg1)) as UINT,
        core::ptr::addr_of_mut!(hsuminfo),
    );
    VariantClear(core::ptr::addr_of_mut!(varg0));
    if ret != ERROR_SUCCESS as UINT {
        return DISP_E_EXCEPTION;
    }

    hr = create_summaryinfo(hsuminfo, core::ptr::addr_of_mut!(dispatch));
    if hr < 0 {
        return hr;
    }

    (*pVarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*pVarResult).n1.n2.n3.pdispVal = dispatch;
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_UILevel(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut ui: INSTALLUILEVEL = core::mem::zeroed();

    if (wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYPUT as i32)) == 0
        && (wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32)) == 0
    {
        return DISP_E_MEMBERNOTFOUND;
    }

    if (wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYPUT as i32)) != 0 {
        VariantInit(core::ptr::addr_of_mut!(varg0));
        hr = DispGetParam(
            pDispParams,
            0 as UINT,
            VT_I4 as VARTYPE,
            core::ptr::addr_of_mut!(varg0),
            puArgErr,
        );
        if hr < 0 {
            return hr;
        }

        ui = MsiSetInternalUI(V_I4!(core::ptr::addr_of_mut!(varg0)) as INSTALLUILEVEL, ::core::ptr::null_mut::<HWND>());
        if ui as ::core::ffi::c_uint == INSTALLUILEVEL_NOCHANGE as ::core::ffi::c_uint {
            return DISP_E_EXCEPTION;
        }
    } else if (wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32)) != 0 {
        ui = MsiSetInternalUI(INSTALLUILEVEL_NOCHANGE as INSTALLUILEVEL, ::core::ptr::null_mut::<HWND>());
        if ui as ::core::ffi::c_uint == INSTALLUILEVEL_NOCHANGE as ::core::ffi::c_uint {
            return DISP_E_EXCEPTION;
        }

        V_VT!(pVarResult) = VT_I4 as VARTYPE;
        V_I4!(pVarResult) = ui as LONG;
    }

    return S_OK;
}

unsafe extern "C" fn InstallerImpl_EnableLog(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    if (wFlags as i32 & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }
    WINE_FIXME!("\n");
    VariantInit(pVarResult);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_InstallProduct(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();

    if ((wFlags as i32) & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND as HRESULT;
    }

    VariantInit(&raw mut varg0);
    hr = DispGetParam(
        pDispParams,
        (0) as UINT,
        (VT_BSTR) as VARTYPE,
        &raw mut varg0,
        puArgErr,
    );
    if hr < (0 as HRESULT) {
        return hr;
    }

    VariantInit(&raw mut varg1);
    hr = DispGetParam(
        pDispParams,
        (1) as UINT,
        (VT_BSTR) as VARTYPE,
        &raw mut varg1,
        puArgErr,
    );
    'done: {
        if hr < (0 as HRESULT) {
            break 'done;
        }

        ret = MsiInstallProductW(
            V_BSTR!(&raw mut varg0) as LPCWSTR,
            V_BSTR!(&raw mut varg1) as LPCWSTR,
        );
        if ret != (ERROR_SUCCESS as UINT) {
            hr = DISP_E_EXCEPTION as HRESULT;
            break 'done;
        }
    }
    VariantClear(&raw mut varg0);
    VariantClear(&raw mut varg1);
    return hr;
}

unsafe extern "C" fn InstallerImpl_Version(
    mut wFlags: WORD,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut verinfo: DLLVERSIONINFO = core::mem::zeroed();
    let mut version: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if (wFlags as i32 & (DISPATCH_PROPERTYGET as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    verinfo.cbSize = core::mem::size_of::<DLLVERSIONINFO>() as DWORD;
    hr = DllGetVersion(&raw mut verinfo);
    if hr < 0 {
        return hr;
    }

    swprintf(
        version.as_mut_ptr(),
        (ARRAY_SIZE!(version)) as _,
        RUSTCONV_WSTR_735FCF7BF2FC.as_ptr(),
        verinfo.dwMajorVersion,
        verinfo.dwMinorVersion,
        verinfo.dwBuildNumber,
        verinfo.dwPlatformID,
    );

    V_VT!(pVarResult) = (VT_BSTR) as u16;
    V_BSTR!(pVarResult) = SysAllocString(version.as_mut_ptr());
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_LastErrorRecord(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    if wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }
    WINE_FIXME!("\n");
    VariantInit(pVarResult);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_RegistryValue(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut posValue: UINT = 0;
    let mut type_0: DWORD = 0;
    let mut size: DWORD = 0;
    let mut szString: LPWSTR = core::ptr::null_mut();
    let mut varg0: VARIANTARG = core::mem::zeroed();
    let mut varg1: VARIANTARG = core::mem::zeroed();
    let mut varg2: VARIANTARG = core::mem::zeroed();

    if (wFlags as ::core::ffi::c_int & DISPATCH_METHOD as ::core::ffi::c_int) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(core::ptr::addr_of_mut!(varg0));
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_I4 as VARTYPE,
        core::ptr::addr_of_mut!(varg0),
        puArgErr,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    VariantInit(core::ptr::addr_of_mut!(varg1));
    hr = DispGetParam(
        pDispParams,
        1 as UINT,
        VT_BSTR as VARTYPE,
        core::ptr::addr_of_mut!(varg1),
        puArgErr,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    'done: {
        /* Save valuePos so we can save puArgErr if we are unable to do our type
         * conversions.
         */
        posValue = 2 as UINT;
        VariantInit(core::ptr::addr_of_mut!(varg2));
        hr = DispGetParam_CopyOnly(
            pDispParams,
            core::ptr::addr_of_mut!(posValue),
            core::ptr::addr_of_mut!(varg2),
        );
        if hr < 0 as HRESULT {
            break 'done;
        }

        if varg0.n1.n2.n3.lVal >= REG_INDEX_CLASSES_ROOT as ::core::ffi::c_long
            && varg0.n1.n2.n3.lVal <= REG_INDEX_DYN_DATA as ::core::ffi::c_long
        {
            varg0.n1.n2.n3.lVal = (varg0.n1.n2.n3.lVal as UINT_PTR
                | HKEY_CLASSES_ROOT as UINT_PTR) as ::core::ffi::c_long;
        }

        ret = RegOpenKeyW(
            varg0.n1.n2.n3.lVal as UINT_PTR as HKEY,
            varg1.n1.n2.n3.bstrVal as LPCWSTR,
            core::ptr::addr_of_mut!(hkey),
        ) as UINT;

        /* Only VT_EMPTY case can do anything if the key doesn't exist. */
        if ret != ERROR_SUCCESS as UINT
            && varg2.n1.n2.vt as ::core::ffi::c_int != VT_EMPTY as ::core::ffi::c_int
        {
            hr = DISP_E_BADINDEX as HRESULT;
            break 'done;
        }

        /* Third parameter can be VT_EMPTY, VT_I4, or VT_BSTR */
        match (varg2.n1.n2.vt as ::core::ffi::c_int) as u32 {
            /* Return VT_BOOL clarifying whether registry key exists or not. */
            VT_EMPTY => {
                (*pVarResult).n1.n2.vt = VT_BOOL as VARTYPE;
                (*pVarResult).n1.n2.n3.boolVal = (if ret == ERROR_SUCCESS as UINT {
                    VARIANT_TRUE as ::core::ffi::c_int
                } else {
                    VARIANT_FALSE as ::core::ffi::c_int
                }) as VARIANT_BOOL;
            }

            /* Return the value of specified key if it exists. */
            VT_BSTR => {
                ret = RegQueryValueExW(
                    hkey,
                    varg2.n1.n2.n3.bstrVal as LPCWSTR,
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::null_mut::<BYTE>(),
                    core::ptr::addr_of_mut!(size),
                ) as UINT;
                if ret != ERROR_SUCCESS as UINT {
                    hr = DISP_E_BADINDEX as HRESULT;
                    break 'done;
                }

                szString = malloc(size as size_t) as LPWSTR;
                if szString.is_null() {
                    hr = E_OUTOFMEMORY as HRESULT;
                    break 'done;
                }

                ret = RegQueryValueExW(
                    hkey,
                    varg2.n1.n2.n3.bstrVal as LPCWSTR,
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::addr_of_mut!(type_0),
                    szString as LPBYTE,
                    core::ptr::addr_of_mut!(size),
                ) as UINT;
                if ret != ERROR_SUCCESS as UINT {
                    free(szString as *mut ::core::ffi::c_void);
                    hr = DISP_E_BADINDEX as HRESULT;
                    break 'done;
                }

                variant_from_registry_value(pVarResult, type_0, szString as LPBYTE, size);
                free(szString as *mut ::core::ffi::c_void);
            }

            /* Try to make it into VT_I4, can use VariantChangeType for this. */
            _ => {
                hr = VariantChangeType(
                    core::ptr::addr_of_mut!(varg2),
                    core::ptr::addr_of_mut!(varg2),
                    0 as USHORT,
                    VT_I4 as VARTYPE,
                );
                if hr < 0 as HRESULT {
                    if hr == DISP_E_TYPEMISMATCH as HRESULT {
                        *puArgErr = posValue;
                    }
                    break 'done;
                }

                /* Retrieve class name or maximum value name or subkey name size. */
                if varg2.n1.n2.n3.lVal == 0 as ::core::ffi::c_long {
                    ret = RegQueryInfoKeyW(
                        hkey,
                        core::ptr::null_mut::<WCHAR>(),
                        core::ptr::addr_of_mut!(size),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<_FILETIME>(),
                    ) as UINT;
                } else if varg2.n1.n2.n3.lVal > 0 as ::core::ffi::c_long {
                    ret = RegQueryInfoKeyW(
                        hkey,
                        core::ptr::null_mut::<WCHAR>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::addr_of_mut!(size),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<_FILETIME>(),
                    ) as UINT;
                } else {
                    /* V_I4(&varg2) < 0 */
                    ret = RegQueryInfoKeyW(
                        hkey,
                        core::ptr::null_mut::<WCHAR>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::addr_of_mut!(size),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<_FILETIME>(),
                    ) as UINT;
                }

                if ret != ERROR_SUCCESS as UINT {
                    break 'done;
                }

                size = size.wrapping_add(1);
                szString = malloc(
                    (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                ) as LPWSTR;
                if szString.is_null() {
                    hr = E_OUTOFMEMORY as HRESULT;
                    break 'done;
                }

                if varg2.n1.n2.n3.lVal == 0 as ::core::ffi::c_long {
                    ret = RegQueryInfoKeyW(
                        hkey,
                        szString,
                        core::ptr::addr_of_mut!(size),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<DWORD>(),
                        core::ptr::null_mut::<_FILETIME>(),
                    ) as UINT;
                } else if varg2.n1.n2.n3.lVal > 0 as ::core::ffi::c_long {
                    ret = RegEnumValueW(
                        hkey,
                        (varg2.n1.n2.n3.lVal - 1 as ::core::ffi::c_long)
                            as DWORD,
                        szString,
                        core::ptr::addr_of_mut!(size),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut::<BYTE>(),
                        core::ptr::null_mut::<DWORD>(),
                    ) as UINT;
                } else {
                    /* V_I4(&varg2) < 0 */
                    ret = RegEnumKeyW(
                        hkey,
                        (-(1 as ::core::ffi::c_int) as ::core::ffi::c_long
                            - varg2.n1.n2.n3.lVal) as DWORD,
                        szString,
                        size,
                    ) as UINT;
                }

                if ret == ERROR_SUCCESS as UINT {
                    (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
                    (*pVarResult).n1.n2.n3.bstrVal =
                        SysAllocString(szString as *const OLECHAR);
                }

                free(szString as *mut ::core::ffi::c_void);
            }
        }
    }

    /* done: */
    VariantClear(core::ptr::addr_of_mut!(varg0));
    VariantClear(core::ptr::addr_of_mut!(varg1));
    VariantClear(core::ptr::addr_of_mut!(varg2));
    RegCloseKey(hkey);
    return hr;
}

unsafe extern "C" fn InstallerImpl_Environment(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    if !((wFlags as ::core::ffi::c_int) & (DISPATCH_METHOD as i32) != 0) {
        return DISP_E_MEMBERNOTFOUND;
    }
    WINE_FIXME!("\n");
    VariantInit(pVarResult);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_FileAttributes(
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    if !(wFlags as ::core::ffi::c_int & (DISPATCH_METHOD as i32) != 0) {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(pVarResult);
    return S_OK;
}
unsafe extern "C" fn InstallerImpl_FileSize(
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    if ((wFlags as i32) & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(pVarResult);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_FileVersion(wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    if (wFlags as i32 & (DISPATCH_METHOD as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(pVarResult);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_ProductState(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut varg0: VARIANTARG = core::mem::zeroed();
    if (wFlags as ::core::ffi::c_int & DISPATCH_PROPERTYGET as ::core::ffi::c_int) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }
    VariantInit(&raw mut varg0);
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_BSTR as VARTYPE,
        &raw mut varg0,
        puArgErr,
    );
    if hr < 0 {
        return hr;
    }
    (*pVarResult).n1.n2.vt = VT_I4 as VARTYPE;
    (*pVarResult).n1.n2.n3.lVal = MsiQueryProductStateW(V_BSTR!(&raw mut varg0) as LPCWSTR) as LONG;
    VariantClear(&raw mut varg0);
    return S_OK;
}

unsafe extern "C" fn InstallerImpl_ProductInfo(
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut ret: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut varg0: VARIANTARG = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut varg1: VARIANTARG = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    if !(wFlags as ::core::ffi::c_int & (DISPATCH_PROPERTYGET as i32) != 0) {
        return DISP_E_MEMBERNOTFOUND;
    }
    VariantInit(&raw mut varg0);
    hr = DispGetParam(
        pDispParams,
        0 as UINT,
        VT_BSTR as VARTYPE,
        &raw mut varg0,
        puArgErr,
    );
    if hr < 0 as HRESULT {
        return hr;
    }
    VariantInit(&raw mut varg1);
    hr = DispGetParam(
        pDispParams,
        1 as UINT,
        VT_BSTR as VARTYPE,
        &raw mut varg1,
        puArgErr,
    );
    'done: {
        if hr < 0 as HRESULT {
            break 'done;
        }
        (*pVarResult).n1.n2.vt = VT_BSTR as VARTYPE;
        (*pVarResult).n1.n2.n3.bstrVal = ::core::ptr::null_mut::<OLECHAR>();
        ret = MsiGetProductInfoW(
            varg0.n1.n2.n3.bstrVal as LPCWSTR,
            varg1.n1.n2.n3.bstrVal as LPCWSTR,
            ::core::ptr::null_mut::<WCHAR>(),
            &raw mut size,
        );
        if ret != ERROR_SUCCESS as UINT {
            hr = DISP_E_EXCEPTION as HRESULT;
            break 'done;
        }
        size = size.wrapping_add(1);
        str = malloc(
            (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if str.is_null() {
            hr = E_OUTOFMEMORY as HRESULT;
            break 'done;
        }
        ret = MsiGetProductInfoW(
            varg0.n1.n2.n3.bstrVal as LPCWSTR,
            varg1.n1.n2.n3.bstrVal as LPCWSTR,
            str,
            &raw mut size,
        );
        if ret != ERROR_SUCCESS as UINT {
            hr = DISP_E_EXCEPTION as HRESULT;
            break 'done;
        }
        (*pVarResult).n1.n2.n3.bstrVal = SysAllocString(str as *const OLECHAR);
        hr = S_OK as HRESULT;
    }
    free(str as *mut ::core::ffi::c_void);
    VariantClear(&raw mut varg0);
    VariantClear(&raw mut varg1);
    return hr;
}

unsafe extern "C" fn InstallerImpl_Products(
    mut flags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut result: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut dispatch: *mut IDispatch = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ((flags as i32) & (DISPATCH_PROPERTYGET as i32)) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    hr = create_list(core::ptr::null_mut(), core::ptr::addr_of_mut!(dispatch));
    if hr < 0 {
        return hr;
    }

    (*result).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*result).n1.n2.n3.pdispVal = dispatch;

    return hr;
}

unsafe extern "C" fn InstallerImpl_RelatedProducts(flags: WORD, pDispParams: *mut DISPPARAMS, result: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut dispatch: *mut IDispatch = core::ptr::null_mut();
    let mut related: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT;
    if (flags as u32 & DISPATCH_PROPERTYGET) == 0 {
        return DISP_E_MEMBERNOTFOUND;
    }

    VariantInit(&raw mut related);
    hr = DispGetParam(pDispParams, 0 as UINT, VT_BSTR as VARTYPE, &raw mut related, puArgErr);
    if hr < 0 {
        return hr;
    }

    hr = create_list(V_BSTR!(&raw mut related) as *const WCHAR, &raw mut dispatch);
    VariantClear(&raw mut related);

    (*result).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*result).n1.n2.n3.pdispVal = dispatch;

    return hr;
}

unsafe extern "C" fn installer_invoke(
    This: *mut automation_object,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    match dispIdMember {
        DISPID_INSTALLER_CREATERECORD => {
            return InstallerImpl_CreateRecord(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_OPENPACKAGE => {
            return InstallerImpl_OpenPackage(This, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_OPENPRODUCT => {
            return InstallerImpl_OpenProduct(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_OPENDATABASE => {
            return InstallerImpl_OpenDatabase(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_SUMMARYINFORMATION => {
            return InstallerImpl_SummaryInformation(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_UILEVEL => {
            return InstallerImpl_UILevel(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_ENABLELOG => {
            return InstallerImpl_EnableLog(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_INSTALLPRODUCT => {
            return InstallerImpl_InstallProduct(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_VERSION => {
            return InstallerImpl_Version(wFlags, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_LASTERRORRECORD => {
            return InstallerImpl_LastErrorRecord(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_REGISTRYVALUE => {
            return InstallerImpl_RegistryValue(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_ENVIRONMENT => {
            return InstallerImpl_Environment(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_FILEATTRIBUTES => {
            return InstallerImpl_FileAttributes(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_FILESIZE => {
            return InstallerImpl_FileSize(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_FILEVERSION => {
            return InstallerImpl_FileVersion(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_PRODUCTSTATE => {
            return InstallerImpl_ProductState(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_PRODUCTINFO => {
            return InstallerImpl_ProductInfo(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_PRODUCTS => {
            return InstallerImpl_Products(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        DISPID_INSTALLER_RELATEDPRODUCTS => {
            return InstallerImpl_RelatedProducts(wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        }
        _ => return DISP_E_MEMBERNOTFOUND,
    }
}
#[no_mangle]
pub unsafe extern "C" fn create_msiserver(mut outer: *mut IUnknown, mut ppObj: *mut LPVOID) -> HRESULT {
    let mut installer: *mut automation_object = core::ptr::null_mut::<automation_object>();
    WINE_TRACE!("(%p %p)\n", outer, ppObj);
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    installer =
        malloc(core::mem::size_of::<automation_object>() as size_t) as *mut automation_object;
    if installer.is_null() {
        return E_OUTOFMEMORY;
    }
    init_automation_object(installer, (0 as MSIHANDLE), Installer_tid);
    *ppObj = core::ptr::addr_of_mut!((*installer).IDispatch_iface) as *mut core::ffi::c_void;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_session(msiHandle: MSIHANDLE, installer: *mut IDispatch, disp: *mut *mut IDispatch) -> HRESULT {
    let mut session: *mut session_object = core::ptr::null_mut();

    session = malloc(core::mem::size_of::<session_object>() as usize) as *mut session_object;
    if session.is_null() {
        return E_OUTOFMEMORY;
    }

    init_automation_object(core::ptr::addr_of_mut!((*session).autoobj), msiHandle, Session_tid);

    (*session).installer = installer;
    *disp = core::ptr::addr_of_mut!((*session).autoobj.IDispatch_iface);

    return S_OK;
}

unsafe extern "C" fn create_database(msiHandle: MSIHANDLE, dispatch: *mut *mut IDispatch) -> HRESULT {
    let mut database: *mut automation_object = core::ptr::null_mut::<automation_object>();
    WINE_TRACE!("%lu %p\n", msiHandle, dispatch);
    database = malloc(core::mem::size_of::<automation_object>() as usize) as *mut automation_object;
    if database.is_null() {
        return E_OUTOFMEMORY;
    }
    init_automation_object(database, msiHandle, Database_tid);
    *dispatch = &raw mut (*database).IDispatch_iface;
    return S_OK;
}

unsafe extern "C" fn create_view(msiHandle: MSIHANDLE, dispatch: *mut *mut IDispatch) -> HRESULT {
    let mut view: *mut automation_object;

    view = malloc(core::mem::size_of::<automation_object>()) as *mut automation_object;
    if view.is_null() {
        return E_OUTOFMEMORY;
    }

    init_automation_object(view, msiHandle, View_tid);

    *dispatch = core::ptr::addr_of_mut!((*view).IDispatch_iface);

    return S_OK;
}

unsafe extern "C" fn create_summaryinfo(msiHandle: MSIHANDLE, disp: *mut *mut IDispatch) -> HRESULT {
    let mut info: *mut automation_object = core::ptr::null_mut();

    info = malloc(core::mem::size_of::<automation_object>() as usize) as *mut automation_object;
    if info.is_null() {
        return E_OUTOFMEMORY;
    }

    init_automation_object(info, msiHandle, SummaryInfo_tid);

    *disp = core::ptr::addr_of_mut!((*info).IDispatch_iface);

    return S_OK;
}

// COM vtable tables — generated from automation.c by vtbl_gen.py
/// automation.c:425 `static const IDispatchVtbl AutomationObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AutomationObjectVtbl: IDispatchVtbl = IDispatchVtbl {
    QueryInterface: Some(AutomationObject_QueryInterface),
    AddRef: Some(AutomationObject_AddRef),
    Release: Some(AutomationObject_Release),
    GetTypeInfoCount: Some(AutomationObject_GetTypeInfoCount),
    GetTypeInfo: Some(AutomationObject_GetTypeInfo),
    GetIDsOfNames: Some(AutomationObject_GetIDsOfNames),
    Invoke: Some(AutomationObject_Invoke),
};

/// automation.c:538 `static const IProvideMultipleClassInfoVtbl ProvideMultipleClassInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ProvideMultipleClassInfoVtbl: IProvideMultipleClassInfoVtbl = IProvideMultipleClassInfoVtbl {
    QueryInterface: Some(ProvideMultipleClassInfo_QueryInterface),
    AddRef: Some(ProvideMultipleClassInfo_AddRef),
    Release: Some(ProvideMultipleClassInfo_Release),
    GetClassInfo: Some(ProvideMultipleClassInfo_GetClassInfo),
    GetGUID: Some(ProvideMultipleClassInfo_GetGUID),
    GetMultiTypeInfoCount: Some(ProvideMultipleClassInfo_GetMultiTypeInfoCount),
    GetInfoOfIndex: Some(ProvideMultipleClassInfo_GetInfoOfIndex),
};

/// automation.c:693 `static const IEnumVARIANTVtbl ListEnumerator_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ListEnumerator_Vtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(ListEnumerator_QueryInterface),
    AddRef: Some(ListEnumerator_AddRef),
    Release: Some(ListEnumerator_Release),
    Next: Some(ListEnumerator_Next),
    Skip: Some(ListEnumerator_Skip),
    Reset: Some(ListEnumerator_Reset),
    Clone: Some(ListEnumerator_Clone),
};
