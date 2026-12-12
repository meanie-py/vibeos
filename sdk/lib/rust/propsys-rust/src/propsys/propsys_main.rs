use crate::propsys::propstore::PropertyStore_CreateInstance;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_FF65F7182CB1: [u16; 51] = [
    0x007Bu16, 0x0025, 0x0030, 0x0038, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058,
    0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058,
    0x0025, 0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025,
    0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032,
    0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x007D,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut InMemoryPropertyStoreFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const InMemoryPropertyStoreFactoryVtbl,
    }
};

static mut propsys: IPropertySystem = unsafe {
    IPropertySystem {
        lpVtbl: &raw const propsysvtbl,
    }
};

static mut hex2bin: [BYTE; 103] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    2 as ::core::ffi::c_int as BYTE,
    3 as ::core::ffi::c_int as BYTE,
    4 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    6 as ::core::ffi::c_int as BYTE,
    7 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    9 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
];

// WINE_DEFAULT_DEBUG_CHANNEL(propsys): debug-channel macro, expanded by the crate's debug-channel setup; no declaration emitted here.

// static const IClassFactoryVtbl InMemoryPropertyStoreFactoryVtbl: COM vtable, generated by vtbl_gen.py (skipped).
// static const IPropertySystemVtbl propsysvtbl: COM vtable, generated by vtbl_gen.py (skipped).

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, fLock);
    S_OK
}
unsafe extern "system" fn InMemoryPropertyStoreFactory_CreateInstance(iface: *mut IClassFactory, outer: *mut IUnknown, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return PropertyStore_CreateInstance(outer, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(CLSID_InMemoryPropertyStore), rclsid) != false {
        TRACE!("(CLSID_InMemoryPropertyStore %s %p)\n", debugstr_guid(riid), ppv);
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(InMemoryPropertyStoreFactory), riid, ppv);
    }
    // wine-11.x: CLSID_PropertySystem is creatable
    if IsEqualGUID!(core::ptr::addr_of!(CLSID_PropertySystem), rclsid) != false {
        TRACE!("(CLSID_PropertySystem %s %p)\n", debugstr_guid(riid), ppv);
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(PropertySystemFactory), riid, ppv);
    }

    FIXME!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

unsafe extern "system" fn propsys_factory_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut LPVOID,
) -> HRESULT {
    TRACE!("%p, %p, %s, %p\n", iface, outer, debugstr_guid(iid), out);

    *out = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    return IPropertySystem_QueryInterface(core::ptr::addr_of_mut!(propsys), iid, out);
}

pub static PropertySystemFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(propsys_factory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

static mut PropertySystemFactory: IClassFactory = IClassFactory { lpVtbl: &raw const PropertySystemFactoryVtbl };
unsafe extern "system" fn propsys_QueryInterface(
    iface: *mut IPropertySystem,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", iface, debugstr_guid(riid), obj);
    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IPropertySystem)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IPropertySystem_AddRef(iface);
        return S_OK;
    }

    FIXME!("%s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn propsys_AddRef(iface: *mut IPropertySystem) -> ULONG {
    2
}
unsafe extern "system" fn propsys_Release(iface: *mut IPropertySystem) -> ULONG {
    1
}

unsafe extern "system" fn propsys_GetPropertyDescription(
    iface: *mut IPropertySystem,
    propkey: REFPROPERTYKEY,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut desc: *mut IPropertyDescription = core::ptr::null_mut();

    TRACE!("(%p, %p, %s, %p)\n", iface, propkey, debugstr_guid(riid), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();
    let hr = propdesc_get_by_key(propkey, &mut desc);
    if hr < 0 {
        FIXME!("propkey not found %s\n", debugstr_guid(&(*propkey).fmtid));
        return hr;
    }

    let hr = propdesc_QueryInterface(desc, riid, ppv);
    propdesc_Release(desc);
    return hr;
}
unsafe extern "system" fn propsys_GetPropertyDescriptionByName(
    iface: *mut IPropertySystem,
    canonical_name: LPCWSTR,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut desc: *mut IPropertyDescription = core::ptr::null_mut();

    TRACE!("(%p, %s, %s, %p)\n", iface, debugstr_w(canonical_name), debugstr_guid(riid), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();
    let hr = propdesc_get_by_name(canonical_name, &mut desc);
    if hr < 0 {
        FIXME!("canonical_name not found %s\n", debugstr_w(canonical_name));
        return hr;
    }
    let hr = propdesc_QueryInterface(desc, riid, ppv);
    propdesc_Release(desc);
    return hr;
}

unsafe extern "system" fn propsys_GetPropertyDescriptionListFromString(
    iface: *mut IPropertySystem,
    proplist: LPCWSTR,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    return PSGetPropertyDescriptionListFromString(proplist, riid, ppv);
}
unsafe extern "system" fn propsys_EnumeratePropertyDescriptions(
    iface: *mut IPropertySystem,
    filter: PROPDESC_ENUMFILTER,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%d %s %p: stub\n", filter, debugstr_guid(riid), ppv);
    E_NOTIMPL
}
unsafe extern "system" fn propsys_FormatForDisplay(
    iface: *mut IPropertySystem,
    key: REFPROPERTYKEY,
    propvar: REFPROPVARIANT,
    flags: PROPDESC_FORMAT_FLAGS,
    dest: LPWSTR,
    destlen: DWORD,
) -> HRESULT {
    // FIXME("%p %p %x %p %ld: stub\n", key, propvar, flags, dest, destlen);
    E_NOTIMPL
}
unsafe extern "system" fn propsys_FormatForDisplayAlloc(
    iface: *mut IPropertySystem,
    key: REFPROPERTYKEY,
    propvar: REFPROPVARIANT,
    flags: PROPDESC_FORMAT_FLAGS,
    text: *mut LPWSTR,
) -> HRESULT {
    // FIXME("%p %p %x %p: stub\n", key, propvar, flags, text);
    E_NOTIMPL
}
unsafe extern "system" fn propsys_RegisterPropertySchema(iface: *mut IPropertySystem, path: LPCWSTR) -> HRESULT {
    return PSRegisterPropertySchema(path as PCWSTR);
}

unsafe extern "system" fn propsys_UnregisterPropertySchema(iface: *mut IPropertySystem, path: LPCWSTR) -> HRESULT {
    return PSUnregisterPropertySchema(path as PCWSTR);
}

unsafe extern "system" fn propsys_RefreshPropertySchema(iface: *mut IPropertySystem) -> HRESULT {
    return PSRefreshPropertySchema();
}

#[no_mangle]
pub unsafe extern "system" fn PSGetPropertySystem(riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    return IPropertySystem_QueryInterface(core::ptr::addr_of_mut!(propsys), riid, obj);
}

#[no_mangle]
pub unsafe extern "system" fn PSRegisterPropertySchema(path: PCWSTR) -> HRESULT {
    // FIXME("%s stub\n", debugstr_w(path));
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn PSUnregisterPropertySchema(path: PCWSTR) -> HRESULT {
    // FIXME("%s stub\n", debugstr_w(path));
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn PSGetPropertyDescription(
    propkey: REFPROPERTYKEY,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("%p, %p, %p\n", propkey, riid, ppv);
    // wine-11.x: answered by the system property table, through the property system
    // (10.0 was an E_NOTIMPL stub). propsys is a static object, so QueryInterface/Release
    // around the call are reference no-ops and the method is called directly.
    return propsys_GetPropertyDescription(core::ptr::addr_of_mut!(propsys), propkey, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn PSGetNameFromPropertyKey(key: REFPROPERTYKEY, name: *mut LPWSTR) -> HRESULT {
    let mut desc: *mut c_void = core::ptr::null_mut();

    TRACE!("(%p, %p)\n", key, name);
    let mut hr = propsys_GetPropertyDescription(
        core::ptr::addr_of_mut!(propsys),
        key,
        core::ptr::addr_of!(IID_IPropertyDescription),
        &mut desc,
    );
    if hr >= 0 {
        hr = propdesc_GetCanonicalName(desc as *mut IPropertyDescription, name);
        propdesc_Release(desc as *mut IPropertyDescription);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn PSGetPropertyDescriptionListFromString(
    proplist: LPCWSTR,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%s, %p, %p\n", debugstr_w(proplist), riid, ppv);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn PSGetPropertyKeyFromName(
    name: PCWSTR,
    key: *mut PROPERTYKEY,
) -> HRESULT {
    let mut desc: *mut c_void = core::ptr::null_mut();

    TRACE!("%s, %p\n", debugstr_w(name), key);
    let mut hr = propsys_GetPropertyDescriptionByName(
        core::ptr::addr_of_mut!(propsys),
        name,
        core::ptr::addr_of!(IID_IPropertyDescription),
        &mut desc,
    );
    if hr >= 0 {
        hr = propdesc_GetPropertyKey(desc as *mut IPropertyDescription, key);
        propdesc_Release(desc as *mut IPropertyDescription);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn PSRefreshPropertySchema() -> HRESULT {
    // FIXME("\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn PSStringFromPropertyKey(pkey: *const PROPERTYKEY, psz: LPWSTR, mut cch: UINT) -> HRESULT {
    let mut pidW: [WCHAR; (PKEY_PIDSTR_MAX + 1) as _] = [0; (PKEY_PIDSTR_MAX + 1) as _];
    let mut p: LPWSTR = psz;
    let mut len: i32 = 0;

    if psz.is_null() {
        return E_POINTER;
    }

    /* GUIDSTRING_MAX accounts for null terminator, +1 for space character. */
    if cch <= (GUIDSTRING_MAX + 1) as UINT {
        return E_NOT_SUFFICIENT_BUFFER;
    }

    if pkey.is_null() {
        *psz.offset(0 as isize) = 0 as WCHAR;
        return E_NOT_SUFFICIENT_BUFFER;
    }

    swprintf(
        psz,
        (cch) as _,
        RUSTCONV_WSTR_FF65F7182CB1.as_ptr(),
        (*pkey).fmtid.Data1,
        (*pkey).fmtid.Data2 as i32,
        (*pkey).fmtid.Data3 as i32,
        (*pkey).fmtid.Data4[0 as usize] as i32,
        (*pkey).fmtid.Data4[1 as usize] as i32,
        (*pkey).fmtid.Data4[2 as usize] as i32,
        (*pkey).fmtid.Data4[3 as usize] as i32,
        (*pkey).fmtid.Data4[4 as usize] as i32,
        (*pkey).fmtid.Data4[5 as usize] as i32,
        (*pkey).fmtid.Data4[6 as usize] as i32,
        (*pkey).fmtid.Data4[7 as usize] as i32,
    );

    /* Overwrite the null terminator with the space character. */
    p = p.offset((GUIDSTRING_MAX - 1) as isize);
    let fresh0 = p;
    p = p.offset(1);
    *fresh0 = ' ' as WCHAR;
    cch = cch.wrapping_sub((GUIDSTRING_MAX - 1 + 1) as UINT);

    len = swprintf(pidW.as_mut_ptr(), (ARRAY_SIZE!(pidW)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), (*pkey).pid);

    if cch >= (len + 1) as UINT {
        lstrcpyW(p, pidW.as_mut_ptr() as LPCWSTR);
        return S_OK;
    } else {
        let mut ptr: *mut WCHAR = pidW.as_mut_ptr().offset((len - 1) as isize);

        *psz.offset(0 as isize) = 0 as WCHAR;
        let fresh1 = p;
        p = p.offset(1);
        *fresh1 = 0 as WCHAR;
        cch = cch.wrapping_sub(1);

        /* Replicate a quirk of the native implementation where the contents
         * of the property ID string are written backwards to the output
         * buffer, skipping the rightmost digit. */
        if cch != 0 {
            ptr = ptr.offset(-1);
            loop {
                let fresh2 = cch;
                cch = cch.wrapping_sub(1);
                if fresh2 == 0 {
                    break;
                }
                let fresh3 = ptr;
                ptr = ptr.offset(-1);
                let fresh4 = p;
                p = p.offset(1);
                *fresh4 = *fresh3;
            }
        }

        return E_NOT_SUFFICIENT_BUFFER;
    }
}

unsafe extern "C" fn validate_indices(s: LPCWSTR, min: ::core::ffi::c_int, max: ::core::ffi::c_int) -> BOOL {
    let mut i: ::core::ffi::c_int;
    i = min;
    while i <= max {
        if *s.offset(i as isize) == 0 {
            return (FALSE) as BOOL;
        }
        if i == 0 {
            if *s.offset(i as isize) as ::core::ffi::c_int != '{' as ::core::ffi::c_int {
                return (FALSE) as BOOL;
            }
        } else if i == 9 || i == 14 || i == 19 || i == 24 {
            if *s.offset(i as isize) as ::core::ffi::c_int != '-' as ::core::ffi::c_int {
                return (FALSE) as BOOL;
            }
        } else if i == 37 {
            if *s.offset(i as isize) as ::core::ffi::c_int != '}' as ::core::ffi::c_int {
                return (FALSE) as BOOL;
            }
        } else {
            if *s.offset(i as isize) as ::core::ffi::c_int > 'f' as ::core::ffi::c_int
                || (hex2bin[*s.offset(i as isize) as usize] == 0
                    && *s.offset(i as isize) as ::core::ffi::c_int != '0' as ::core::ffi::c_int)
            {
                return (FALSE) as BOOL;
            }
        }
        i += 1;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn string_to_guid(s: LPCWSTR, id: LPGUID) -> BOOL {
    if validate_indices(s, 0, 8) == 0 { return (FALSE) as BOOL; }
    (*id).Data1 = ((hex2bin[*s.offset(1 as isize) as usize] as ::core::ffi::c_int) << 28
        | (hex2bin[*s.offset(2 as isize) as usize] as ::core::ffi::c_int) << 24
        | (hex2bin[*s.offset(3 as isize) as usize] as ::core::ffi::c_int) << 20
        | (hex2bin[*s.offset(4 as isize) as usize] as ::core::ffi::c_int) << 16
        | (hex2bin[*s.offset(5 as isize) as usize] as ::core::ffi::c_int) << 12
        | (hex2bin[*s.offset(6 as isize) as usize] as ::core::ffi::c_int) << 8
        | (hex2bin[*s.offset(7 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(8 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uint;
    if validate_indices(s, 9, 14) == 0 { return (FALSE) as BOOL; }
    (*id).Data2 = ((hex2bin[*s.offset(10 as isize) as usize] as ::core::ffi::c_int) << 12
        | (hex2bin[*s.offset(11 as isize) as usize] as ::core::ffi::c_int) << 8
        | (hex2bin[*s.offset(12 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(13 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_ushort;
    if validate_indices(s, 15, 19) == 0 { return (FALSE) as BOOL; }
    (*id).Data3 = ((hex2bin[*s.offset(15 as isize) as usize] as ::core::ffi::c_int) << 12
        | (hex2bin[*s.offset(16 as isize) as usize] as ::core::ffi::c_int) << 8
        | (hex2bin[*s.offset(17 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(18 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_ushort;
    if validate_indices(s, 20, 21) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[0 as usize] = ((hex2bin[*s.offset(20 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(21 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 22, 24) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[1 as usize] = ((hex2bin[*s.offset(22 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(23 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 25, 26) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[2 as usize] = ((hex2bin[*s.offset(25 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(26 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 27, 28) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[3 as usize] = ((hex2bin[*s.offset(27 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(28 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 29, 30) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[4 as usize] = ((hex2bin[*s.offset(29 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(30 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 31, 32) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[5 as usize] = ((hex2bin[*s.offset(31 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(32 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 33, 34) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[6 as usize] = ((hex2bin[*s.offset(33 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(34 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if validate_indices(s, 35, 37) == 0 { return (FALSE) as BOOL; }
    (*id).Data4[7 as usize] = ((hex2bin[*s.offset(35 as isize) as usize] as ::core::ffi::c_int) << 4
        | hex2bin[*s.offset(36 as isize) as usize] as ::core::ffi::c_int) as ::core::ffi::c_uchar;

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn PSPropertyKeyFromString(
    mut pszString: LPCWSTR,
    mut pkey: *mut PROPERTYKEY,
) -> HRESULT {
    let mut has_minus: BOOL = (FALSE as i32);
    let mut has_comma: BOOL = (FALSE as i32);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/propsys/propsys_main.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"PSPropertyKeyFromString\0" as *const u8 as *const ::core::ffi::c_char,
            393 as ::core::ffi::c_int,
            b"(%s, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_w(pszString as *const WCHAR),
            pkey,
        );
    }
    if pszString.is_null() || pkey.is_null() {
        return E_POINTER;
    }
    memset(
        pkey as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<PROPERTYKEY>() as size_t,
    );
    if string_to_guid(pszString, &raw mut (*pkey).fmtid) == 0 {
        return E_INVALIDARG;
    }
    pszString = pszString.offset((GUIDSTRING_MAX - 1) as isize);
    if *pszString == 0 {
        return E_INVALIDARG;
    }
    while *pszString as ::core::ffi::c_int == ' ' as i32
        || *pszString as ::core::ffi::c_int == ',' as i32
    {
        if *pszString as ::core::ffi::c_int == ',' as i32 {
            if has_comma != 0 {
                return S_OK;
            } else {
                has_comma = (TRUE as i32);
            }
        }
        pszString = pszString.offset(1);
    }
    if *pszString == 0 {
        return E_INVALIDARG;
    }
    if has_comma != 0 {
        if *pszString as ::core::ffi::c_int == '-' as i32 {
            has_minus = (TRUE as i32);
            pszString = pszString.offset(1);
        }
    } else {
        if *pszString as ::core::ffi::c_int == '-' as i32 {
            pszString = pszString.offset(1);
        }
        while *pszString as ::core::ffi::c_int == ' ' as i32 {
            pszString = pszString.offset(1);
        }
        if *pszString as ::core::ffi::c_int == '-' as i32 {
            has_minus = (TRUE as i32);
            pszString = pszString.offset(1);
        }
        while *pszString as ::core::ffi::c_int == ' ' as i32 {
            pszString = pszString.offset(1);
        }
    }
    while '0' as i32 <= *pszString as ::core::ffi::c_int
        && *pszString as ::core::ffi::c_int <= '9' as i32
    {
        (*pkey).pid = (*pkey).pid.wrapping_mul(10 as DWORD);
        (*pkey).pid = (*pkey)
            .pid
            .wrapping_add((*pszString as ::core::ffi::c_int - '0' as i32) as DWORD);
        pszString = pszString.offset(1);
    }
    if has_minus != 0 {
        (*pkey).pid = (!(*pkey).pid).wrapping_add(1 as DWORD);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn PSCreateMemoryPropertyStore(
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/propsys/propsys_main.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"PSCreateMemoryPropertyStore\0" as *const u8 as *const ::core::ffi::c_char,
            473 as ::core::ffi::c_int,
            b"(%s, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_guid(riid as *const _GUID),
            ppv,
        );
    }
    return PropertyStore_CreateInstance(core::ptr::null_mut(), riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

// COM vtable tables — generated from propsys_main.c by vtbl_gen.py
/// propsys_main.c:85 `static const IClassFactoryVtbl InMemoryPropertyStoreFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InMemoryPropertyStoreFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(InMemoryPropertyStoreFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// propsys_main.c:187 `static const IPropertySystemVtbl propsysvtbl`  (slot order: rust:types_amd64.rs)
pub static propsysvtbl: IPropertySystemVtbl = IPropertySystemVtbl {
    QueryInterface: Some(propsys_QueryInterface),
    AddRef: Some(propsys_AddRef),
    Release: Some(propsys_Release),
    GetPropertyDescription: Some(propsys_GetPropertyDescription),
    GetPropertyDescriptionByName: Some(propsys_GetPropertyDescriptionByName),
    GetPropertyDescriptionListFromString: Some(propsys_GetPropertyDescriptionListFromString),
    EnumeratePropertyDescriptions: Some(propsys_EnumeratePropertyDescriptions),
    FormatForDisplay: Some(propsys_FormatForDisplay),
    FormatForDisplayAlloc: Some(propsys_FormatForDisplayAlloc),
    RegisterPropertySchema: Some(propsys_RegisterPropertySchema),
    UnregisterPropertySchema: Some(propsys_UnregisterPropertySchema),
    RefreshPropertySchema: Some(propsys_RefreshPropertySchema),
};

// ---- wine-11.x: IPropertyDescription over a small table of system properties ----

/// `L"..."` of an ASCII literal, NUL-terminated, at compile time.
macro_rules! ascii_wide {
    ($s:literal) => {{
        const S: &[u8] = $s.as_bytes();
        const W: [u16; S.len() + 1] = {
            let mut w = [0u16; S.len() + 1];
            let mut i = 0;
            while i < S.len() {
                w[i] = S[i] as u16;
                i += 1;
            }
            w
        };
        W
    }};
}

#[repr(C)]
struct property_description {
    IPropertyDescription_iface: IPropertyDescription,
    ref_: LONG,

    key: PROPERTYKEY,
    type_: VARTYPE,
    type_flags: PROPDESC_TYPE_FLAGS,
    /// The C wcsdup()s the table's name; the table is static and the name is never written,
    /// so this points at it instead (nothing to free, no allocation to fail).
    canonical_name: *const WCHAR,
}

#[inline]
unsafe fn impl_from_IPropertyDescription(iface: *mut IPropertyDescription) -> *mut property_description {
    // IPropertyDescription_iface is the first field
    iface as *mut property_description
}

unsafe extern "system" fn propdesc_QueryInterface(
    iface: *mut IPropertyDescription,
    iid: *const IID,
    out: *mut *mut c_void,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", iface, debugstr_guid(iid), out);
    *out = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), iid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IPropertyDescription), iid) != false
    {
        *out = iface as *mut c_void;
        IUnknown_AddRef(iface as *mut IUnknown);
        return S_OK;
    }

    FIXME!("%s not implemented\n", debugstr_guid(iid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn propdesc_AddRef(iface: *mut IPropertyDescription) -> ULONG {
    let propdesc = impl_from_IPropertyDescription(iface);
    TRACE!("(%p)\n", iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*propdesc).ref_)) as ULONG;
}

unsafe extern "system" fn propdesc_Release(iface: *mut IPropertyDescription) -> ULONG {
    let propdesc = impl_from_IPropertyDescription(iface);

    TRACE!("(%p)\n", iface);
    let ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*propdesc).ref_)) as ULONG;
    if ref_ == 0 {
        heap_free(propdesc as *mut c_void);
    }
    return ref_;
}

unsafe extern "system" fn propdesc_GetPropertyKey(iface: *mut IPropertyDescription, pkey: *mut PROPERTYKEY) -> HRESULT {
    let propdesc = impl_from_IPropertyDescription(iface);

    TRACE!("(%p, %p)\n", iface, pkey);
    *pkey = core::ptr::read(core::ptr::addr_of!((*propdesc).key));
    return S_OK;
}

unsafe extern "system" fn propdesc_GetCanonicalName(iface: *mut IPropertyDescription, name: *mut LPWSTR) -> HRESULT {
    let propdesc = impl_from_IPropertyDescription(iface);

    TRACE!("(%p, %p)\n", iface, name);
    let len = wcslen((*propdesc).canonical_name) as usize + 1;
    *name = CoTaskMemAlloc((len * core::mem::size_of::<WCHAR>()) as _) as LPWSTR;
    if (*name).is_null() {
        return E_OUTOFMEMORY;
    }
    core::ptr::copy_nonoverlapping((*propdesc).canonical_name, *name, len);
    return S_OK;
}

unsafe extern "system" fn propdesc_GetPropertyType(iface: *mut IPropertyDescription, vt: *mut VARTYPE) -> HRESULT {
    let propdesc = impl_from_IPropertyDescription(iface);

    TRACE!("(%p, %p)\n", iface, vt);
    *vt = (*propdesc).type_;
    return S_OK;
}

unsafe extern "system" fn propdesc_GetDisplayName(iface: *mut IPropertyDescription, name: *mut LPWSTR) -> HRESULT {
    FIXME!("(%p, %p) semi-stub!\n", iface, name);
    return propdesc_GetCanonicalName(iface, name);
}

unsafe extern "system" fn propdesc_GetEditInvitation(iface: *mut IPropertyDescription, invite: *mut LPWSTR) -> HRESULT {
    FIXME!("(%p, %p) stub!\n", iface, invite);
    return E_NOTIMPL;
}

unsafe extern "system" fn propdesc_GetTypeFlags(
    iface: *mut IPropertyDescription,
    mask: PROPDESC_TYPE_FLAGS,
    flags: *mut PROPDESC_TYPE_FLAGS,
) -> HRESULT {
    let propdesc = impl_from_IPropertyDescription(iface);

    TRACE!("(%p, %#x, %p)\n", iface, mask, flags);
    *flags = mask & (*propdesc).type_flags;
    return S_OK;
}

macro_rules! propdesc_stub {
    ($name:ident ( $($arg:ident : $ty:ty),* ) $fmt:literal) => {
        unsafe extern "system" fn $name(iface: *mut IPropertyDescription, $($arg: $ty),*) -> HRESULT {
            FIXME!($fmt, iface $(, $arg)*);
            return E_NOTIMPL;
        }
    };
}

propdesc_stub!(propdesc_GetViewFlags(flags: *mut PROPDESC_VIEW_FLAGS) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetDefaultColumnWidth(chars: *mut UINT) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetDisplayType(type_: *mut PROPDESC_DISPLAYTYPE) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetColumnState(flags: *mut SHCOLSTATEF) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetGroupingRange(range: *mut PROPDESC_GROUPING_RANGE) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetRelativeDescriptionType(type_: *mut PROPDESC_RELATIVEDESCRIPTION_TYPE) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetRelativeDescription(propvar1: *const PROPVARIANT, propvar2: *const PROPVARIANT, desc1: *mut LPWSTR, desc2: *mut LPWSTR) "(%p, %p, %p, %p, %p) stub!\n");
propdesc_stub!(propdesc_GetSortDescription(psd: *mut PROPDESC_SORTDESCRIPTION) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetSortDescriptionLabel(descending: BOOL, desc: *mut LPWSTR) "(%p, %d, %p) stub!\n");
propdesc_stub!(propdesc_GetAggregationType(type_: *mut PROPDESC_AGGREGATION_TYPE) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_GetConditionType(cond_type: *mut PROPDESC_CONDITION_TYPE, op_default: *mut CONDITION_OPERATION) "(%p, %p, %p) stub!\n");
propdesc_stub!(propdesc_CoerceToCanonicalValue(propvar: *mut PROPVARIANT) "(%p, %p) stub!\n");
propdesc_stub!(propdesc_FormatForDisplay(propvar: *const PROPVARIANT, flags: PROPDESC_FORMAT_FLAGS, display: *mut LPWSTR) "(%p, %p, %#x, %p) stub!\n");
propdesc_stub!(propdesc_IsValueCanonical(propvar: *const PROPVARIANT) "(%p, %p) stub!\n");

unsafe extern "system" fn propdesc_GetEnumTypeList(
    iface: *mut IPropertyDescription,
    riid: *const IID,
    out: *mut *mut c_void,
) -> HRESULT {
    FIXME!("(%p, %s, %p) stub!\n", iface, debugstr_guid(riid), out);
    *out = core::ptr::null_mut();
    return E_NOTIMPL;
}

static property_description_vtbl: IPropertyDescriptionVtbl = IPropertyDescriptionVtbl {
    QueryInterface: Some(propdesc_QueryInterface),
    AddRef: Some(propdesc_AddRef),
    Release: Some(propdesc_Release),
    GetPropertyKey: Some(propdesc_GetPropertyKey),
    GetCanonicalName: Some(propdesc_GetCanonicalName),
    GetPropertyType: Some(propdesc_GetPropertyType),
    GetDisplayName: Some(propdesc_GetDisplayName),
    GetEditInvitation: Some(propdesc_GetEditInvitation),
    GetTypeFlags: Some(propdesc_GetTypeFlags),
    GetViewFlags: Some(propdesc_GetViewFlags),
    GetDefaultColumnWidth: Some(propdesc_GetDefaultColumnWidth),
    GetDisplayType: Some(propdesc_GetDisplayType),
    GetColumnState: Some(propdesc_GetColumnState),
    GetGroupingRange: Some(propdesc_GetGroupingRange),
    GetRelativeDescriptionType: Some(propdesc_GetRelativeDescriptionType),
    GetRelativeDescription: Some(propdesc_GetRelativeDescription),
    GetSortDescription: Some(propdesc_GetSortDescription),
    GetSortDescriptionLabel: Some(propdesc_GetSortDescriptionLabel),
    GetAggregationType: Some(propdesc_GetAggregationType),
    GetConditionType: Some(propdesc_GetConditionType),
    GetEnumTypeList: Some(propdesc_GetEnumTypeList),
    CoerceToCanonicalValue: Some(propdesc_CoerceToCanonicalValue),
    FormatForDisplay: Some(propdesc_FormatForDisplay),
    IsValueCanonical: Some(propdesc_IsValueCanonical),
};

struct SystemPropertyDescription {
    canonical_name: &'static [u16],
    key: &'static PROPERTYKEY,
    type_: VARTYPE,
}

// The keys' values, from propkey.h (wine-11.19). Wine takes them from its libuuid; ours holds
// 16-byte GUIDs only, so the ones the table needs live here.
static PKEY_Devices_ContainerId: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x8c7ed206, Data2: 0x3f8a, Data3: 0x4827, Data4: [0xb3, 0xab, 0xae, 0x9e, 0x1f, 0xae, 0xfc, 0x6c] },
    pid: 2,
};

static PKEY_Devices_InterfaceClassGuid: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x026e516e, Data2: 0xb814, Data3: 0x414b, Data4: [0x83, 0xcd, 0x85, 0x6d, 0x6f, 0xef, 0x48, 0x22] },
    pid: 4,
};

static PKEY_Devices_DeviceInstanceId: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x78c34fc8, Data2: 0x104a, Data3: 0x4aca, Data4: [0x9e, 0xa4, 0x52, 0x4d, 0x52, 0x99, 0x6e, 0x57] },
    pid: 256,
};

static PKEY_Devices_InterfaceEnabled: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x026e516e, Data2: 0xb814, Data3: 0x414b, Data4: [0x83, 0xcd, 0x85, 0x6d, 0x6f, 0xef, 0x48, 0x22] },
    pid: 3,
};

static PKEY_Devices_ClassGuid: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa45c254e, Data2: 0xdf1c, Data3: 0x4efd, Data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0] },
    pid: 10,
};

static PKEY_Devices_CompatibleIds: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa45c254e, Data2: 0xdf1c, Data3: 0x4efd, Data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0] },
    pid: 4,
};

static PKEY_Devices_DeviceCapabilities: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa45c254e, Data2: 0xdf1c, Data3: 0x4efd, Data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0] },
    pid: 17,
};

static PKEY_Devices_DeviceHasProblem: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x540b947e, Data2: 0x8b40, Data3: 0x45bc, Data4: [0xa8, 0xa2, 0x6a, 0x0b, 0x89, 0x4c, 0xbd, 0xa2] },
    pid: 6,
};

static PKEY_Devices_DeviceManufacturer: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa45c254e, Data2: 0xdf1c, Data3: 0x4efd, Data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0] },
    pid: 13,
};

static PKEY_Devices_HardwareIds: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa45c254e, Data2: 0xdf1c, Data3: 0x4efd, Data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0] },
    pid: 3,
};

static PKEY_Devices_Parent: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x4340a6c5, Data2: 0x93fa, Data3: 0x4706, Data4: [0x97, 0x2c, 0x7b, 0x64, 0x80, 0x08, 0xa5, 0xa7] },
    pid: 8,
};

static PKEY_ItemNameDisplay: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xb725f130, Data2: 0x47ef, Data3: 0x101a, Data4: [0xa5, 0xf1, 0x02, 0x60, 0x8c, 0x9e, 0xeb, 0xac] },
    pid: 10,
};

static PKEY_Devices_Category: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x78c34fc8, Data2: 0x104a, Data3: 0x4aca, Data4: [0x9e, 0xa4, 0x52, 0x4d, 0x52, 0x99, 0x6e, 0x57] },
    pid: 91,
};

static PKEY_Devices_CategoryIds: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x78c34fc8, Data2: 0x104a, Data3: 0x4aca, Data4: [0x9e, 0xa4, 0x52, 0x4d, 0x52, 0x99, 0x6e, 0x57] },
    pid: 90,
};

static PKEY_Devices_CategoryPlural: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x78c34fc8, Data2: 0x104a, Data3: 0x4aca, Data4: [0x9e, 0xa4, 0x52, 0x4d, 0x52, 0x99, 0x6e, 0x57] },
    pid: 92,
};

static PKEY_Devices_Connected: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x78c34fc8, Data2: 0x104a, Data3: 0x4aca, Data4: [0x9e, 0xa4, 0x52, 0x4d, 0x52, 0x99, 0x6e, 0x57] },
    pid: 55,
};

static PKEY_Devices_GlyphIcon: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x51236583, Data2: 0x0c4a, Data3: 0x4fe8, Data4: [0xb8, 0x1f, 0x16, 0x6a, 0xec, 0x13, 0xf5, 0x10] },
    pid: 123,
};

static PKEY_Devices_DevObjectType: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x13673f42, Data2: 0xa3d6, Data3: 0x49f6, Data4: [0xb4, 0xda, 0xae, 0x46, 0xe0, 0xc5, 0x23, 0x7c] },
    pid: 2,
};

static PKEY_DeviceInterface_Bluetooth_DeviceAddress: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x2bd67d8b, Data2: 0x8beb, Data3: 0x48d5, Data4: [0x87, 0xe0, 0x6c, 0xda, 0x34, 0x28, 0x04, 0x0a] },
    pid: 1,
};

static PKEY_Devices_Aep_AepId: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x3b2ce006, Data2: 0x5e61, Data3: 0x4fde, Data4: [0xba, 0xb8, 0x9b, 0x8a, 0xac, 0x9b, 0x26, 0xdf] },
    pid: 8,
};

static PKEY_Devices_Aep_ProtocolId: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x3b2ce006, Data2: 0x5e61, Data3: 0x4fde, Data4: [0xba, 0xb8, 0x9b, 0x8a, 0xac, 0x9b, 0x26, 0xdf] },
    pid: 5,
};

static PKEY_Devices_Aep_IsPaired: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa35996ab, Data2: 0x11cf, Data3: 0x4935, Data4: [0x8b, 0x61, 0xa6, 0x76, 0x10, 0x81, 0xec, 0xdf] },
    pid: 16,
};

static PKEY_Devices_Aep_IsConnected: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa35996ab, Data2: 0x11cf, Data3: 0x4935, Data4: [0x8b, 0x61, 0xa6, 0x76, 0x10, 0x81, 0xec, 0xdf] },
    pid: 7,
};

static PKEY_Devices_Aep_Bluetooth_Le_AddressType: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x995ef0b0, Data2: 0x7eb3, Data3: 0x4a8b, Data4: [0xb9, 0xce, 0x06, 0x8b, 0xb3, 0xf4, 0xaf, 0x69] },
    pid: 4,
};

static PKEY_Devices_Aep_DeviceAddress: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xa35996ab, Data2: 0x11cf, Data3: 0x4935, Data4: [0x8b, 0x61, 0xa6, 0x76, 0x10, 0x81, 0xec, 0xdf] },
    pid: 12,
};

static PKEY_Devices_AepContainer_IsPaired: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x0bba1ede, Data2: 0x7566, Data3: 0x4f47, Data4: [0x90, 0xec, 0x25, 0xfc, 0x56, 0x7c, 0xed, 0x2a] },
    pid: 4,
};

static PKEY_Devices_AepService_ProtocolId: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0xc9c141a9, Data2: 0x1b4c, Data3: 0x4f17, Data4: [0xa9, 0xd1, 0xf2, 0x98, 0x53, 0x8c, 0xad, 0xb8] },
    pid: 5,
};

static PKEY_Devices_ModelName: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x656a3bb3, Data2: 0xecc0, Data3: 0x43fd, Data4: [0x84, 0x77, 0x4a, 0xe0, 0x40, 0x4a, 0x96, 0xcd] },
    pid: 8194,
};

static PKEY_Devices_Manufacturer: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID { Data1: 0x656a3bb3, Data2: 0xecc0, Data3: 0x43fd, Data4: [0x84, 0x77, 0x4a, 0xe0, 0x40, 0x4a, 0x96, 0xcd] },
    pid: 8192,
};

/* It may be ideal to construct rb_trees for looking up property descriptions by name and key if this array gets large
 * enough. */
static system_properties: [SystemPropertyDescription; 29] = [
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.ContainerId"), key: &PKEY_Devices_ContainerId, type_: (VT_CLSID) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.InterfaceClassGuid"), key: &PKEY_Devices_InterfaceClassGuid, type_: (VT_CLSID) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.DeviceInstanceId"), key: &PKEY_Devices_DeviceInstanceId, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.InterfaceEnabled"), key: &PKEY_Devices_InterfaceEnabled, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.ClassGuid"), key: &PKEY_Devices_ClassGuid, type_: (VT_CLSID) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.CompatibleIds"), key: &PKEY_Devices_CompatibleIds, type_: (VT_VECTOR | VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.DeviceCapabilities"), key: &PKEY_Devices_DeviceCapabilities, type_: (VT_UI2) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.DeviceHasProblem"), key: &PKEY_Devices_DeviceHasProblem, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.DeviceManufacturer"), key: &PKEY_Devices_DeviceManufacturer, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.HardwareIds"), key: &PKEY_Devices_HardwareIds, type_: (VT_VECTOR | VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Parent"), key: &PKEY_Devices_Parent, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.ItemNameDisplay"), key: &PKEY_ItemNameDisplay, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Category"), key: &PKEY_Devices_Category, type_: (VT_VECTOR | VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.CategoryIds"), key: &PKEY_Devices_CategoryIds, type_: (VT_VECTOR | VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.CategoryPlural"), key: &PKEY_Devices_CategoryPlural, type_: (VT_VECTOR | VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Connected"), key: &PKEY_Devices_Connected, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.GlyphIcon"), key: &PKEY_Devices_GlyphIcon, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.DevObjectType"), key: &PKEY_Devices_DevObjectType, type_: (VT_UI4) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.DeviceInterface.Bluetooth.DeviceAddress"), key: &PKEY_DeviceInterface_Bluetooth_DeviceAddress, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.AepId"), key: &PKEY_Devices_Aep_AepId, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.ProtocolId"), key: &PKEY_Devices_Aep_ProtocolId, type_: (VT_CLSID) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.IsPaired"), key: &PKEY_Devices_Aep_IsPaired, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.IsConnected"), key: &PKEY_Devices_Aep_IsConnected, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.Bluetooth.Le.AddressType"), key: &PKEY_Devices_Aep_Bluetooth_Le_AddressType, type_: (VT_UI1) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Aep.DeviceAddress"), key: &PKEY_Devices_Aep_DeviceAddress, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.AepContainer.IsPaired"), key: &PKEY_Devices_AepContainer_IsPaired, type_: (VT_BOOL) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.AepService.ProtocolId"), key: &PKEY_Devices_AepService_ProtocolId, type_: (VT_CLSID) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.ModelName"), key: &PKEY_Devices_ModelName, type_: (VT_LPWSTR) as VARTYPE },
    SystemPropertyDescription { canonical_name: &ascii_wide!("System.Devices.Manufacturer"), key: &PKEY_Devices_Manufacturer, type_: (VT_LPWSTR) as VARTYPE },
];

unsafe fn propdesc_from_system_property(
    desc: &SystemPropertyDescription,
    out: *mut *mut IPropertyDescription,
) -> HRESULT {
    let propdesc = heap_alloc_zero(core::mem::size_of::<property_description>()) as *mut property_description;
    if propdesc.is_null() {
        return E_OUTOFMEMORY;
    }

    (*propdesc).IPropertyDescription_iface.lpVtbl = &property_description_vtbl;
    (*propdesc).canonical_name = desc.canonical_name.as_ptr();
    (*propdesc).key = core::ptr::read(desc.key);
    (*propdesc).type_ = desc.type_;
    (*propdesc).type_flags = PROPDESC_TYPE_FLAGS_PDTF_ISINNATE;
    if ((*propdesc).type_ as i32 & VT_VECTOR) != 0 {
        (*propdesc).type_flags |= PROPDESC_TYPE_FLAGS_PDTF_MULTIPLEVALUES;
    }
    (*propdesc).ref_ = 1;

    *out = core::ptr::addr_of_mut!((*propdesc).IPropertyDescription_iface);
    return S_OK;
}

unsafe fn propdesc_get_by_name(name: *const WCHAR, desc: *mut *mut IPropertyDescription) -> HRESULT {
    // wcscmp(name, canonical_name) == 0: same units, both NUL-terminated
    let len = wcslen(name) as usize + 1;
    let name = core::slice::from_raw_parts(name, len);
    for p in system_properties.iter() {
        if name == p.canonical_name {
            return propdesc_from_system_property(p, desc);
        }
    }
    return TYPE_E_ELEMENTNOTFOUND;
}

unsafe fn propdesc_get_by_key(key: *const PROPERTYKEY, desc: *mut *mut IPropertyDescription) -> HRESULT {
    for p in system_properties.iter() {
        if memcmp(
            key as *const c_void,
            p.key as *const PROPERTYKEY as *const c_void,
            core::mem::size_of::<PROPERTYKEY>(),
        ) == 0
        {
            return propdesc_from_system_property(p, desc);
        }
    }
    return TYPE_E_ELEMENTNOTFOUND;
}
