use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn PvkGetCryptProv(
    hwnd: HWND,
    pwszCaption: LPCWSTR,
    pwszCapiProvider: LPCWSTR,
    dwProviderType: DWORD,
    pwszPvkFile: LPCWSTR,
    pwszKeyContainerName: LPCWSTR,
    pdwKeySpec: *mut DWORD,
    ppwszTmpContainer: *mut LPWSTR,
    phCryptProv: *mut HCRYPTPROV,
) -> HRESULT {
    FIXME!("%p %s %s %ld %s %s %p %p %p stub\n", hwnd, debugstr_w(pwszCaption), debugstr_w(pwszCapiProvider), dwProviderType, debugstr_w(pwszPvkFile), debugstr_w(pwszKeyContainerName), pdwKeySpec, ppwszTmpContainer, phCryptProv);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn PvkPrivateKeyAcquireContextFromMemory(
    pwszProvName: LPCWSTR,
    dwProvType: DWORD,
    pbData: *mut BYTE,
    cbData: DWORD,
    hwndOwner: HWND,
    pwszKeyName: LPCWSTR,
    pdwKeySpec: *mut DWORD,
    phCryptProv: *mut HCRYPTPROV,
    ppwszTmpContainer: *mut LPWSTR,
) -> BOOL {
    FIXME!("%s %ld %p %ld %p %s %p %p %p stub\n", debugstr_w(pwszProvName), dwProvType, pbData, cbData, hwndOwner, debugstr_w(pwszKeyName), pdwKeySpec, phCryptProv, ppwszTmpContainer);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn PvkFreeCryptProv(
    hProv: HCRYPTPROV,
    pwszCapiProvider: LPCWSTR,
    dwProviderType: DWORD,
    pwszTmpContainer: LPWSTR,
) {
    FIXME!("%08Ix %s %ld %s stub\n", hProv, debugstr_w(pwszCapiProvider), dwProviderType, debugstr_w(pwszTmpContainer));
}

#[no_mangle]
pub unsafe extern "system" fn SignerSign(
    subject: *mut SIGNER_SUBJECT_INFO,
    cert: *mut SIGNER_CERT,
    signature: *mut SIGNER_SIGNATURE_INFO,
    provider: *mut SIGNER_PROVIDER_INFO,
    timestamp: *const WCHAR,
    attrs: *mut CRYPT_ATTRIBUTES,
    sip_data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("%p %p %p %p %s %p %p stub\n", subject, cert, signature, provider, debugstr_w(timestamp), attrs, sip_data);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SignerSignEx(
    flags: DWORD,
    subject_info: *mut SIGNER_SUBJECT_INFO,
    signer_cert: *mut SIGNER_CERT,
    signature_info: *mut SIGNER_SIGNATURE_INFO,
    provider_info: *mut SIGNER_PROVIDER_INFO,
    http_time_stamp: *const WCHAR,
    request: *mut CRYPT_ATTRIBUTES,
    sip_data: *mut core::ffi::c_void,
    signer_context: *mut *mut SIGNER_CONTEXT,
) -> HRESULT {
    FIXME!("%lx %p %p %p %p %s %p %p %p stub\n", flags, subject_info, signer_cert, signature_info, provider_info, wine_dbgstr_w(http_time_stamp), request, sip_data, signer_cert);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SignerFreeSignerContext(signer_context: *mut SIGNER_CONTEXT) -> HRESULT {
    heap_free(signer_context as *mut core::ffi::c_void);
    return S_OK;
}
