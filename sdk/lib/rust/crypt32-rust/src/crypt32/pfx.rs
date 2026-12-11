use crate::crypt32::cert::CertAddCertificateContextToStore;
use crate::crypt32::cert::CertCreateContext;
use crate::crypt32::cert::CertFreeCertificateContext;
use crate::crypt32::cert::CertSetCertificateContextProperty;
use crate::crypt32::main::CryptMemAlloc;
use crate::crypt32::main::CryptMemFree;
use crate::crypt32::unixlib::__reactos_call_unix_close_cert_store;
use crate::crypt32::unixlib::__reactos_call_unix_import_store_cert;
use crate::crypt32::unixlib::__reactos_call_unix_open_cert_store;
use crate::crypt32::unixlib::__reactos_call_unix_import_store_key;
use crate::crypt32::unixlib::__reactos_call_unix_export_cert_store;
use crate::crypt32::cert::{CRYPT32_AllocateUniqueContainerName, CertGetCertificateContextProperty};
use crate::crypt32::store::CertEnumCertificatesInStore;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static MS_ENHANCED_PROV_W: [::core::ffi::c_ushort; 47] = unsafe {
    ::core::mem::transmute::<
        [u8; 94],
        [::core::ffi::c_ushort; 47],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0E\0n\0h\0a\0n\0c\0e\0d\0 \0C\0r\0y\0p\0t\0o\0g\0r\0a\0p\0h\0i\0c\0 \0P\0r\0o\0v\0i\0d\0e\0r\0 \0v\x001\0.\x000\0\0\0",
    )
};

unsafe extern "C" fn import_key(data: cert_store_data_t, flags: DWORD) -> HCRYPTPROV {
    let mut prov: HCRYPTPROV = 0;
    let mut cryptkey: HCRYPTKEY = 0;
    let mut size: DWORD = 0;
    let acquire_flags: DWORD;
    let key: *mut ::core::ffi::c_void;
    let mut params: import_store_key_params = import_store_key_params {
        data: data,
        buf: core::ptr::null_mut(),
        buf_size: core::ptr::addr_of_mut!(size),
    };
    // wine-11.x: a unique container per import. With a NULL container + CRYPT_NEWKEYSET the
    // CSP falls back to its per-user default container, so a second PFX import overwrote the
    // first import's private key, and a cert still held from the first then used the second's.
    let container: *mut WCHAR = CRYPT32_AllocateUniqueContainerName();

    if container.is_null() {
        return 0;
    }

    'done: {
        if __reactos_call_unix_import_store_key(
            core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void,
        ) != STATUS_BUFFER_TOO_SMALL
        {
            break 'done;
        }

        acquire_flags = (flags & CRYPT_MACHINE_KEYSET) | CRYPT_NEWKEYSET;
        if CryptAcquireContextW(
            core::ptr::addr_of_mut!(prov),
            container as LPCWSTR,
            (MS_ENH_RSA_AES_PROV_W).as_ptr(),
            PROV_RSA_AES,
            acquire_flags,
        ) == 0
        {
            WARN!("CryptAcquireContextW failed %08lx\n", GetLastError());
            break 'done;
        }

        key = CryptMemAlloc(size) as *mut ::core::ffi::c_void;
        params.buf = key;
        if __reactos_call_unix_import_store_key(
            core::ptr::addr_of_mut!(params) as *mut ::core::ffi::c_void,
        ) != 0
            || CryptImportKey(
                prov,
                key as *const BYTE,
                size,
                0,
                flags & CRYPT_EXPORTABLE,
                core::ptr::addr_of_mut!(cryptkey),
            ) == 0
        {
            WARN!("CryptImportKey failed %08lx\n", GetLastError());
            CryptReleaseContext(prov, 0);
            prov = 0;
            CryptMemFree(key);
            break 'done;
        }
        CryptDestroyKey(cryptkey);
        CryptMemFree(key);
    }

    CryptMemFree(container as LPVOID);
    return prov;
}

unsafe extern "C" fn set_key_context(ctx: *const core::ffi::c_void, prov: HCRYPTPROV) -> BOOL {
    let mut key_ctx: CERT_KEY_CONTEXT = CERT_KEY_CONTEXT {
        cbSize: 0,
        __bindgen_anon_1: _CERT_KEY_CONTEXT__bindgen_ty_1 { hCryptProv: 0 },
        dwKeySpec: 0,
    };
    key_ctx.cbSize = core::mem::size_of::<CERT_KEY_CONTEXT>() as DWORD;
    key_ctx.__bindgen_anon_1.hCryptProv = prov;
    key_ctx.dwKeySpec = AT_KEYEXCHANGE as DWORD;
    return CertSetCertificateContextProperty(
        ctx as PCCERT_CONTEXT,
        CERT_KEY_CONTEXT_PROP_ID as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(key_ctx) as *const core::ffi::c_void,
    );
}

unsafe extern "C" fn get_provider_property(prov: HCRYPTPROV, prop_id: DWORD, len: *mut DWORD) -> *mut WCHAR {
    let mut size: DWORD = 0 as DWORD;
    let mut ret: *mut WCHAR;
    let mut str: *mut ::core::ffi::c_char;

    CryptGetProvParam(
        prov,
        prop_id,
        core::ptr::null_mut::<BYTE>(),
        &raw mut size,
        0 as DWORD,
    );
    if size == 0 {
        return core::ptr::null_mut::<WCHAR>();
    }
    str = CryptMemAlloc(size as ULONG) as *mut ::core::ffi::c_char;
    if str.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }
    CryptGetProvParam(
        prov,
        prop_id,
        str as *mut BYTE,
        &raw mut size,
        0 as DWORD,
    );

    *len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        str as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    ret = CryptMemAlloc(
        (*len as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as ULONG,
    ) as *mut WCHAR;
    if !ret.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ret as LPWSTR,
            *len as ::core::ffi::c_int,
        );
    }
    CryptMemFree(str as LPVOID);
    return ret;
}

unsafe extern "C" fn set_key_prov_info(ctx: *const core::ffi::c_void, prov: HCRYPTPROV) -> BOOL {
    let mut prov_info: *mut CRYPT_KEY_PROV_INFO = core::ptr::null_mut::<CRYPT_KEY_PROV_INFO>();
    let mut size: DWORD = 0;
    let mut len_container: DWORD = 0;
    let mut len_name: DWORD = 0;
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut container: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = 0;

    container = get_provider_property(prov, PP_CONTAINER, core::ptr::addr_of_mut!(len_container));
    if container.is_null() {
        return (FALSE) as BOOL;
    }
    name = get_provider_property(prov, PP_NAME, core::ptr::addr_of_mut!(len_name));
    if name.is_null() {
        CryptMemFree(container as LPVOID);
        return (FALSE) as BOOL;
    }
    prov_info = CryptMemAlloc(
        (core::mem::size_of::<CRYPT_KEY_PROV_INFO>() as usize).wrapping_add(
            (len_container.wrapping_add(len_name) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        ) as ULONG,
    ) as *mut CRYPT_KEY_PROV_INFO;
    if prov_info.is_null() {
        CryptMemFree(container as LPVOID);
        CryptMemFree(name as LPVOID);
        return (FALSE) as BOOL;
    }

    ptr = prov_info.offset(1 as isize) as *mut WCHAR;
    (*prov_info).pwszContainerName = ptr as LPWSTR;
    lstrcpyW((*prov_info).pwszContainerName, container as LPCWSTR);

    ptr = ptr.offset(len_container as isize);
    (*prov_info).pwszProvName = ptr as LPWSTR;
    lstrcpyW((*prov_info).pwszProvName, name as LPCWSTR);

    size = core::mem::size_of::<DWORD>() as DWORD;
    CryptGetProvParam(
        prov,
        PP_PROVTYPE,
        core::ptr::addr_of_mut!((*prov_info).dwProvType) as *mut BYTE,
        core::ptr::addr_of_mut!(size),
        0,
    );

    (*prov_info).dwFlags = 0;
    (*prov_info).cProvParam = 0;
    (*prov_info).rgProvParam = core::ptr::null_mut::<_CRYPT_KEY_PROV_PARAM>();
    size = core::mem::size_of::<DWORD>() as DWORD;
    CryptGetProvParam(
        prov,
        PP_KEYSPEC,
        core::ptr::addr_of_mut!((*prov_info).dwKeySpec) as *mut BYTE,
        core::ptr::addr_of_mut!(size),
        0,
    );

    ret = CertSetCertificateContextProperty(
        ctx as PCCERT_CONTEXT,
        CERT_KEY_PROV_INFO_PROP_ID,
        0,
        prov_info as *const core::ffi::c_void,
    );

    CryptMemFree(prov_info as LPVOID);
    CryptMemFree(name as LPVOID);
    CryptMemFree(container as LPVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn PFXImportCertStore(
    pfx: *mut CRYPT_DATA_BLOB,
    password: *const WCHAR,
    flags: DWORD,
) -> HCERTSTORE {
    let mut i: DWORD = 0;
    let mut size: DWORD = 0;
    let mut store: HCERTSTORE = core::ptr::null_mut();
    let mut prov: HCRYPTPROV = 0;
    let mut data: cert_store_data_t = 0;
    let mut key_count: ::core::ffi::c_uint = 0;
    let mut open_params: open_cert_store_params = open_cert_store_params {
        pfx: pfx,
        password: password,
        data_ret: core::ptr::addr_of_mut!(data),
        key_count_ret: core::ptr::addr_of_mut!(key_count),
    };
    let mut close_params: close_cert_store_params = core::mem::zeroed();

    if pfx.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }
    if (flags
        & !(CRYPT_EXPORTABLE
            | CRYPT_USER_KEYSET
            | CRYPT_MACHINE_KEYSET
            | PKCS12_NO_PERSIST_KEY
            | PKCS12_ALWAYS_CNG_KSP))
        != 0
    {
        return core::ptr::null_mut();
    }
    if (flags & PKCS12_ALWAYS_CNG_KSP) != 0 {
        FIXME!("flag PKCS12_ALWAYS_CNG_KSP ignored\n");
    }
    if __reactos_call_unix_open_cert_store(core::ptr::addr_of_mut!(open_params) as *mut core::ffi::c_void) != 0 {
        return core::ptr::null_mut();
    }

    'error: {
        // wine-11.x: a PFX that carries only certificates imports without a key
        if key_count != 0 {
            prov = import_key(data, flags);
            if prov == 0 {
                break 'error;
            }
        }

        store = CertOpenStore(
            CERT_STORE_PROV_MEMORY,
            0,
            0,
            0,
            core::ptr::null_mut(),
        );
        if store.is_null() {
            WARN!("CertOpenStore failed %08lx\n", GetLastError());
            break 'error;
        }

        loop {
            let mut ctx: *const core::ffi::c_void = core::ptr::null();
            let mut cert: *mut core::ffi::c_void = core::ptr::null_mut();
            let mut import_params: import_store_cert_params = import_store_cert_params {
                data: data,
                index: i,
                buf: core::ptr::null_mut(),
                buf_size: core::ptr::addr_of_mut!(size),
            };
            if __reactos_call_unix_import_store_cert(
                core::ptr::addr_of_mut!(import_params) as *mut core::ffi::c_void,
            ) as NTSTATUS
                != STATUS_BUFFER_TOO_SMALL
            {
                break;
            }
            cert = CryptMemAlloc(size);
            import_params.buf = cert;
            if __reactos_call_unix_import_store_cert(
                core::ptr::addr_of_mut!(import_params) as *mut core::ffi::c_void,
            ) == 0
            {
                ctx = CertCreateContext(
                    CERT_STORE_CERTIFICATE_CONTEXT,
                    X509_ASN_ENCODING,
                    cert as *const BYTE,
                    size,
                    0,
                    core::ptr::null_mut(),
                );
            }
            CryptMemFree(cert as LPVOID);
            if ctx.is_null() {
                WARN!("CertCreateContext failed %08lx\n", GetLastError());
                break 'error;
            }
            if prov != 0 {
                if (flags & PKCS12_NO_PERSIST_KEY) != 0 {
                    if set_key_context(ctx, prov) == 0 {
                        WARN!("failed to set context property %08lx\n", GetLastError());
                        CertFreeCertificateContext(ctx as PCCERT_CONTEXT);
                        break 'error;
                    }
                } else if set_key_prov_info(ctx, prov) == 0 {
                    WARN!("failed to set provider info property %08lx\n", GetLastError());
                    CertFreeCertificateContext(ctx as PCCERT_CONTEXT);
                    break 'error;
                }
            }
            if CertAddCertificateContextToStore(
                store,
                ctx as PCCERT_CONTEXT,
                CERT_STORE_ADD_ALWAYS,
                core::ptr::null_mut(),
            ) == 0
            {
                WARN!("CertAddCertificateContextToStore failed %08lx\n", GetLastError());
                CertFreeCertificateContext(ctx as PCCERT_CONTEXT);
                break 'error;
            }
            CertFreeCertificateContext(ctx as PCCERT_CONTEXT);
            i = i.wrapping_add(1);
        }

        close_params.data = data;
        __reactos_call_unix_close_cert_store(
            core::ptr::addr_of_mut!(close_params) as *mut core::ffi::c_void,
        );
        return store;
    }

    // error:
    if prov != 0 {
        CryptReleaseContext(prov, 0);
    }
    CertCloseStore(store, 0);
    close_params.data = data;
    __reactos_call_unix_close_cert_store(
        core::ptr::addr_of_mut!(close_params) as *mut core::ffi::c_void,
    );
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn PFXVerifyPassword(
    pfx: *mut CRYPT_DATA_BLOB,
    password: *const WCHAR,
    flags: DWORD,
) -> BOOL {
    // FIXME( "(%p, %p, %08lx): stub\n", pfx, password, flags );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn PFXExportCertStore(
    store: HCERTSTORE,
    pfx: *mut CRYPT_DATA_BLOB,
    password: *const WCHAR,
    flags: DWORD,
) -> BOOL {
    PFXExportCertStoreEx(store, pfx, password, core::ptr::null_mut(), flags)
}

unsafe extern "C" fn reverse_bytes(src: *const BYTE, dst: *mut BYTE, len: DWORD) {
    for i in 0..len as usize {
        *dst.add(i) = *src.add(len as usize - i - 1);
    }
}

/// A CAPI PRIVATEKEYBLOB re-laid as a BCRYPT_RSAFULLPRIVATE_BLOB (little- to big-endian).
unsafe extern "C" fn export_capi_key(
    prov: HCRYPTPROV,
    key_spec: DWORD,
    out_size: *mut DWORD,
) -> *mut BYTE {
    let mut hkey: HCRYPTKEY = 0;
    let capi_blob: *mut BYTE;
    let bcrypt_blob: *mut BYTE;
    let mut capi_size: DWORD;

    if CryptGetUserKey(prov, key_spec, &mut hkey) == 0 {
        WARN!("CryptGetUserKey failed %08lx\n", GetLastError());
        return core::ptr::null_mut();
    }

    /* Query size. */
    capi_size = 0;
    if CryptExportKey(hkey, 0, PRIVATEKEYBLOB, 0, core::ptr::null_mut(), &mut capi_size) == 0 {
        WARN!("CryptExportKey size query failed %08lx\n", GetLastError());
        CryptDestroyKey(hkey);
        return core::ptr::null_mut();
    }

    capi_blob = CryptMemAlloc(capi_size) as *mut BYTE;
    if capi_blob.is_null() {
        CryptDestroyKey(hkey);
        return core::ptr::null_mut();
    }

    if CryptExportKey(hkey, 0, PRIVATEKEYBLOB, 0, capi_blob, &mut capi_size) == 0 {
        WARN!("CryptExportKey failed %08lx\n", GetLastError());
        CryptMemFree(capi_blob as LPVOID);
        CryptDestroyKey(hkey);
        return core::ptr::null_mut();
    }
    CryptDestroyKey(hkey);

    let hdr = capi_blob as *const BLOBHEADER;
    let rsakey = hdr.add(1) as *const RSAPUBKEY;
    let bitlen: DWORD = (*rsakey).bitlen;
    let mod_len: DWORD = bitlen / 8;
    let prime_len: DWORD = bitlen / 16;
    let mut pos: usize = core::mem::size_of::<BLOBHEADER>() + core::mem::size_of::<RSAPUBKEY>();

    // Divergence from the C, which trusts `bitlen`: the CAPI key material it walks is
    // 2*mod_len + 5*prime_len bytes past the headers, so check the CSP gave that many.
    if (capi_size as usize) < pos + mod_len as usize * 2 + prime_len as usize * 5 {
        WARN!("PRIVATEKEYBLOB of %lu bytes is short for bitlen %lu\n", capi_size, bitlen);
        CryptMemFree(capi_blob as LPVOID);
        return core::ptr::null_mut();
    }

    /* Build BCRYPT_RSAFULLPRIVATE_BLOB. */
    let pubexp_size = core::mem::size_of_val(&(*rsakey).pubexp) as DWORD;
    *out_size = core::mem::size_of::<BCRYPT_RSAKEY_BLOB>() as DWORD
        + pubexp_size
        + mod_len * 2
        + prime_len * 5;
    bcrypt_blob = CryptMemAlloc(*out_size) as *mut BYTE;
    if bcrypt_blob.is_null() {
        CryptMemFree(capi_blob as LPVOID);
        return core::ptr::null_mut();
    }

    let rsa_hdr = bcrypt_blob as *mut BCRYPT_RSAKEY_BLOB;
    (*rsa_hdr).Magic = BCRYPT_RSAFULLPRIVATE_MAGIC as ULONG;
    (*rsa_hdr).BitLength = bitlen;
    (*rsa_hdr).cbPublicExp = pubexp_size;
    (*rsa_hdr).cbModulus = mod_len;
    (*rsa_hdr).cbPrime1 = prime_len;
    (*rsa_hdr).cbPrime2 = prime_len;

    let mut out_pos: usize = core::mem::size_of::<BCRYPT_RSAKEY_BLOB>();
    /* PublicExp (big-endian). */
    reverse_bytes(
        core::ptr::addr_of!((*rsakey).pubexp) as *const BYTE,
        bcrypt_blob.add(out_pos),
        pubexp_size,
    );
    out_pos += pubexp_size as usize;

    // Modulus, Prime1, Prime2, Exponent1, Exponent2, Coefficient, PrivateExponent: the CAPI
    // blob's order, each reversed into the BCRYPT blob.
    for len in [mod_len, prime_len, prime_len, prime_len, prime_len, prime_len, mod_len] {
        reverse_bytes(capi_blob.add(pos), bcrypt_blob.add(out_pos), len);
        pos += len as usize;
        out_pos += len as usize;
    }

    CryptMemFree(capi_blob as LPVOID);
    return bcrypt_blob;
}

#[no_mangle]
pub unsafe extern "system" fn PFXExportCertStoreEx(
    store: HCERTSTORE,
    pfx: *mut CRYPT_DATA_BLOB,
    password: *const WCHAR,
    reserved: *mut core::ffi::c_void,
    flags: DWORD,
) -> BOOL {
    let cert: PCCERT_CONTEXT;
    let mut key_ctx: CERT_KEY_CONTEXT = core::mem::zeroed();
    let mut key_ctx_size: DWORD;
    let mut key_blob_size: DWORD = 0;
    let mut key_blob: *mut BYTE = core::ptr::null_mut();
    let sec_status: SECURITY_STATUS;
    let mut status: NTSTATUS;
    let mut ret: BOOL = FALSE as BOOL;

    TRACE!("(%p, %p, %p, %p, %08lx)\n", store, pfx, password, reserved, flags);

    if store.is_null() || pfx.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE as BOOL;
    }

    /* Find the first certificate in the store (may be NULL for empty stores). */
    cert = CertEnumCertificatesInStore(store, core::ptr::null());

    /* Get the private key if EXPORT_PRIVATE_KEYS is requested. */
    if !cert.is_null() && (flags & EXPORT_PRIVATE_KEYS) != 0 {
        key_ctx_size = core::mem::size_of::<CERT_KEY_CONTEXT>() as DWORD;
        if CertGetCertificateContextProperty(
            cert,
            CERT_KEY_CONTEXT_PROP_ID,
            core::ptr::addr_of_mut!(key_ctx) as *mut core::ffi::c_void,
            &mut key_ctx_size,
        ) == 0
        {
            WARN!("no key context on certificate, error %08lx\n", GetLastError());
            if (flags & REPORT_NOT_ABLE_TO_EXPORT_PRIVATE_KEY) != 0 {
                SetLastError(NTE_NOT_FOUND as DWORD);
                CertFreeCertificateContext(cert);
                return FALSE as BOOL;
            }
        } else if key_ctx.dwKeySpec == CERT_NCRYPT_KEY_SPEC {
            /* Query key blob size first. */
            let s = NCryptExportKey(
                key_ctx.__bindgen_anon_1.hNCryptKey,
                0,
                BCRYPT_RSAFULLPRIVATE_BLOB.as_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
                &mut key_blob_size,
                0,
            );
            if s != 0 {
                WARN!("NCryptExportKey size query failed %08lx\n", s);
                SetLastError(s as DWORD);
                CertFreeCertificateContext(cert);
                return FALSE as BOOL;
            }

            key_blob = CryptMemAlloc(key_blob_size) as *mut BYTE;
            if key_blob.is_null() {
                SetLastError(ERROR_OUTOFMEMORY);
                CertFreeCertificateContext(cert);
                return FALSE as BOOL;
            }

            sec_status = NCryptExportKey(
                key_ctx.__bindgen_anon_1.hNCryptKey,
                0,
                BCRYPT_RSAFULLPRIVATE_BLOB.as_ptr(),
                core::ptr::null_mut(),
                key_blob,
                key_blob_size,
                &mut key_blob_size,
                0,
            );
            if sec_status != 0 {
                WARN!("NCryptExportKey failed %08lx\n", sec_status);
                SetLastError(sec_status as DWORD);
                CryptMemFree(key_blob as LPVOID);
                CertFreeCertificateContext(cert);
                return FALSE as BOOL;
            }
        } else if key_ctx.dwKeySpec == AT_KEYEXCHANGE || key_ctx.dwKeySpec == AT_SIGNATURE {
            key_blob = export_capi_key(
                key_ctx.__bindgen_anon_1.hCryptProv,
                key_ctx.dwKeySpec,
                &mut key_blob_size,
            );
            if key_blob.is_null() {
                WARN!("failed to export CAPI key\n");
                if (flags & REPORT_NOT_ABLE_TO_EXPORT_PRIVATE_KEY) != 0 {
                    SetLastError(NTE_NOT_FOUND as DWORD);
                    CertFreeCertificateContext(cert);
                    return FALSE as BOOL;
                }
            }
        } else {
            FIXME!("dwKeySpec %lu not supported\n", key_ctx.dwKeySpec);
            if (flags & REPORT_NOT_ABLE_TO_EXPORT_PRIVATE_KEY) != 0 {
                SetLastError(NTE_NOT_FOUND as DWORD);
                CertFreeCertificateContext(cert);
                return FALSE as BOOL;
            }
        }
    }

    let mut params = export_cert_store_params {
        cert_data: if cert.is_null() { core::ptr::null() } else { (*cert).pbCertEncoded },
        cert_size: if cert.is_null() { 0 } else { (*cert).cbCertEncoded },
        key_blob: key_blob,
        key_blob_size: if key_blob.is_null() { 0 } else { key_blob_size },
        password: password,
        pfx_data: (*pfx).pbData,
        pfx_size: core::ptr::addr_of_mut!((*pfx).cbData),
    };
    status = __reactos_call_unix_export_cert_store(
        core::ptr::addr_of_mut!(params) as *mut core::ffi::c_void,
    ) as NTSTATUS;
    if status == STATUS_BUFFER_TOO_SMALL {
        status = STATUS_SUCCESS;
    } else if status != 0 {
        WARN!("unix export_cert_store failed %08lx\n", status);
    } else {
        ret = TRUE as BOOL;
    }

    CryptMemFree(key_blob as LPVOID);
    CertFreeCertificateContext(cert);
    SetLastError(RtlNtStatusToDosError(status) as DWORD);
    return ret;
}
