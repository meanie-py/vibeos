use crate::wbemprox::class::create_signature;
use crate::wbemprox::query::set_variant;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0C27251508BD: [u16; 7] = [0x0075u16, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_24F3077A8EB1: [u16; 11] = [
    0x0045u16, 0x006E, 0x0075, 0x006D, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_2C550169B9D7: [u16; 12] = [
    0x0073u16, 0x0053, 0x0075, 0x0062, 0x004B, 0x0065, 0x0079, 0x004E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_340033D066AB: [u16; 15] = [
    0x0047u16, 0x0065, 0x0074, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0056,
    0x0061, 0x006C, 0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_4E471FB35C83: [u16; 14] = [
    0x0053u16, 0x0065, 0x0074, 0x0044, 0x0057, 0x004F, 0x0052, 0x0044, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_816E1048CD95: [u16; 10] = [0x0043u16, 0x0072, 0x0065, 0x0061, 0x0074, 0x0065, 0x004B, 0x0065, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_834DE754E629: [u16; 7] = [0x0073u16, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_91AF80940BE0: [u16; 15] = [
    0x0053u16, 0x0065, 0x0074, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0056,
    0x0061, 0x006C, 0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_97DA0281F347: [u16; 8] = [0x0045u16, 0x006E, 0x0075, 0x006D, 0x004B, 0x0065, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_A1CDAB70DD84: [u16; 11] = [
    0x0053u16, 0x0074, 0x0064, 0x0052, 0x0065, 0x0067, 0x0050, 0x0072, 0x006F, 0x0076,
    0x0000,
];
pub static RUSTCONV_WSTR_A3257D757D5D: [u16; 23] = [
    0x005Fu16, 0x005F, 0x0050, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072,
    0x0041, 0x0072, 0x0063, 0x0068, 0x0069, 0x0074, 0x0065, 0x0063, 0x0074, 0x0075,
    0x0072, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_AC20A36FAE3A: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_C6E23C62E5C6: [u16; 7] = [0x0073u16, 0x004E, 0x0061, 0x006D, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_D064B2645625: [u16; 15] = [
    0x0047u16, 0x0065, 0x0074, 0x0042, 0x0069, 0x006E, 0x0061, 0x0072, 0x0079, 0x0056,
    0x0061, 0x006C, 0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_D9E44D6FEF13: [u16; 11] = [
    0x0073u16, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x004E, 0x0061, 0x006D, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_E6F0A91465C5: [u16; 10] = [0x0044u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x004B, 0x0065, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_EBF9151BE6F2: [u16; 6] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_F6EFC36E7C86: [u16; 8] = [0x0068u16, 0x0044, 0x0065, 0x0066, 0x004B, 0x0065, 0x0079, 0x0000];

use core::ffi::c_void;

unsafe extern "C" fn to_bstr_array(
    mut strings: *mut BSTR,
    mut count: DWORD,
    mut var: *mut VARIANT,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();
    let mut hr: HRESULT = 0;
    let mut i: LONG = 0;
    sa = SafeArrayCreateVector(
        VT_BSTR as VARTYPE,
        0 as LONG,
        count as ULONG,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }
    i = 0 as LONG;
    while (i as DWORD) < count {
        hr = SafeArrayPutElement(
            sa,
            ::core::ptr::addr_of_mut!(i),
            *strings.offset(i as isize) as *mut ::core::ffi::c_void,
        );
        if hr != S_OK {
            SafeArrayDestroy(sa);
            return hr;
        }
        i += 1;
    }
    set_variant(
        (VT_BSTR | (VT_ARRAY as i32)) as VARTYPE,
        0 as LONGLONG,
        sa as *mut ::core::ffi::c_void,
        var,
    );
    return S_OK;
}

unsafe extern "C" fn free_bstr_array(mut strings: *mut BSTR, mut count: DWORD) {
    while count != 0 {
        count = count.wrapping_sub(1);
        let fresh0 = strings;
        strings = strings.offset(1);
        SysFreeString(*fresh0);
    }
}

unsafe extern "C" fn to_i4_array(
    mut values: *mut DWORD,
    mut count: DWORD,
    mut var: *mut VARIANT,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut hr: HRESULT = 0;
    let mut i: LONG = 0;

    sa = SafeArrayCreateVector(
        (VT_I4 as u16),
        0,
        count as ULONG,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }
    i = 0;
    while (i as DWORD) < count {
        hr = SafeArrayPutElement(
            sa,
            &raw mut i,
            values.offset(i as isize) as *mut DWORD as *mut ::core::ffi::c_void,
        );
        if hr != S_OK {
            SafeArrayDestroy(sa);
            return hr;
        }
        i += 1;
    }
    set_variant(
        (VT_I4 | (VT_ARRAY as i32)) as VARTYPE,
        0,
        sa as *mut ::core::ffi::c_void,
        var,
    );
    return S_OK;
}

unsafe extern "C" fn get_access_mask(mut context: *mut IWbemContext) -> ::core::ffi::c_uint {
    let mut value: VARIANT = core::mem::zeroed();

    if context.is_null() {
        return 0;
    }

    V_VT!(&raw mut value) = VT_EMPTY;
    if (IWbemContext_GetValue(
        context,
        RUSTCONV_WSTR_A3257D757D5D.as_ptr(),
        0,
        &raw mut value,
    )) < 0
    {
        return 0;
    }

    if (VariantChangeType(
        &raw mut value,
        &raw mut value,
        0,
        (VT_I4 as u16),
    )) < 0
    {
        VariantClear(&raw mut value);
        return 0;
    }

    if V_I4!(&raw mut value) == 32 {
        return KEY_WOW64_32KEY;
    } else if V_I4!(&raw mut value) == 64 {
        return KEY_WOW64_64KEY;
    }

    return 0;
}

unsafe extern "C" fn create_key(
    root: HKEY,
    subkey: *const WCHAR,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut res: LONG = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    TRACE!("%p, %s\n", root, debugstr_w(subkey));
    res = RegCreateKeyExW(
        root,
        subkey as LPCWSTR,
        0 as DWORD,
        core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
        KEY_ENUMERATE_SUB_KEYS as REGSAM | get_access_mask(context) as REGSAM,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        core::ptr::addr_of_mut!(hkey),
        core::ptr::null_mut::<DWORD>(),
    ) as LONG;
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    if res == 0 {
        RegCloseKey(hkey);
        return S_OK;
    }
    return HRESULT_FROM_WIN32!(res);
}
#[no_mangle]
pub unsafe extern "C" fn reg_create_key(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(in_0, RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(), 0, &raw mut defkey, core::ptr::null_mut(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(in_0, RUSTCONV_WSTR_2C550169B9D7.as_ptr(), 0, &raw mut subkey, core::ptr::null_mut(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(WBEMPROX_NAMESPACE_CIMV2, RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(), RUSTCONV_WSTR_816E1048CD95.as_ptr(), PARAM_OUT, &raw mut sig);
    if hr != S_OK {
        VariantClear(&raw mut subkey);
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
        if hr != S_OK {
            VariantClear(&raw mut subkey);
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    hr = create_key(
        V_I4!(&raw mut defkey) as INT_PTR as HKEY,
        V_BSTR!(&raw mut subkey) as *const WCHAR,
        context,
        &raw mut retval,
    );
    if hr == S_OK && !out_params.is_null() {
        hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(), 0, &raw mut retval, (CIM_UINT32) as CIMTYPE);
    }

    VariantClear(&raw mut subkey);
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn enum_key(
    root: HKEY,
    subkey: *const WCHAR,
    names: *mut VARIANT,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut strings: *mut BSTR = core::ptr::null_mut();
    let mut tmp: *mut BSTR = core::ptr::null_mut();
    let mut count: DWORD = 2;
    let mut len: DWORD = ARRAY_SIZE!(buf) as DWORD;
    let mut res: LONG = 0;
    let mut i: LONG = 0;

    strings = malloc((count as usize).wrapping_mul(core::mem::size_of::<BSTR>())) as *mut BSTR;
    if strings.is_null() {
        return E_OUTOFMEMORY;
    }
    res = RegOpenKeyExW(
        root,
        subkey as LPCWSTR,
        0 as DWORD,
        KEY_ENUMERATE_SUB_KEYS as REGSAM | get_access_mask(context) as REGSAM,
        core::ptr::addr_of_mut!(hkey),
    ) as LONG;
    if res != 0 {
        set_variant(
            VT_UI4 as VARTYPE,
            res as LONGLONG,
            core::ptr::null_mut(),
            retval,
        );
        free(strings as *mut core::ffi::c_void);
        return S_OK;
    }
    loop {
        if i as DWORD >= count {
            count = count.wrapping_mul(2);
            tmp = realloc(
                strings as *mut core::ffi::c_void,
                (count as usize).wrapping_mul(core::mem::size_of::<BSTR>()),
            ) as *mut BSTR;
            if tmp.is_null() {
                RegCloseKey(hkey);
                free(strings as *mut core::ffi::c_void);
                return E_OUTOFMEMORY;
            }
            strings = tmp;
        }
        res = RegEnumKeyW(
            hkey,
            i as DWORD,
            core::ptr::addr_of_mut!(buf) as LPWSTR,
            len,
        ) as LONG;
        if res == ERROR_NO_MORE_ITEMS as LONG {
            if i != 0 {
                res = ERROR_SUCCESS as LONG;
            }
            break;
        }
        if res != 0 {
            break;
        }
        *strings.offset(i as isize) = SysAllocString(core::ptr::addr_of_mut!(buf) as *mut WCHAR);
        if (*strings.offset(i as isize)).is_null() {
            i -= 1;
            while i >= 0 as LONG {
                SysFreeString(*strings.offset(i as isize));
                i -= 1;
            }
            hr = E_OUTOFMEMORY;
            break;
        }
        i += 1;
    }
    if hr == S_OK && res == 0 {
        hr = to_bstr_array(strings, i as DWORD, names);
        free_bstr_array(strings, i as DWORD);
    }
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    RegCloseKey(hkey);
    free(strings as *mut core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn reg_enum_key(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut names: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        &raw mut defkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        &raw mut subkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_97DA0281F347.as_ptr(),
        PARAM_OUT,
        &raw mut sig,
    );
    if hr != S_OK {
        VariantClear(&raw mut subkey);
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
        if hr != S_OK {
            VariantClear(&raw mut subkey);
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    VariantInit(&raw mut names);
    hr = enum_key(
        (V_I4!(&raw mut defkey) as INT_PTR as HKEY),
        V_BSTR!(&raw mut subkey),
        &raw mut names,
        context,
        &raw mut retval,
    );

    'done: {
        if hr != S_OK {
            break 'done;
        }
        if !out_params.is_null() {
            if V_UI4!(&raw mut retval) == 0 {
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_C6E23C62E5C6.as_ptr(),
                    0,
                    &raw mut names,
                    (CIM_STRING | CIM_FLAG_ARRAY) as CIMTYPE,
                );
                if hr != S_OK {
                    break 'done;
                }
            }
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                &raw mut retval,
                (CIM_UINT32) as CIMTYPE,
            );
        }
    }

    VariantClear(&raw mut names);
    VariantClear(&raw mut subkey);
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn enum_values(
    root: HKEY,
    subkey: *const WCHAR,
    names: *mut VARIANT,
    types: *mut VARIANT,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut value_names: *mut BSTR = core::ptr::null_mut();
    let mut count: DWORD = 0;
    let mut buflen: DWORD = 0;
    let mut len: DWORD = 0;
    let mut value_types: *mut DWORD = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut i: LONG = 0;
    let mut buf: *mut WCHAR = core::ptr::null_mut();

    'done: {
        res = RegOpenKeyExW(
            root,
            subkey,
            0,
            KEY_QUERY_VALUE | get_access_mask(context),
            core::ptr::addr_of_mut!(hkey),
        ) as LONG;
        if res != 0 {
            break 'done;
        }
        res = RegQueryInfoKeyW(
            hkey,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(count),
            core::ptr::addr_of_mut!(buflen),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) as LONG;
        if res != 0 {
            break 'done;
        }

        hr = E_OUTOFMEMORY;
        buf = malloc(
            (buflen.wrapping_add(1) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if buf.is_null() {
            break 'done;
        }
        value_names = malloc(
            (count as size_t).wrapping_mul(core::mem::size_of::<BSTR>() as size_t),
        ) as *mut BSTR;
        if value_names.is_null() {
            break 'done;
        }
        value_types = malloc(
            (count as size_t).wrapping_mul(core::mem::size_of::<DWORD>() as size_t),
        ) as *mut DWORD;
        if value_types.is_null() {
            break 'done;
        }

        hr = S_OK;
        loop {
            len = buflen.wrapping_add(1);
            res = RegEnumValueW(
                hkey,
                i as DWORD,
                buf,
                core::ptr::addr_of_mut!(len),
                core::ptr::null_mut(),
                value_types.offset(i as isize),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as LONG;
            if res == (ERROR_NO_MORE_ITEMS as LONG) {
                if i != 0 {
                    res = ERROR_SUCCESS as LONG;
                }
                break;
            }
            if res != 0 {
                break;
            }
            let v = SysAllocString(buf);
            *value_names.offset(i as isize) = v;
            if v.is_null() {
                i -= 1;
                while i >= (0 as LONG) {
                    SysFreeString(*value_names.offset(i as isize));
                    i -= 1;
                }
                hr = E_OUTOFMEMORY;
                break;
            }
            i += 1;
        }
        if hr == S_OK && res == 0 {
            hr = to_bstr_array(value_names, i as DWORD, names);
            free_bstr_array(value_names, i as DWORD);
            if hr == S_OK {
                hr = to_i4_array(value_types, i as DWORD, types);
            }
        }
    }

    // done:
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    RegCloseKey(hkey);
    free(value_names as *mut core::ffi::c_void);
    free(value_types as *mut core::ffi::c_void);
    free(buf as *mut core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn reg_enum_values(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut names: VARIANT = core::mem::zeroed();
    let mut types: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        core::ptr::addr_of_mut!(defkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        core::ptr::addr_of_mut!(subkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_24F3077A8EB1.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(subkey));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    VariantInit(core::ptr::addr_of_mut!(names));
    VariantInit(core::ptr::addr_of_mut!(types));
    hr = enum_values(
        V_I4!(core::ptr::addr_of_mut!(defkey)) as INT_PTR as HKEY,
        V_BSTR!(core::ptr::addr_of_mut!(subkey)) as *const WCHAR,
        core::ptr::addr_of_mut!(names),
        core::ptr::addr_of_mut!(types),
        context,
        core::ptr::addr_of_mut!(retval),
    );
    'done: {
        if hr != S_OK {
            break 'done;
        }
        if !out_params.is_null() {
            if ((V_UI4!(core::ptr::addr_of_mut!(retval))) == 0) {
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_C6E23C62E5C6.as_ptr(),
                    0,
                    core::ptr::addr_of_mut!(names),
                    (CIM_STRING | CIM_FLAG_ARRAY) as CIMTYPE,
                );
                if hr != S_OK {
                    break 'done;
                }
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_EBF9151BE6F2.as_ptr(),
                    0,
                    core::ptr::addr_of_mut!(types),
                    (CIM_SINT32 | CIM_FLAG_ARRAY) as CIMTYPE,
                );
                if hr != S_OK {
                    break 'done;
                }
            }
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                core::ptr::addr_of_mut!(retval),
                (CIM_UINT32) as CIMTYPE,
            );
        }
    }

    VariantClear(core::ptr::addr_of_mut!(types));
    VariantClear(core::ptr::addr_of_mut!(names));
    VariantClear(core::ptr::addr_of_mut!(subkey));
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn get_stringvalue(
    mut root: HKEY,
    mut subkey: *const WCHAR,
    mut name: *const WCHAR,
    mut value: *mut VARIANT,
    mut context: *mut IWbemContext,
    mut retval: *mut VARIANT,
) -> HRESULT {
    let mut size: DWORD = 0;
    let mut mask: DWORD = 0;
    let mut flags: DWORD = RRF_RT_REG_SZ as DWORD;
    let mut hr: HRESULT = S_OK;
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut res: LONG = 0;
    WINE_TRACE!("%p, %s, %s\n", root, debugstr_w(subkey), debugstr_w(name));
    mask = get_access_mask(context) as DWORD;
    if (mask & KEY_WOW64_64KEY as DWORD) != 0 {
        flags |= RRF_SUBKEY_WOW6464KEY as DWORD;
    } else if (mask & KEY_WOW64_32KEY as DWORD) != 0 {
        flags |= RRF_SUBKEY_WOW6432KEY as DWORD;
    }
    'done: {
        res = RegGetValueW(
            root,
            subkey as LPCWSTR,
            name as LPCWSTR,
            flags,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut(),
            &raw mut size,
        ) as LONG;
        if res != 0 {
            break 'done;
        }
        str = SysAllocStringLen(
            core::ptr::null::<OLECHAR>(),
            (size as usize)
                .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as UINT,
        );
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
        res = RegGetValueW(
            root,
            subkey as LPCWSTR,
            name as LPCWSTR,
            flags,
            core::ptr::null_mut::<DWORD>(),
            str as PVOID,
            &raw mut size,
        ) as LONG;
        if res == 0 {
            set_variant(
                VT_BSTR as VARTYPE,
                0 as LONGLONG,
                str as *mut ::core::ffi::c_void,
                value,
            );
        }
    }
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    if res != 0 {
        SysFreeString(str);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn reg_get_stringvalue(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut name: VARIANT = core::mem::zeroed();
    let mut value: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        core::ptr::addr_of_mut!(defkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        core::ptr::addr_of_mut!(subkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_D9E44D6FEF13.as_ptr(),
        0,
        core::ptr::addr_of_mut!(name),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_340033D066AB.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(name));
            VariantClear(core::ptr::addr_of_mut!(subkey));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    VariantInit(core::ptr::addr_of_mut!(value));
    hr = get_stringvalue(
        V_I4!(core::ptr::addr_of_mut!(defkey)) as INT_PTR as HKEY,
        V_BSTR!(core::ptr::addr_of_mut!(subkey)) as *const WCHAR,
        V_BSTR!(core::ptr::addr_of_mut!(name)) as *const WCHAR,
        core::ptr::addr_of_mut!(value),
        context,
        core::ptr::addr_of_mut!(retval),
    );
    'done: {
        if hr != S_OK {
            break 'done;
        }
        if !out_params.is_null() {
            if V_UI4!(core::ptr::addr_of_mut!(retval)) == 0 {
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_834DE754E629.as_ptr(),
                    0,
                    core::ptr::addr_of_mut!(value),
                    (CIM_STRING) as CIMTYPE,
                );
                if hr != S_OK {
                    break 'done;
                }
            }
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                core::ptr::addr_of_mut!(retval),
                (CIM_UINT32) as CIMTYPE,
            );
        }
    }

    VariantClear(core::ptr::addr_of_mut!(name));
    VariantClear(core::ptr::addr_of_mut!(subkey));
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn to_ui1_array(
    mut value: *mut BYTE,
    mut size: DWORD,
    mut var: *mut VARIANT,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();
    let mut hr: HRESULT = 0;
    let mut i: LONG = 0;
    sa = SafeArrayCreateVector(
        VT_UI1 as VARTYPE,
        0 as LONG,
        size as ULONG,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    i = 0 as LONG;
    while (i as DWORD) < size {
        hr = SafeArrayPutElement(
            sa,
            core::ptr::addr_of_mut!(i),
            value.offset(i as isize) as *mut BYTE as *mut ::core::ffi::c_void,
        );
        if hr != S_OK as HRESULT {
            SafeArrayDestroy(sa);
            return hr;
        }
        i += 1;
    }
    set_variant(
        (VT_UI1 | (VT_ARRAY as i32)) as VARTYPE,
        0 as LONGLONG,
        sa as *mut ::core::ffi::c_void,
        var,
    );
    return S_OK as HRESULT;
}

unsafe extern "C" fn get_binaryvalue(
    root: HKEY,
    subkey: *const WCHAR,
    name: *const WCHAR,
    value: *mut VARIANT,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut size: DWORD = 0;
    let mut mask: DWORD = 0;
    let mut flags: DWORD = RRF_RT_REG_BINARY as DWORD;
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut buf: *mut BYTE = core::ptr::null_mut();
    let mut res: LONG = 0;

    WINE_TRACE!("%p, %s, %s\n", root, debugstr_w(subkey), debugstr_w(name));

    mask = get_access_mask(context) as DWORD;

    if (mask & (KEY_WOW64_64KEY as DWORD)) != 0 {
        flags |= RRF_SUBKEY_WOW6464KEY as DWORD;
    } else if (mask & (KEY_WOW64_32KEY as DWORD)) != 0 {
        flags |= RRF_SUBKEY_WOW6432KEY as DWORD;
    }

    'done: {
        res = RegGetValueW(
            root,
            subkey as LPCWSTR,
            name as LPCWSTR,
            flags,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw mut size,
        ) as LONG;
        if res != 0 {
            break 'done;
        }
        buf = malloc(size as usize) as *mut BYTE;
        if buf.is_null() {
            return E_OUTOFMEMORY as HRESULT;
        }
        res = RegGetValueW(
            root,
            subkey as LPCWSTR,
            name as LPCWSTR,
            flags,
            core::ptr::null_mut(),
            buf as PVOID,
            &raw mut size,
        ) as LONG;
        if res == 0 {
            hr = to_ui1_array(buf, size, value);
        }
    }

    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    free(buf as *mut core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn reg_get_binaryvalue(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut name: VARIANT = core::mem::zeroed();
    let mut value: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        core::ptr::addr_of_mut!(defkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        core::ptr::addr_of_mut!(subkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_D9E44D6FEF13.as_ptr(),
        0,
        core::ptr::addr_of_mut!(name),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_D064B2645625.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(name));
            VariantClear(core::ptr::addr_of_mut!(subkey));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    VariantInit(core::ptr::addr_of_mut!(value));
    'done: {
        hr = get_binaryvalue(
            V_I4!(core::ptr::addr_of_mut!(defkey)) as INT_PTR as HKEY,
            V_BSTR!(core::ptr::addr_of_mut!(subkey)) as *const WCHAR,
            V_BSTR!(core::ptr::addr_of_mut!(name)) as *const WCHAR,
            core::ptr::addr_of_mut!(value),
            context,
            core::ptr::addr_of_mut!(retval),
        );
        if hr != S_OK {
            break 'done;
        }
        if !out_params.is_null() {
            if V_UI4!(core::ptr::addr_of_mut!(retval)) == 0 {
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_0C27251508BD.as_ptr(),
                    0,
                    core::ptr::addr_of_mut!(value),
                    (CIM_UINT8 | CIM_FLAG_ARRAY) as CIMTYPE,
                );
                if hr != S_OK {
                    break 'done;
                }
            }
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                core::ptr::addr_of_mut!(retval),
                CIM_UINT32 as CIMTYPE,
            );
        }
    }

    VariantClear(core::ptr::addr_of_mut!(name));
    VariantClear(core::ptr::addr_of_mut!(subkey));
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn set_stringvalue(
    root: HKEY,
    subkey: *const WCHAR,
    name: *const WCHAR,
    value: *const WCHAR,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    WINE_TRACE!("%p, %s, %s, %s\n", root, debugstr_w(subkey), debugstr_w(name), debugstr_w(value));
    res = RegOpenKeyExW(
        root,
        subkey as LPCWSTR,
        0 as DWORD,
        KEY_SET_VALUE as REGSAM | get_access_mask(context) as REGSAM,
        &raw mut hkey,
    ) as LONG;
    if res != 0 {
        set_variant(
            VT_UI4 as VARTYPE,
            res as LONGLONG,
            core::ptr::null_mut(),
            retval,
        );
        return;
    }
    res = RegSetKeyValueW(
        hkey,
        core::ptr::null::<WCHAR>(),
        name as LPCWSTR,
        REG_SZ as DWORD,
        value as LPCVOID,
        ((lstrlenW(value as LPCWSTR) + 1 as ::core::ffi::c_int)
            as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD,
    ) as LONG;
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    RegCloseKey(hkey);
}
#[no_mangle]
pub unsafe extern "C" fn reg_set_stringvalue(mut obj: *mut IWbemClassObject, mut context: *mut IWbemContext, mut in_0: *mut IWbemClassObject, mut out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut name: VARIANT = core::mem::zeroed();
    let mut value: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        core::ptr::addr_of_mut!(defkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        core::ptr::addr_of_mut!(subkey),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_D9E44D6FEF13.as_ptr(),
        0,
        core::ptr::addr_of_mut!(name),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_834DE754E629.as_ptr(),
        0,
        core::ptr::addr_of_mut!(value),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        VariantClear(core::ptr::addr_of_mut!(subkey));
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_91AF80940BE0.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        VariantClear(core::ptr::addr_of_mut!(subkey));
        VariantClear(core::ptr::addr_of_mut!(value));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(name));
            VariantClear(core::ptr::addr_of_mut!(subkey));
            VariantClear(core::ptr::addr_of_mut!(value));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }

    set_stringvalue(
        V_I4!(core::ptr::addr_of_mut!(defkey)) as INT_PTR as HKEY,
        V_BSTR!(core::ptr::addr_of_mut!(subkey)) as *const WCHAR,
        V_BSTR!(core::ptr::addr_of_mut!(name)) as *const WCHAR,
        V_BSTR!(core::ptr::addr_of_mut!(value)) as *const WCHAR,
        context,
        core::ptr::addr_of_mut!(retval),
    );
    if !out_params.is_null() {
        hr = IWbemClassObject_Put(
            out_params,
            RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
            0,
            core::ptr::addr_of_mut!(retval),
            (CIM_UINT32) as CIMTYPE,
        );
    }

    VariantClear(core::ptr::addr_of_mut!(name));
    VariantClear(core::ptr::addr_of_mut!(subkey));
    VariantClear(core::ptr::addr_of_mut!(value));
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn set_dwordvalue(
    root: HKEY,
    subkey: *const WCHAR,
    name: *const WCHAR,
    mut value: DWORD,
    context: *mut IWbemContext,
    retval: *mut VARIANT,
) {
    let mut hkey: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut res: LONG = 0;
    WINE_TRACE!("%p, %s, %s, %#lx\n", root, debugstr_w(subkey), debugstr_w(name), value);
    res = RegOpenKeyExW(
        root,
        subkey as LPCWSTR,
        0 as DWORD,
        KEY_SET_VALUE as REGSAM | get_access_mask(context) as REGSAM,
        core::ptr::addr_of_mut!(hkey),
    ) as LONG;
    if res != 0 {
        set_variant(
            VT_UI4 as VARTYPE,
            res as LONGLONG,
            core::ptr::null_mut(),
            retval,
        );
        return;
    }
    res = RegSetKeyValueW(
        hkey,
        core::ptr::null::<WCHAR>(),
        name as LPCWSTR,
        REG_DWORD as DWORD,
        core::ptr::addr_of_mut!(value) as LPCVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    ) as LONG;
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    RegCloseKey(hkey);
}
#[no_mangle]
pub unsafe extern "C" fn reg_set_dwordvalue(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut name: VARIANT = core::mem::zeroed();
    let mut value: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = ::core::ptr::null_mut::<IWbemClassObject>();
    let mut out_params: *mut IWbemClassObject = ::core::ptr::null_mut::<IWbemClassObject>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        &raw mut defkey,
        ::core::ptr::null_mut::<CIMTYPE>(),
        ::core::ptr::null_mut::<LONG>(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        &raw mut subkey,
        ::core::ptr::null_mut::<CIMTYPE>(),
        ::core::ptr::null_mut::<LONG>(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_D9E44D6FEF13.as_ptr(),
        0,
        &raw mut name,
        ::core::ptr::null_mut::<CIMTYPE>(),
        ::core::ptr::null_mut::<LONG>(),
    );
    if hr != S_OK {
        VariantClear(&raw mut subkey);
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_0C27251508BD.as_ptr(),
        0,
        &raw mut value,
        ::core::ptr::null_mut::<CIMTYPE>(),
        ::core::ptr::null_mut::<LONG>(),
    );
    if hr != S_OK {
        VariantClear(&raw mut name);
        VariantClear(&raw mut subkey);
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_4E471FB35C83.as_ptr(),
        PARAM_OUT,
        &raw mut sig,
    );
    if hr != S_OK {
        VariantClear(&raw mut name);
        VariantClear(&raw mut subkey);
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            &raw mut out_params,
        );
        if hr != S_OK {
            VariantClear(&raw mut name);
            VariantClear(&raw mut subkey);
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    set_dwordvalue(
        V_I4!(&raw mut defkey) as INT_PTR as HKEY,
        V_BSTR!(&raw mut subkey) as *const WCHAR,
        V_BSTR!(&raw mut name) as *const WCHAR,
        V_UI4!(&raw mut value) as DWORD,
        context,
        &raw mut retval,
    );
    if !out_params.is_null() {
        hr = IWbemClassObject_Put(
            out_params,
            RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
            0,
            &raw mut retval,
            CIM_UINT32 as CIMTYPE,
        );
    }

    VariantClear(&raw mut name);
    VariantClear(&raw mut subkey);
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}

unsafe extern "C" fn delete_key(
    mut root: HKEY,
    mut subkey: *const WCHAR,
    mut context: *mut IWbemContext,
    mut retval: *mut VARIANT,
) {
    let mut res: LONG = 0;
    TRACE!("%p, %s\n", root, debugstr_w(subkey));
    res = RegDeleteKeyExW(
        root,
        subkey as LPCWSTR,
        get_access_mask(context) as REGSAM,
        0 as DWORD,
    ) as LONG;
    set_variant(
        VT_UI4 as VARTYPE,
        res as LONGLONG,
        NULL,
        retval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn reg_delete_key(mut obj: *mut IWbemClassObject, mut context: *mut IWbemContext, mut in_0: *mut IWbemClassObject, mut out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut defkey: VARIANT = core::mem::zeroed();
    let mut subkey: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_F6EFC36E7C86.as_ptr(),
        0,
        &raw mut defkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }
    hr = IWbemClassObject_Get(
        in_0,
        RUSTCONV_WSTR_2C550169B9D7.as_ptr(),
        0,
        &raw mut subkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_A1CDAB70DD84.as_ptr(),
        RUSTCONV_WSTR_E6F0A91465C5.as_ptr(),
        PARAM_OUT,
        &raw mut sig,
    );
    if hr != S_OK {
        VariantClear(&raw mut subkey);
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
        if hr != S_OK {
            VariantClear(&raw mut subkey);
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    delete_key(
        V_I4!(&raw mut defkey) as INT_PTR as HKEY,
        V_BSTR!(&raw mut subkey),
        context,
        &raw mut retval,
    );
    if !out_params.is_null() {
        hr = IWbemClassObject_Put(
            out_params,
            RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
            0,
            &raw mut retval,
            (CIM_UINT32) as CIMTYPE,
        );
    }

    VariantClear(&raw mut subkey);
    IWbemClassObject_Release(sig);
    if hr == S_OK && !out.is_null() {
        *out = out_params;
        IWbemClassObject_AddRef(out_params);
    }
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    return hr;
}
