use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct PropertyBag {
    pub IPropertyBag_iface: IPropertyBag,
    pub IPropertyBag2_iface: IPropertyBag2,
    pub r#ref: LONG,
    pub props: _LIST_ENTRY,
}

#[repr(C)]
pub struct param_prop_t {
    pub entry: _LIST_ENTRY,
    pub name: *mut WCHAR,
    pub value: *mut WCHAR,
}
unsafe extern "C" fn free_prop(prop: *mut param_prop_t) {
    list_remove(core::ptr::addr_of_mut!((*prop).entry));

    heap_free((*prop).name as *mut core::ffi::c_void);
    heap_free((*prop).value as *mut core::ffi::c_void);
    heap_free(prop as *mut core::ffi::c_void);
}
unsafe extern "C" fn find_prop(prop_bag: *mut PropertyBag, name: *const WCHAR) -> *mut param_prop_t {
    let head = core::ptr::addr_of_mut!((*prop_bag).props);
    let mut entry = (*head).next;
    while entry != head {
        let iter = (entry as *mut u8).sub(core::mem::offset_of!(param_prop_t, entry)) as *mut param_prop_t;
        if strcmpiW((*iter).name, name) == 0 {
            return iter;
        }
        entry = (*entry).next;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn add_prop(prop_bag: *mut PropertyBag, name: *const WCHAR, value: *const WCHAR) -> HRESULT {
    let mut prop: *mut param_prop_t;

    if name.is_null() || value.is_null() {
        return S_OK;
    }

    prop = heap_alloc(core::mem::size_of::<param_prop_t>() as usize) as *mut param_prop_t;
    if prop.is_null() {
        return E_OUTOFMEMORY;
    }

    (*prop).name = heap_strdupW(name) as *mut WCHAR;
    (*prop).value = heap_strdupW(value) as *mut WCHAR;
    if (*prop).name.is_null() || (*prop).value.is_null() {
        list_init(&raw mut (*prop).entry);
        free_prop(prop);
        return E_OUTOFMEMORY;
    }

    list_add_tail(&raw mut (*prop_bag).props, &raw mut (*prop).entry);
    return S_OK;
}
unsafe extern "C" fn impl_from_IPropertyBag(iface: *mut IPropertyBag) -> *mut PropertyBag {
    (iface as usize).wrapping_sub(
        core::ptr::addr_of_mut!((*core::ptr::null_mut::<PropertyBag>()).IPropertyBag_iface) as usize,
    ) as *mut PropertyBag
}
unsafe extern "system" fn PropertyBag_QueryInterface(iface: *mut IPropertyBag, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IPropertyBag_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPropertyBag, riid) {
        *ppv = &raw mut (*This).IPropertyBag_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPropertyBag2, riid) {
        *ppv = &raw mut (*This).IPropertyBag2_iface as *mut core::ffi::c_void;
    } else {
        WARN!(
            b"Unsopported interface %s\n\0".as_ptr() as *const core::ffi::c_char,
            debugstr_guid(riid),
        );
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn PropertyBag_AddRef(iface: *mut IPropertyBag) -> ULONG {
    let This: *mut PropertyBag = impl_from_IPropertyBag(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn PropertyBag_Release(iface: *mut IPropertyBag) -> ULONG {
    let This: *mut PropertyBag = impl_from_IPropertyBag(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        while list_empty(core::ptr::addr_of_mut!((*This).props)) == 0 {
            free_prop(
                ((*This).props.next as *mut u8)
                    .sub(core::mem::offset_of!(param_prop_t, entry)) as *mut param_prop_t,
            );
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn PropertyBag_Read(iface: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag(iface);
    let mut prop: *mut param_prop_t;
    let mut v: VARIANT = core::mem::zeroed();

    prop = find_prop(This, pszPropName as *const WCHAR);
    if prop.is_null() {
        return E_INVALIDARG;
    }

    v.n1.n2.n3.bstrVal = SysAllocString((*prop).value);
    if v.n1.n2.n3.bstrVal.is_null() {
        return E_OUTOFMEMORY;
    }

    if (*pVar).n1.n2.vt != VT_BSTR {
        let mut hres: HRESULT = 0;

        v.n1.n2.vt = VT_BSTR;
        hres = VariantChangeType(pVar as *mut VARIANTARG, &raw mut v, 0, (*pVar).n1.n2.vt);
        SysFreeString(v.n1.n2.n3.bstrVal);
        return hres;
    }

    (*pVar).n1.n2.n3.bstrVal = v.n1.n2.n3.bstrVal;
    return S_OK;
}

unsafe extern "system" fn PropertyBag_Write(iface: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag(iface);
    let _ = (pszPropName, pVar);
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IPropertyBag2(iface: *mut IPropertyBag2) -> *mut PropertyBag {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(PropertyBag, IPropertyBag2_iface)) as *mut PropertyBag
}

unsafe extern "system" fn PropertyBag2_QueryInterface(iface: *mut IPropertyBag2, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    return IPropertyBag_QueryInterface(core::ptr::addr_of_mut!((*This).IPropertyBag_iface), riid, ppv);
}
unsafe extern "system" fn PropertyBag2_AddRef(iface: *mut IPropertyBag2) -> ULONG {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    return IPropertyBag_AddRef(core::ptr::addr_of_mut!((*This).IPropertyBag_iface));
}
unsafe extern "system" fn PropertyBag2_Release(iface: *mut IPropertyBag2) -> ULONG {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    return IPropertyBag_Release(core::ptr::addr_of_mut!((*This).IPropertyBag_iface));
}
unsafe extern "system" fn PropertyBag2_Read(iface: *mut IPropertyBag2, cProperties: ULONG, pPropBag: *mut PROPBAG2, pErrLog: *mut IErrorLog, pvarValue: *mut VARIANT, phrError: *mut HRESULT) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PropertyBag2_Write(iface: *mut IPropertyBag2, cProperties: ULONG, pPropBag: *mut PROPBAG2, pvarValue: *mut VARIANT) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/propbag.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"PropertyBag2_Write\0".as_ptr() as *const ::core::ffi::c_char,
            216 as ::core::ffi::c_int,
            b"(%p)->(%d %p %s)\n\0".as_ptr() as *const ::core::ffi::c_char,
            This,
            cProperties,
            pPropBag,
            debugstr_variant(pvarValue),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn PropertyBag2_CountProperties(iface: *mut IPropertyBag2, pcProperties: *mut ULONG) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn PropertyBag2_GetPropertyInfo(iface: *mut IPropertyBag2, iProperty: ULONG, cProperties: ULONG, pPropBag: *mut PROPBAG2, pcProperties: *mut ULONG) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    let _ = (This, iProperty, cProperties, pPropBag, pcProperties);
    return E_NOTIMPL;
}

unsafe extern "system" fn PropertyBag2_LoadObject(iface: *mut IPropertyBag2, pstrName: LPCOLESTR, dwHint: DWORD, pUnkObject: *mut IUnknown, pErrLog: *mut IErrorLog) -> HRESULT {
    let This: *mut PropertyBag = impl_from_IPropertyBag2(iface);
    let _ = (This, pstrName, dwHint, pUnkObject, pErrLog);
    return E_NOTIMPL;
}
unsafe extern "C" fn fill_props(nselem: *mut nsIDOMHTMLElement, prop_bag: *mut PropertyBag) -> HRESULT {
    let mut name: *const PRUnichar = core::ptr::null();
    let mut value: *const PRUnichar = core::ptr::null();
    let mut name_str: nsAString = core::mem::zeroed();
    let mut value_str: nsAString = core::mem::zeroed();
    let mut params: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut param_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    static nameW: [PRUnichar; 5] = [
        'n' as PRUnichar,
        'a' as PRUnichar,
        'm' as PRUnichar,
        'e' as PRUnichar,
        0 as PRUnichar,
    ];
    static paramW: [PRUnichar; 6] = [
        'p' as PRUnichar,
        'a' as PRUnichar,
        'r' as PRUnichar,
        'a' as PRUnichar,
        'm' as PRUnichar,
        0 as PRUnichar,
    ];
    static valueW: [PRUnichar; 6] = [
        'v' as PRUnichar,
        'a' as PRUnichar,
        'l' as PRUnichar,
        'u' as PRUnichar,
        'e' as PRUnichar,
        0 as PRUnichar,
    ];

    nsAString_InitDepend(&raw mut name_str, &raw const paramW as *const PRUnichar);
    nsres = nsIDOMHTMLElement_GetElementsByTagName(nselem, &raw mut name_str, &raw mut params);
    nsAString_Finish(&raw mut name_str);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = nsIDOMHTMLCollection_GetLength(params, &raw mut length);
    if NS_FAILED(nsres) {
        length = 0;
    }

    i = 0;
    while i < length {
        nsres = nsIDOMHTMLCollection_Item(params, i, &raw mut nsnode);
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break;
        }

        nsres = nsIDOMNode_QueryInterface(
            nsnode,
            &raw const IID_nsIDOMHTMLElement,
            &raw mut param_elem as *mut *mut core::ffi::c_void,
        );
        nsIDOMNode_Release(nsnode);
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break;
        }

        nsres = get_elem_attr_value(
            param_elem,
            &raw const nameW as *const WCHAR,
            &raw mut name_str,
            &raw mut name,
        );
        if NS_SUCCEEDED(nsres) {
            nsres = get_elem_attr_value(
                param_elem,
                &raw const valueW as *const WCHAR,
                &raw mut value_str,
                &raw mut value,
            );
            if NS_SUCCEEDED(nsres) {
                hres = add_prop(prop_bag, name as *const WCHAR, value as *const WCHAR);
                nsAString_Finish(&raw mut value_str);
            }

            nsAString_Finish(&raw mut name_str);
        }

        nsIDOMHTMLElement_Release(param_elem);
        if hres < 0 {
            break;
        }
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break;
        }
        i = i.wrapping_add(1);
    }

    nsIDOMHTMLCollection_Release(params);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_param_prop_bag(nselem: *mut nsIDOMHTMLElement, ret: *mut *mut IPropertyBag) -> HRESULT {
    let mut prop_bag: *mut PropertyBag = core::ptr::null_mut();
    let mut hres: HRESULT;

    prop_bag = heap_alloc(core::mem::size_of::<PropertyBag>() as usize) as *mut PropertyBag;
    if prop_bag.is_null() {
        return E_OUTOFMEMORY;
    }

    (*prop_bag).IPropertyBag_iface.lpVtbl = &raw const PropertyBagVtbl;
    (*prop_bag).IPropertyBag2_iface.lpVtbl = &raw const PropertyBag2Vtbl;
    (*prop_bag).ref_ = 1 as LONG;

    list_init(&raw mut (*prop_bag).props);
    hres = fill_props(nselem, prop_bag);
    if hres < 0 || list_empty(&raw mut (*prop_bag).props) != 0 {
        IPropertyBag_Release(&raw mut (*prop_bag).IPropertyBag_iface);
        *ret = core::ptr::null_mut();
        return hres;
    }

    *ret = &raw mut (*prop_bag).IPropertyBag_iface;
    return S_OK;
}

// COM vtable tables — generated from propbag.c by vtbl_gen.py
/// propbag.c:174 `static const IPropertyBagVtbl PropertyBagVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PropertyBagVtbl: IPropertyBagVtbl = IPropertyBagVtbl {
    QueryInterface: Some(PropertyBag_QueryInterface),
    AddRef: Some(PropertyBag_AddRef),
    Release: Some(PropertyBag_Release),
    Read: Some(PropertyBag_Read),
    Write: Some(PropertyBag_Write),
};

/// propbag.c:243 `static const IPropertyBag2Vtbl PropertyBag2Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PropertyBag2Vtbl: IPropertyBag2Vtbl = IPropertyBag2Vtbl {
    QueryInterface: Some(PropertyBag2_QueryInterface),
    AddRef: Some(PropertyBag2_AddRef),
    Release: Some(PropertyBag2_Release),
    Read: Some(PropertyBag2_Read),
    Write: Some(PropertyBag2_Write),
    CountProperties: Some(PropertyBag2_CountProperties),
    GetPropertyInfo: Some(PropertyBag2_GetPropertyInfo),
    LoadObject: Some(PropertyBag2_LoadObject),
};
