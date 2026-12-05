use crate::wbemprox::class::create_signature;
use crate::wbemprox::query::set_variant;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_277A85BFAEAD: [u16; 14] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0052, 0x0065, 0x0073, 0x0074,
    0x006F, 0x0072, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_32491EF24F87: [u16; 6] = [0x0044u16, 0x0072, 0x0069, 0x0076, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_AC20A36FAE3A: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_D0065156FE9C: [u16; 7] = [0x0045u16, 0x006E, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];

use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn sysrestore_create(obj: *mut IWbemClassObject, context: *mut IWbemContext, r#in: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "C" fn sysrestore_disable(obj: *mut IWbemClassObject, context: *mut IWbemContext, r#in: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn sysrestore_enable(obj: *mut IWbemClassObject, context: *mut IWbemContext, in_: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut drive: VARIANT = core::mem::zeroed();
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IWbemClassObject_Get(
        in_,
        RUSTCONV_WSTR_32491EF24F87.as_ptr(),
        0,
        core::ptr::addr_of_mut!(drive),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_277A85BFAEAD.as_ptr(),
        RUSTCONV_WSTR_D0065156FE9C.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );
    if hr != S_OK {
        VariantClear(core::ptr::addr_of_mut!(drive));
        return hr;
    }

    if !out.is_null() {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );
        if hr != S_OK {
            VariantClear(core::ptr::addr_of_mut!(drive));
            IWbemClassObject_Release(sig);
            return hr;
        }
    }

    VariantClear(core::ptr::addr_of_mut!(drive));
    IWbemClassObject_Release(sig);

    if !out_params.is_null() {
        set_variant(
            (VT_UI4) as VARTYPE,
            (ERROR_SUCCESS) as LONGLONG,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(retval),
        );
        hr = IWbemClassObject_Put(
            out_params,
            RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
            0,
            core::ptr::addr_of_mut!(retval),
            (CIM_UINT32) as CIMTYPE,
        );
    }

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
pub unsafe extern "C" fn sysrestore_get_last_status(obj: *mut IWbemClassObject, context: *mut IWbemContext, r#in: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    // FIXME("stub\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "C" fn sysrestore_restore(obj: *mut IWbemClassObject, context: *mut IWbemContext, r#in: *mut IWbemClassObject, out: *mut *mut IWbemClassObject) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}
