use crate::wbemprox::class::create_class_object;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_801A8B51C550: [u16; 7] = [0x0046u16, 0x006C, 0x0061, 0x0076, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_82A2C3123201: [u16; 13] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0067, 0x0065, 0x0072, 0x0056, 0x0061, 0x006C,
    0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_82A475F0508D: [u16; 10] = [0x0042u16, 0x006F, 0x006F, 0x006C, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_86C888520A4C: [u16; 12] = [
    0x0053u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_D47D43486FD2: [u16; 5] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wbemprox): debug-channel registration, no Rust declaration emitted.
// COBJMACROS: preprocessor-only define, no Rust equivalent.

#[repr(C)]
pub struct qualifier_set {
    pub IWbemQualifierSet_iface: IWbemQualifierSet,
    pub refs: i32,
    pub ns: wbm_namespace,
    pub class: *mut u16,
    pub member: *mut u16,
}

unsafe extern "C" fn impl_from_IWbemQualifierSet(
    iface: *mut IWbemQualifierSet,
) -> *mut qualifier_set {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(qualifier_set, IWbemQualifierSet_iface),
    ) as *mut qualifier_set;
}

unsafe extern "system" fn qualifier_set_AddRef(iface: *mut IWbemQualifierSet) -> ULONG {
    let set: *mut qualifier_set = impl_from_IWbemQualifierSet(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*set).refs)) as ULONG;
}
unsafe extern "system" fn qualifier_set_Release(iface: *mut IWbemQualifierSet) -> ULONG {
    let set: *mut qualifier_set = impl_from_IWbemQualifierSet(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*set).refs));
    if refs == 0 {
        TRACE!("destroying %p\n", set);
        free((*set).class as *mut core::ffi::c_void);
        free((*set).member as *mut core::ffi::c_void);
        free(set as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn qualifier_set_QueryInterface(
    iface: *mut IWbemQualifierSet,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut set: *mut qualifier_set = impl_from_IWbemQualifierSet(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWbemQualifierSet)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*set).IWbemQualifierSet_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IWbemQualifierSet_AddRef(iface);
    return S_OK;
}

unsafe extern "C" fn create_qualifier_enum(
    mut ns: wbm_namespace,
    mut class: *const WCHAR,
    mut member: *const WCHAR,
    mut name: *const WCHAR,
    mut iter: *mut *mut IEnumWbemClassObject,
) -> HRESULT {
    static fmtW: [WCHAR; 74] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x005F, 0x005F, 0x0051, 0x0055, 0x0041, 0x004C,
    0x0049, 0x0046, 0x0049, 0x0045, 0x0052, 0x0053, 0x0020, 0x0057, 0x0048, 0x0045,
    0x0052, 0x0045, 0x0020, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x003D, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x004D, 0x0065,
    0x006D, 0x0062, 0x0065, 0x0072, 0x003D, 0x0027, 0x0025, 0x0073, 0x0027, 0x0020,
    0x0041, 0x004E, 0x0044, 0x0020, 0x004E, 0x0061, 0x006D, 0x0065, 0x003D, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0000,
];
    static fmt2W: [WCHAR; 60] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x005F, 0x005F, 0x0051, 0x0055, 0x0041, 0x004C,
    0x0049, 0x0046, 0x0049, 0x0045, 0x0052, 0x0053, 0x0020, 0x0057, 0x0048, 0x0045,
    0x0052, 0x0045, 0x0020, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x003D, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x004D, 0x0065,
    0x006D, 0x0062, 0x0065, 0x0072, 0x003D, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
    static fmt3W: [WCHAR; 44] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x005F, 0x005F, 0x0051, 0x0055, 0x0041, 0x004C,
    0x0049, 0x0046, 0x0049, 0x0045, 0x0052, 0x0053, 0x0020, 0x0057, 0x0048, 0x0045,
    0x0052, 0x0045, 0x0020, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x003D, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0000,
];
    let mut query: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: core::ffi::c_int = 0;

    if !member.is_null() && !name.is_null() {
        len = lstrlenW(class) + lstrlenW(member) + lstrlenW(name) + ARRAY_SIZE!(fmtW) as core::ffi::c_int;
        query = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if query.is_null() {
            return E_OUTOFMEMORY;
        }
        swprintf(
            query,
            len as usize,
            core::ptr::addr_of!(fmtW) as *const WCHAR,
            class,
            member,
            name,
        );
    } else if !member.is_null() {
        len = lstrlenW(class) + lstrlenW(member) + ARRAY_SIZE!(fmt2W) as core::ffi::c_int;
        query = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if query.is_null() {
            return E_OUTOFMEMORY;
        }
        swprintf(
            query,
            len as usize,
            core::ptr::addr_of!(fmt2W) as *const WCHAR,
            class,
            member,
        );
    } else {
        len = lstrlenW(class) + ARRAY_SIZE!(fmt3W) as core::ffi::c_int;
        query = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if query.is_null() {
            return E_OUTOFMEMORY;
        }
        swprintf(
            query,
            len as usize,
            core::ptr::addr_of!(fmt3W) as *const WCHAR,
            class,
        );
    }

    hr = exec_query(ns, query, iter);
    free(query as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn get_qualifier_value(
    mut ns: wbm_namespace,
    mut class: *const WCHAR,
    mut member: *const WCHAR,
    mut name: *const WCHAR,
    mut val: *mut VARIANT,
    mut flavor: *mut LONG,
) -> HRESULT {
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = create_qualifier_enum(ns, class, member, name, &raw mut iter);
    if hr < 0 {
        return hr;
    }

    hr = create_class_object(ns, core::ptr::null(), iter, 0, core::ptr::null_mut(), &raw mut obj);
    IEnumWbemClassObject_Release(iter);
    if hr < 0 {
        return hr;
    }

    'done: {
        if !flavor.is_null() {
            hr = IWbemClassObject_Get(
                obj,
                RUSTCONV_WSTR_801A8B51C550.as_ptr(),
                0,
                &raw mut var,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if hr != S_OK {
                break 'done;
            }
            *flavor = V_I4!(&raw mut var);
        }
        hr = IWbemClassObject_Get(
            obj,
            RUSTCONV_WSTR_D47D43486FD2.as_ptr(),
            0,
            &raw mut var,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if hr != S_OK {
            break 'done;
        }
        match V_UI4!(&raw mut var) {
            CIM_STRING => {
                hr = IWbemClassObject_Get(
                    obj,
                    RUSTCONV_WSTR_86C888520A4C.as_ptr(),
                    0,
                    val,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            CIM_SINT32 => {
                hr = IWbemClassObject_Get(
                    obj,
                    RUSTCONV_WSTR_82A2C3123201.as_ptr(),
                    0,
                    val,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            CIM_BOOLEAN => {
                hr = IWbemClassObject_Get(
                    obj,
                    RUSTCONV_WSTR_82A475F0508D.as_ptr(),
                    0,
                    val,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            _ => {
                ERR!("unhandled type %lu\n", V_UI4!(&raw mut var));
            }
        }
    }

    IWbemClassObject_Release(obj);
    return hr;
}

unsafe extern "system" fn qualifier_set_Get(
    iface: *mut IWbemQualifierSet,
    wszName: LPCWSTR,
    lFlags: LONG,
    pVal: *mut VARIANT,
    plFlavor: *mut LONG,
) -> HRESULT {
    let set: *mut qualifier_set = impl_from_IWbemQualifierSet(iface);

    TRACE!(
        "%p, %s, %#lx, %p, %p\n",
        iface,
        debugstr_w(wszName as *const WCHAR),
        lFlags,
        pVal,
        plFlavor
    );
    if lFlags != 0 {
        FIXME!("flags %#lx not supported\n", lFlags);
        return E_NOTIMPL;
    }
    return get_qualifier_value(
        (*set).ns,
        (*set).class,
        (*set).member,
        wszName as *const WCHAR,
        pVal,
        plFlavor,
    );
}
unsafe extern "system" fn qualifier_set_Put(
    iface: *mut IWbemQualifierSet,
    wszName: LPCWSTR,
    pVal: *mut VARIANT,
    lFlavor: LONG,
) -> HRESULT {
    // FIXME( "%p, %s, %p, %ld\n", iface, debugstr_w(wszName), pVal, lFlavor );
    E_NOTIMPL
}
unsafe extern "system" fn qualifier_set_Delete(
    iface: *mut IWbemQualifierSet,
    wszName: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s\n", iface, debugstr_w(wszName));
    E_NOTIMPL
}

unsafe extern "system" fn qualifier_set_GetNames(
    iface: *mut IWbemQualifierSet,
    lFlags: LONG,
    pNames: *mut *mut SAFEARRAY,
) -> HRESULT {
    let set: *mut qualifier_set = impl_from_IWbemQualifierSet(iface);
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("%p, %#lx, %p\n", iface, lFlags, pNames);
    if lFlags != 0 {
        FIXME!("flags %#lx not supported\n", lFlags);
        return E_NOTIMPL;
    }

    hr = create_qualifier_enum(
        (*set).ns,
        (*set).class,
        (*set).member,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(iter),
    );
    if hr < 0 {
        return hr;
    }

    hr = create_class_object(
        (*set).ns,
        core::ptr::null_mut(),
        iter,
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(obj),
    );
    IEnumWbemClassObject_Release(iter);
    if hr < 0 {
        return hr;
    }

    hr = IWbemClassObject_GetNames(
        obj,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        pNames,
    );
    IWbemClassObject_Release(obj);
    return hr;
}
unsafe extern "system" fn qualifier_set_BeginEnumeration(
    iface: *mut IWbemQualifierSet,
    lFlags: LONG,
) -> HRESULT {
    // FIXME( "%p, %#lx\n", iface, lFlags );
    E_NOTIMPL
}
unsafe extern "system" fn qualifier_set_Next(
    iface: *mut IWbemQualifierSet,
    lFlags: LONG,
    pstrName: *mut BSTR,
    pVal: *mut VARIANT,
    plFlavor: *mut LONG,
) -> HRESULT {
    // FIXME( "%p, %#lx, %p, %p, %p\n", iface, lFlags, pstrName, pVal, plFlavor );
    E_NOTIMPL
}
unsafe extern "system" fn qualifier_set_EndEnumeration(
    iface: *mut IWbemQualifierSet,
) -> HRESULT {
    // FIXME("%p\n", iface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn WbemQualifierSet_create(
    mut ns: wbm_namespace,
    mut class: *const WCHAR,
    mut member: *const WCHAR,
    mut ppObj: *mut LPVOID,
) -> HRESULT {
    let mut set: *mut qualifier_set = core::ptr::null_mut::<qualifier_set>();
    set = malloc(core::mem::size_of::<qualifier_set>() as usize) as *mut qualifier_set;
    if set.is_null() {
        return E_OUTOFMEMORY;
    }
    (*set).IWbemQualifierSet_iface.lpVtbl = &raw const qualifier_set_vtbl;
    (*set).class = wcsdup(class) as *mut WCHAR;
    if (*set).class.is_null() {
        free(set as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    if member.is_null() {
        (*set).member = core::ptr::null_mut::<WCHAR>();
    } else {
        (*set).member = wcsdup(member) as *mut WCHAR;
        if (*set).member.is_null() {
            free((*set).class as *mut core::ffi::c_void);
            free(set as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }
    (*set).ns = ns;
    (*set).refs = 1;
    *ppObj = &raw mut (*set).IWbemQualifierSet_iface as LPVOID;
    return S_OK;
}

// COM vtable tables — generated from qualifier.c by vtbl_gen.py
/// qualifier.c:262 `static const IWbemQualifierSetVtbl qualifier_set_vtbl`  (slot order: rust:types_amd64.rs)
pub static qualifier_set_vtbl: IWbemQualifierSetVtbl = IWbemQualifierSetVtbl {
    QueryInterface: Some(qualifier_set_QueryInterface),
    AddRef: Some(qualifier_set_AddRef),
    Release: Some(qualifier_set_Release),
    Get: Some(qualifier_set_Get),
    Put: Some(qualifier_set_Put),
    Delete: Some(qualifier_set_Delete),
    GetNames: Some(qualifier_set_GetNames),
    BeginEnumeration: Some(qualifier_set_BeginEnumeration),
    Next: Some(qualifier_set_Next),
    EndEnumeration: Some(qualifier_set_EndEnumeration),
};
