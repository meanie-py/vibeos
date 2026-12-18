use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn schan_AcceptSecurityContext(
    phCredential: PCredHandle,
    phContext: PCtxtHandle,
    pInput: PSecBufferDesc,
    fContextReq: ULONG,
    TargetDataRep: ULONG,
    phNewContext: PCtxtHandle,
    pOutput: PSecBufferDesc,
    pfContextAttr: *mut ULONG,
    ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    SEC_E_UNSUPPORTED_FUNCTION
}

#[no_mangle]
pub unsafe extern "system" fn schan_ApplyControlToken(
    phContext: PCtxtHandle,
    pInput: PSecBufferDesc,
) -> SECURITY_STATUS {
    SEC_E_UNSUPPORTED_FUNCTION
}

#[no_mangle]
pub unsafe extern "system" fn schan_CompleteAuthToken(
    phContext: PCtxtHandle,
    pToken: PSecBufferDesc,
) -> SECURITY_STATUS {
    SEC_E_UNSUPPORTED_FUNCTION
}

#[no_mangle]
pub unsafe extern "system" fn schan_ImpersonateSecurityContext(
    phContext: PCtxtHandle,
) -> SECURITY_STATUS {
    SEC_E_UNSUPPORTED_FUNCTION
}
