use crate::wbemprox::class::create_signature;
use crate::wbemprox::query::set_variant;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_69EF088F0869: [u16; 12] = [
    0x0053u16, 0x0074, 0x006F, 0x0070, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_76E480513E2C: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_9E206DC7A306: [u16; 13] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069,
    0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_AC20A36FAE3A: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_AE00C6B79318: [u16; 13] = [
    0x0050u16, 0x0061, 0x0075, 0x0073, 0x0065, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069,
    0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_E87B2D863D50: [u16; 14] = [
    0x0057u16, 0x0069, 0x006E, 0x0033, 0x0032, 0x005F, 0x0053, 0x0065, 0x0072, 0x0076,
    0x0069, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_EFDBBA8A0BED: [u16; 14] = [
    0x0052u16, 0x0065, 0x0073, 0x0075, 0x006D, 0x0065, 0x0053, 0x0065, 0x0072, 0x0076,
    0x0069, 0x0063, 0x0065, 0x0000,
];

use core::ffi::c_void;

unsafe extern "C" fn map_error(mut error: DWORD) -> UINT {
    match error {
        ERROR_SUCCESS => return 0,
        ERROR_ACCESS_DENIED => return 2,
        ERROR_DEPENDENT_SERVICES_RUNNING => return 3,
        ERROR_INVALID_SERVICE_CONTROL => return 4,
        ERROR_SERVICE_CANNOT_ACCEPT_CTRL => return 5,
        ERROR_SERVICE_NOT_ACTIVE => return 6,
        ERROR_SERVICE_REQUEST_TIMEOUT => return 7,
        ERROR_SERVICE_ALREADY_RUNNING => return 10,
        _ => {
            WARN!("unknown error %lu\n", error);
        }
    }
    return 8;
}

unsafe extern "C" fn control_service(
    name: *const WCHAR,
    control: DWORD,
    retval: *mut VARIANT,
) -> HRESULT {
    let mut manager: SC_HANDLE = core::ptr::null_mut();
    let mut service: SC_HANDLE = core::ptr::null_mut();
    let mut status: SERVICE_STATUS = core::mem::zeroed();
    let mut error: UINT = 0 as UINT;

    'done: {
        manager = OpenSCManagerW(
            core::ptr::null::<WCHAR>(),
            core::ptr::null::<WCHAR>(),
            SC_MANAGER_ENUMERATE_SERVICE as DWORD,
        );
        if manager.is_null() {
            error = map_error(GetLastError());
            break 'done;
        }
        service = OpenServiceW(
            manager,
            name as LPCWSTR,
            (SERVICE_STOP | SERVICE_START | SERVICE_PAUSE_CONTINUE) as DWORD,
        );
        if service.is_null() {
            error = map_error(GetLastError());
            break 'done;
        }
        if ControlService(service, control, core::ptr::addr_of_mut!(status)) == 0 {
            error = map_error(GetLastError());
        }
        CloseServiceHandle(service);
    }

    set_variant(
        VT_UI4 as VARTYPE,
        error as LONGLONG,
        core::ptr::null_mut(),
        retval,
    );
    if !manager.is_null() {
        CloseServiceHandle(manager);
    }
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn service_pause_service(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut name: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IWbemClassObject_Get(obj, RUSTCONV_WSTR_76E480513E2C.as_ptr(), 0, core::ptr::addr_of_mut!(name), core::ptr::null_mut(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(WBEMPROX_NAMESPACE_CIMV2, RUSTCONV_WSTR_E87B2D863D50.as_ptr(), RUSTCONV_WSTR_AE00C6B79318.as_ptr(), PARAM_OUT, core::ptr::addr_of_mut!(sig));
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, core::ptr::addr_of_mut!(out_params));
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(name));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    'done: {
        hr = control_service(V_BSTR!(core::ptr::addr_of_mut!(name)), SERVICE_CONTROL_PAUSE, core::ptr::addr_of_mut!(retval));
        if hr != S_OK {
            break 'done;
        }

        if !out_params.is_null() {
            hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(), 0, core::ptr::addr_of_mut!(retval), (CIM_UINT32) as CIMTYPE);
        }
    }

    VariantClear(core::ptr::addr_of_mut!(name));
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
pub unsafe extern "C" fn service_resume_service(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut name: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWbemClassObject_Get(obj, RUSTCONV_WSTR_76E480513E2C.as_ptr(), 0, core::ptr::addr_of_mut!(name), core::ptr::null_mut(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(WBEMPROX_NAMESPACE_CIMV2, RUSTCONV_WSTR_E87B2D863D50.as_ptr(), RUSTCONV_WSTR_EFDBBA8A0BED.as_ptr(), PARAM_OUT, core::ptr::addr_of_mut!(sig));
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, core::ptr::addr_of_mut!(out_params));
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(name));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }

    'done: {
        hr = control_service(V_BSTR!(core::ptr::addr_of_mut!(name)), SERVICE_CONTROL_CONTINUE, core::ptr::addr_of_mut!(retval));
        if hr != S_OK {
            break 'done;
        }

        if !out_params.is_null() {
            hr = IWbemClassObject_Put(out_params, RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(), 0, core::ptr::addr_of_mut!(retval), (CIM_UINT32) as CIMTYPE);
        }
    }

    VariantClear(core::ptr::addr_of_mut!(name));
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

unsafe extern "C" fn start_service(name: *const WCHAR, retval: *mut VARIANT) -> HRESULT {
    let mut manager: SC_HANDLE = core::ptr::null_mut();
    let mut service: SC_HANDLE = core::ptr::null_mut();
    let mut error: UINT = 0;

    'done: {
        manager = OpenSCManagerW(core::ptr::null(), core::ptr::null(), SC_MANAGER_ENUMERATE_SERVICE as DWORD);
        if manager.is_null() {
            error = map_error(GetLastError());
            break 'done;
        }
        service = OpenServiceW(manager, name, SERVICE_START as DWORD);
        if service.is_null() {
            error = map_error(GetLastError());
            break 'done;
        }
        if StartServiceW(service, 0 as DWORD, core::ptr::null_mut()) == 0 {
            error = map_error(GetLastError());
        }
        CloseServiceHandle(service);
    }

    set_variant((VT_UI4) as VARTYPE, (error) as LONGLONG, core::ptr::null_mut(), retval);
    if !manager.is_null() {
        CloseServiceHandle(manager);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn service_start_service(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut name: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        obj,
        RUSTCONV_WSTR_76E480513E2C.as_ptr(),
        0,
        core::ptr::addr_of_mut!(name),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_E87B2D863D50.as_ptr(),
        RUSTCONV_WSTR_9E206DC7A306.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(name));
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
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    hr = start_service(
        V_BSTR!(core::ptr::addr_of_mut!(name)) as *const u16,
        core::ptr::addr_of_mut!(retval),
    );
    'done: {
        if hr != S_OK {
            break 'done;
        }

        if !out_params.is_null() {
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
pub unsafe extern "C" fn service_stop_service(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_0: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut name: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = IWbemClassObject_Get(
        obj,
        RUSTCONV_WSTR_76E480513E2C.as_ptr(),
        0,
        &raw mut name,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_E87B2D863D50.as_ptr(),
        RUSTCONV_WSTR_69EF088F0869.as_ptr(),
        PARAM_OUT,
        &raw mut sig,
    );
    if hr != S_OK {
        VariantClear(&raw mut name);
        return hr;
    }
    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(sig, 0, &raw mut out_params);
        if hr != S_OK {
            VariantClear(&raw mut name);
            IWbemClassObject_Release(sig);
            return hr;
        }
    }
    'done: {
        hr = control_service(
            V_BSTR!(&raw mut name),
            SERVICE_CONTROL_STOP,
            &raw mut retval,
        );
        if hr != S_OK {
            break 'done;
        }

        if !out_params.is_null() {
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                &raw mut retval,
                (CIM_UINT32) as CIMTYPE,
            );
        }
    }
    VariantClear(&raw mut name);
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
