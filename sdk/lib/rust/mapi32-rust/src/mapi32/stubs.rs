use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type LPMAPIFORMMGR = PVOID;
pub type LPADDRESSBOOK = PVOID;

#[no_mangle]
pub unsafe extern "system" fn MAPIOpenFormMgr(
    pSession: LPMAPISESSION,
    ppmgr: *mut LPMAPIFORMMGR,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn OpenTnefStream(
    lpvSupport: LPVOID,
    lpStream: LPSTREAM,
    lpszStreamName: LPTSTR,
    ulFlags: ULONG,
    lpMessage: LPMESSAGE,
    wKey: WORD,
    lppTNEF: *mut LPSTREAM,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn OpenTnefStreamEx(
    lpvSupport: LPVOID,
    lpStream: LPSTREAM,
    lpszStreamName: LPTSTR,
    ulFlags: ULONG,
    lpMessage: LPMESSAGE,
    wKeyVal: WORD,
    lpAddressBook: LPADDRESSBOOK,
    lppTNEF: *mut LPSTREAM,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetTnefStreamCodepage(
    lpStream: LPSTREAM,
    lpulCodepage: *mut ULONG,
    lpulSubCodepage: *mut ULONG,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RTFSync(
    lpMessage: LPMESSAGE,
    ulFlags: ULONG,
    lpfMessageUpdated: *mut BOOL,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn HrGetOmiProvidersFlags(
    dwUnknown1: DWORD,
    dwUnknown2: DWORD,
) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn HrSetOmiProvidersFlagsInvalid(dwUnknown1: DWORD) -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetOutlookVersion() -> ULONG {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn FixMAPI() -> HRESULT {
    // UNIMPLEMENTED;
    E_NOTIMPL
}
