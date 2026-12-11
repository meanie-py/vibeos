use crate::wintrust::asn::BOOL;
use crate::wintrust::asn::BYTE;
use crate::wintrust::asn::DWORD;
use crate::wintrust::register::WintrustLoadFunctionPointers;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static szOID_AUTHORITY_KEY_IDENTIFIER: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"2.5.29.1\0") };

pub static szOID_AUTHORITY_KEY_IDENTIFIER2: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"2.5.29.35\0") };

static mut Software_Publishing: [WCHAR; 87] = [
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut State: [WCHAR; 6] = [
    'S' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const __wine_dbch_default: [u8; 9] = *b"wintrust\0";

pub type wintrust_step_func = Option<unsafe extern "system" fn(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct wintrust_step {
    pub func: wintrust_step_func,
    pub error_index: DWORD,
}

#[no_mangle]
pub unsafe extern "system" fn TrustIsCertificateSelfSigned(cert: PCCERT_CONTEXT) -> BOOL {
    let mut ext: PCERT_EXTENSION;
    let mut size: DWORD = core::mem::zeroed();
    let mut ret: BOOL;

    ext = CertFindExtension(
        szOID_AUTHORITY_KEY_IDENTIFIER2.as_ptr() as LPCSTR,
        (*(*cert).pCertInfo).cExtension,
        (*(*cert).pCertInfo).rgExtension as *mut CERT_EXTENSION,
    );
    if !ext.is_null() {
        let mut info: *mut CERT_AUTHORITY_KEY_ID2_INFO = core::ptr::null_mut();
        ret = CryptDecodeObjectEx(
            (*cert).dwCertEncodingType,
            X509_AUTHORITY_KEY_ID2,
            (*ext).Value.pbData,
            (*ext).Value.cbData,
            (CRYPT_DECODE_ALLOC_FLAG | CRYPT_DECODE_NOCOPY_FLAG) as DWORD,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );
        if ret != 0 {
            if (*info).AuthorityCertIssuer.cAltEntry != 0
                && (*info).AuthorityCertSerialNumber.cbData != 0
            {
                let mut directoryName: PCERT_ALT_NAME_ENTRY = core::ptr::null_mut();
                let mut i: DWORD;
                i = 0;
                while directoryName.is_null() && i < (*info).AuthorityCertIssuer.cAltEntry {
                    if (*(*info).AuthorityCertIssuer.rgAltEntry.offset(i as isize))
                        .dwAltNameChoice
                        == CERT_ALT_NAME_DIRECTORY_NAME
                    {
                        directoryName = (*info).AuthorityCertIssuer.rgAltEntry.offset(i as isize)
                            as *mut CERT_ALT_NAME_ENTRY
                            as PCERT_ALT_NAME_ENTRY;
                    }
                    i = i.wrapping_add(1);
                }
                if !directoryName.is_null() {
                    ret = (CertCompareCertificateName(
                        (*cert).dwCertEncodingType,
                        core::ptr::addr_of_mut!((*directoryName).__bindgen_anon_1.DirectoryName),
                        core::ptr::addr_of_mut!((*(*cert).pCertInfo).Issuer),
                    ) != 0
                        && CertCompareIntegerBlob(
                            core::ptr::addr_of_mut!((*info).AuthorityCertSerialNumber),
                            core::ptr::addr_of_mut!((*(*cert).pCertInfo).SerialNumber),
                        ) != 0) as core::ffi::c_int as BOOL;
                } else {
                    ret = (FALSE) as BOOL;
                }
            } else if (*info).KeyId.cbData != 0 {
                ret = CertGetCertificateContextProperty(
                    cert,
                    CERT_KEY_IDENTIFIER_PROP_ID,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(size),
                );
                if ret != 0 && size == (*info).KeyId.cbData {
                    let mut buf: LPBYTE = CryptMemAlloc(size as ULONG) as LPBYTE;
                    if !buf.is_null() {
                        CertGetCertificateContextProperty(
                            cert,
                            CERT_KEY_IDENTIFIER_PROP_ID,
                            buf as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(size),
                        );
                        ret = (memcmp(
                            buf as *const core::ffi::c_void,
                            (*info).KeyId.pbData as *const core::ffi::c_void,
                            size as usize,
                        ) == 0) as core::ffi::c_int as BOOL;
                        CryptMemFree(buf as LPVOID);
                    } else {
                        ret = (FALSE) as BOOL;
                    }
                } else {
                    ret = (FALSE) as BOOL;
                }
            }
            LocalFree(info as HLOCAL);
        }
    } else {
        ext = CertFindExtension(
            szOID_AUTHORITY_KEY_IDENTIFIER.as_ptr() as LPCSTR,
            (*(*cert).pCertInfo).cExtension,
            (*(*cert).pCertInfo).rgExtension as *mut CERT_EXTENSION,
        );
        if !ext.is_null() {
            let mut info: *mut CERT_AUTHORITY_KEY_ID_INFO = core::ptr::null_mut();
            ret = CryptDecodeObjectEx(
                (*cert).dwCertEncodingType,
                X509_AUTHORITY_KEY_ID,
                (*ext).Value.pbData,
                (*ext).Value.cbData,
                (CRYPT_DECODE_ALLOC_FLAG | CRYPT_DECODE_NOCOPY_FLAG) as DWORD,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            );
            if ret != 0 {
                if (*info).CertIssuer.cbData != 0 && (*info).CertSerialNumber.cbData != 0 {
                    ret = (CertCompareCertificateName(
                        (*cert).dwCertEncodingType,
                        core::ptr::addr_of_mut!((*info).CertIssuer),
                        core::ptr::addr_of_mut!((*(*cert).pCertInfo).Issuer),
                    ) != 0
                        && CertCompareIntegerBlob(
                            core::ptr::addr_of_mut!((*info).CertSerialNumber),
                            core::ptr::addr_of_mut!((*(*cert).pCertInfo).SerialNumber),
                        ) != 0) as core::ffi::c_int as BOOL;
                } else if (*info).KeyId.cbData != 0 {
                    ret = CertGetCertificateContextProperty(
                        cert,
                        CERT_KEY_IDENTIFIER_PROP_ID,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(size),
                    );
                    if ret != 0 && size == (*info).KeyId.cbData {
                        let mut buf: LPBYTE = CryptMemAlloc(size as ULONG) as LPBYTE;
                        if !buf.is_null() {
                            CertGetCertificateContextProperty(
                                cert,
                                CERT_KEY_IDENTIFIER_PROP_ID,
                                buf as *mut core::ffi::c_void,
                                core::ptr::addr_of_mut!(size),
                            );
                            ret = (memcmp(
                                buf as *const core::ffi::c_void,
                                (*info).KeyId.pbData as *const core::ffi::c_void,
                                size as usize,
                            ) == 0) as core::ffi::c_int as BOOL;
                            CryptMemFree(buf as LPVOID);
                        } else {
                            ret = (FALSE) as BOOL;
                        }
                    } else {
                        ret = (FALSE) as BOOL;
                    }
                } else {
                    ret = (FALSE) as BOOL;
                }
                LocalFree(info as HLOCAL);
            }
        } else {
            ret = CertCompareCertificateName(
                (*cert).dwCertEncodingType,
                core::ptr::addr_of_mut!((*(*cert).pCertInfo).Subject),
                core::ptr::addr_of_mut!((*(*cert).pCertInfo).Issuer),
            );
        }
    }
    return ret;
}

unsafe extern "C" fn WINTRUST_ExecuteSteps(steps: *const wintrust_step, numSteps: DWORD, provData: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut i: DWORD = 0;
    let mut err: DWORD = ERROR_SUCCESS;

    while !(err != 0) && i < numSteps {
        err = (*steps.offset(i as isize)).func.unwrap_unchecked()(provData) as DWORD;
        if err != 0 {
            err = *(*provData).padwTrustStepErrors.offset((*steps.offset(i as isize)).error_index as isize);
        }
        i = i.wrapping_add(1);
    }
    return err;
}

unsafe extern "C" fn WINTRUST_AllocateProviderData() -> *mut CRYPT_PROVIDER_DATA {
    let mut provData: *mut CRYPT_PROVIDER_DATA = core::ptr::null_mut::<CRYPT_PROVIDER_DATA>();
    'oom: {
        provData = calloc(
            1 as size_t,
            core::mem::size_of::<CRYPT_PROVIDER_DATA>() as size_t,
        ) as *mut CRYPT_PROVIDER_DATA;
        if provData.is_null() {
            break 'oom;
        }
        (*provData).cbStruct = core::mem::size_of::<CRYPT_PROVIDER_DATA>() as DWORD;

        (*provData).padwTrustStepErrors = calloc(
            TRUSTERROR_MAX_STEPS as size_t,
            core::mem::size_of::<DWORD>() as size_t,
        ) as *mut DWORD;
        if (*provData).padwTrustStepErrors.is_null() {
            break 'oom;
        }
        (*provData).cdwTrustStepErrors = TRUSTERROR_MAX_STEPS;

        (*provData).__bindgen_anon_1.pPDSip = calloc(
            1 as size_t,
            core::mem::size_of::<PROVDATA_SIP>() as size_t,
        ) as *mut _PROVDATA_SIP;
        if (*provData).__bindgen_anon_1.pPDSip.is_null() {
            break 'oom;
        }
        (*(*provData).__bindgen_anon_1.pPDSip).cbStruct =
            core::mem::size_of::<PROVDATA_SIP>() as DWORD;

        (*provData).psPfns = calloc(
            1 as size_t,
            core::mem::size_of::<CRYPT_PROVIDER_FUNCTIONS>() as size_t,
        ) as *mut CRYPT_PROVIDER_FUNCTIONS;
        if (*provData).psPfns.is_null() {
            break 'oom;
        }
        (*(*provData).psPfns).cbStruct =
            core::mem::size_of::<CRYPT_PROVIDER_FUNCTIONS>() as DWORD;
        return provData;
    }

    if !provData.is_null() {
        free((*provData).padwTrustStepErrors as *mut ::core::ffi::c_void);
        free((*provData).__bindgen_anon_1.pPDSip as *mut ::core::ffi::c_void);
        free((*provData).psPfns as *mut ::core::ffi::c_void);
        free(provData as *mut ::core::ffi::c_void);
    }
    return core::ptr::null_mut::<CRYPT_PROVIDER_DATA>();
}

unsafe extern "C" fn WINTRUST_AddTrustStepsFromFunctions(
    mut steps: *mut wintrust_step,
    mut psPfns: *const CRYPT_PROVIDER_FUNCTIONS,
) -> DWORD {
    let mut numSteps: DWORD = 0 as DWORD;
    if (*psPfns).pfnInitialize.is_some() {
        let ref mut fresh15 = (*steps.offset(numSteps as isize)).func;
        *fresh15 = (*psPfns).pfnInitialize as wintrust_step_func;
        let fresh16 = numSteps;
        numSteps = numSteps.wrapping_add(1);
        (*steps.offset(fresh16 as isize)).error_index = TRUSTERROR_STEP_FINAL_WVTINIT as DWORD;
    }
    if (*psPfns).pfnObjectTrust.is_some() {
        let ref mut fresh17 = (*steps.offset(numSteps as isize)).func;
        *fresh17 = (*psPfns).pfnObjectTrust as wintrust_step_func;
        let fresh18 = numSteps;
        numSteps = numSteps.wrapping_add(1);
        (*steps.offset(fresh18 as isize)).error_index = TRUSTERROR_STEP_FINAL_OBJPROV as DWORD;
    }
    if (*psPfns).pfnSignatureTrust.is_some() {
        let ref mut fresh19 = (*steps.offset(numSteps as isize)).func;
        *fresh19 = (*psPfns).pfnSignatureTrust as wintrust_step_func;
        let fresh20 = numSteps;
        numSteps = numSteps.wrapping_add(1);
        (*steps.offset(fresh20 as isize)).error_index = TRUSTERROR_STEP_FINAL_SIGPROV as DWORD;
    }
    if (*psPfns).pfnCertificateTrust.is_some() {
        let ref mut fresh21 = (*steps.offset(numSteps as isize)).func;
        *fresh21 = (*psPfns).pfnCertificateTrust as wintrust_step_func;
        let fresh22 = numSteps;
        numSteps = numSteps.wrapping_add(1);
        (*steps.offset(fresh22 as isize)).error_index = TRUSTERROR_STEP_FINAL_CERTPROV as DWORD;
    }
    if (*psPfns).pfnFinalPolicy.is_some() {
        let ref mut fresh23 = (*steps.offset(numSteps as isize)).func;
        *fresh23 = (*psPfns).pfnFinalPolicy as wintrust_step_func;
        let fresh24 = numSteps;
        numSteps = numSteps.wrapping_add(1);
        (*steps.offset(fresh24 as isize)).error_index = TRUSTERROR_STEP_FINAL_POLICYPROV as DWORD;
    }
    return numSteps;
}

unsafe extern "C" fn WINTRUST_DefaultVerify(
    mut hwnd: HWND,
    mut actionID: *mut GUID,
    mut data: *mut WINTRUST_DATA,
) -> LONG {
    let mut err: DWORD = ERROR_SUCCESS;
    let mut numSteps: DWORD = 0;
    let mut provData: *mut CRYPT_PROVIDER_DATA = core::ptr::null_mut();
    let mut ret: BOOL;
    let mut verifySteps: [wintrust_step; 5] =
        [wintrust_step { func: None, error_index: 0 }; 5];

    TRACE!("(%p, %s, %p)\n", hwnd, debugstr_guid(actionID), data);

    'done: {
        'error: {
            provData = WINTRUST_AllocateProviderData();
            if provData.is_null() {
                return ERROR_OUTOFMEMORY as LONG;
            }

            ret = WintrustLoadFunctionPointers(actionID, (*provData).psPfns);
            if ret == 0 {
                err = GetLastError();
                break 'error;
            }

            (*data).hWVTStateData = provData as HANDLE;
            (*provData).pWintrustData = data;

            if WVT_ISINSTRUCT!(WINTRUST_DATA, (*data).cbStruct, pSignatureSettings) != 0 {
                (*provData).pSigSettings = (*data).pSignatureSettings;
            }

            if hwnd == (INVALID_HANDLE_VALUE).cast() {
                (*provData).hWndParent = GetDesktopWindow();
            } else {
                (*provData).hWndParent = hwnd;
            }
            (*provData).pgActionID = actionID;
            WintrustGetRegPolicyFlags(core::ptr::addr_of_mut!((*provData).dwRegPolicySettings));

            numSteps = WINTRUST_AddTrustStepsFromFunctions(
                verifySteps.as_mut_ptr(),
                (*provData).psPfns,
            );
            err = WINTRUST_ExecuteSteps(verifySteps.as_mut_ptr(), numSteps, provData);
            break 'done;
        }

        // error:
        free((*provData).padwTrustStepErrors as *mut ::core::ffi::c_void);
        free((*provData).__bindgen_anon_1.pPDSip as *mut ::core::ffi::c_void);
        free((*provData).psPfns as *mut ::core::ffi::c_void);
        free(provData as *mut ::core::ffi::c_void);
    }

    // done:
    TRACE!("returning %08lx\n", err);
    return err as LONG;
}

unsafe extern "C" fn WINTRUST_DefaultClose(
    hwnd: HWND,
    actionID: *mut GUID,
    data: *mut WINTRUST_DATA,
) -> LONG {
    let mut err: DWORD = ERROR_SUCCESS;
    let mut provData: *mut CRYPT_PROVIDER_DATA = (*data).hWVTStateData as *mut CRYPT_PROVIDER_DATA;

    if !provData.is_null() {
        if (*(*provData).psPfns).pfnCleanupPolicy.is_some() {
            err = (*(*provData).psPfns)
                .pfnCleanupPolicy
                .unwrap_unchecked()(
                provData as *mut _CRYPT_PROVIDER_DATA
            ) as DWORD;
        }

        free((*provData).padwTrustStepErrors as *mut ::core::ffi::c_void);
        free((*provData).__bindgen_anon_1.pPDSip as *mut ::core::ffi::c_void);
        free((*provData).psPfns as *mut ::core::ffi::c_void);
        free(provData as *mut ::core::ffi::c_void);
        (*data).hWVTStateData = core::ptr::null_mut();
    }

    return err as LONG;
}
unsafe extern "C" fn WINTRUST_DefaultVerifyAndClose(hwnd: HWND, actionID: *mut GUID, data: *mut WINTRUST_DATA) -> LONG {
    let mut err: LONG;

    err = WINTRUST_DefaultVerify(hwnd, actionID, data);
    WINTRUST_DefaultClose(hwnd, actionID, data);
    return err;
}

unsafe extern "C" fn WINTRUST_PublishedSoftware(
    mut hwnd: HWND,
    mut actionID: *mut GUID,
    mut data: *mut WINTRUST_DATA,
) -> LONG {
    let mut wintrust_data: WINTRUST_DATA = WINTRUST_DATA {
        cbStruct: ::core::mem::size_of::<WINTRUST_DATA>() as DWORD,
        pPolicyCallbackData: core::ptr::null_mut(),
        pSIPClientData: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        dwUIChoice: 0,
        fdwRevocationChecks: 0,
        dwUnionChoice: 0,
        __bindgen_anon_1: _WINTRUST_DATA__bindgen_ty_1 { pFile: ::core::ptr::null_mut::<WINTRUST_FILE_INFO_>(),
        },
        dwStateAction: 0,
        hWVTStateData: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        pwszURLReference: ::core::ptr::null_mut::<WCHAR>(),
        dwProvFlags: 0,
        dwUIContext: 0,
        pSignatureSettings: ::core::ptr::null_mut::<WINTRUST_SIGNATURE_SETTINGS_>(),
    };
    let mut subjectFile: LPWIN_TRUST_SUBJECT_FILE =
        (*data).pSIPClientData as LPWIN_TRUST_SUBJECT_FILE;
    let mut fileInfo: WINTRUST_FILE_INFO = WINTRUST_FILE_INFO_ {
        cbStruct: ::core::mem::size_of::<WINTRUST_FILE_INFO>() as DWORD,
        pcwszFilePath: core::ptr::null(),
        hFile: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        pgKnownSubject: ::core::ptr::null_mut::<GUID>(),
    };
    TRACE!(
        "subjectFile->hFile: %p\n",
        (*subjectFile).hFile
    );
    TRACE!(
        "subjectFile->lpPath: %s\n",
        debugstr_w((*subjectFile).lpPath as *const WCHAR)
    );
    fileInfo.pcwszFilePath = (*subjectFile).lpPath;
    fileInfo.hFile = (*subjectFile).hFile;
    wintrust_data.__bindgen_anon_1.pFile = &raw mut fileInfo as *mut WINTRUST_FILE_INFO_;
    wintrust_data.dwUnionChoice = WTD_CHOICE_FILE as DWORD;
    wintrust_data.dwUIChoice = WTD_UI_NONE as DWORD;
    return WINTRUST_DefaultVerifyAndClose(hwnd, actionID, &raw mut wintrust_data);
}
unsafe extern "system" fn WINTRUST_CertVerifyObjTrust(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: BOOL = 0;

    TRACE!("(%p)\n", data);

    if (*data).padwTrustStepErrors.is_null() {
        return S_FALSE;
    }

    'error: {
        match (*(*data).pWintrustData).dwUnionChoice {
            WTD_CHOICE_BLOB => {
                if !(*(*data).pWintrustData).__bindgen_anon_1.pBlob.is_null()
                    && WVT_IS_CBSTRUCT_GT_MEMBEROFFSET!(
                        WINTRUST_BLOB_INFO,
                        (*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).cbStruct,
                        pbMemObject,
                    ) != 0
                    && (*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).cbMemObject as usize
                        == core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as usize
                    && !(*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).pbMemObject.is_null()
                {
                    let pCert: *mut CERT_VERIFY_CERTIFICATE_TRUST =
                        (*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).pbMemObject as *mut CERT_VERIFY_CERTIFICATE_TRUST;

                    if (*pCert).cbSize as usize
                        == core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as usize
                        && !(*pCert).pccert.is_null()
                    {
                        let mut signer: CRYPT_PROVIDER_SGNR = core::mem::zeroed();
                        signer.cbStruct = core::mem::size_of::<CRYPT_PROVIDER_SGNR>() as DWORD;
                        signer.sftVerifyAsOf.dwLowDateTime = 0;
                        let mut i: DWORD;
                        let mut sysTime: SYSTEMTIME = core::mem::zeroed();

                        /* Add a signer with nothing but the time to verify, so we can
                         * add a cert to it
                         */
                        GetSystemTime(core::ptr::addr_of_mut!(sysTime));
                        SystemTimeToFileTime(
                            core::ptr::addr_of_mut!(sysTime),
                            core::ptr::addr_of_mut!(signer.sftVerifyAsOf),
                        );
                        ret = (*(*data).psPfns).pfnAddSgnr2Chain.unwrap_unchecked()(
                            data,
                            (FALSE as i32),
                            0,
                            core::ptr::addr_of_mut!(signer),
                        );
                        if ret == 0 {
                            break 'error;
                        }
                        ret = (*(*data).psPfns).pfnAddCert2Chain.unwrap_unchecked()(
                            data,
                            0,
                            (FALSE as i32),
                            0,
                            (*pCert).pccert,
                        );
                        if ret == 0 {
                            break 'error;
                        }
                        i = 0;
                        while ret != 0 && i < (*pCert).cRootStores {
                            ret = (*(*data).psPfns).pfnAddStore2Chain.unwrap_unchecked()(
                                data,
                                *(*pCert).rghstoreRoots.offset(i as isize),
                            );
                            i = i.wrapping_add(1);
                        }
                        i = 0;
                        while ret != 0 && i < (*pCert).cStores {
                            ret = (*(*data).psPfns).pfnAddStore2Chain.unwrap_unchecked()(
                                data,
                                *(*pCert).rghstoreCAs.offset(i as isize),
                            );
                            i = i.wrapping_add(1);
                        }
                        i = 0;
                        while ret != 0 && i < (*pCert).cTrustStores {
                            ret = (*(*data).psPfns).pfnAddStore2Chain.unwrap_unchecked()(
                                data,
                                *(*pCert).rghstoreTrust.offset(i as isize),
                            );
                            i = i.wrapping_add(1);
                        }
                    } else {
                        SetLastError(ERROR_INVALID_PARAMETER);
                        ret = (FALSE) as BOOL;
                    }
                } else {
                    SetLastError(ERROR_INVALID_PARAMETER);
                    ret = (FALSE) as BOOL;
                }
            }
            _ => {
                FIXME!("unimplemented for %ld\n", (*(*data).pWintrustData).dwUnionChoice);
                SetLastError(ERROR_INVALID_PARAMETER);
                ret = (FALSE) as BOOL;
            }
        }
    }

    if ret == 0 {
        *(*data)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_OBJPROV as isize) = GetLastError();
    }

    TRACE!("returning %ld (%08lx)\n", if ret != 0 { 0 as LONG } else { 1 }, *(*data).padwTrustStepErrors.offset(32 as isize));

    return if ret != 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn WINTRUST_CertVerify(hwnd: HWND, actionID: *mut GUID, data: *mut WINTRUST_DATA) -> LONG {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut numSteps: DWORD = 0 as DWORD;
    let mut provData: *mut CRYPT_PROVIDER_DATA;
    let mut ret: BOOL;
    let mut verifySteps: [wintrust_step; 5] = [wintrust_step {
        func: None,
        error_index: 0,
    }; 5];

    provData = WINTRUST_AllocateProviderData();
    if provData.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    ret = WintrustLoadFunctionPointers(actionID, (*provData).psPfns);
    if ret == 0 {
        err = GetLastError();
        free((*provData).padwTrustStepErrors as *mut c_void);
        free((*provData).__bindgen_anon_1.pPDSip as *mut c_void);
        free((*provData).psPfns as *mut c_void);
        free(provData as *mut c_void);
    } else {
        if (*(*provData).psPfns).pfnObjectTrust.is_none() {
            (*(*provData).psPfns).pfnObjectTrust = Some(WINTRUST_CertVerifyObjTrust);
        }
        /* Not sure why, but native skips the policy check */
        (*(*provData).psPfns).pfnCertCheckPolicy = None;

        (*data).hWVTStateData = provData as HANDLE;
        (*provData).pWintrustData = data;
        if hwnd == INVALID_HANDLE_VALUE as HWND {
            (*provData).hWndParent = GetDesktopWindow();
        } else {
            (*provData).hWndParent = hwnd;
        }
        (*provData).pgActionID = actionID;
        WintrustGetRegPolicyFlags(core::ptr::addr_of_mut!((*provData).dwRegPolicySettings));

        numSteps = WINTRUST_AddTrustStepsFromFunctions(
            core::ptr::addr_of_mut!(verifySteps) as *mut wintrust_step,
            (*provData).psPfns,
        );
        err = WINTRUST_ExecuteSteps(
            core::ptr::addr_of_mut!(verifySteps) as *mut wintrust_step,
            numSteps,
            provData,
        );
    }

    TRACE!("returning %08lx\n", err);
    return err as LONG;
}

unsafe extern "C" fn WINTRUST_CertVerifyAndClose(hwnd: HWND, actionID: *mut GUID, data: *mut WINTRUST_DATA) -> LONG {
    let mut err: LONG;

    err = WINTRUST_CertVerify(hwnd, actionID, data);
    WINTRUST_DefaultClose(hwnd, actionID, data);
    return err;
}

unsafe extern "C" fn WINTRUST_CertActionVerify(
    mut hwnd: HWND,
    mut actionID: *mut GUID,
    mut data: *mut WINTRUST_DATA,
) -> LONG {
    let mut stateAction: DWORD;
    let mut err: LONG = (ERROR_SUCCESS) as LONG;

    if WVT_ISINSTRUCT!(WINTRUST_DATA, (*data).cbStruct, dwStateAction) != 0 {
        stateAction = (*data).dwStateAction;
    } else {
        stateAction = WTD_STATEACTION_IGNORE;
    }
    if stateAction == WTD_STATEACTION_IGNORE {
        err = WINTRUST_CertVerifyAndClose(hwnd, actionID, data);
    } else if stateAction == WTD_STATEACTION_VERIFY {
        err = WINTRUST_CertVerify(hwnd, actionID, data);
    } else if stateAction == WTD_STATEACTION_CLOSE {
        err = WINTRUST_DefaultClose(hwnd, actionID, data);
    } else {
        FIXME!("unimplemented for %ld\n", (*data).dwStateAction);
    }
    return err;
}

unsafe extern "C" fn dump_file_info(mut pFile: *mut WINTRUST_FILE_INFO) {
    WINE_TRACE!("%p\n", pFile);
    if !pFile.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*pFile).cbStruct);
        WINE_TRACE!("pcwszFilePath: %s\n", debugstr_w((*pFile).pcwszFilePath as *const WCHAR));
        WINE_TRACE!("hFile: %p\n", (*pFile).hFile);
        WINE_TRACE!("pgKnownSubject: %s\n", debugstr_guid((*pFile).pgKnownSubject));
    }
}

unsafe extern "C" fn dump_catalog_info(mut catalog: *mut WINTRUST_CATALOG_INFO) {
    WINE_TRACE!("%p\n", catalog);
    if !catalog.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*catalog).cbStruct);
        WINE_TRACE!("dwCatalogVersion: %ld\n", (*catalog).dwCatalogVersion);
        WINE_TRACE!("pcwszCatalogFilePath: %s\n", debugstr_w((*catalog).pcwszCatalogFilePath as *const WCHAR));
        WINE_TRACE!("pcwszMemberTag: %s\n", debugstr_w((*catalog).pcwszMemberTag as *const WCHAR));
        WINE_TRACE!("pcwszMemberFilePath: %s\n", debugstr_w((*catalog).pcwszMemberFilePath as *const WCHAR));
        WINE_TRACE!("hMemberFile: %p\n", (*catalog).hMemberFile);
        WINE_TRACE!("pbCalculatedFileHash: %p\n", (*catalog).pbCalculatedFileHash);
        WINE_TRACE!("cbCalculatedFileHash: %ld\n", (*catalog).cbCalculatedFileHash);
        WINE_TRACE!("pcCatalogContext: %p\n", (*catalog).pcCatalogContext);
    }
}

unsafe extern "C" fn dump_blob_info(mut blob: *mut WINTRUST_BLOB_INFO) {
    WINE_TRACE!("%p\n", blob);
    if !blob.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*blob).cbStruct);
        WINE_TRACE!("gSubject: %s\n", debugstr_guid(core::ptr::addr_of_mut!((*blob).gSubject)));
        WINE_TRACE!("pcwszDisplayName: %s\n", debugstr_w((*blob).pcwszDisplayName as *const WCHAR));
        WINE_TRACE!("cbMemObject: %ld\n", (*blob).cbMemObject);
        WINE_TRACE!("pbMemObject: %p\n", (*blob).pbMemObject);
        WINE_TRACE!("cbMemSignedMsg: %ld\n", (*blob).cbMemSignedMsg);
        WINE_TRACE!("pbMemSignedMsg: %p\n", (*blob).pbMemSignedMsg);
    }
}

unsafe extern "C" fn dump_sgnr_info(mut sgnr: *mut WINTRUST_SGNR_INFO) {
    WINE_TRACE!("%p\n", sgnr);
    if !sgnr.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*sgnr).cbStruct);
        WINE_TRACE!("pcwszDisplayName: %s\n", debugstr_w((*sgnr).pcwszDisplayName as *const WCHAR));
        WINE_TRACE!("psSignerInfo: %p\n", (*sgnr).psSignerInfo);
        WINE_TRACE!("chStores: %ld\n", (*sgnr).chStores);
    }
}

unsafe extern "C" fn dump_cert_info(mut cert: *mut WINTRUST_CERT_INFO) {
    WINE_TRACE!("%p\n", cert);
    if !cert.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*cert).cbStruct);
        WINE_TRACE!("pcwszDisplayName: %s\n", debugstr_w((*cert).pcwszDisplayName as *const WCHAR));
        WINE_TRACE!("psCertContext: %p\n", (*cert).psCertContext);
        WINE_TRACE!("chStores: %ld\n", (*cert).chStores);
        WINE_TRACE!("dwFlags: %08lx\n", (*cert).dwFlags);
        WINE_TRACE!("psftVerifyAsOf: %p\n", (*cert).psftVerifyAsOf);
    }
}

unsafe extern "C" fn dump_wintrust_data(mut data: *mut WINTRUST_DATA) {
    WINE_TRACE!("%p\n", data);
    if !data.is_null() {
        WINE_TRACE!("cbStruct: %ld\n", (*data).cbStruct);
        WINE_TRACE!("pPolicyCallbackData: %p\n", (*data).pPolicyCallbackData);
        WINE_TRACE!("pSIPClientData: %p\n", (*data).pSIPClientData);
        WINE_TRACE!("dwUIChoice: %ld\n", (*data).dwUIChoice);
        WINE_TRACE!("fdwRevocationChecks: %08lx\n", (*data).fdwRevocationChecks);
        WINE_TRACE!("dwUnionChoice: %ld\n", (*data).dwUnionChoice);
        match (*data).dwUnionChoice {
            WTD_CHOICE_FILE => {
                dump_file_info((*data).__bindgen_anon_1.pFile as *mut WINTRUST_FILE_INFO);
            }
            WTD_CHOICE_CATALOG => {
                dump_catalog_info((*data).__bindgen_anon_1.pCatalog as *mut WINTRUST_CATALOG_INFO);
            }
            WTD_CHOICE_BLOB => {
                dump_blob_info((*data).__bindgen_anon_1.pBlob as *mut WINTRUST_BLOB_INFO);
            }
            WTD_CHOICE_SIGNER => {
                dump_sgnr_info((*data).__bindgen_anon_1.pSgnr as *mut WINTRUST_SGNR_INFO);
            }
            WTD_CHOICE_CERT => {
                dump_cert_info((*data).__bindgen_anon_1.pCert as *mut WINTRUST_CERT_INFO);
            }
            _ => {}
        }
        WINE_TRACE!("dwStateAction: %ld\n", (*data).dwStateAction);
        WINE_TRACE!("hWVTStateData: %p\n", (*data).hWVTStateData);
        WINE_TRACE!("pwszURLReference: %s\n", debugstr_w((*data).pwszURLReference));
        WINE_TRACE!("dwProvFlags: %08lx\n", (*data).dwProvFlags);
        WINE_TRACE!("dwUIContext: %ld\n", (*data).dwUIContext);
    }
}

#[no_mangle]
pub unsafe extern "system" fn WinVerifyTrust(hwnd: HWND, ActionID: *mut GUID, ActionData: LPVOID) -> LONG {
    static unknown: GUID = GUID {
        Data1: 0xC689AAB8,
        Data2: 0x8E78,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static published_software: GUID = WIN_SPUB_ACTION_PUBLISHED_SOFTWARE;
    static generic_verify_v2: GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    static generic_cert_verify: GUID = WINTRUST_ACTION_GENERIC_CERT_VERIFY;
    static generic_chain_verify: GUID = WINTRUST_ACTION_GENERIC_CHAIN_VERIFY;
    static cert_action_verify: GUID = CERT_CERTIFICATE_ACTION_VERIFY;
    let mut err: LONG = ERROR_SUCCESS as LONG;
    let mut actionData: *mut WINTRUST_DATA = ActionData as *mut WINTRUST_DATA;

    TRACE!("(%p, %s, %p)\n", hwnd, debugstr_guid(ActionID), ActionData);

    dump_wintrust_data(ActionData as *mut WINTRUST_DATA);

    /* Support for known old-style callers: */
    if IsEqualGUID!(ActionID, core::ptr::addr_of!(published_software)) != false {
        err = WINTRUST_PublishedSoftware(hwnd, ActionID, ActionData as *mut WINTRUST_DATA);
    } else if IsEqualGUID!(ActionID, core::ptr::addr_of!(cert_action_verify)) != false {
        err = WINTRUST_CertActionVerify(hwnd, ActionID, ActionData as *mut WINTRUST_DATA);
    } else {
        let mut stateAction: DWORD = 0;

        /* Check known actions to warn of possible problems */
        if IsEqualGUID!(ActionID, core::ptr::addr_of!(unknown)) == false
            && IsEqualGUID!(ActionID, core::ptr::addr_of!(generic_verify_v2)) == false
            && IsEqualGUID!(ActionID, core::ptr::addr_of!(generic_cert_verify)) == false
            && IsEqualGUID!(ActionID, core::ptr::addr_of!(generic_chain_verify)) == false
        {
            WARN!(
                "unknown action %s, default behavior may not be right\n",
                debugstr_guid(ActionID)
            );
        }
        // C: WVT_ISINSTRUCT(WINTRUST_DATA, actionData->cbStruct, dwStateAction). The translation
        // expanded it as sizeof(WINTRUST_DATA) + sizeof(DWORD) <= cbStruct, which no
        // full-size caller satisfies: every WinVerifyTrust state action became IGNORE.
        if WVT_ISINSTRUCT!(WINTRUST_DATA, (*actionData).cbStruct, dwStateAction) != 0 {
            stateAction = (*actionData).dwStateAction;
        } else {
            TRACE!("no dwStateAction, assuming WTD_STATEACTION_IGNORE\n");
            stateAction = WTD_STATEACTION_IGNORE as DWORD;
        }
        match stateAction {
            WTD_STATEACTION_IGNORE => {
                err = WINTRUST_DefaultVerifyAndClose(hwnd, ActionID, ActionData as *mut WINTRUST_DATA);
            }
            WTD_STATEACTION_VERIFY => {
                err = WINTRUST_DefaultVerify(hwnd, ActionID, ActionData as *mut WINTRUST_DATA);
            }
            WTD_STATEACTION_CLOSE => {
                err = WINTRUST_DefaultClose(hwnd, ActionID, ActionData as *mut WINTRUST_DATA);
            }
            _ => {
                FIXME!("unimplemented for %ld\n", (*actionData).dwStateAction);
            }
        }
    }

    if err != 0 {
        SetLastError(err as DWORD);
    }

    TRACE!("returning %08lx\n", err);
    return err;
}

#[no_mangle]
pub unsafe extern "system" fn WinVerifyTrustEx(
    hwnd: HWND,
    ActionID: *mut GUID,
    ActionData: *mut WINTRUST_DATA,
) -> HRESULT {
    WinVerifyTrust(hwnd, ActionID, (ActionData).cast())
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetProvSignerFromChain(
    mut pProvData: *mut CRYPT_PROVIDER_DATA,
    mut idxSigner: DWORD,
    mut fCounterSigner: BOOL,
    mut idxCounterSigner: DWORD,
) -> *mut CRYPT_PROVIDER_SGNR {
    let mut sgnr: *mut CRYPT_PROVIDER_SGNR = core::ptr::null_mut::<CRYPT_PROVIDER_SGNR>();
    WINE_TRACE!("(%p %ld %d %ld)\n", pProvData, idxSigner, fCounterSigner, idxCounterSigner);
    if idxSigner >= (*pProvData).csSigners || (*pProvData).pasSigners.is_null() {
        return core::ptr::null_mut::<CRYPT_PROVIDER_SGNR>();
    }
    sgnr = (*pProvData).pasSigners.offset(idxSigner as isize) as *mut CRYPT_PROVIDER_SGNR;
    if fCounterSigner != 0 {
        if idxCounterSigner >= (*sgnr).csCounterSigners || (*sgnr).pasCounterSigners.is_null() {
            return core::ptr::null_mut::<CRYPT_PROVIDER_SGNR>();
        }
        sgnr = (*sgnr).pasCounterSigners.offset(idxCounterSigner as isize) as *mut CRYPT_PROVIDER_SGNR;
    }
    WINE_TRACE!("returning %p\n", sgnr);
    return sgnr;
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetProvCertFromChain(
    pSgnr: *mut CRYPT_PROVIDER_SGNR,
    idxCert: DWORD,
) -> *mut CRYPT_PROVIDER_CERT {
    let mut cert: *mut CRYPT_PROVIDER_CERT = core::ptr::null_mut();

    TRACE!("(%p %ld)\n", pSgnr, idxCert);

    if idxCert >= (*pSgnr).csCertChain || (*pSgnr).pasCertChain.is_null() {
        return core::ptr::null_mut();
    }
    cert = (*pSgnr).pasCertChain.offset(idxCert as isize) as *mut CRYPT_PROVIDER_CERT;

    TRACE!("returning %p\n", cert);

    return cert;
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetProvPrivateDataFromChain(
    pProvData: *mut CRYPT_PROVIDER_DATA,
    pgProviderID: *mut GUID,
) -> *mut CRYPT_PROVIDER_PRIVDATA {
    let mut privdata: *mut CRYPT_PROVIDER_PRIVDATA = core::ptr::null_mut();
    let mut i: DWORD = 0;

    WINE_TRACE!("(%p, %s)\n", pProvData, debugstr_guid(pgProviderID));

    i = 0;
    while i < (*pProvData).csProvPrivData {
        if IsEqualGUID!(
            pgProviderID,
            core::ptr::addr_of_mut!((*(*pProvData).pasProvPrivData.offset(i as isize)).gProviderID),
        ) != false
        {
            privdata = (*pProvData).pasProvPrivData.offset(i as isize);
            break;
        }
        i += 1;
    }

    return privdata;
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperProvDataFromStateData(hStateData: HANDLE) -> *mut CRYPT_PROVIDER_DATA {
    TRACE!("%p\n", hStateData);
    return hStateData as *mut CRYPT_PROVIDER_DATA;
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetFileName(data: *mut WINTRUST_DATA) -> LPCWSTR {
    if (*data).dwUnionChoice == WTD_CHOICE_FILE as DWORD {
        return (*(*data).__bindgen_anon_1.pFile).pcwszFilePath;
    } else {
        return core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetFileHandle(data: *mut WINTRUST_DATA) -> HANDLE {
    if (*data).dwUnionChoice == WTD_CHOICE_FILE {
        return (*(*data).__bindgen_anon_1.pFile).hFile;
    } else {
        return INVALID_HANDLE_VALUE;
    }
}

unsafe extern "system" fn WINTRUST_enumUsages(mut pInfo: PCCRYPT_OID_INFO, mut pvArg: *mut ::core::ffi::c_void) -> BOOL {
    let mut usages: *mut *mut PCCRYPT_OID_INFO = pvArg as *mut *mut PCCRYPT_OID_INFO;
    let mut cUsages: DWORD = 0;
    let mut ret: BOOL = 0;
    if (*usages).is_null() {
        cUsages = 0;
        *usages = malloc(
            (2 as usize) * core::mem::size_of::<PCCRYPT_OID_INFO>(),
        ) as *mut PCCRYPT_OID_INFO;
    } else {
        let mut ptr: *mut PCCRYPT_OID_INFO = core::ptr::null_mut::<PCCRYPT_OID_INFO>();

        /* Count the existing usages.
         * FIXME: make sure the new usage doesn't duplicate any in the list?
         */
        cUsages = 0;
        ptr = *usages;
        while !(*ptr).is_null() {
            ptr = ptr.add(1);
            cUsages += 1;
        }
        *usages = realloc(
            *usages as *mut ::core::ffi::c_void,
            ((cUsages + 2) as usize) * core::mem::size_of::<PCCRYPT_OID_INFO>(),
        ) as *mut PCCRYPT_OID_INFO;
    }
    if !(*usages).is_null() {
        *(*usages).add(cUsages as usize) = pInfo;
        *(*usages).add((cUsages + 1) as usize) = core::ptr::null_mut();
        ret = (TRUE) as BOOL;
    } else {
        SetLastError(ERROR_OUTOFMEMORY);
        ret = (FALSE) as BOOL;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperGetKnownUsages(action: DWORD, usages: *mut *mut PCCRYPT_OID_INFO) -> BOOL {
    let ret: BOOL;
    if usages.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    if action == 1 as DWORD {
        *usages = core::ptr::null_mut();
        ret = CryptEnumOIDInfo(
            CRYPT_ENHKEY_USAGE_OID_GROUP_ID as DWORD,
            0 as DWORD,
            usages as *mut core::ffi::c_void,
            Some(
                WINTRUST_enumUsages,
            ),
        );
    } else if action == 2 as DWORD {
        free(*usages as *mut core::ffi::c_void);
        *usages = core::ptr::null_mut();
        ret = (TRUE) as BOOL;
    } else {
        WARN!("unknown action %ld\n", action);
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        ret = (FALSE) as BOOL;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WintrustGetRegPolicyFlags(pdwPolicyFlags: *mut DWORD) {
    let mut key: HKEY = core::ptr::null_mut();
    let mut r: LONG;

    *pdwPolicyFlags = 0 as DWORD;
    r = RegCreateKeyExW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(Software_Publishing) as LPCWSTR,
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(key),
        core::ptr::null_mut(),
    ) as LONG;
    if r == 0 {
        let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;

        r = RegQueryValueExW(
            key,
            core::ptr::addr_of!(State) as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            pdwPolicyFlags as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) as LONG;
        RegCloseKey(key);
        if r != 0 {
            /* Failed to query, create and return default value */
            *pdwPolicyFlags = (WTPF_IGNOREREVOCATIONONTS as DWORD
                | WTPF_OFFLINEOKNBU_COM as DWORD
                | WTPF_OFFLINEOKNBU_IND as DWORD
                | WTPF_OFFLINEOK_COM as DWORD
                | WTPF_OFFLINEOK_IND as DWORD) as DWORD;
            WintrustSetRegPolicyFlags(*pdwPolicyFlags);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn WintrustSetRegPolicyFlags(mut dwPolicyFlags: DWORD) -> BOOL {
    let mut key: HKEY = core::ptr::null_mut();
    let mut r: LONG;

    r = RegCreateKeyExW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(Software_Publishing) as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(key),
        core::ptr::null_mut(),
    ) as LONG;
    if r == 0 {
        r = RegSetValueExW(
            key,
            core::ptr::addr_of!(State) as LPCWSTR,
            0,
            REG_DWORD,
            core::ptr::addr_of_mut!(dwPolicyFlags) as LPBYTE as *const BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        ) as LONG;
        RegCloseKey(key);
    }
    if r != 0 {
        SetLastError(r as DWORD);
    }
    return (r == (ERROR_SUCCESS as LONG)) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WINTRUST_AddStore(data: *mut CRYPT_PROVIDER_DATA, store: HCERTSTORE) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    TRACE!("(%p, %p)\n", data, store);

    (*data).pahStores = realloc(
        (*data).pahStores as *mut core::ffi::c_void,
        ((*data).chStores.wrapping_add(1 as DWORD) as usize)
            .wrapping_mul(core::mem::size_of::<HCERTSTORE>()),
    ) as *mut HCERTSTORE;
    if !(*data).pahStores.is_null() {
        let fresh25 = (*data).chStores;
        (*data).chStores = (*data).chStores.wrapping_add(1);
        let fresh26 = (*data).pahStores.offset(fresh25 as isize);
        *fresh26 = CertDuplicateStore(store);
        ret = TRUE as BOOL;
    } else {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WINTRUST_AddSgnr(data: *mut CRYPT_PROVIDER_DATA, fCounterSigner: BOOL, idxSigner: DWORD, sgnr: *mut CRYPT_PROVIDER_SGNR) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;

    if (*sgnr).cbStruct as usize > core::mem::size_of::<CRYPT_PROVIDER_SGNR>() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }
    if fCounterSigner != 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }
    (*data).pasSigners = realloc(
        (*data).pasSigners as *mut core::ffi::c_void,
        (((*data).csSigners + 1) as usize)
            * core::mem::size_of::<CRYPT_PROVIDER_SGNR>(),
    ) as *mut CRYPT_PROVIDER_SGNR;
    if !(*data).pasSigners.is_null() {
        if idxSigner < (*data).csSigners {
            memmove(
                (*data).pasSigners.add(idxSigner as usize) as *mut core::ffi::c_void,
                (*data).pasSigners.add((idxSigner + 1) as usize)
                    as *const core::ffi::c_void,
                (((*data).csSigners - idxSigner) as usize)
                    * core::mem::size_of::<CRYPT_PROVIDER_SGNR>(),
            );
        }
        ret = TRUE as BOOL;
        if (*sgnr).cbStruct as usize == core::mem::size_of::<CRYPT_PROVIDER_SGNR>() {
            memcpy(
                (*data).pasSigners.add(idxSigner as usize) as *mut core::ffi::c_void,
                sgnr as *const core::ffi::c_void,
                core::mem::size_of::<CRYPT_PROVIDER_SGNR>(),
            );
        } else {
            memset(
                (*data).pasSigners.add(idxSigner as usize) as *mut core::ffi::c_void,
                0 as i32,
                core::mem::size_of::<CRYPT_PROVIDER_SGNR>(),
            );
        }
        (*data).csSigners = (*data).csSigners + 1;
    } else {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WINTRUST_AddCert(data: *mut CRYPT_PROVIDER_DATA, idxSigner: DWORD, fCounterSigner: BOOL, idxCounterSigner: DWORD, pCert2Add: PCCERT_CONTEXT) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    if fCounterSigner != 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    (*(*data).pasSigners.offset(idxSigner as isize)).pasCertChain = realloc(
        (*(*data).pasSigners.offset(idxSigner as isize)).pasCertChain as *mut core::ffi::c_void,
        (((*(*data).pasSigners.offset(idxSigner as isize)).csCertChain as usize)
            .wrapping_add(1 as usize))
            .wrapping_mul(core::mem::size_of::<CRYPT_PROVIDER_CERT>()),
    ) as *mut CRYPT_PROVIDER_CERT;
    if !(*(*data).pasSigners.offset(idxSigner as isize))
        .pasCertChain
        .is_null()
    {
        let cert: *mut CRYPT_PROVIDER_CERT = (*(*data).pasSigners.offset(idxSigner as isize))
            .pasCertChain
            .offset((*(*data).pasSigners.offset(idxSigner as isize)).csCertChain as isize);

        (*cert).cbStruct = core::mem::size_of::<CRYPT_PROVIDER_CERT>() as DWORD;
        (*cert).pCert = CertDuplicateCertificateContext(pCert2Add);
        (*(*data).pasSigners.offset(idxSigner as isize)).csCertChain =
            (*(*data).pasSigners.offset(idxSigner as isize))
                .csCertChain
                .wrapping_add(1);
        ret = (TRUE) as BOOL;
    } else {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WINTRUST_AddPrivData(data: *mut CRYPT_PROVIDER_DATA, pPrivData2Add: *mut CRYPT_PROVIDER_PRIVDATA) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    if (*pPrivData2Add).cbStruct as usize > core::mem::size_of::<CRYPT_PROVIDER_PRIVDATA>() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        WARN!("invalid struct size\n");
        return (FALSE) as BOOL;
    }
    (*data).pasProvPrivData = realloc(
        (*data).pasProvPrivData as *mut core::ffi::c_void,
        ((*data).csProvPrivData.wrapping_add(1) as usize)
            * core::mem::size_of::<CRYPT_PROVIDER_PRIVDATA>(),
    ) as *mut CRYPT_PROVIDER_PRIVDATA;
    if !(*data).pasProvPrivData.is_null() {
        let mut i: DWORD = 0;

        while i < (*data).csProvPrivData {
            if IsEqualGUID!(
                core::ptr::addr_of!((*pPrivData2Add).gProviderID),
                (*data).pasProvPrivData.offset(i as isize) as *const GUID,
            ) != false
            {
                break;
            }
            i = i.wrapping_add(1);
        }

        *(*data).pasProvPrivData.offset(i as isize) = *pPrivData2Add;
        if i == (*data).csProvPrivData {
            (*data).csProvPrivData = (*data).csProvPrivData.wrapping_add(1);
        }
    } else {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn OpenPersonalTrustDBDialog(hwnd: HWND) -> BOOL {
    let mut uiCertMgr: CRYPTUI_CERT_MGR_STRUCT = CRYPTUI_CERT_MGR_STRUCT {
        dwSize: 0,
        hwndParent: core::ptr::null_mut(),
        dwFlags: 0,
        pwszTitle: core::ptr::null(),
        pszInitUsageOID: core::ptr::null(),
    };

    uiCertMgr.dwSize = core::mem::size_of::<CRYPTUI_CERT_MGR_STRUCT>() as DWORD;
    uiCertMgr.hwndParent = hwnd;
    uiCertMgr.dwFlags = CRYPTUI_CERT_MGR_PUBLISHER_TAB;
    uiCertMgr.pwszTitle = core::ptr::null();
    uiCertMgr.pszInitUsageOID = core::ptr::null();
    return CryptUIDlgCertMgr(core::ptr::addr_of_mut!(uiCertMgr) as PCCRYPTUI_CERT_MGR_STRUCT);
}

#[no_mangle]
pub unsafe extern "system" fn WTHelperCertCheckValidSignature(
    pProvData: *mut CRYPT_PROVIDER_DATA,
) -> HRESULT {
    // FIXME("Stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn IsCatalogFile(hFile: HANDLE, pwszFileName: *mut WCHAR) -> BOOL {
    static catGUID: GUID = GUID {
        Data1: 0xDE351A43,
        Data2: 0x8E59,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    let mut guid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if CryptSIPRetrieveSubjectGuid(pwszFileName as LPCWSTR, hFile, core::ptr::addr_of_mut!(guid)) == 0 {
        return (FALSE) as BOOL;
    }
    return (IsEqualGUID!(
        core::ptr::addr_of!(guid) as *const GUID,
        core::ptr::addr_of!(catGUID) as *const GUID,
    )) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn FindCertsByIssuer(
    pCertChains: PCERT_CHAIN,
    pcbCertChains: *mut DWORD,
    pcCertChains: *mut DWORD,
    pbEncodedIssuerName: *mut BYTE,
    cbEncodedIssuerName: DWORD,
    pwszPurpose: LPCWSTR,
    dwKeySpec: DWORD,
) -> HRESULT {
    // FIXME("(%p, %p, %p, %p, %ld, %s, %ld): stub\n", pCertChains, pcbCertChains, pcCertChains, pbEncodedIssuerName, cbEncodedIssuerName, debugstr_w(pwszPurpose), dwKeySpec);
    E_FAIL
}
