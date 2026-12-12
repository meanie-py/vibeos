use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct PropertyBag {
    pub IPropertyBag2_iface: IPropertyBag2,
    pub ref_: LONG,
    pub prop_count: UINT,
    pub properties: *mut PROPBAG2,
    pub values: *mut VARIANT,
}
pub type PPropertyBag = *mut PropertyBag;

unsafe extern "C" fn impl_from_IPropertyBag2(iface: *mut IPropertyBag2) -> *mut PropertyBag {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(PropertyBag, IPropertyBag2_iface)) as *mut PropertyBag;
}

unsafe extern "system" fn PropertyBag_QueryInterface(iface: *mut IPropertyBag2, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut PropertyBag = impl_from_IPropertyBag2(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IPropertyBag2), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IPropertyBag2_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn PropertyBag_AddRef(iface: *mut IPropertyBag2) -> ULONG {
    let mut This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    let mut ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn PropertyBag_Release(iface: *mut IPropertyBag2) -> ULONG {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        let mut i: ULONG = 0;
        if !(*This).properties.is_null() && !(*This).values.is_null() {
            i = 0;
            while i < (*This).prop_count as ULONG {
                CoTaskMemFree((*(*This).properties.offset(i as isize)).pstrName as LPVOID);
                VariantClear((*This).values.offset(i as isize));
                i = i.wrapping_add(1);
            }
        }

        free((*This).properties as *mut core::ffi::c_void);
        free((*This).values as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn find_item(This: *mut PropertyBag, name: LPCOLESTR) -> LONG {
    let mut i: LONG;
    if (*This).properties.is_null() {
        return -(1) as LONG;
    }
    if name.is_null() {
        return -(1) as LONG;
    }
    i = 0 as LONG;
    while (i as u32) < (*This).prop_count {
        if wcscmp(name, (*(*This).properties.offset(i as isize)).pstrName) == 0 {
            return i;
        }
        i += 1;
    }
    return -(1) as LONG;
}
unsafe extern "system" fn PropertyBag_Read(
    iface: *mut IPropertyBag2,
    cProperties: ULONG,
    pPropBag: *mut PROPBAG2,
    pErrLog: *mut IErrorLog,
    pvarValue: *mut VARIANT,
    phrError: *mut HRESULT,
) -> HRESULT {
    let mut res: HRESULT = S_OK;
    let mut i: ULONG;
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);

    i = 0;
    while i < cProperties {
        let mut idx: LONG;
        if (*pPropBag.offset(i as isize)).dwHint != 0
            && (*pPropBag.offset(i as isize)).dwHint <= (*This).prop_count as DWORD
        {
            idx = (*pPropBag.offset(i as isize))
                .dwHint
                .wrapping_sub(1 as DWORD) as LONG;
        } else {
            idx = find_item(This, (*pPropBag.offset(i as isize)).pstrName as LPCOLESTR);
        }

        if idx > -(1 as LONG) {
            VariantInit(pvarValue.offset(i as isize));
            res = VariantCopy(
                pvarValue.offset(i as isize),
                (*This).values.offset(idx as isize),
            );
            if res < 0 {
                break;
            }
            *phrError.offset(i as isize) = res;
        } else {
            res = E_FAIL;
            break;
        }
        i = i.wrapping_add(1);
    }

    return res;
}

unsafe extern "system" fn PropertyBag_Write(
    iface: *mut IPropertyBag2,
    cProperties: ULONG,
    pPropBag: *mut PROPBAG2,
    pvarValue: *mut VARIANT,
) -> HRESULT {
    let mut res: HRESULT = S_OK;
    let mut i: ULONG = 0;
    let mut This: *mut PropertyBag = impl_from_IPropertyBag2(iface);

    TRACE!("(%p,%lu,%p,%p)\n", iface, cProperties, pPropBag, pvarValue);

    while i < cProperties {
        let mut idx: LONG;
        if (*pPropBag.offset(i as isize)).dwHint != 0
            && (*pPropBag.offset(i as isize)).dwHint <= (*This).prop_count as DWORD
        {
            idx = (*pPropBag.offset(i as isize))
                .dwHint
                .wrapping_sub(1 as DWORD) as LONG;
        } else {
            idx = find_item(This, (*pPropBag.offset(i as isize)).pstrName as LPCOLESTR);
        }

        if idx > -(1 as LONG) {
            if (*(*This).properties.offset(idx as isize)).vt as i32
                != V_VT!(pvarValue.offset(i as isize)) as i32
            {
                return WINCODEC_ERR_PROPERTYUNEXPECTEDTYPE;
            }
            res = VariantCopy(
                (*This).values.offset(idx as isize),
                pvarValue.offset(i as isize),
            );
            if res < (0 as HRESULT) {
                return E_FAIL;
            }
        } else {
            if !(*pPropBag.offset(i as isize)).pstrName.is_null() {
                FIXME!(
                    "Application tried to set the unknown option %s.\n",
                    debugstr_w((*pPropBag.offset(i as isize)).pstrName as *const WCHAR)
                );
            }

            /* FIXME: Function is not atomar on error, but MSDN does not say anything about it
             *        (no reset of items between 0 and i-1) */
            return E_FAIL;
        }
        i = i.wrapping_add(1);
    }

    return res;
}

unsafe extern "system" fn PropertyBag_CountProperties(iface: *mut IPropertyBag2, pcProperties: *mut ULONG) -> HRESULT {
    let mut This: *mut PropertyBag = impl_from_IPropertyBag2(iface);

    if pcProperties.is_null() {
        return E_INVALIDARG;
    }

    *pcProperties = (*This).prop_count;

    return S_OK;
}

unsafe extern "C" fn copy_propbag2(dest: *mut PROPBAG2, src: *const PROPBAG2) -> HRESULT {
    (*dest).cfType = (*src).cfType;
    (*dest).clsid = (*src).clsid;
    (*dest).dwHint = (*src).dwHint;
    (*dest).dwType = (*src).dwType;
    (*dest).vt = (*src).vt;
    (*dest).pstrName = CoTaskMemAlloc(
        ((lstrlenW((*src).pstrName as LPCWSTR) + 1) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPOLESTR;
    if (*dest).pstrName.is_null() {
        return E_OUTOFMEMORY;
    }
    lstrcpyW((*dest).pstrName as LPWSTR, (*src).pstrName as LPCWSTR);
    return S_OK;
}
unsafe extern "system" fn PropertyBag_GetPropertyInfo(
    iface: *mut IPropertyBag2,
    iProperty: ULONG,
    cProperties: ULONG,
    pPropBag: *mut PROPBAG2,
    pcProperties: *mut ULONG,
) -> HRESULT {
    let mut res: HRESULT = S_OK;
    let mut i: ULONG;
    let mut This: *mut PropertyBag = impl_from_IPropertyBag2(iface);

    if iProperty >= (*This).prop_count as ULONG && iProperty > 0 {
        return WINCODEC_ERR_VALUEOUTOFRANGE;
    }
    if iProperty.wrapping_add(cProperties) > (*This).prop_count as ULONG {
        return WINCODEC_ERR_VALUEOUTOFRANGE;
    }

    *pcProperties = min!(
        cProperties,
        ((*This).prop_count as ULONG).wrapping_sub(iProperty),
    );

    i = 0;
    while i < *pcProperties {
        res = copy_propbag2(
            pPropBag.offset(i as isize),
            (*This).properties.offset(iProperty as isize).offset(i as isize),
        );
        if res < 0 {
            loop {
                i = i.wrapping_sub(1);
                CoTaskMemFree((*pPropBag.offset(i as isize)).pstrName as LPVOID);
                if !(i != 0) {
                    break;
                }
            }
            break;
        }
        i = i.wrapping_add(1);
    }

    return res;
}
unsafe extern "system" fn PropertyBag_LoadObject(
    iface: *mut IPropertyBag2,
    pstrName: LPCOLESTR,
    dwHint: DWORD,
    pUnkObject: *mut IUnknown,
    pErrLog: *mut IErrorLog,
) -> HRESULT {
    // FIXME("(%p,%s,%lu,%p,%p): stub\n", iface, debugstr_w(pstrName), dwHint, pUnkObject, pErrLog);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn CreatePropertyBag2(options: *const PROPBAG2, count: UINT, ppPropertyBag2: *mut *mut IPropertyBag2) -> HRESULT {
    let mut i: UINT;
    let mut res: HRESULT = S_OK as HRESULT;
    let mut This: *mut PropertyBag;

    This = malloc(core::mem::size_of::<PropertyBag>() as size_t) as *mut PropertyBag;
    if This.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    (*This).IPropertyBag2_iface.lpVtbl = core::ptr::addr_of!(PropertyBag_Vtbl);
    (*This).ref_ = 1 as LONG;
    (*This).prop_count = count;

    if count == 0 as UINT {
        (*This).properties = core::ptr::null_mut::<PROPBAG2>();
        (*This).values = core::ptr::null_mut::<VARIANT>();
    } else {
        (*This).properties = calloc(
            (count as size_t) as _,
            (core::mem::size_of::<PROPBAG2>() as size_t) as _,
        ) as *mut PROPBAG2;
        (*This).values = calloc(
            (count as size_t) as _,
            (core::mem::size_of::<VARIANT>() as size_t) as _,
        ) as *mut VARIANT;

        if (*This).properties.is_null() || (*This).values.is_null() {
            res = E_OUTOFMEMORY as HRESULT;
        } else {
            i = 0 as UINT;
            while i < count {
                res = copy_propbag2(
                    (*This).properties.offset(i as isize),
                    options.offset(i as isize),
                );
                if res < 0 as HRESULT {
                    break;
                }
                (*(*This).properties.offset(i as isize)).dwHint =
                    i.wrapping_add(1 as UINT) as DWORD;
                i = i.wrapping_add(1);
            }
        }
    }

    if res < 0 as HRESULT {
        PropertyBag_Release(core::ptr::addr_of_mut!((*This).IPropertyBag2_iface));
        *ppPropertyBag2 = core::ptr::null_mut::<IPropertyBag2>();
    } else {
        *ppPropertyBag2 = core::ptr::addr_of_mut!((*This).IPropertyBag2_iface);
    }

    return res;
}

// COM vtable tables — generated from propertybag.c by vtbl_gen.py
/// propertybag.c:267 `static const IPropertyBag2Vtbl PropertyBag_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PropertyBag_Vtbl: IPropertyBag2Vtbl = IPropertyBag2Vtbl {
    QueryInterface: Some(PropertyBag_QueryInterface),
    AddRef: Some(PropertyBag_AddRef),
    Release: Some(PropertyBag_Release),
    Read: Some(PropertyBag_Read),
    Write: Some(PropertyBag_Write),
    CountProperties: Some(PropertyBag_CountProperties),
    GetPropertyInfo: Some(PropertyBag_GetPropertyInfo),
    LoadObject: Some(PropertyBag_LoadObject),
};
