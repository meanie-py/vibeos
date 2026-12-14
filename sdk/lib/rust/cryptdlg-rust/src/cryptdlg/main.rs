// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1567DD259501: [u16; 4] = [0x003Au16, 0x000D, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_60D66E63DB29: [u16; 13] = [
    0x0063u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0064, 0x006C, 0x0067, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_6D00EC3B3BB4: [u16; 71] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0043,
    0x0072, 0x0079, 0x0070, 0x0074, 0x006F, 0x0067, 0x0072, 0x0061, 0x0070, 0x0068,
    0x0079, 0x005C, 0x007B, 0x0037, 0x0038, 0x0030, 0x0031, 0x0065, 0x0062, 0x0064,
    0x0030, 0x002D, 0x0063, 0x0066, 0x0034, 0x0062, 0x002D, 0x0031, 0x0031, 0x0064,
    0x0030, 0x002D, 0x0038, 0x0035, 0x0031, 0x0066, 0x002D, 0x0030, 0x0030, 0x0036,
    0x0030, 0x0039, 0x0037, 0x0039, 0x0033, 0x0038, 0x0037, 0x0065, 0x0061, 0x007D,
    0x0000,
];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_82294FD79A0D: [u16; 3] = [0x002Cu16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_997B10FEC0D2: [u16; 3] = [0x003Au16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_A75A9106944B: [u16; 6] = [0x0025u16, 0x0030, 0x0032, 0x0078, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_AA2A982F0618: [u16; 5] = [0x0025u16, 0x0030, 0x0032, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_B3C5105E7C90: [u16; 12] = [
    0x0050u16, 0x006F, 0x006C, 0x0069, 0x0063, 0x0079, 0x0046, 0x006C, 0x0061, 0x0067,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B89AF30006C8: [u16; 11] = [
    0x0044u16, 0x0069, 0x0073, 0x0061, 0x006C, 0x006C, 0x006F, 0x0077, 0x0065, 0x0064,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const CRYPT_OID_ENCODE_OBJECT_FUNC: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"CryptDllEncodeObject\0")
};

pub const CRYPT_OID_DECODE_OBJECT_FUNC: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"CryptDllDecodeObject\0")
};

pub const CRYPT_OID_FORMAT_OBJECT_FUNC: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"CryptDllFormatObject\0")
};

pub const szOID_CERT_POLICIES: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"2.5.29.32\0") };

pub static szOID_PKIX_POLICY_QUALIFIER_CPS: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.2.1\0")
};

pub static szOID_PKIX_POLICY_QUALIFIER_USERNOTICE: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.2.2\0")
};

pub const szOID_PKIX_KP_EMAIL_PROTECTION: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.4\0")
};

static mut hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut indent: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b" \0 \0 \0 \0 \0\0\0") };

pub const szOID_MICROSOFT_Encryption_Key_Preference: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"1.3.6.1.4.1.311.16.4\0")
};

// WINE_DEFAULT_DEBUG_CHANNEL(cryptdlg): debug channel is provided by the crate's DPRINT/WARN/ERR macros; no declaration emitted here.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    TRACE!("(0x%p, %ld, %p)\n", hinstDLL, fdwReason, lpvReserved);

    if fdwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hinstDLL as HMODULE);
        hInstance = hinstDLL;
    }
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn GetFriendlyNameOfCertA(pccert: PCCERT_CONTEXT, pchBuffer: LPSTR, cchBuffer: DWORD) -> DWORD {
    return CertGetNameStringA(pccert, CERT_NAME_FRIENDLY_DISPLAY_TYPE, 0, core::ptr::null_mut(), pchBuffer, cchBuffer);
}

#[no_mangle]
pub unsafe extern "system" fn GetFriendlyNameOfCertW(pccert: PCCERT_CONTEXT, pchBuffer: LPWSTR, cchBuffer: DWORD) -> DWORD {
    return CertGetNameStringW(pccert, CERT_NAME_FRIENDLY_DISPLAY_TYPE, 0, core::ptr::null_mut(), pchBuffer, cchBuffer);
}

#[no_mangle]
pub unsafe extern "system" fn CertTrustInit(pProvData: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: HRESULT = S_FALSE;
    WINE_TRACE!("(%p)\n", pProvData);
    if !(*pProvData).padwTrustStepErrors.is_null()
        && *(*pProvData)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_WVTINIT as isize)
            == 0
    {
        ret = S_OK;
    }
    WINE_TRACE!("returning %08lx\n", ret);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CertTrustCertPolicy(
    pProvData: *mut CRYPT_PROVIDER_DATA,
    idxSigner: DWORD,
    fCounterSignerChain: BOOL,
    idxCounterSigner: DWORD,
) -> BOOL {
    FIXME!("(%p, %ld, %s, %ld)\n", pProvData, idxSigner, (if fCounterSignerChain != 0 { c"TRUE" } else { c"FALSE" }).as_ptr(), idxCounterSigner);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn CertTrustCleanup(pProvData: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    FIXME!("(%p)\n", pProvData);
    E_NOTIMPL
}

unsafe extern "C" fn CRYPTDLG_CheckOnlineCRL() -> BOOL {
    let mut key: HKEY = core::ptr::null_mut();
    let mut ret: BOOL = FALSE;

    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        RUSTCONV_WSTR_6D00EC3B3BB4.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(key),
    ) == 0
    {
        let mut type_: DWORD = 0;
        let mut flags: DWORD = 0;
        let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;

        if RegQueryValueExW(
            key,
            RUSTCONV_WSTR_B3C5105E7C90.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!(flags) as *mut BYTE,
            core::ptr::addr_of_mut!(size),
        ) == 0
            && type_ == REG_DWORD as DWORD
        {
            /* The flag values aren't defined in any header I'm aware of, but
             * this value is well documented on the net.
             */
            if flags & 0x00010000 as DWORD != 0 {
                ret = TRUE as BOOL;
            }
        }
        RegCloseKey(key);
    }
    return ret;
}

unsafe extern "C" fn CRYPTDLG_IsCertAllowed(pCert: PCCERT_CONTEXT) -> BOOL {
    let mut ret: BOOL = 0;
    let mut hash: [BYTE; 20] = [0; 20];
    let mut size: DWORD = core::mem::size_of::<[BYTE; 20]>() as DWORD;

    ret = CertGetCertificateContextProperty(
        pCert,
        CERT_SIGNATURE_HASH_PROP_ID,
        core::ptr::addr_of_mut!(hash) as *mut BYTE as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        let mut disallowed: HCERTSTORE = CertOpenStore(
            CERT_STORE_PROV_SYSTEM_W,
            X509_ASN_ENCODING,
            0,
            CERT_SYSTEM_STORE_CURRENT_USER,
            RUSTCONV_WSTR_B89AF30006C8.as_ptr() as *const core::ffi::c_void,
        );

        if !disallowed.is_null() {
            let mut found: PCCERT_CONTEXT = CertFindCertificateInStore(
                disallowed,
                X509_ASN_ENCODING,
                0,
                CERT_FIND_SIGNATURE_HASH,
                core::ptr::addr_of_mut!(hash) as *mut BYTE as *const core::ffi::c_void,
                core::ptr::null(),
            );

            if !found.is_null() {
                ret = FALSE;
                CertFreeCertificateContext(found);
            }
            CertCloseStore(disallowed, 0);
        }
    }
    return ret;
}

unsafe extern "C" fn CRYPTDLG_TrustStatusToConfidence(errorStatus: DWORD) -> DWORD {
    let mut confidence: DWORD = 0;

    confidence = 0;
    if (errorStatus & CERT_TRUST_IS_NOT_SIGNATURE_VALID) == 0 {
        confidence |= CERT_CONFIDENCE_SIG;
    }
    if (errorStatus & CERT_TRUST_IS_NOT_TIME_VALID) == 0 {
        confidence |= CERT_CONFIDENCE_TIME;
    }
    if (errorStatus & CERT_TRUST_IS_NOT_TIME_NESTED) == 0 {
        confidence |= CERT_CONFIDENCE_TIMENEST;
    }
    return confidence;
}

unsafe extern "C" fn CRYPTDLG_CopyChain(
    mut data: *mut CRYPT_PROVIDER_DATA,
    mut chain: PCCERT_CHAIN_CONTEXT,
) -> BOOL {
    let mut ret: BOOL;
    let mut signer: CRYPT_PROVIDER_SGNR = core::mem::zeroed();
    let mut simpleChain: PCERT_SIMPLE_CHAIN =
        *(*chain).rgpChain.offset(0 as isize);
    let mut i: DWORD;

    memset(
        core::ptr::addr_of_mut!(signer) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<CRYPT_PROVIDER_SGNR>() as size_t,
    );
    signer.cbStruct = core::mem::size_of::<CRYPT_PROVIDER_SGNR>() as DWORD;
    ret = (*(*data).psPfns).pfnAddSgnr2Chain.unwrap_unchecked()(
        data as *mut _CRYPT_PROVIDER_DATA,
        FALSE,
        0,
        core::ptr::addr_of_mut!(signer),
    );
    if ret != 0 {
        let mut sgnr: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
            data,
            0,
            FALSE,
            0,
        );

        if !sgnr.is_null() {
            (*sgnr).dwError = (*simpleChain).TrustStatus.dwErrorStatus;
            (*sgnr).pChainContext = CertDuplicateCertificateChain(chain);
        } else {
            ret = FALSE;
        }
        i = 0;
        while ret != 0 && i < (*simpleChain).cElement {
            ret = (*(*data).psPfns).pfnAddCert2Chain.unwrap_unchecked()(
                data as *mut _CRYPT_PROVIDER_DATA,
                0,
                FALSE,
                0,
                (**(*simpleChain).rgpElement.offset(i as isize)).pCertContext,
            );
            if ret != 0 {
                let mut cert: *mut CRYPT_PROVIDER_CERT;

                cert = WTHelperGetProvCertFromChain(sgnr, i);
                if !cert.is_null() {
                    let mut element: *mut CERT_CHAIN_ELEMENT =
                        *(*simpleChain).rgpElement.offset(i as isize);

                    (*cert).dwConfidence = CRYPTDLG_TrustStatusToConfidence(
                        (*element).TrustStatus.dwErrorStatus,
                    );
                    (*cert).dwError = (*element).TrustStatus.dwErrorStatus;
                    (*cert).pChainElement = element;
                } else {
                    ret = FALSE;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    return ret;
}

unsafe extern "C" fn CRYPTDLG_GetVerifyData(
    mut data: *mut CRYPT_PROVIDER_DATA,
) -> *mut CERT_VERIFY_CERTIFICATE_TRUST {
    let mut pCert: *mut CERT_VERIFY_CERTIFICATE_TRUST =
        ::core::ptr::null_mut::<CERT_VERIFY_CERTIFICATE_TRUST>();
    if (*(*data).pWintrustData).dwUnionChoice == WTD_CHOICE_BLOB as DWORD
        && !(*(*data).pWintrustData).__bindgen_anon_1.pBlob.is_null()
        && (*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).cbMemObject as usize
            == ::core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as usize
        && !(*(*(*data).pWintrustData).__bindgen_anon_1.pBlob)
            .pbMemObject
            .is_null()
    {
        pCert = (*(*(*data).pWintrustData).__bindgen_anon_1.pBlob).pbMemObject
            as *mut CERT_VERIFY_CERTIFICATE_TRUST;
    }
    return pCert;
}

unsafe extern "C" fn CRYPTDLG_MakeEngine(cert: *mut CERT_VERIFY_CERTIFICATE_TRUST) -> HCERTCHAINENGINE {
    let mut engine: HCERTCHAINENGINE = core::ptr::null_mut();
    let mut root: HCERTSTORE = core::ptr::null_mut();
    let mut trust: HCERTSTORE = core::ptr::null_mut();
    let mut i: DWORD;

    if (*cert).cRootStores != 0 {
        root = CertOpenStore(
            CERT_STORE_PROV_COLLECTION,
            0,
            0,
            CERT_STORE_CREATE_NEW_FLAG,
            core::ptr::null_mut(),
        );
        if !root.is_null() {
            i = 0;
            while i < (*cert).cRootStores {
                CertAddStoreToCollection(
                    root,
                    *(*cert).rghstoreRoots.offset(i as isize),
                    0,
                    0,
                );
                i = i.wrapping_add(1);
            }
        }
    }
    if (*cert).cTrustStores != 0 {
        trust = CertOpenStore(
            CERT_STORE_PROV_COLLECTION,
            0,
            0,
            CERT_STORE_CREATE_NEW_FLAG,
            core::ptr::null_mut(),
        );
        if !trust.is_null() {
            i = 0;
            while i < (*cert).cTrustStores {
                CertAddStoreToCollection(
                    trust,
                    *(*cert).rghstoreTrust.offset(i as isize),
                    0,
                    0,
                );
                i = i.wrapping_add(1);
            }
        }
    }
    if (*cert).cRootStores != 0 || (*cert).cStores != 0 || (*cert).cTrustStores != 0 {
        let mut config: CERT_CHAIN_ENGINE_CONFIG = core::mem::zeroed();

        memset(
            core::ptr::addr_of_mut!(config) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<CERT_CHAIN_ENGINE_CONFIG>() as size_t,
        );
        config.cbSize = core::mem::size_of::<CERT_CHAIN_ENGINE_CONFIG>() as DWORD;
        config.hRestrictedRoot = root;
        config.hRestrictedTrust = trust;
        config.cAdditionalStore = (*cert).cStores;
        config.rghAdditionalStore = (*cert).rghstoreCAs;
        config.hRestrictedRoot = root;
        CertCreateCertificateChainEngine(
            core::ptr::addr_of_mut!(config),
            core::ptr::addr_of_mut!(engine),
        );
        CertCloseStore(root, 0);
        CertCloseStore(trust, 0);
    }
    return engine;
}

#[no_mangle]
pub unsafe extern "system" fn CertTrustFinalPolicy(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: BOOL;
    let mut err: DWORD = S_OK as DWORD;
    let mut pCert: *mut CERT_VERIFY_CERTIFICATE_TRUST = CRYPTDLG_GetVerifyData(data);

    TRACE!("(%p)\n", data);

    if (*(*data).pWintrustData).dwUIChoice != WTD_UI_NONE {
        FIXME!(
            "unimplemented for UI choice %ld\n",
            (*(*data).pWintrustData).dwUIChoice
        );
    }
    if !pCert.is_null() {
        let mut flags: DWORD = 0;
        let mut chainPara: CERT_CHAIN_PARA = core::mem::zeroed();
        let mut engine: HCERTCHAINENGINE;

        memset(
            core::ptr::addr_of_mut!(chainPara) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<CERT_CHAIN_PARA>(),
        );
        chainPara.cbSize = core::mem::size_of::<CERT_CHAIN_PARA>() as DWORD;
        if CRYPTDLG_CheckOnlineCRL() != 0 {
            flags |= CERT_CHAIN_REVOCATION_CHECK_END_CERT;
        }
        engine = CRYPTDLG_MakeEngine(pCert);
        GetSystemTimeAsFileTime(core::ptr::addr_of_mut!((*data).sftSystemTime));
        ret = CRYPTDLG_IsCertAllowed((*pCert).pccert);
        if ret != 0 {
            let mut chain: PCCERT_CHAIN_CONTEXT = core::ptr::null_mut();

            ret = CertGetCertificateChain(
                engine,
                (*pCert).pccert,
                core::ptr::addr_of_mut!((*data).sftSystemTime),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(chainPara),
                flags,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(chain),
            );
            if ret != 0 {
                if (*chain).cChain != 1 {
                    FIXME!("unimplemented for more than 1 simple chain\n");
                    err = TRUST_E_SUBJECT_FORM_UNKNOWN as DWORD;
                    ret = FALSE;
                } else {
                    ret = CRYPTDLG_CopyChain(data, chain);
                    if ret != 0 {
                        if CertVerifyTimeValidity(
                            core::ptr::addr_of_mut!((*data).sftSystemTime),
                            (*(*pCert).pccert).pCertInfo,
                        ) != 0
                        {
                            ret = FALSE;
                            err = CERT_E_EXPIRED as DWORD;
                        }
                    } else {
                        err = TRUST_E_SYSTEM_ERROR as DWORD;
                    }
                }
                CertFreeCertificateChain(chain);
            } else {
                err = TRUST_E_SUBJECT_NOT_TRUSTED as DWORD;
            }
        }
        CertFreeCertificateChainEngine(engine);
    } else {
        ret = FALSE;
        err = TRUST_E_NOSIGNATURE as DWORD;
    }
    if ret == 0 {
        (*data).dwFinalError = err;
    }
    TRACE!("returning %ld (%08lx)\n", 0 as HRESULT, (*data).dwFinalError);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CertViewPropertiesA(info: *mut CERT_VIEWPROPERTIES_STRUCT_A) -> BOOL {
    let mut infoW: CERT_VIEWPROPERTIES_STRUCT_W = core::mem::zeroed();
    let mut title: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    TRACE!("(%p)\n", info);

    memcpy(
        core::ptr::addr_of_mut!(infoW) as *mut core::ffi::c_void,
        info as *const core::ffi::c_void,
        core::mem::size_of::<CERT_VIEWPROPERTIES_STRUCT_W>() as usize,
    );
    'error: {
        if !(*info).szTitle.is_null() {
            let len: core::ffi::c_int = MultiByteToWideChar(
                CP_ACP,
                0,
                (*info).szTitle,
                -1,
                core::ptr::null_mut(),
                0,
            );

            title = HeapAlloc(
                GetProcessHeap(),
                0,
                (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if !title.is_null() {
                MultiByteToWideChar(
                    CP_ACP,
                    0,
                    (*info).szTitle,
                    -1,
                    title,
                    len,
                );
                infoW.szTitle = title as LPCWSTR;
            } else {
                ret = FALSE;
                break 'error;
            }
        }
        ret = CertViewPropertiesW(core::ptr::addr_of_mut!(infoW));
        HeapFree(
            GetProcessHeap(),
            0,
            title as PVOID,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CertViewPropertiesW(info: *mut CERT_VIEWPROPERTIES_STRUCT_W) -> BOOL {
    static mut cert_action_verify: GUID = CERT_CERTIFICATE_ACTION_VERIFY;
    let mut trust: CERT_VERIFY_CERTIFICATE_TRUST = core::mem::zeroed();
    let mut blob: WINTRUST_BLOB_INFO = core::mem::zeroed();
    let mut wtd: WINTRUST_DATA = core::mem::zeroed();
    let mut err: LONG = 0;
    let mut ret: BOOL = 0;

    WINE_TRACE!("(%p)\n", info);

    memset(
        core::ptr::addr_of_mut!(trust) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as size_t,
    );
    trust.cbSize = core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as DWORD;
    trust.pccert = (*info).pCertContext;
    trust.cRootStores = (*info).cRootStores;
    trust.rghstoreRoots = (*info).rghstoreRoots;
    trust.cStores = (*info).cStores;
    trust.rghstoreCAs = (*info).rghstoreCAs;
    trust.cTrustStores = (*info).cTrustStores;
    trust.rghstoreTrust = (*info).rghstoreTrust;

    memset(
        core::ptr::addr_of_mut!(blob) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<WINTRUST_BLOB_INFO>() as size_t,
    );
    blob.cbStruct = core::mem::size_of::<WINTRUST_BLOB_INFO>() as DWORD;
    blob.cbMemObject = core::mem::size_of::<CERT_VERIFY_CERTIFICATE_TRUST>() as DWORD;
    blob.pbMemObject = core::ptr::addr_of_mut!(trust) as *mut BYTE;

    memset(
        core::ptr::addr_of_mut!(wtd) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<WINTRUST_DATA>() as size_t,
    );
    wtd.cbStruct = core::mem::size_of::<WINTRUST_DATA>() as DWORD;
    wtd.dwUIChoice = WTD_UI_NONE as DWORD;
    wtd.dwUnionChoice = WTD_CHOICE_BLOB as DWORD;
    wtd.__bindgen_anon_1.pBlob = core::ptr::addr_of_mut!(blob) as *mut WINTRUST_BLOB_INFO_;
    wtd.dwStateAction = WTD_STATEACTION_VERIFY as DWORD;
    err = WinVerifyTrust(
        core::ptr::null_mut::<HWND__>(),
        core::ptr::addr_of_mut!(cert_action_verify),
        core::ptr::addr_of_mut!(wtd) as LPVOID,
    );
    if err == ERROR_SUCCESS as LONG {
        let mut uiInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
        let mut propsChanged: BOOL = FALSE as BOOL;

        memset(
            core::ptr::addr_of_mut!(uiInfo) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
        );
        uiInfo.dwSize = core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
        uiInfo.hwndParent = (*info).hwndParent;
        uiInfo.dwFlags =
            (CRYPTUI_DISABLE_ADDTOSTORE | CRYPTUI_ENABLE_EDITPROPERTIES) as DWORD;
        uiInfo.szTitle = (*info).szTitle;
        uiInfo.pCertContext = (*info).pCertContext;
        uiInfo.cPurposes = (*info).cArrayPurposes;
        uiInfo.rgszPurposes = (*info).arrayPurposes as *mut LPCSTR;
        uiInfo.__bindgen_anon_1.hWVTStateData = wtd.hWVTStateData;
        uiInfo.fpCryptProviderDataTrustedUsage = TRUE as BOOL;
        uiInfo.cPropSheetPages = (*info).cArrayPropSheetPages;
        uiInfo.rgPropSheetPages = (*info).arrayPropSheetPages as LPCPROPSHEETPAGEW;
        uiInfo.nStartPage = (*info).nStartPage;
        ret = CryptUIDlgViewCertificateW(
            core::ptr::addr_of_mut!(uiInfo) as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
            core::ptr::addr_of_mut!(propsChanged),
        );
        wtd.dwStateAction = WTD_STATEACTION_CLOSE as DWORD;
        WinVerifyTrust(
            core::ptr::null_mut::<HWND__>(),
            core::ptr::addr_of_mut!(cert_action_verify),
            core::ptr::addr_of_mut!(wtd) as LPVOID,
        );
    } else {
        ret = FALSE as BOOL;
    }
    return ret;
}

unsafe extern "C" fn CRYPT_FormatHexString(
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    str: *mut WCHAR,
    pcchStr: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut charsNeeded: DWORD;

    if cbEncoded != 0 {
        charsNeeded = cbEncoded.wrapping_mul(3);
    } else {
        charsNeeded = 1;
    }
    if str.is_null() {
        *pcchStr = charsNeeded;
        ret = TRUE;
    } else if *pcchStr < charsNeeded {
        *pcchStr = charsNeeded;
        SetLastError(ERROR_MORE_DATA);
        ret = FALSE;
    } else {
        let mut i: DWORD;
        let mut ptr: LPWSTR = str;

        *pcchStr = charsNeeded;
        if cbEncoded != 0 {
            i = 0;
            while i < cbEncoded {
                if i < cbEncoded.wrapping_sub(1) {
                    ptr = ptr.offset(swprintf(
                        ptr,
                        4,
                        RUSTCONV_WSTR_A75A9106944B.as_ptr(),
                        *pbEncoded.offset(i as isize) as core::ffi::c_int,
                    ) as isize);
                } else {
                    ptr = ptr.offset(swprintf(
                        ptr,
                        3,
                        RUSTCONV_WSTR_AA2A982F0618.as_ptr(),
                        *pbEncoded.offset(i as isize) as core::ffi::c_int,
                    ) as isize);
                }
                i = i.wrapping_add(1);
            }
        } else {
            *ptr = 0;
        }
        ret = TRUE;
    }
    return ret;
}

unsafe extern "C" fn CRYPT_FormatCPS(
    dwCertEncodingType: DWORD,
    dwFormatStrType: DWORD,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    mut str: *mut WCHAR,
    pcchStr: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut size: DWORD = 0;
    let mut charsNeeded: DWORD = 1;
    let mut cpsValue: *mut CERT_NAME_VALUE = core::ptr::null_mut();

    ret = CryptDecodeObjectEx(
        dwCertEncodingType,
        X509_UNICODE_ANY_STRING,
        pbEncoded,
        cbEncoded,
        CRYPT_DECODE_ALLOC_FLAG,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(cpsValue) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        let mut sep: LPCWSTR;
        let mut sepLen: DWORD;

        if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
            sep = RUSTCONV_WSTR_80E09B2F645F.as_ptr();
        } else {
            sep = RUSTCONV_WSTR_82294FD79A0D.as_ptr();
        }

        sepLen = lstrlenW(sep) as DWORD;

        if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
            charsNeeded = charsNeeded.wrapping_add(
                (3 as DWORD)
                    .wrapping_mul(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as DWORD),
            );
            if !str.is_null() && *pcchStr >= charsNeeded {
                lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
            }
        }
        charsNeeded = charsNeeded.wrapping_add(
            (*cpsValue).Value.cbData / (core::mem::size_of::<WCHAR>() as DWORD),
        );
        if !str.is_null() && *pcchStr >= charsNeeded {
            lstrcpyW(str as LPWSTR, (*cpsValue).Value.pbData as LPWSTR);
            str = str.offset(
                ((*cpsValue).Value.cbData / (core::mem::size_of::<WCHAR>() as DWORD)) as isize,
            );
        }
        charsNeeded = charsNeeded.wrapping_add(sepLen);
        if !str.is_null() && *pcchStr >= charsNeeded {
            lstrcpyW(str as LPWSTR, sep);
            str = str.offset(sepLen as isize);
        }
        LocalFree(cpsValue as HLOCAL);
        if str.is_null() {
            *pcchStr = charsNeeded;
        } else if *pcchStr < charsNeeded {
            *pcchStr = charsNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE;
        } else {
            *pcchStr = charsNeeded;
        }
    }
    return ret;
}

unsafe extern "C" fn CRYPT_FormatUserNotice(
    dwCertEncodingType: DWORD,
    dwFormatStrType: DWORD,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    mut str: *mut WCHAR,
    pcchStr: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut size: DWORD = 0;
    let mut charsNeeded: DWORD = 1;
    let mut notice: *mut CERT_POLICY_QUALIFIER_USER_NOTICE = core::ptr::null_mut();

    ret = CryptDecodeObjectEx(
        dwCertEncodingType,
        X509_PKIX_POLICY_QUALIFIER_USERNOTICE,
        pbEncoded,
        cbEncoded,
        CRYPT_DECODE_ALLOC_FLAG as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(notice) as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        let mut pNoticeRef: *mut CERT_POLICY_QUALIFIER_NOTICE_REFERENCE = (*notice).pNoticeReference;
        let mut headingSep: LPCWSTR = core::ptr::null();
        let mut sep: LPCWSTR = core::ptr::null();
        let mut headingSepLen: DWORD = 0;
        let mut sepLen: DWORD = 0;
        let mut noticeRef: LPWSTR = core::ptr::null_mut();
        let mut organization: LPWSTR = core::ptr::null_mut();
        let mut noticeNum: LPWSTR = core::ptr::null_mut();
        let mut noticeText: LPWSTR = core::ptr::null_mut();
        let mut noticeRefLen: DWORD = 0;
        let mut organizationLen: DWORD = 0;
        let mut noticeNumLen: DWORD = 0;
        let mut noticeTextLen: DWORD = 0;
        let mut noticeNumStr: [WCHAR; 11] = [0; 11];

        noticeRefLen = LoadStringW(
            hInstance,
            IDS_NOTICE_REF as UINT,
            core::ptr::addr_of_mut!(noticeRef) as LPWSTR,
            0 as ::core::ffi::c_int,
        ) as DWORD;
        organizationLen = LoadStringW(
            hInstance,
            IDS_ORGANIZATION as UINT,
            core::ptr::addr_of_mut!(organization) as LPWSTR,
            0 as ::core::ffi::c_int,
        ) as DWORD;
        noticeNumLen = LoadStringW(
            hInstance,
            IDS_NOTICE_NUM as UINT,
            core::ptr::addr_of_mut!(noticeNum) as LPWSTR,
            0 as ::core::ffi::c_int,
        ) as DWORD;
        noticeTextLen = LoadStringW(
            hInstance,
            IDS_NOTICE_TEXT as UINT,
            core::ptr::addr_of_mut!(noticeText) as LPWSTR,
            0 as ::core::ffi::c_int,
        ) as DWORD;
        if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
            headingSep = RUSTCONV_WSTR_1567DD259501.as_ptr();
            sep = RUSTCONV_WSTR_80E09B2F645F.as_ptr();
        } else {
            headingSep = RUSTCONV_WSTR_997B10FEC0D2.as_ptr();
            sep = RUSTCONV_WSTR_82294FD79A0D.as_ptr();
        }
        sepLen = lstrlenW(sep) as DWORD;
        headingSepLen = lstrlenW(headingSep) as DWORD;

        if !pNoticeRef.is_null() {
            let mut k: DWORD = 0;
            let mut src: LPCSTR = core::ptr::null();

            if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
                charsNeeded = charsNeeded.wrapping_add(
                    (3 * lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR)) as DWORD,
                );
                if !str.is_null() && *pcchStr >= charsNeeded {
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                }
            }
            charsNeeded = charsNeeded.wrapping_add(noticeRefLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                memcpy(
                    str as *mut ::core::ffi::c_void,
                    noticeRef as *const ::core::ffi::c_void,
                    (noticeRefLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                str = str.offset(noticeRefLen as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(headingSepLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                lstrcpyW(str as LPWSTR, headingSep);
                str = str.offset(headingSepLen as isize);
            }
            if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
                charsNeeded = charsNeeded.wrapping_add(
                    (4 * lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR)) as DWORD,
                );
                if !str.is_null() && *pcchStr >= charsNeeded {
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                }
            }
            charsNeeded = charsNeeded.wrapping_add(organizationLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                memcpy(
                    str as *mut ::core::ffi::c_void,
                    organization as *const ::core::ffi::c_void,
                    (organizationLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                str = str.offset(organizationLen as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(
                strlen((*pNoticeRef).pszOrganization as *const ::core::ffi::c_char) as DWORD,
            );
            if !str.is_null() && *pcchStr >= charsNeeded {
                src = (*pNoticeRef).pszOrganization as LPCSTR;
                while !src.is_null() && *src as ::core::ffi::c_int != 0 {
                    *str = *src as WCHAR;
                    src = src.offset(1);
                    str = str.offset(1);
                }
            }
            charsNeeded = charsNeeded.wrapping_add(sepLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                lstrcpyW(str as LPWSTR, sep);
                str = str.offset(sepLen as isize);
            }
            k = 0;
            while k < (*pNoticeRef).cNoticeNumbers {
                if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
                    charsNeeded = charsNeeded.wrapping_add(
                        (4 * lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR)) as DWORD,
                    );
                    if !str.is_null() && *pcchStr >= charsNeeded {
                        lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                        lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                        lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                        lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    }
                }
                charsNeeded = charsNeeded.wrapping_add(noticeNumLen);
                if !str.is_null() && *pcchStr >= charsNeeded {
                    memcpy(
                        str as *mut ::core::ffi::c_void,
                        noticeNum as *const ::core::ffi::c_void,
                        (noticeNumLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    str = str.offset(noticeNumLen as isize);
                }
                swprintf(
                    core::ptr::addr_of_mut!(noticeNumStr) as *mut WCHAR,
                    ARRAY_SIZE!(noticeNumStr) as size_t,
                    RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                    k.wrapping_add(1),
                );
                charsNeeded = charsNeeded.wrapping_add(
                    lstrlenW(core::ptr::addr_of_mut!(noticeNumStr) as *mut WCHAR as LPCWSTR) as DWORD,
                );
                if !str.is_null() && *pcchStr >= charsNeeded {
                    lstrcpyW(
                        str as LPWSTR,
                        core::ptr::addr_of_mut!(noticeNumStr) as *mut WCHAR as LPCWSTR,
                    );
                    str = str.offset(
                        lstrlenW(core::ptr::addr_of_mut!(noticeNumStr) as *mut WCHAR as LPCWSTR) as isize,
                    );
                }
                charsNeeded = charsNeeded.wrapping_add(sepLen);
                if !str.is_null() && *pcchStr >= charsNeeded {
                    lstrcpyW(str as LPWSTR, sep);
                    str = str.offset(sepLen as isize);
                }
                k = k.wrapping_add(1);
            }
        }
        if !(*notice).pszDisplayText.is_null() {
            if (dwFormatStrType & CRYPT_FORMAT_STR_MULTI_LINE) != 0 {
                charsNeeded = charsNeeded.wrapping_add(
                    (3 * lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR)) as DWORD,
                );
                if !str.is_null() && *pcchStr >= charsNeeded {
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                    lstrcpyW(str as LPWSTR, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize);
                }
            }
            charsNeeded = charsNeeded.wrapping_add(noticeTextLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                memcpy(
                    str as *mut ::core::ffi::c_void,
                    noticeText as *const ::core::ffi::c_void,
                    (noticeTextLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                str = str.offset(noticeTextLen as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(
                lstrlenW((*notice).pszDisplayText as LPCWSTR) as DWORD,
            );
            if !str.is_null() && *pcchStr >= charsNeeded {
                lstrcpyW(str as LPWSTR, (*notice).pszDisplayText as LPCWSTR);
                str = str.offset(lstrlenW((*notice).pszDisplayText as LPCWSTR) as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(sepLen);
            if !str.is_null() && *pcchStr >= charsNeeded {
                lstrcpyW(str as LPWSTR, sep);
                str = str.offset(sepLen as isize);
            }
        }
        LocalFree(notice as HLOCAL);
        if str.is_null() {
            *pcchStr = charsNeeded;
        } else if *pcchStr < charsNeeded {
            *pcchStr = charsNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE as BOOL;
        } else {
            *pcchStr = charsNeeded;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn FormatVerisignExtension(
    dwCertEncodingType: DWORD,
    dwFormatType: DWORD,
    dwFormatStrType: DWORD,
    pFormatStruct: *mut ::core::ffi::c_void,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    pbFormat: *mut ::core::ffi::c_void,
    pcbFormat: *mut DWORD,
) -> BOOL {
    let mut policies: *mut CERT_POLICIES_INFO = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut ret: BOOL = FALSE;

    if cbEncoded == 0 {
        SetLastError(E_INVALIDARG as DWORD);
        return FALSE;
    }
    ret = CryptDecodeObjectEx(
        dwCertEncodingType,
        X509_CERT_POLICIES,
        pbEncoded,
        cbEncoded,
        CRYPT_DECODE_ALLOC_FLAG,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(policies) as LPVOID,
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        let mut charsNeeded: DWORD = 1; /* space for NULL terminator */
        let mut headingSep: LPCWSTR = core::ptr::null();
        let mut sep: LPCWSTR = core::ptr::null();
        let mut headingSepLen: DWORD = 0;
        let mut sepLen: DWORD = 0;
        let mut policyNum: [WCHAR; 11] = [0; 11];
        let mut policyQualifierNum: [WCHAR; 11] = [0; 11];
        let mut certPolicy: LPWSTR = core::ptr::null_mut();
        let mut policyId: LPWSTR = core::ptr::null_mut();
        let mut policyQualifierInfo: LPWSTR = core::ptr::null_mut();
        let mut policyQualifierId: LPWSTR = core::ptr::null_mut();
        let mut cps: LPWSTR = core::ptr::null_mut();
        let mut userNotice: LPWSTR = core::ptr::null_mut();
        let mut qualifier: LPWSTR = core::ptr::null_mut();
        let mut certPolicyLen: DWORD = 0;
        let mut policyIdLen: DWORD = 0;
        let mut policyQualifierInfoLen: DWORD = 0;
        let mut policyQualifierIdLen: DWORD = 0;
        let mut cpsLen: DWORD = 0;
        let mut userNoticeLen: DWORD = 0;
        let mut qualifierLen: DWORD = 0;
        let mut i: DWORD = 0;
        let mut str: LPWSTR = pbFormat as LPWSTR;

        certPolicyLen = LoadStringW(
            hInstance,
            IDS_CERT_POLICY,
            core::ptr::addr_of_mut!(certPolicy) as LPWSTR,
            0,
        ) as DWORD;
        policyIdLen = LoadStringW(
            hInstance,
            IDS_POLICY_ID,
            core::ptr::addr_of_mut!(policyId) as LPWSTR,
            0,
        ) as DWORD;
        policyQualifierInfoLen = LoadStringW(
            hInstance,
            IDS_POLICY_QUALIFIER_INFO,
            core::ptr::addr_of_mut!(policyQualifierInfo) as LPWSTR,
            0,
        ) as DWORD;
        policyQualifierIdLen = LoadStringW(
            hInstance,
            IDS_POLICY_QUALIFIER_ID,
            core::ptr::addr_of_mut!(policyQualifierId) as LPWSTR,
            0,
        ) as DWORD;
        cpsLen = LoadStringW(
            hInstance,
            IDS_CPS,
            core::ptr::addr_of_mut!(cps) as LPWSTR,
            0,
        ) as DWORD;
        userNoticeLen = LoadStringW(
            hInstance,
            IDS_USER_NOTICE,
            core::ptr::addr_of_mut!(userNotice) as LPWSTR,
            0,
        ) as DWORD;
        qualifierLen = LoadStringW(
            hInstance,
            IDS_QUALIFIER,
            core::ptr::addr_of_mut!(qualifier) as LPWSTR,
            0,
        ) as DWORD;
        if (dwFormatStrType & (CRYPT_FORMAT_STR_MULTI_LINE as DWORD)) != 0 {
            headingSep = RUSTCONV_WSTR_1567DD259501.as_ptr();
            sep = RUSTCONV_WSTR_80E09B2F645F.as_ptr();
        } else {
            headingSep = RUSTCONV_WSTR_997B10FEC0D2.as_ptr();
            sep = RUSTCONV_WSTR_82294FD79A0D.as_ptr();
        }
        sepLen = lstrlenW(sep) as DWORD;
        headingSepLen = lstrlenW(headingSep) as DWORD;

        i = 0 as DWORD;
        while ret != 0 && i < (*policies).cPolicyInfo {
            let mut policy: *mut CERT_POLICY_INFO = (*policies).rgPolicyInfo.offset(i as isize);
            let mut j: DWORD = 0;
            let mut src: LPCSTR = core::ptr::null();

            charsNeeded = charsNeeded.wrapping_add(1 as DWORD); /* '['*/
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                *str = '[' as WCHAR;
                str = str.offset(1);
            }
            swprintf(
                core::ptr::addr_of_mut!(policyNum) as *mut WCHAR,
                ARRAY_SIZE!(policyNum) as size_t,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                i.wrapping_add(1 as DWORD),
            );
            charsNeeded = charsNeeded.wrapping_add(
                lstrlenW(core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR)
                    as DWORD,
            );
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                lstrcpyW(str, core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR);
                str = str.offset(
                    lstrlenW(core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR)
                        as isize,
                );
            }
            charsNeeded = charsNeeded.wrapping_add(1 as DWORD); /* ']'*/
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                *str = ']' as WCHAR;
                str = str.offset(1);
            }
            charsNeeded = charsNeeded.wrapping_add(certPolicyLen);
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                memcpy(
                    str as *mut ::core::ffi::c_void,
                    certPolicy as *const ::core::ffi::c_void,
                    (certPolicyLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                str = str.offset(certPolicyLen as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(headingSepLen);
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                lstrcpyW(str, headingSep);
                str = str.offset(headingSepLen as isize);
            }
            if (dwFormatStrType & (CRYPT_FORMAT_STR_MULTI_LINE as DWORD)) != 0 {
                charsNeeded = charsNeeded
                    .wrapping_add(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as DWORD);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                    str = str.offset(
                        lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                    );
                }
            }
            charsNeeded = charsNeeded.wrapping_add(policyIdLen);
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                memcpy(
                    str as *mut ::core::ffi::c_void,
                    policyId as *const ::core::ffi::c_void,
                    (policyIdLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                str = str.offset(policyIdLen as isize);
            }
            charsNeeded = charsNeeded.wrapping_add(
                strlen((*policy).pszPolicyIdentifier as *const ::core::ffi::c_char)
                    as DWORD,
            );
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                src = (*policy).pszPolicyIdentifier as LPCSTR;
                while !src.is_null() && *src != 0 {
                    *str = *src as WCHAR;
                    src = src.offset(1);
                    str = str.offset(1);
                }
            }
            charsNeeded = charsNeeded.wrapping_add(sepLen);
            if !str.is_null()
                && (*pcbFormat as usize)
                    >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                lstrcpyW(str, sep);
                str = str.offset(sepLen as isize);
            }
            j = 0 as DWORD;
            while j < (*policy).cPolicyQualifier {
                let mut qualifierInfo: *mut CERT_POLICY_QUALIFIER_INFO =
                    (*policy).rgPolicyQualifier.offset(j as isize);
                let mut sizeRemaining: DWORD = 0;

                if (dwFormatStrType & (CRYPT_FORMAT_STR_MULTI_LINE as DWORD)) != 0 {
                    charsNeeded = charsNeeded.wrapping_add(
                        lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as DWORD,
                    );
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(
                            lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                        );
                    }
                }
                charsNeeded = charsNeeded.wrapping_add(1 as DWORD); /* '['*/
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    *str = '[' as WCHAR;
                    str = str.offset(1);
                }
                charsNeeded = charsNeeded.wrapping_add(
                    lstrlenW(core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR)
                        as DWORD,
                );
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(str, core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR);
                    str = str.offset(
                        lstrlenW(core::ptr::addr_of_mut!(policyNum) as *mut WCHAR as LPCWSTR)
                            as isize,
                    );
                }
                charsNeeded = charsNeeded.wrapping_add(1 as DWORD); /* ','*/
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    *str = ',' as WCHAR;
                    str = str.offset(1);
                }
                swprintf(
                    core::ptr::addr_of_mut!(policyQualifierNum) as *mut WCHAR,
                    ARRAY_SIZE!(policyQualifierNum) as size_t,
                    RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                    j.wrapping_add(1 as DWORD),
                );
                charsNeeded = charsNeeded.wrapping_add(
                    lstrlenW(
                        core::ptr::addr_of_mut!(policyQualifierNum) as *mut WCHAR as LPCWSTR,
                    ) as DWORD,
                );
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(
                        str,
                        core::ptr::addr_of_mut!(policyQualifierNum) as *mut WCHAR as LPCWSTR,
                    );
                    str = str.offset(
                        lstrlenW(
                            core::ptr::addr_of_mut!(policyQualifierNum) as *mut WCHAR as LPCWSTR,
                        ) as isize,
                    );
                }
                charsNeeded = charsNeeded.wrapping_add(1 as DWORD); /* ']'*/
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    *str = ']' as WCHAR;
                    str = str.offset(1);
                }
                charsNeeded = charsNeeded.wrapping_add(policyQualifierInfoLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    memcpy(
                        str as *mut ::core::ffi::c_void,
                        policyQualifierInfo as *const ::core::ffi::c_void,
                        (policyQualifierInfoLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    str = str.offset(policyQualifierInfoLen as isize);
                }
                charsNeeded = charsNeeded.wrapping_add(headingSepLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(str, headingSep);
                    str = str.offset(headingSepLen as isize);
                }
                if (dwFormatStrType & (CRYPT_FORMAT_STR_MULTI_LINE as DWORD)) != 0 {
                    charsNeeded = charsNeeded.wrapping_add(
                        (2 as DWORD)
                            .wrapping_mul(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as DWORD),
                    );
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(
                            lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                        );
                        lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(
                            lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                        );
                    }
                }
                charsNeeded = charsNeeded.wrapping_add(policyQualifierIdLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    memcpy(
                        str as *mut ::core::ffi::c_void,
                        policyQualifierId as *const ::core::ffi::c_void,
                        (policyQualifierIdLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    str = str.offset(policyQualifierIdLen as isize);
                }
                if strcmp(
                    (*qualifierInfo).pszPolicyQualifierId as *const ::core::ffi::c_char,
                    szOID_PKIX_POLICY_QUALIFIER_CPS.as_ptr(),
                ) == 0
                {
                    charsNeeded = charsNeeded.wrapping_add(cpsLen);
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        memcpy(
                            str as *mut ::core::ffi::c_void,
                            cps as *const ::core::ffi::c_void,
                            (cpsLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                        str = str.offset(cpsLen as isize);
                    }
                } else if strcmp(
                    (*qualifierInfo).pszPolicyQualifierId as *const ::core::ffi::c_char,
                    szOID_PKIX_POLICY_QUALIFIER_USERNOTICE.as_ptr(),
                ) == 0
                {
                    charsNeeded = charsNeeded.wrapping_add(userNoticeLen);
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        memcpy(
                            str as *mut ::core::ffi::c_void,
                            userNotice as *const ::core::ffi::c_void,
                            (userNoticeLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                        str = str.offset(userNoticeLen as isize);
                    }
                } else {
                    charsNeeded = charsNeeded.wrapping_add(
                        strlen(
                            (*qualifierInfo).pszPolicyQualifierId as *const ::core::ffi::c_char,
                        ) as DWORD,
                    );
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        src = (*qualifierInfo).pszPolicyQualifierId as LPCSTR;
                        while !src.is_null() && *src != 0 {
                            *str = *src as WCHAR;
                            src = src.offset(1);
                            str = str.offset(1);
                        }
                    }
                }
                charsNeeded = charsNeeded.wrapping_add(sepLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(str, sep);
                    str = str.offset(sepLen as isize);
                }
                if (dwFormatStrType & (CRYPT_FORMAT_STR_MULTI_LINE as DWORD)) != 0 {
                    charsNeeded = charsNeeded.wrapping_add(
                        (2 as DWORD)
                            .wrapping_mul(lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as DWORD),
                    );
                    if !str.is_null()
                        && (*pcbFormat as usize)
                            >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(
                            lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                        );
                        lstrcpyW(str, core::ptr::addr_of!(indent) as LPCWSTR);
                        str = str.offset(
                            lstrlenW(core::ptr::addr_of!(indent) as LPCWSTR) as isize,
                        );
                    }
                }
                charsNeeded = charsNeeded.wrapping_add(qualifierLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    memcpy(
                        str as *mut ::core::ffi::c_void,
                        qualifier as *const ::core::ffi::c_void,
                        (qualifierLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    str = str.offset(qualifierLen as isize);
                }
                charsNeeded = charsNeeded.wrapping_add(headingSepLen);
                if !str.is_null()
                    && (*pcbFormat as usize)
                        >= (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                {
                    lstrcpyW(str, headingSep);
                    str = str.offset(headingSepLen as isize);
                }
                /* This if block is deliberately redundant with the same if
                 * block above, in order to keep the code more readable (the
                 * code flow follows the order in which the strings are output.)
                 */
                if strcmp(
                    (*qualifierInfo).pszPolicyQualifierId as *const ::core::ffi::c_char,
                    szOID_PKIX_POLICY_QUALIFIER_CPS.as_ptr(),
                ) == 0
                {
                    if str.is_null()
                        || (*pcbFormat as usize)
                            < (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        /* Insufficient space, determine how much is needed. */
                        ret = CRYPT_FormatCPS(
                            dwCertEncodingType,
                            dwFormatStrType,
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(size),
                        );
                        if ret != 0 {
                            charsNeeded = charsNeeded
                                .wrapping_add(size.wrapping_sub(1 as DWORD));
                        }
                    } else {
                        sizeRemaining = (*pcbFormat as usize)
                            .wrapping_div(core::mem::size_of::<WCHAR>()) as DWORD;
                        sizeRemaining = sizeRemaining
                            .wrapping_sub(str.offset_from(pbFormat as LPWSTR) as DWORD);
                        ret = CRYPT_FormatCPS(
                            dwCertEncodingType,
                            dwFormatStrType,
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            str,
                            core::ptr::addr_of_mut!(sizeRemaining),
                        );
                        if ret != 0
                            || GetLastError() == (ERROR_MORE_DATA as DWORD)
                        {
                            charsNeeded = charsNeeded.wrapping_add(
                                sizeRemaining.wrapping_sub(1 as DWORD),
                            );
                            str = str.offset(
                                sizeRemaining.wrapping_sub(1 as DWORD) as isize,
                            );
                        }
                    }
                } else if strcmp(
                    (*qualifierInfo).pszPolicyQualifierId as *const ::core::ffi::c_char,
                    szOID_PKIX_POLICY_QUALIFIER_USERNOTICE.as_ptr(),
                ) == 0
                {
                    if str.is_null()
                        || (*pcbFormat as usize)
                            < (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        /* Insufficient space, determine how much is needed. */
                        ret = CRYPT_FormatUserNotice(
                            dwCertEncodingType,
                            dwFormatStrType,
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(size),
                        );
                        if ret != 0 {
                            charsNeeded = charsNeeded
                                .wrapping_add(size.wrapping_sub(1 as DWORD));
                        }
                    } else {
                        sizeRemaining = (*pcbFormat as usize)
                            .wrapping_div(core::mem::size_of::<WCHAR>()) as DWORD;
                        sizeRemaining = sizeRemaining
                            .wrapping_sub(str.offset_from(pbFormat as LPWSTR) as DWORD);
                        ret = CRYPT_FormatUserNotice(
                            dwCertEncodingType,
                            dwFormatStrType,
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            str,
                            core::ptr::addr_of_mut!(sizeRemaining),
                        );
                        if ret != 0
                            || GetLastError() == (ERROR_MORE_DATA as DWORD)
                        {
                            charsNeeded = charsNeeded.wrapping_add(
                                sizeRemaining.wrapping_sub(1 as DWORD),
                            );
                            str = str.offset(
                                sizeRemaining.wrapping_sub(1 as DWORD) as isize,
                            );
                        }
                    }
                } else {
                    if str.is_null()
                        || (*pcbFormat as usize)
                            < (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                    {
                        /* Insufficient space, determine how much is needed. */
                        ret = CRYPT_FormatHexString(
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(size),
                        );
                        if ret != 0 {
                            charsNeeded = charsNeeded
                                .wrapping_add(size.wrapping_sub(1 as DWORD));
                        }
                    } else {
                        sizeRemaining = (*pcbFormat as usize)
                            .wrapping_div(core::mem::size_of::<WCHAR>()) as DWORD;
                        sizeRemaining = sizeRemaining
                            .wrapping_sub(str.offset_from(pbFormat as LPWSTR) as DWORD);
                        ret = CRYPT_FormatHexString(
                            (*qualifierInfo).Qualifier.pbData,
                            (*qualifierInfo).Qualifier.cbData,
                            str,
                            core::ptr::addr_of_mut!(sizeRemaining),
                        );
                        if ret != 0
                            || GetLastError() == (ERROR_MORE_DATA as DWORD)
                        {
                            charsNeeded = charsNeeded.wrapping_add(
                                sizeRemaining.wrapping_sub(1 as DWORD),
                            );
                            str = str.offset(
                                sizeRemaining.wrapping_sub(1 as DWORD) as isize,
                            );
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        LocalFree(policies as HLOCAL);
        if ret != 0 {
            if pbFormat.is_null() {
                *pcbFormat = (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
            } else if (*pcbFormat as usize)
                < (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                *pcbFormat = (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
                SetLastError(ERROR_MORE_DATA as DWORD);
                ret = FALSE;
            } else {
                *pcbFormat = (charsNeeded as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
            }
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    static mut cryptdlg: [u16; 13] = [
    0x0063u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0064, 0x006C, 0x0067, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
    static mut wintrust: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0074, 0x0072, 0x0075, 0x0073, 0x0074, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
    static mut certTrustInit: [u16; 14] = [
    0x0043u16, 0x0065, 0x0072, 0x0074, 0x0054, 0x0072, 0x0075, 0x0073, 0x0074, 0x0049,
    0x006E, 0x0069, 0x0074, 0x0000,
];
    static mut wintrustCertificateTrust: [u16; 25] = [
    0x0057u16, 0x0069, 0x006E, 0x0074, 0x0072, 0x0075, 0x0073, 0x0074, 0x0043, 0x0065,
    0x0072, 0x0074, 0x0069, 0x0066, 0x0069, 0x0063, 0x0061, 0x0074, 0x0065, 0x0054,
    0x0072, 0x0075, 0x0073, 0x0074, 0x0000,
];
    static mut certTrustCertPolicy: [u16; 20] = [
    0x0043u16, 0x0065, 0x0072, 0x0074, 0x0054, 0x0072, 0x0075, 0x0073, 0x0074, 0x0043,
    0x0065, 0x0072, 0x0074, 0x0050, 0x006F, 0x006C, 0x0069, 0x0063, 0x0079, 0x0000,
];
    static mut certTrustFinalPolicy: [u16; 21] = [
    0x0043u16, 0x0065, 0x0072, 0x0074, 0x0054, 0x0072, 0x0075, 0x0073, 0x0074, 0x0046,
    0x0069, 0x006E, 0x0061, 0x006C, 0x0050, 0x006F, 0x006C, 0x0069, 0x0063, 0x0079,
    0x0000,
];
    static mut certTrustCleanup: [u16; 17] = [
    0x0043u16, 0x0065, 0x0072, 0x0074, 0x0054, 0x0072, 0x0075, 0x0073, 0x0074, 0x0043,
    0x006C, 0x0065, 0x0061, 0x006E, 0x0075, 0x0070, 0x0000,
];
    let mut reg: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();
    let mut guid: GUID = CERT_CERTIFICATE_ACTION_VERIFY;
    let mut hr: HRESULT = S_OK;

    memset(
        core::ptr::addr_of_mut!(reg) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as usize,
    );
    reg.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    reg.sInitProvider.cbStruct = core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    reg.sInitProvider.pwszDLLName = core::ptr::addr_of_mut!(cryptdlg) as *mut u16;
    reg.sInitProvider.pwszFunctionName = core::ptr::addr_of_mut!(certTrustInit) as *mut u16;
    reg.sCertificateProvider.cbStruct = core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    reg.sCertificateProvider.pwszDLLName = core::ptr::addr_of_mut!(wintrust) as *mut u16;
    reg.sCertificateProvider.pwszFunctionName =
        core::ptr::addr_of_mut!(wintrustCertificateTrust) as *mut u16;
    reg.sCertificatePolicyProvider.cbStruct =
        core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    reg.sCertificatePolicyProvider.pwszDLLName = core::ptr::addr_of_mut!(cryptdlg) as *mut u16;
    reg.sCertificatePolicyProvider.pwszFunctionName =
        core::ptr::addr_of_mut!(certTrustCertPolicy) as *mut u16;
    reg.sFinalPolicyProvider.cbStruct = core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    reg.sFinalPolicyProvider.pwszDLLName = core::ptr::addr_of_mut!(cryptdlg) as *mut u16;
    reg.sFinalPolicyProvider.pwszFunctionName =
        core::ptr::addr_of_mut!(certTrustFinalPolicy) as *mut u16;
    reg.sCleanupProvider.cbStruct = core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    reg.sCleanupProvider.pwszDLLName = core::ptr::addr_of_mut!(cryptdlg) as *mut u16;
    reg.sCleanupProvider.pwszFunctionName = core::ptr::addr_of_mut!(certTrustCleanup) as *mut u16;
    if WintrustAddActionID(
        core::ptr::addr_of_mut!(guid),
        WT_ADD_ACTION_ID_RET_RESULT_FLAG,
        core::ptr::addr_of_mut!(reg),
    ) == 0
    {
        hr = GetLastError() as HRESULT;
    }
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_ENCODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.1.1\0" as *const u8 as LPCSTR,
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"EncodeAttrSequence\0" as *const u8 as LPCSTR,
    );
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_ENCODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.4\0" as *const u8 as LPCSTR, // szOID_MICROSOFT_Encryption_Key_Preference
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"EncodeRecipientID\0" as *const u8 as LPCSTR,
    );
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_DECODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.1.1\0" as *const u8 as LPCSTR,
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"DecodeAttrSequence\0" as *const u8 as LPCSTR,
    );
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_DECODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.4\0" as *const u8 as LPCSTR, // szOID_MICROSOFT_Encryption_Key_Preference
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"DecodeRecipientID\0" as *const u8 as LPCSTR,
    );
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_FORMAT_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.5.5.7.3.4\0" as *const u8 as LPCSTR, // szOID_PKIX_KP_EMAIL_PROTECTION
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"FormatPKIXEmailProtection\0" as *const u8 as LPCSTR,
    );
    CryptRegisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_FORMAT_OBJECT_FUNC.as_ptr(),
        b"2.5.29.32\0" as *const u8 as LPCSTR, // szOID_CERT_POLICIES
        RUSTCONV_WSTR_60D66E63DB29.as_ptr(),
        b"FormatVerisignExtension\0" as *const u8 as LPCSTR,
    );
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut guid: GUID = CERT_CERTIFICATE_ACTION_VERIFY;

    WintrustRemoveActionID(core::ptr::addr_of_mut!(guid));
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_ENCODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.1.1\0".as_ptr() as LPCSTR,
    );
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_ENCODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.4\0".as_ptr() as LPCSTR,
    );
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_DECODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.1.1\0".as_ptr() as LPCSTR,
    );
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_DECODE_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.4.1.311.16.4\0".as_ptr() as LPCSTR,
    );
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_FORMAT_OBJECT_FUNC.as_ptr(),
        b"1.3.6.1.5.5.7.3.4\0".as_ptr() as LPCSTR, // szOID_PKIX_KP_EMAIL_PROTECTION
    );
    CryptUnregisterOIDFunction(
        X509_ASN_ENCODING,
        CRYPT_OID_FORMAT_OBJECT_FUNC.as_ptr(),
        b"2.5.29.32\0".as_ptr() as LPCSTR, // szOID_CERT_POLICIES
    );
    return S_OK;
}
