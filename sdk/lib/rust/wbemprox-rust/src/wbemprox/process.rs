use crate::wbemprox::class::create_signature;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_143DF792730B: [u16; 17] = [
    0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0044, 0x0069, 0x0072,
    0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_5DA7525FBFA3: [u16; 7] = [0x0043u16, 0x0072, 0x0065, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_7507FC717B22: [u16; 12] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x004C, 0x0069, 0x006E,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_79F5CB2D5A4D: [u16; 9] = [0x0047u16, 0x0065, 0x0074, 0x004F, 0x0077, 0x006E, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_980C44F56507: [u16; 14] = [
    0x0057u16, 0x0069, 0x006E, 0x0033, 0x0032, 0x005F, 0x0050, 0x0072, 0x006F, 0x0063,
    0x0065, 0x0073, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_AC20A36FAE3A: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B170F156B0A6: [u16; 26] = [
    0x0050u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0053, 0x0074, 0x0061,
    0x0072, 0x0074, 0x0075, 0x0070, 0x0049, 0x006E, 0x0066, 0x006F, 0x0072, 0x006D,
    0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_B539C2422917: [u16; 10] = [0x0050u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0049, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F72BD237063F: [u16; 7] = [0x0044u16, 0x006F, 0x006D, 0x0061, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_FB538A5E49E1: [u16; 5] = [0x0055u16, 0x0073, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

unsafe extern "C" fn get_owner(
    user: *mut VARIANT,
    domain: *mut VARIANT,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut len: DWORD;
    let mut error: UINT = 8;

    'done: {
        len = 0;
        GetUserNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(len));
        if GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            break 'done;
        }
        (*user).n1.n2.n3.bstrVal = SysAllocStringLen(
            core::ptr::null(),
            len - 1,
        );
        if (*user).n1.n2.n3.bstrVal.is_null() {
            break 'done;
        }
        (*user).n1.n2.vt = (VT_BSTR as u16);
        if GetUserNameW(
            (*user).n1.n2.n3.bstrVal,
            core::ptr::addr_of_mut!(len),
        ) == 0
        {
            break 'done;
        }

        len = 0;
        GetComputerNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(len));
        if GetLastError() != ERROR_BUFFER_OVERFLOW {
            break 'done;
        }
        (*domain).n1.n2.n3.bstrVal = SysAllocStringLen(
            core::ptr::null(),
            len - 1,
        );
        if (*domain).n1.n2.n3.bstrVal.is_null() {
            break 'done;
        }
        (*domain).n1.n2.vt = (VT_BSTR as u16);
        if GetComputerNameW(
            (*domain).n1.n2.n3.bstrVal,
            core::ptr::addr_of_mut!(len),
        ) == 0
        {
            break 'done;
        }

        error = 0;
    }

    if error != 0 {
        VariantClear(user);
        VariantClear(domain);
    }
    set_variant(
        (VT_UI4) as VARTYPE,
        error as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn process_get_owner(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut user: VARIANT = core::mem::zeroed();
    let mut domain: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = create_signature(WBEMPROX_NAMESPACE_CIMV2, RUSTCONV_WSTR_980C44F56507.as_ptr(), RUSTCONV_WSTR_79F5CB2D5A4D.as_ptr(), PARAM_OUT, &raw mut sig);
    if hr != S_OK {
        return hr;
    }

    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
        if hr != S_OK {
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    VariantInit(&raw mut user);
    VariantInit(&raw mut domain);
    hr = get_owner(&raw mut user, &raw mut domain, &raw mut retval);
    'done: {
        if hr != S_OK {
            break 'done;
        }
        if !out_params.is_null() {
            if ((V_UI4!(&raw mut retval)) == 0) {
                hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_FB538A5E49E1.as_ptr(), 0, &raw mut user, (CIM_STRING) as CIMTYPE);
                if hr != S_OK {
                    break 'done;
                }
                hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_F72BD237063F.as_ptr(), 0, &raw mut domain, (CIM_STRING) as CIMTYPE);
                if hr != S_OK {
                    break 'done;
                }
            }
            hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(), 0, &raw mut retval, (CIM_UINT32) as CIMTYPE);
        }
    }

    VariantClear(&raw mut user);
    VariantClear(&raw mut domain);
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
#[no_mangle]
pub unsafe extern "C" fn process_create(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut command_line: VARIANT = core::mem::zeroed();
    let mut current_directory: VARIANT = core::mem::zeroed();
    let mut startup_info: VARIANT = core::mem::zeroed();
    let mut ret: HRESULT = (WBEM_E_INVALID_PARAMETER) as i32;
    let mut hr: HRESULT = 0;
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut error: UINT32 = 0;
    let mut v: VARIANT = core::mem::zeroed();
    let mut bret: BOOL = 0;
    let mut type_: CIMTYPE = 0;

    *out = core::ptr::null_mut();

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_980C44F56507.as_ptr(),
        RUSTCONV_WSTR_5DA7525FBFA3.as_ptr(),
        PARAM_OUT,
        &raw mut sig,
    );
    if hr != 0 {
        return hr;
    }

    VariantInit(&raw mut command_line);
    VariantInit(&raw mut current_directory);
    VariantInit(&raw mut startup_info);

    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_7507FC717B22.as_ptr(),
        0,
        &raw mut command_line,
        &raw mut type_,
        core::ptr::null_mut(),
    );
    if hr < 0 || V_VT!(&raw mut command_line) != (VT_BSTR as u16) {
        WARN!(
            "invalid CommandLine, hr %#lx, type %u\n",
            hr,
            V_VT!(&raw mut command_line) as c_uint
        );
    } else {
        TRACE!(
            "CommandLine %s.\n",
            debugstr_w(V_BSTR!(&raw mut command_line))
        );
    }

    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_143DF792730B.as_ptr(),
        0,
        &raw mut current_directory,
        &raw mut type_,
        core::ptr::null_mut(),
    );
    if hr < 0 || V_VT!(&raw mut current_directory) != (VT_BSTR as u16) {
        WARN!(
            "invalid CurrentDirectory, hr %#lx, type %u\n",
            hr,
            V_VT!(&raw mut current_directory) as c_uint
        );
    } else {
        TRACE!(
            "CurrentDirectory %s.\n",
            debugstr_w(V_BSTR!(&raw mut current_directory))
        );
    }

    if IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_B170F156B0A6.as_ptr(),
        0,
        &raw mut startup_info,
        &raw mut type_,
        core::ptr::null_mut(),
    ) >= 0
        && V_VT!(&raw mut startup_info) == VT_UNKNOWN
        && !V_UNKNOWN!(&raw mut startup_info).is_null()
    {
        FIXME!(
            "ProcessStartupInformation is not implemented, vt_type %u, type %lu, val %p\n",
            V_VT!(&raw mut startup_info) as c_uint,
            type_,
            V_UNKNOWN!(&raw mut startup_info)
        );
    }

    'done: {
        if !out.is_null() {
            hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
            if hr != 0 {
                ret = hr;
                break 'done;
            }
        }

        memset(
            &raw mut si as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<STARTUPINFOW>() as usize,
        );
        si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;

        if V_VT!(&raw mut command_line) == (VT_BSTR as u16)
            && !V_BSTR!(&raw mut command_line).is_null()
        {
            bret = CreateProcessW(
                core::ptr::null_mut(),
                V_BSTR!(&raw mut command_line),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (FALSE) as BOOL,
                0,
                core::ptr::null_mut(),
                if V_VT!(&raw mut current_directory) == (VT_BSTR as u16) {
                    V_BSTR!(&raw mut current_directory)
                } else {
                    core::ptr::null_mut()
                },
                &raw mut si,
                &raw mut pi,
            );

            if bret != 0 {
                CloseHandle(pi.hThread);
                CloseHandle(pi.hProcess);
                error = 0;
            } else {
                match GetLastError() {
                    ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => {
                        error = 9;
                    }
                    ERROR_ACCESS_DENIED => {
                        error = 2;
                    }
                    _ => {
                        error = 8;
                    }
                }
            }
        } else {
            bret = (FALSE as i32);
            error = 21;
        }

        if !out.is_null() {
            VariantInit(&raw mut v);

            v.n1.n2.vt = (VT_UI4 as u16);
            v.n1.n2.n3.ulVal = pi.dwProcessId as ULONG;

            if bret != 0 {
                ret = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_B539C2422917.as_ptr(),
                    0,
                    &raw mut v,
                    0,
                );
                if ret != 0 {
                    break 'done;
                }
            }

            v.n1.n2.n3.ulVal = error as ULONG;
            ret = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                &raw mut v,
                0,
            );
            if ret != 0 {
                break 'done;
            }

            *out = out_params;
            IWbemClassObject_AddRef(out_params);
        }
        ret = S_OK;
    }

    // done:
    IWbemClassObject_Release(sig);
    if !out_params.is_null() {
        IWbemClassObject_Release(out_params);
    }
    VariantClear(&raw mut command_line);
    VariantClear(&raw mut current_directory);
    VariantClear(&raw mut startup_info);

    return ret;
}
