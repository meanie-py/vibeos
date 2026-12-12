use crate::devenum::createdevenum::create_filter_data;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0DBBE8F192E3: [u16; 13] = [
    0x0040u16, 0x0064, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x003A, 0x0064, 0x006D,
    0x006F, 0x003A, 0x0000,
];
pub static RUSTCONV_WSTR_23E0E3085920: [u16; 10] = [0x005Cu16, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_2FB49A1D5337: [u16; 12] = [
    0x0040u16, 0x0064, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x003A, 0x0063, 0x006D,
    0x003A, 0x0000,
];
pub static RUSTCONV_WSTR_609DD19583A5: [u16; 11] = [
    0x0046u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0044, 0x0061, 0x0074, 0x0061,
    0x0000,
];
pub static RUSTCONV_WSTR_6E342AB1A0F1: [u16; 7] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_91A09FAFC531: [u16; 12] = [
    0x0040u16, 0x0064, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x003A, 0x0073, 0x0077,
    0x003A, 0x0000,
];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B5B0A80B585D: [u16; 13] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_E866A870CC44: [u16; 40] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0041,
    0x0063, 0x0074, 0x0069, 0x0076, 0x0065, 0x004D, 0x006F, 0x0076, 0x0069, 0x0065,
    0x005C, 0x0064, 0x0065, 0x0076, 0x0065, 0x006E, 0x0075, 0x006D, 0x005C, 0x0000,
];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(devenum): debug-channel macro, handled by the DPRINT!/ERR!/WARN! macros in the crate.

#[repr(C)]
pub struct EnumMonikerImpl {
    pub IEnumMoniker_iface: IEnumMoniker,
    pub class: CLSID,
    pub ref_: LONG,
    pub dmo_enum: *mut IEnumDMO,
    pub dmo_enum2: *mut IEnumDMO,
    pub sw_key: HKEY,
    pub sw_index: DWORD,
    pub cm_key: HKEY,
    pub cm_index: DWORD,
}
pub type PEnumMonikerImpl = *mut EnumMonikerImpl;
#[no_mangle]
pub unsafe extern "C" fn array_reserve(elements: *mut *mut ::core::ffi::c_void, capacity: *mut ::core::ffi::c_uint, count: ::core::ffi::c_uint, size: ::core::ffi::c_uint) -> BOOL {
    let mut max_capacity: ::core::ffi::c_uint = 0;
    let mut new_capacity: ::core::ffi::c_uint = 0;
    let mut new_elements: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as ::core::ffi::c_uint)) / size;
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(8, *capacity);
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity = new_capacity.wrapping_mul(2);
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, new_capacity.wrapping_mul(size) as usize);
    if new_elements.is_null() {
        ERR!("Failed to allocate memory.\n");
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IPropertyBag(iface: *mut IPropertyBag) -> *mut moniker {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(moniker, IPropertyBag_iface)) as *mut moniker;
}

unsafe extern "system" fn property_bag_QueryInterface(iface: *mut IPropertyBag, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let moniker = impl_from_IPropertyBag(iface);

    if out.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IPropertyBag)) != false {
        *out = iface as *mut core::ffi::c_void;
        IPropertyBag_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn property_bag_AddRef(iface: *mut IPropertyBag) -> ULONG {
    let moniker: *mut moniker = impl_from_IPropertyBag(iface);
    return IMoniker_AddRef(core::ptr::addr_of_mut!((*moniker).IMoniker_iface));
}

unsafe extern "system" fn property_bag_Release(iface: *mut IPropertyBag) -> ULONG {
    let moniker: *mut moniker = impl_from_IPropertyBag(iface);
    return IMoniker_Release(core::ptr::addr_of_mut!((*moniker).IMoniker_iface));
}

unsafe extern "system" fn property_bag_Read(
    iface: *mut IPropertyBag,
    name: *const WCHAR,
    var: *mut VARIANT,
    errorlog: *mut IErrorLog,
) -> HRESULT {
    let moniker: *mut moniker = impl_from_IPropertyBag(iface);
    let mut dmo_name: [WCHAR; 80] = [0; 80];
    let mut size: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut parent: HKEY = core::ptr::null_mut();
    let mut key: HKEY = core::ptr::null_mut();
    let mut path: [WCHAR; 78] = [0; 78];
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut ret: LONG = 0;

    TRACE!(
        "moniker %p, name %s, var %p, errorlog %p.\n",
        moniker,
        debugstr_w(name),
        var,
        errorlog
    );

    if name.is_null() || var.is_null() {
        return E_POINTER;
    }

    match (*moniker).type_ {
        DEVICE_DMO => {
            if wcscmp(name, RUSTCONV_WSTR_B5B0A80B585D.as_ptr()) == 0 {
                hr = DMOGetName(&raw mut (*moniker).clsid, &raw mut dmo_name as *mut WCHAR);
                if hr >= 0 {
                    (*var).n1.n2.vt = VT_BSTR as VARTYPE;
                    (*var).n1.n2.n3.bstrVal =
                        SysAllocString(&raw mut dmo_name as *mut WCHAR);
                }
                return hr;
            }
            if wcscmp(name, RUSTCONV_WSTR_609DD19583A5.as_ptr()) == 0 {
                let mut types: *mut DMO_PARTIAL_MEDIATYPE = core::ptr::null_mut();
                let mut new_array: *mut DMO_PARTIAL_MEDIATYPE = core::ptr::null_mut();
                let mut count: ULONG = 1 as ULONG;
                let mut input_count: ULONG = 0;
                let mut output_count: ULONG = 0;
                let mut i: ULONG = 0;
                let mut reg_pins: [REGFILTERPINS2; 2] =
                    core::mem::zeroed();
                reg_pins[0].dwFlags = 0 as DWORD;
                let mut reg_filter: REGFILTER2 = core::mem::zeroed();
                let mut reg_types: *mut REGPINTYPES = core::ptr::null_mut();
                let mut hr_0: HRESULT = 0;

                loop {
                    count = count.wrapping_mul(2 as ULONG);
                    new_array = realloc(
                        types as *mut core::ffi::c_void,
                        ((2 as ULONG).wrapping_mul(count) as size_t)
                            .wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>() as size_t),
                    ) as *mut DMO_PARTIAL_MEDIATYPE;
                    if new_array.is_null() {
                        free(types as *mut core::ffi::c_void);
                        return E_OUTOFMEMORY;
                    }
                    types = new_array;

                    hr_0 = DMOGetTypes(
                        &raw mut (*moniker).clsid,
                        count,
                        &raw mut input_count,
                        types,
                        count,
                        &raw mut output_count,
                        types.offset(count as isize),
                    );
                    if hr_0 < 0 {
                        free(types as *mut core::ffi::c_void);
                        return hr_0;
                    }
                    if !(input_count == count || output_count == count) {
                        break;
                    }
                }

                reg_types = malloc(
                    ((2 as ULONG).wrapping_mul(count) as size_t)
                        .wrapping_mul(core::mem::size_of::<REGPINTYPES>() as size_t),
                ) as *mut REGPINTYPES;
                if reg_types.is_null() {
                    free(types as *mut core::ffi::c_void);
                    return hr_0;
                }

                i = 0 as ULONG;
                while i < input_count {
                    (*reg_types.offset(i as isize)).clsMajorType =
                        &raw mut (*types.offset(i as isize)).type_;
                    (*reg_types.offset(i as isize)).clsMinorType =
                        &raw mut (*types.offset(i as isize)).subtype;
                    i = i.wrapping_add(1);
                }
                i = 0 as ULONG;
                while i < output_count {
                    (*reg_types.offset(count.wrapping_add(i) as isize)).clsMajorType =
                        &raw mut (*types.offset(count.wrapping_add(i) as isize)).type_;
                    (*reg_types.offset(count.wrapping_add(i) as isize)).clsMinorType =
                        &raw mut (*types.offset(count.wrapping_add(i) as isize)).subtype;
                    i = i.wrapping_add(1);
                }

                reg_pins[0 as usize].cInstances = 1 as UINT;
                reg_pins[0 as usize].nMediaTypes = input_count as UINT;
                reg_pins[0 as usize].lpMediaType = reg_types;
                reg_pins[1 as usize].dwFlags = REG_PINFLAG_B_OUTPUT as DWORD;
                reg_pins[1 as usize].cInstances = 1 as UINT;
                reg_pins[1 as usize].nMediaTypes = output_count as UINT;
                reg_pins[1 as usize].lpMediaType =
                    reg_types.offset(count as isize);
                reg_filter.dwVersion = 2 as DWORD;
                reg_filter.dwMerit = (MERIT_NORMAL + 0x800) as DWORD;
                reg_filter.__bindgen_anon_1.__bindgen_anon_2.cPins2 = 2 as ULONG;
                reg_filter.__bindgen_anon_1.__bindgen_anon_2.rgPins2 =
                    &raw mut reg_pins as *mut REGFILTERPINS2;

                hr_0 = create_filter_data(var, &raw mut reg_filter);
                free(reg_types as *mut core::ffi::c_void);
                free(types as *mut core::ffi::c_void);
                return hr_0;
            }
            return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
        }

        DEVICE_FILTER => {
            wcscpy(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
            if (*moniker).has_class != 0 {
                StringFromGUID2(
                    &raw mut (*moniker).class,
                    (&raw mut path as *mut WCHAR)
                        .offset(wcslen(&raw mut path as *mut WCHAR) as isize),
                    (CHARS_IN_GUID) as INT,
                );
                wcscat(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_23E0E3085920.as_ptr());
            }
            ret = RegOpenKeyExW(
                HKEY_CLASSES_ROOT,
                &raw mut path as *mut WCHAR,
                0 as DWORD,
                KEY_ENUMERATE_SUB_KEYS as REGSAM,
                &raw mut parent,
            ) as LONG;
            if ret != 0 {
                return HRESULT_FROM_WIN32!(ret as u32);
            }
        }

        DEVICE_CODEC => {
            wcscpy(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_E866A870CC44.as_ptr());
            if (*moniker).has_class != 0 {
                StringFromGUID2(
                    &raw mut (*moniker).class,
                    (&raw mut path as *mut WCHAR)
                        .offset(wcslen(&raw mut path as *mut WCHAR) as isize),
                    (CHARS_IN_GUID) as INT,
                );
            }
            ret = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                &raw mut path as *mut WCHAR,
                0 as DWORD,
                KEY_ENUMERATE_SUB_KEYS as REGSAM,
                &raw mut parent,
            ) as LONG;
            if ret != 0 {
                return HRESULT_FROM_WIN32!(ret as u32);
            }
        }

        _ => {
            // C: DEFAULT_UNREACHABLE (`default: __builtin_unreachable()`). `type` is a closed
            // enum, so reaching this means a corrupt moniker: panic rather than UB.
            unreachable!();
        }
    }

    ret = RegOpenKeyExW(
        parent,
        (*moniker).name as LPCWSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut key,
    ) as LONG;
    RegCloseKey(parent);
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret as u32);
    }

    ret = RegQueryValueExW(
        key,
        name as LPCWSTR,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw mut size,
    ) as LONG;
    if ret != 0 {
        RegCloseKey(key);
        return HRESULT_FROM_WIN32!(ret as u32);
    }

    data = malloc(size as size_t);
    ret = RegQueryValueExW(
        key,
        name as LPCWSTR,
        core::ptr::null_mut(),
        &raw mut type_0,
        data as LPBYTE,
        &raw mut size,
    ) as LONG;
    if ret != 0 {
        RegCloseKey(key);
        free(data);
        return HRESULT_FROM_WIN32!(ret as u32);
    }
    RegCloseKey(key);

    match type_0 {
        REG_SZ => {
            if (*var).n1.n2.vt as i32 == VT_EMPTY as i32 {
                (*var).n1.n2.vt = VT_BSTR as VARTYPE;
            }
            if (*var).n1.n2.vt as i32 != VT_BSTR as i32 {
                WARN!("Invalid type %s.\n", debugstr_vt((*var).n1.n2.vt));
                return E_INVALIDARG;
            }
            (*var).n1.n2.n3.bstrVal = SysAllocStringLen(
                data as *const OLECHAR,
                (size as usize)
                    .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                    .wrapping_sub(1 as usize) as UINT,
            );
            free(data);
            return S_OK;
        }

        REG_DWORD => {
            if (*var).n1.n2.vt as i32 == VT_EMPTY as i32 {
                (*var).n1.n2.vt = VT_I4 as VARTYPE;
            }
            if (*var).n1.n2.vt as i32 != VT_I4 as i32 {
                WARN!("Invalid type %s.\n", debugstr_vt((*var).n1.n2.vt));
                return E_INVALIDARG;
            }
            (*var).n1.n2.n3.lVal = *(data as *mut DWORD) as LONG;
            free(data);
            return S_OK;
        }

        REG_BINARY => {
            let mut bound: SAFEARRAYBOUND = SAFEARRAYBOUND {
                cElements: size as ULONG,
                lLbound: 0,
            };
            let mut array_data: *mut core::ffi::c_void = core::ptr::null_mut();

            if (*var).n1.n2.vt as i32 == VT_EMPTY as i32 {
                (*var).n1.n2.vt = (VT_ARRAY | VT_UI1) as VARTYPE;
            }
            if (*var).n1.n2.vt as i32 != (VT_ARRAY | VT_UI1) as i32 {
                WARN!("Invalid type %s.\n", debugstr_vt((*var).n1.n2.vt));
                return E_INVALIDARG;
            }

            (*var).n1.n2.n3.parray = SafeArrayCreate(
                VT_UI1 as VARTYPE,
                1 as UINT,
                &raw mut bound,
            );
            if (*var).n1.n2.n3.parray.is_null() {
                free(data);
                return E_OUTOFMEMORY;
            }

            SafeArrayAccessData((*var).n1.n2.n3.parray, &raw mut array_data);
            memcpy(array_data, data, size as size_t);
            SafeArrayUnaccessData((*var).n1.n2.n3.parray);
            free(data);
            return S_OK;
        }

        _ => {
            FIXME!("Unhandled type %#lx.\n", type_0);
            free(data);
            return E_NOTIMPL;
        }
    }
}
unsafe extern "system" fn property_bag_Write(
    mut iface: *mut IPropertyBag,
    mut name: *const WCHAR,
    mut var: *mut VARIANT,
) -> HRESULT {
    let mut moniker: *mut moniker = impl_from_IPropertyBag(iface);
    let mut parent: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut path: [WCHAR; 78] = [0; 78];
    let mut ret: LONG = 0;
    WINE_TRACE!("moniker %p, name %s, var %s.\n", moniker, debugstr_w(name), debugstr_variant(var));
    match (*moniker).type_ {
        DEVICE_DMO => return E_ACCESSDENIED,
        DEVICE_FILTER => {
            wcscpy(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
            if (*moniker).has_class != 0 {
                StringFromGUID2(
                    &raw mut (*moniker).class,
                    (&raw mut path as *mut WCHAR)
                        .offset(wcslen(&raw mut path as *mut WCHAR) as isize),
                    (CHARS_IN_GUID) as INT,
                );
                wcscat(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_23E0E3085920.as_ptr());
            }
            ret = RegCreateKeyExW(
                HKEY_CLASSES_ROOT,
                &raw mut path as *mut WCHAR as LPCWSTR,
                0,
                ::core::ptr::null_mut::<WCHAR>(),
                0,
                KEY_CREATE_SUB_KEY,
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                &raw mut parent,
                ::core::ptr::null_mut::<DWORD>(),
            ) as LONG;
            if ret != 0 {
                return HRESULT_FROM_WIN32!(ret as ::core::ffi::c_ulong) as HRESULT;
            }
        }
        DEVICE_CODEC => {
            wcscpy(&raw mut path as *mut WCHAR, RUSTCONV_WSTR_E866A870CC44.as_ptr());
            if (*moniker).has_class != 0 {
                StringFromGUID2(
                    &raw mut (*moniker).class,
                    (&raw mut path as *mut WCHAR)
                        .offset(wcslen(&raw mut path as *mut WCHAR) as isize),
                    (CHARS_IN_GUID) as INT,
                );
            }
            ret = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &raw mut path as *mut WCHAR as LPCWSTR,
                0,
                ::core::ptr::null_mut::<WCHAR>(),
                0,
                KEY_CREATE_SUB_KEY,
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                &raw mut parent,
                ::core::ptr::null_mut::<DWORD>(),
            ) as LONG;
            if ret != 0 {
                return HRESULT_FROM_WIN32!(ret as ::core::ffi::c_ulong) as HRESULT;
            }
        }
        _ => {
            // C: DEFAULT_UNREACHABLE (`default: __builtin_unreachable()`). `type` is a closed
            // enum, so reaching this means a corrupt moniker: panic rather than UB.
            unreachable!();
        }
    }
    ret = RegCreateKeyExW(
        parent,
        (*moniker).name as LPCWSTR,
        0,
        ::core::ptr::null_mut::<WCHAR>(),
        0,
        KEY_WRITE,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        &raw mut key,
        ::core::ptr::null_mut::<DWORD>(),
    ) as LONG;
    RegCloseKey(parent);
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret as ::core::ffi::c_ulong) as HRESULT;
    }
    match (V_VT!(var)) as i32 {
        VT_BSTR => {
            ret = RegSetValueExW(
                key,
                name as LPCWSTR,
                0,
                REG_SZ,
                V_BSTR!(var) as *mut BYTE,
                (wcslen(V_BSTR!(var) as *const wchar_t) as usize)
                    .wrapping_add(1 as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                    as DWORD,
            ) as LONG;
        }
        VT_I4 => {
            ret = RegSetValueExW(
                key,
                name as LPCWSTR,
                0,
                REG_DWORD,
                &raw mut V_I4!(var) as *mut BYTE,
                ::core::mem::size_of::<DWORD>() as DWORD,
            ) as LONG;
        }
        x if (x) as i32 == VT_ARRAY | VT_UI1 => {
            let mut lbound: LONG = 0;
            let mut ubound: LONG = 0;
            let mut array_data: *mut ::core::ffi::c_void =
                ::core::ptr::null_mut::<::core::ffi::c_void>();
            SafeArrayGetLBound(V_ARRAY!(var), 1, &raw mut lbound);
            SafeArrayGetUBound(V_ARRAY!(var), 1, &raw mut ubound);
            SafeArrayAccessData(V_ARRAY!(var), &raw mut array_data);
            ret = RegSetValueExW(
                key,
                name as LPCWSTR,
                0,
                REG_BINARY,
                array_data as *const BYTE,
                (ubound as ::core::ffi::c_int - lbound as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int) as DWORD,
            ) as LONG;
            SafeArrayUnaccessData(V_ARRAY!(var));
        }
        _ => {
            WARN!(
                "Unhandled type %s.\n",
                debugstr_vt(V_VT!(var))
            );
            return E_INVALIDARG;
        }
    }

    RegCloseKey(key);
    return S_OK;
}

unsafe extern "C" fn impl_from_IMoniker(iface: *mut IMoniker) -> *mut moniker {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(moniker, IMoniker_iface)) as *mut moniker;
}
unsafe extern "system" fn moniker_QueryInterface(
    mut iface: *mut IMoniker,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("\n\tIID:\t%s\n", debugstr_guid(riid as *const _GUID));

    if ppv.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_IPersist) != false
        || IsEqualGUID!(riid, &raw const IID_IPersistStream) != false
        || IsEqualGUID!(riid, &raw const IID_IMoniker) != false
    {
        *ppv = iface as *mut ::core::ffi::c_void;
        IMoniker_AddRef(iface);
        return S_OK;
    }

    WINE_FIXME!("- no interface IID: %s\n", debugstr_guid(riid as *const _GUID));

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn moniker_AddRef(iface: *mut IMoniker) -> ULONG {
    let moniker: *mut moniker = impl_from_IMoniker(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*moniker).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", moniker, refcount);
    return refcount;
}

unsafe extern "system" fn moniker_Release(iface: *mut IMoniker) -> ULONG {
    let This: *mut moniker = impl_from_IMoniker(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", This, refcount);
    if refcount == 0 {
        free((*This).name as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn moniker_GetClassID(iface: *mut IMoniker, pClassID: *mut CLSID) -> HRESULT {
    let mut This: *mut moniker = impl_from_IMoniker(iface);
    TRACE!("(%p)->(%p)\n", This, pClassID);

    if pClassID.is_null() {
        return E_INVALIDARG;
    }

    *pClassID = CLSID_CDeviceMoniker as CLSID;

    return S_OK;
}
unsafe extern "system" fn moniker_IsDirty(iface: *mut IMoniker) -> HRESULT {
    // FIXME("(%p)->(): stub\n", iface);
    S_FALSE
}
unsafe extern "system" fn moniker_Load(iface: *mut IMoniker, pStm: *mut IStream) -> HRESULT {
    // FIXME("(%p)->(%p): stub\n", iface, pStm);
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Save(
    iface: *mut IMoniker,
    pStm: *mut IStream,
    fClearDirty: BOOL,
) -> HRESULT {
    // FIXME("(%p)->(%p, %s): stub\n", iface, pStm, fClearDirty ? "true" : "false");
    STG_E_CANTSAVE
}

unsafe extern "system" fn moniker_GetSizeMax(iface: *mut IMoniker, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
    ZeroMemory!(pcbSize as *mut core::ffi::c_void, core::mem::size_of::<ULARGE_INTEGER>());

    return S_OK;
}

unsafe extern "system" fn moniker_BindToObject(
    iface: *mut IMoniker,
    bind_ctx: *mut IBindCtx,
    left: *mut IMoniker,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let moniker: *mut moniker = impl_from_IMoniker(iface);
    let mut persist_bag: *mut IPersistPropertyBag = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut clsid: CLSID = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if out.is_null() {
        return E_POINTER;
    }

    *out = core::ptr::null_mut();

    if (*moniker).type_ as ::core::ffi::c_uint == DEVICE_DMO as ::core::ffi::c_uint {
        let mut wrapper: *mut IDMOWrapperFilter = core::ptr::null_mut();

        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_DMOWrapperFilter),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::addr_of!(IID_IDMOWrapperFilter),
            core::ptr::addr_of_mut!(wrapper) as *mut LPVOID,
        );
        if hr < 0 {
            return hr;
        }

        hr = IDMOWrapperFilter_Init(
            wrapper,
            core::ptr::addr_of_mut!((*moniker).clsid),
            core::ptr::addr_of_mut!((*moniker).class),
        );
        if hr >= 0 {
            hr = IDMOWrapperFilter_QueryInterface(wrapper, iid, out);
        }
        IDMOWrapperFilter_Release(wrapper);
        return hr;
    }

    VariantInit(core::ptr::addr_of_mut!(var));
    var.n1.n2.vt = VT_BSTR as VARTYPE;
    hr = IPropertyBag_Read(
        core::ptr::addr_of_mut!((*moniker).IPropertyBag_iface),
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        core::ptr::addr_of_mut!(var),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    hr = CLSIDFromString(var.n1.n2.n3.bstrVal as LPCOLESTR, core::ptr::addr_of_mut!(clsid));
    VariantClear(core::ptr::addr_of_mut!(var));
    if hr < 0 {
        return hr;
    }

    hr = CoCreateInstance(
        core::ptr::addr_of_mut!(clsid),
        core::ptr::null_mut(),
        CLSCTX_ALL as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(unk) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    if IUnknown_QueryInterface(
        unk,
        core::ptr::addr_of!(IID_IPersistPropertyBag),
        core::ptr::addr_of_mut!(persist_bag) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        hr = IPersistPropertyBag_Load(
            persist_bag,
            core::ptr::addr_of_mut!((*moniker).IPropertyBag_iface),
            core::ptr::null_mut(),
        );
        IPersistPropertyBag_Release(persist_bag);
    }

    if hr >= 0 {
        hr = IUnknown_QueryInterface(unk, iid, out);
    }

    IUnknown_Release(unk);

    return hr;
}

unsafe extern "system" fn moniker_BindToStorage(iface: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let moniker: *mut moniker = impl_from_IMoniker(iface);

    if !pbc.is_null() {
        TRACE!("moniker %p, left %p, iid %s, out %p.\n", moniker, pmkToLeft, debugstr_guid(riid), out);
    }

    *out = core::ptr::null_mut();

    if !pmkToLeft.is_null() {
        return MK_E_NOSTORAGE;
    }

    if !pbc.is_null() {
        static mut reported: DWORD = 0;
        if reported == 0 {
            FIXME!("ignoring IBindCtx %p\n", pbc);
            reported = reported.wrapping_add(1);
        }
    }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IPropertyBag)) {
        *out = core::ptr::addr_of_mut!((*moniker).IPropertyBag_iface) as *mut core::ffi::c_void;
        IPropertyBag_AddRef(core::ptr::addr_of_mut!((*moniker).IPropertyBag_iface));
        return S_OK;
    }

    MK_E_NOSTORAGE
}
unsafe extern "system" fn moniker_Reduce(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut dwReduceHowFar: DWORD,
    mut ppmkToLeft: *mut *mut IMoniker,
    mut ppmkReduced: *mut *mut IMoniker,
) -> HRESULT {
    let mut moniker: *mut moniker = impl_from_IMoniker(iface);
    WINE_TRACE!("moniker %p, bind_ctx %p, how_far %#lx, left %p, reduced %p.\n", moniker, pbc, dwReduceHowFar, ppmkToLeft, ppmkReduced);
    if !ppmkToLeft.is_null() {
        *ppmkToLeft = core::ptr::null_mut::<IMoniker>();
    }
    *ppmkReduced = iface;
    return MK_S_REDUCED_TO_SELF;
}

unsafe extern "system" fn moniker_ComposeWith(
    iface: *mut IMoniker,
    pmkRight: *mut IMoniker,
    fOnlyIfNotGeneric: BOOL,
    ppmkComposite: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!(
        "(%p)->(%p, %s, %p): stub\n",
        iface,
        pmkRight,
        if fOnlyIfNotGeneric != 0 { "true" } else { "false" },
        ppmkComposite
    );

    /* FIXME: use CreateGenericComposite? */
    *ppmkComposite = core::ptr::null_mut();

    return E_NOTIMPL;
}

unsafe extern "system" fn moniker_Enum(iface: *mut IMoniker, fForward: BOOL, ppenumMoniker: *mut *mut IEnumMoniker) -> HRESULT {
    WINE_FIXME!("(%p)->(%s, %p): stub\n", iface, if fForward != 0 { b"true\0".as_ptr() as *const core::ffi::c_char } else { b"false\0".as_ptr() as *const core::ffi::c_char }, ppenumMoniker);

    *ppenumMoniker = core::ptr::null_mut::<IEnumMoniker>();

    return S_OK;
}
unsafe extern "system" fn moniker_IsEqual(
    mut iface: *mut IMoniker,
    mut pmkOtherMoniker: *mut IMoniker,
) -> HRESULT {
    let mut clsid: CLSID = core::mem::zeroed();
    let mut this_name: LPOLESTR = core::ptr::null_mut::<OLECHAR>();
    let mut other_name: LPOLESTR = core::ptr::null_mut::<OLECHAR>();
    let mut bind: *mut IBindCtx = core::ptr::null_mut::<IBindCtx>();
    let mut res: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", iface, pmkOtherMoniker);
    if pmkOtherMoniker.is_null() {
        return E_INVALIDARG;
    }
    IMoniker_GetClassID(pmkOtherMoniker, &raw mut clsid);
    if IsEqualCLSID!(&raw mut clsid, &raw const CLSID_CDeviceMoniker) == 0 {
        return S_FALSE;
    }
    res = CreateBindCtx(0, &raw mut bind);
    if res < 0 {
        return res;
    }
    res = S_FALSE;
    if IMoniker_GetDisplayName(
        iface,
        bind,
        core::ptr::null_mut::<IMoniker>(),
        &raw mut this_name,
    ) >= 0
        && IMoniker_GetDisplayName(
            pmkOtherMoniker,
            bind,
            core::ptr::null_mut::<IMoniker>(),
            &raw mut other_name,
        ) >= 0
    {
        let mut result: ::core::ffi::c_int =
            wcsicmp(this_name as *const wchar_t, other_name as *const wchar_t);
        CoTaskMemFree(this_name as LPVOID);
        CoTaskMemFree(other_name as LPVOID);
        if result == 0 {
            res = S_OK;
        }
    }
    IBindCtx_Release(bind);
    return res;
}

unsafe extern "system" fn moniker_Hash(iface: *mut IMoniker, pdwHash: *mut DWORD) -> HRESULT {
    TRACE!("(%p)->(%p)\n", iface, pdwHash);

    *pdwHash = 0;

    return S_OK;
}
unsafe extern "system" fn moniker_IsRunning(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pmkNewlyRunning: *mut IMoniker,
) -> HRESULT {
    // FIXME("(%p)->(%p, %p, %p): stub\n", iface, pbc, pmkToLeft, pmkNewlyRunning);
    S_FALSE
}

unsafe extern "system" fn moniker_GetTimeOfLastChange(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pFileTime: *mut FILETIME,
) -> HRESULT {
    (*pFileTime).dwLowDateTime = 0xFFFFFFFF;
    (*pFileTime).dwHighDateTime = 0x7FFFFFFF;

    return MK_E_UNAVAILABLE;
}
unsafe extern "system" fn moniker_Inverse(iface: *mut IMoniker, ppmk: *mut *mut IMoniker) -> HRESULT {
    *ppmk = core::ptr::null_mut();

    return MK_E_NOINVERSE;
}

unsafe extern "system" fn moniker_CommonPrefixWith(
    iface: *mut IMoniker,
    pmkOtherMoniker: *mut IMoniker,
    ppmkPrefix: *mut *mut IMoniker,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%p, %p)\n", iface, pmkOtherMoniker, ppmkPrefix);
    *ppmkPrefix = core::ptr::null_mut::<IMoniker>();
    return MK_E_NOPREFIX;
}
unsafe extern "system" fn moniker_RelativePathTo(
    mut iface: *mut IMoniker,
    mut pmkOther: *mut IMoniker,
    mut ppmkRelPath: *mut *mut IMoniker,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%p, %p)\n", iface, pmkOther, ppmkRelPath);
    *ppmkRelPath = pmkOther;

    return MK_S_HIM;
}
unsafe extern "system" fn moniker_GetDisplayName(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut pmkToLeft: *mut IMoniker,
    mut ppszDisplayName: *mut LPOLESTR,
) -> HRESULT {
    let mut This: *mut moniker = impl_from_IMoniker(iface);
    let mut buffer: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("(%p)->(%p, %p, %p)\n", iface, pbc, pmkToLeft, ppszDisplayName);
    *ppszDisplayName = ::core::ptr::null_mut::<OLECHAR>();
    if (*This).type_ as ::core::ffi::c_uint == DEVICE_DMO as ::core::ffi::c_uint {
        buffer = CoTaskMemAlloc(
            ((12 as SIZE_T)
                + (2 as SIZE_T) * (CHARS_IN_GUID as SIZE_T)
                + (1 as SIZE_T))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if buffer.is_null() {
            return E_OUTOFMEMORY;
        }
        wcscpy(buffer as *mut wchar_t, RUSTCONV_WSTR_0DBBE8F192E3.as_ptr());
        StringFromGUID2(
            &raw mut (*This).clsid,
            buffer.offset(wcslen(buffer) as isize),
            (CHARS_IN_GUID) as INT,
        );
        StringFromGUID2(
            &raw mut (*This).class,
            buffer.offset(wcslen(buffer) as isize),
            (CHARS_IN_GUID) as INT,
        );
    } else {
        buffer = CoTaskMemAlloc(
            ((11 as SIZE_T)
                + (if (*This).has_class != 0 {
                    CHARS_IN_GUID as SIZE_T
                } else {
                    0 as SIZE_T
                })
                + (wcslen((*This).name) as SIZE_T)
                + (1 as SIZE_T))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if buffer.is_null() {
            return E_OUTOFMEMORY;
        }
        if (*This).type_ as ::core::ffi::c_uint == DEVICE_FILTER as ::core::ffi::c_uint {
            wcscpy(buffer as *mut wchar_t, RUSTCONV_WSTR_91A09FAFC531.as_ptr());
        } else if (*This).type_ as ::core::ffi::c_uint
            == DEVICE_CODEC as ::core::ffi::c_uint
        {
            wcscpy(buffer as *mut wchar_t, RUSTCONV_WSTR_2FB49A1D5337.as_ptr());
        }
        if (*This).has_class != 0 {
            StringFromGUID2(
                &raw mut (*This).class,
                buffer.offset(wcslen(buffer) as isize),
                (CHARS_IN_GUID) as INT,
            );
            wcscat(buffer as *mut wchar_t, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
        }
        wcscat(buffer as *mut wchar_t, (*This).name);
    }
    *ppszDisplayName = buffer as LPOLESTR;
    return S_OK;
}

unsafe extern "system" fn moniker_ParseDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pszDisplayName: LPOLESTR,
    pchEaten: *mut ULONG,
    ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    *pchEaten = 0;
    *ppmkOut = core::ptr::null_mut::<IMoniker>();

    return MK_E_SYNTAX;
}
unsafe extern "system" fn moniker_IsSystemMoniker(
    iface: *mut IMoniker,
    pdwMksys: *mut DWORD,
) -> HRESULT {
    // TRACE("(%p)->(%p)\n", iface, pdwMksys);
    S_FALSE
}
#[no_mangle]
pub unsafe extern "C" fn filter_moniker_create(class: *const GUID, name: *const WCHAR) -> *mut moniker {
    let mut object: *mut moniker = calloc(1 as size_t, core::mem::size_of::<moniker>() as size_t) as *mut moniker;
    if object.is_null() {
        return core::ptr::null_mut();
    }
    (*object).IMoniker_iface.lpVtbl = core::ptr::addr_of!(IMoniker_Vtbl);
    (*object).IPropertyBag_iface.lpVtbl = core::ptr::addr_of!(IPropertyBag_Vtbl);
    (*object).ref_ = 1 as LONG;
    (*object).type_ = DEVICE_FILTER;
    if !class.is_null() {
        (*object).class = *class;
    }
    (*object).has_class = (!class.is_null()) as BOOL;
    (*object).name = wcsdup(name) as *mut WCHAR;
    return object;
}
#[no_mangle]
pub unsafe extern "C" fn codec_moniker_create(class: *const GUID, name: *const WCHAR) -> *mut moniker {
    let mut object: *mut moniker = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<moniker>()) as *mut moniker;
    if object.is_null() {
        return core::ptr::null_mut();
    }

    (*object).IMoniker_iface.lpVtbl = core::ptr::addr_of!(IMoniker_Vtbl);
    (*object).IPropertyBag_iface.lpVtbl = core::ptr::addr_of!(IPropertyBag_Vtbl);
    (*object).ref_ = 1;
    (*object).type_ = DEVICE_CODEC;
    if !class.is_null() {
        (*object).class = *class;
    }
    (*object).has_class = (!class.is_null()) as BOOL;
    (*object).name = wcsdup(name) as *mut WCHAR;

    return object;
}
#[no_mangle]
pub unsafe extern "C" fn dmo_moniker_create(class: GUID, clsid: GUID) -> *mut moniker {
    let mut object: *mut moniker = core::ptr::null_mut::<moniker>();
    object = calloc(1, core::mem::size_of::<moniker>() as usize) as *mut moniker;
    if object.is_null() {
        return core::ptr::null_mut::<moniker>();
    }
    (*object).IMoniker_iface.lpVtbl = &raw const IMoniker_Vtbl;
    (*object).IPropertyBag_iface.lpVtbl = &raw const IPropertyBag_Vtbl;
    (*object).ref_ = 1;
    (*object).type_ = DEVICE_DMO;
    (*object).class = class;
    (*object).clsid = clsid;
    return object;
}

unsafe extern "C" fn impl_from_IEnumMoniker(iface: *mut IEnumMoniker) -> *mut EnumMonikerImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(EnumMonikerImpl, IEnumMoniker_iface)) as *mut EnumMonikerImpl;
}

unsafe extern "system" fn enum_moniker_QueryInterface(
    iface: *mut IEnumMoniker,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumMoniker)) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
        IEnumMoniker_AddRef(iface);
        return S_OK;
    }
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn enum_moniker_AddRef(iface: *mut IEnumMoniker) -> ULONG {
    let enumerator: *mut EnumMonikerImpl = impl_from_IEnumMoniker(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*enumerator).ref_)) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", enumerator, refcount);
    return refcount;
}

unsafe extern "system" fn enum_moniker_Release(iface: *mut IEnumMoniker) -> ULONG {
    let mut This: *mut EnumMonikerImpl = impl_from_IEnumMoniker(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if refcount == 0 {
        if !(*This).dmo_enum.is_null() {
            IEnumDMO_Release((*This).dmo_enum);
        }
        if !(*This).dmo_enum2.is_null() {
            IEnumDMO_Release((*This).dmo_enum2);
        }
        RegCloseKey((*This).sw_key);
        RegCloseKey((*This).cm_key);
        free(This as *mut ::core::ffi::c_void);
        return 0;
    }
    return refcount;
}

unsafe extern "C" fn get_dmo_moniker(enum_moniker: *mut EnumMonikerImpl) -> *mut moniker {
    let mut clsid: GUID = core::mem::zeroed();

    if IsEqualGUID!(&raw mut (*enum_moniker).class, &raw const CLSID_LegacyAmFilterCategory) != false {
        if !(*enum_moniker).dmo_enum.is_null()
            && IEnumDMO_Next((*enum_moniker).dmo_enum, 1, &raw mut clsid, core::ptr::null_mut(), core::ptr::null_mut()) == S_OK
        {
            return dmo_moniker_create(DMOCATEGORY_AUDIO_DECODER, clsid);
        }
        if !(*enum_moniker).dmo_enum2.is_null()
            && IEnumDMO_Next((*enum_moniker).dmo_enum2, 1, &raw mut clsid, core::ptr::null_mut(), core::ptr::null_mut()) == S_OK
        {
            return dmo_moniker_create(DMOCATEGORY_VIDEO_DECODER, clsid);
        }
    } else {
        if !(*enum_moniker).dmo_enum.is_null()
            && IEnumDMO_Next((*enum_moniker).dmo_enum, 1, &raw mut clsid, core::ptr::null_mut(), core::ptr::null_mut()) == S_OK
        {
            return dmo_moniker_create((*enum_moniker).class, clsid);
        }
    }

    return core::ptr::null_mut();
}

unsafe extern "system" fn enum_moniker_Next(
    iface: *mut IEnumMoniker,
    celt: ULONG,
    rgelt: *mut *mut IMoniker,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut EnumMonikerImpl = impl_from_IEnumMoniker(iface);
    let mut buffer: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut moniker: *mut moniker = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut fetched: ULONG = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    WINE_TRACE!("enumerator %p, count %lu, monikers %p, ret_count %p.\n", This, celt, rgelt, pceltFetched);
    while fetched < celt {
        /* FIXME: try PNP devices first */

        /* try DMOs */
        moniker = get_dmo_moniker(This);
        if moniker.is_null() {
            /* try DirectShow filters */
            res = RegEnumKeyW(
                (*This).sw_key,
                (*This).sw_index,
                &raw mut buffer as LPWSTR,
                ARRAY_SIZE!(buffer) as DWORD,
            ) as LONG;
            if res == 0 {
                (*This).sw_index = (*This).sw_index.wrapping_add(1);
                res = RegOpenKeyExW(
                    (*This).sw_key,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    0,
                    KEY_QUERY_VALUE,
                    &raw mut hkey,
                ) as LONG;
                if res != 0 {
                    break;
                }
                moniker = filter_moniker_create(&raw mut (*This).class, &raw mut buffer as *mut WCHAR);
            } else {
                /* then try codecs */
                res = RegEnumKeyW(
                    (*This).cm_key,
                    (*This).cm_index,
                    &raw mut buffer as LPWSTR,
                    ARRAY_SIZE!(buffer) as DWORD,
                ) as LONG;
                if !(res == 0) {
                    break;
                }
                (*This).cm_index = (*This).cm_index.wrapping_add(1);

                res = RegOpenKeyExW(
                    (*This).cm_key,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    0,
                    KEY_QUERY_VALUE,
                    &raw mut hkey,
                ) as LONG;
                if res != 0 {
                    break;
                }
                moniker = codec_moniker_create(&raw mut (*This).class, &raw mut buffer as *mut WCHAR);
            }
        }

        if moniker.is_null() {
            return E_OUTOFMEMORY;
        }

        let fresh20 = fetched;
        fetched = fetched.wrapping_add(1);
        let ref mut fresh21 = *rgelt.offset(fresh20 as isize);
        *fresh21 = &raw mut (*moniker).IMoniker_iface;
    }

    WINE_TRACE!("Returning %lu monikers.\n", fetched);

    if !pceltFetched.is_null() {
        *pceltFetched = fetched;
    }

    if fetched != celt {
        return S_FALSE;
    } else {
        return S_OK;
    }
}

unsafe extern "system" fn enum_moniker_Skip(iface: *mut IEnumMoniker, mut celt: ULONG) -> HRESULT {
    let This: *mut EnumMonikerImpl = impl_from_IEnumMoniker(iface);

    loop {
        let fresh = celt;
        celt = celt.wrapping_sub(1);
        if !(fresh != 0) {
            break;
        }
        if !(*This).dmo_enum.is_null()
            && IEnumDMO_Skip((*This).dmo_enum, 1 as DWORD) == S_OK
        {
            // try DMOs
        } else if !(*This).dmo_enum2.is_null()
            && IEnumDMO_Skip((*This).dmo_enum2, 1 as DWORD) == S_OK
        {
            // try DMOs (second enumerator)
        } else if RegEnumKeyW(
            (*This).sw_key,
            (*This).sw_index,
            core::ptr::null_mut::<WCHAR>(),
            0 as DWORD,
        ) != (ERROR_NO_MORE_ITEMS as i32)
        {
            // try DirectShow filters
            (*This).sw_index = (*This).sw_index.wrapping_add(1);
        } else if RegEnumKeyW(
            (*This).cm_key,
            (*This).cm_index,
            core::ptr::null_mut::<WCHAR>(),
            0 as DWORD,
        ) != (ERROR_NO_MORE_ITEMS as i32)
        {
            // then try codecs
            (*This).cm_index = (*This).cm_index.wrapping_add(1);
        } else {
            return S_FALSE;
        }
    }

    return S_OK;
}

unsafe extern "system" fn enum_moniker_Reset(iface: *mut IEnumMoniker) -> HRESULT {
    let This: *mut EnumMonikerImpl = impl_from_IEnumMoniker(iface);
    WINE_TRACE!("(%p)->()\n", iface);
    if !(*This).dmo_enum.is_null() {
        IEnumDMO_Reset((*This).dmo_enum);
    }
    if !(*This).dmo_enum2.is_null() {
        IEnumDMO_Reset((*This).dmo_enum2);
    }
    (*This).sw_index = 0;
    (*This).cm_index = 0;

    return S_OK;
}
unsafe extern "system" fn enum_moniker_Clone(
    iface: *mut IEnumMoniker,
    ppenum: *mut *mut IEnumMoniker,
) -> HRESULT {
    // FIXME("(%p)->(%p): stub\n", iface, ppenum);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn enum_moniker_create(class: *const CLSID, out: *mut *mut IEnumMoniker) -> HRESULT {
    let mut object: *mut EnumMonikerImpl = core::ptr::null_mut::<EnumMonikerImpl>();
    let mut buffer: [WCHAR; 78] = [0; 78];

    object = calloc(
        1 as size_t,
        core::mem::size_of::<EnumMonikerImpl>() as size_t,
    ) as *mut EnumMonikerImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumMoniker_iface.lpVtbl = &raw const IEnumMoniker_Vtbl;
    (*object).ref_ = 1 as LONG;
    (*object).class = *class;

    wcscpy(buffer.as_mut_ptr(), RUSTCONV_WSTR_6E342AB1A0F1.as_ptr() as *const WCHAR);
    StringFromGUID2(
        class as *const GUID,
        buffer.as_mut_ptr().offset(wcslen(buffer.as_mut_ptr()) as isize),
        (CHARS_IN_GUID) as INT,
    );
    wcscat(buffer.as_mut_ptr(), RUSTCONV_WSTR_23E0E3085920.as_ptr() as *const WCHAR);
    if RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        buffer.as_mut_ptr() as LPCWSTR,
        0 as DWORD,
        KEY_ENUMERATE_SUB_KEYS as REGSAM,
        core::ptr::addr_of_mut!((*object).sw_key),
    ) != 0
    {
        (*object).sw_key = core::ptr::null_mut::<HKEY__>();
    }

    wcscpy(buffer.as_mut_ptr(), RUSTCONV_WSTR_E866A870CC44.as_ptr() as *const WCHAR);
    StringFromGUID2(
        class as *const GUID,
        buffer.as_mut_ptr().offset(wcslen(buffer.as_mut_ptr()) as isize),
        (CHARS_IN_GUID) as INT,
    );
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        buffer.as_mut_ptr() as LPCWSTR,
        0 as DWORD,
        KEY_ENUMERATE_SUB_KEYS as REGSAM,
        core::ptr::addr_of_mut!((*object).cm_key),
    ) != 0
    {
        (*object).cm_key = core::ptr::null_mut::<HKEY__>();
    }

    if IsEqualGUID!(class, core::ptr::addr_of!(CLSID_LegacyAmFilterCategory)) {
        if DMOEnum(
            &raw const DMOCATEGORY_AUDIO_DECODER,
            0 as DWORD,
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            core::ptr::addr_of_mut!((*object).dmo_enum),
        ) < 0 as HRESULT
        {
            (*object).dmo_enum = core::ptr::null_mut::<IEnumDMO>();
        }
        if DMOEnum(
            &raw const DMOCATEGORY_VIDEO_DECODER,
            0 as DWORD,
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            core::ptr::addr_of_mut!((*object).dmo_enum2),
        ) < 0 as HRESULT
        {
            (*object).dmo_enum2 = core::ptr::null_mut::<IEnumDMO>();
        }
    } else {
        if DMOEnum(
            class as *const GUID,
            0 as DWORD,
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            0 as DWORD,
            core::ptr::null::<DMO_PARTIAL_MEDIATYPE>(),
            core::ptr::addr_of_mut!((*object).dmo_enum),
        ) < 0 as HRESULT
        {
            (*object).dmo_enum = core::ptr::null_mut::<IEnumDMO>();
        }
    }

    *out = core::ptr::addr_of_mut!((*object).IEnumMoniker_iface);

    return S_OK;
}

// COM vtable tables — generated from mediacatenum.c by vtbl_gen.py
/// mediacatenum.c:378 `static const IPropertyBagVtbl IPropertyBag_Vtbl`  (slot order: com-sys/bindgen_amd64.rs)
pub static IPropertyBag_Vtbl: IPropertyBagVtbl = IPropertyBagVtbl {
    QueryInterface: Some(property_bag_QueryInterface),
    AddRef: Some(property_bag_AddRef),
    Release: Some(property_bag_Release),
    Read: Some(property_bag_Read),
    Write: Some(property_bag_Write),
};
/// mediacatenum.c:763 `static const IMonikerVtbl IMoniker_Vtbl`  (slot order: com-sys/bindgen_amd64.rs)
pub static IMoniker_Vtbl: IMonikerVtbl = IMonikerVtbl {
    QueryInterface: Some(moniker_QueryInterface),
    AddRef: Some(moniker_AddRef),
    Release: Some(moniker_Release),
    GetClassID: Some(moniker_GetClassID),
    IsDirty: Some(moniker_IsDirty),
    Load: Some(moniker_Load),
    Save: Some(moniker_Save),
    GetSizeMax: Some(moniker_GetSizeMax),
    BindToObject: Some(moniker_BindToObject),
    BindToStorage: Some(moniker_BindToStorage),
    Reduce: Some(moniker_Reduce),
    ComposeWith: Some(moniker_ComposeWith),
    Enum: Some(moniker_Enum),
    IsEqual: Some(moniker_IsEqual),
    Hash: Some(moniker_Hash),
    IsRunning: Some(moniker_IsRunning),
    GetTimeOfLastChange: Some(moniker_GetTimeOfLastChange),
    Inverse: Some(moniker_Inverse),
    CommonPrefixWith: Some(moniker_CommonPrefixWith),
    RelativePathTo: Some(moniker_RelativePathTo),
    GetDisplayName: Some(moniker_GetDisplayName),
    ParseDisplayName: Some(moniker_ParseDisplayName),
    IsSystemMoniker: Some(moniker_IsSystemMoniker),
};
/// mediacatenum.c:1037 `static const IEnumMonikerVtbl IEnumMoniker_Vtbl`  (slot order: com-sys/bindgen_amd64.rs)
pub static IEnumMoniker_Vtbl: IEnumMonikerVtbl = IEnumMonikerVtbl {
    QueryInterface: Some(enum_moniker_QueryInterface),
    AddRef: Some(enum_moniker_AddRef),
    Release: Some(enum_moniker_Release),
    Next: Some(enum_moniker_Next),
    Skip: Some(enum_moniker_Skip),
    Reset: Some(enum_moniker_Reset),
    Clone: Some(enum_moniker_Clone),
};
