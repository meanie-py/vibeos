use crate::schannel::secur32_wine::SECUR32_addPackages;
use crate::schannel::secur32_wine::SECUR32_addProvider;
use crate::schannel::secur32_wine::schan_EnumerateSecurityPackagesA;
use crate::schannel::secur32_wine::schan_EnumerateSecurityPackagesW;
use crate::schannel::secur32_wine::schan_FreeContextBuffer;
use crate::schannel::schannel_mbedtls::schan_imp_allocate_certificate_credentials;
use crate::schannel::schannel_mbedtls::schan_imp_create_session;
use crate::schannel::schannel_mbedtls::schan_imp_deinit;
use crate::schannel::schannel_mbedtls::schan_imp_dispose_session;
use crate::schannel::schannel_mbedtls::schan_imp_free_certificate_credentials;
use crate::schannel::schannel_mbedtls::schan_imp_get_connection_info;
use crate::schannel::schannel_mbedtls::schan_imp_get_max_message_size;
use crate::schannel::schannel_mbedtls::schan_imp_get_session_cipher_block_size;
use crate::schannel::schannel_mbedtls::schan_imp_get_session_peer_certificate;
use crate::schannel::schannel_mbedtls::schan_imp_handshake;
use crate::schannel::schannel_mbedtls::schan_imp_init;
use crate::schannel::schannel_mbedtls::schan_imp_recv;
use crate::schannel::schannel_mbedtls::schan_imp_send;
use crate::schannel::schannel_mbedtls::schan_imp_set_session_target;
use crate::schannel::schannel_mbedtls::schan_imp_set_session_transport;
use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const UNISP_NAME_W: [::core::ffi::c_ushort; 45] = unsafe {
    ::core::mem::transmute::<
        [u8; 90],
        [::core::ffi::c_ushort; 45],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0U\0n\0i\0f\0i\0e\0d\0 \0S\0e\0c\0u\0r\0i\0t\0y\0 \0P\0r\0o\0t\0o\0c\0o\0l\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

pub const SCHANNEL_NAME_W: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"S\0c\0h\0a\0n\0n\0e\0l\0\0\0")
};

static mut schan_handle_table: *mut schan_handle =
    ::core::ptr::null::<schan_handle>() as *mut schan_handle;

static mut schan_free_handles: *mut schan_handle =
    ::core::ptr::null::<schan_handle>() as *mut schan_handle;

static mut schan_handle_table_size: SIZE_T = 0;

static mut schan_handle_count: SIZE_T = 0;

static mut config_enabled_protocols: DWORD = 0;

static mut config_default_disabled_protocols: DWORD = 0;

/// `L"..."` as a NUL-terminated UTF-16 array, at compile time (ASCII only).
const fn wide<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}

struct ProtocolConfigKey {
    key_name: [WCHAR; 20],
    prot_client_flag: DWORD,
    /// If no config is present, enable the protocol.
    enabled: BOOL,
    /// Disable if the caller asks for the default protocol set.
    disabled_by_default: BOOL,
}

const fn key20(s: &[u8; 8]) -> [WCHAR; 20] {
    let w = wide(s);
    let mut out = [0u16; 20];
    let mut i = 0;
    while i < 8 {
        out[i] = w[i];
        i += 1;
    }
    out
}

/// Hand-ported: the bought `read_config` lost a different sealed fact from this table on
/// each of two samples (recall of the famous body), so it was skipped and written here
/// against the C, line for line.
unsafe fn read_config() {
    static mut config_read: BOOL = FALSE;
    static protocol_config_key_name: [WCHAR; 70] =
        wide(b"SYSTEM\\CurrentControlSet\\Control\\SecurityProviders\\SCHANNEL\\Protocols\0");
    static clientW: [WCHAR; 8] = wide(b"\\Client\0");
    static enabledW: [WCHAR; 8] = wide(b"enabled\0");
    static disabledbydefaultW: [WCHAR; 18] = wide(b"DisabledByDefault\0");
    static protocol_config_keys: [ProtocolConfigKey; 5] = [
        // NOTE: TRUE, TRUE on Windows
        ProtocolConfigKey { key_name: key20(b"SSL 2.0\0"), prot_client_flag: SP_PROT_SSL2_CLIENT as DWORD, enabled: FALSE, disabled_by_default: TRUE },
        ProtocolConfigKey { key_name: key20(b"SSL 3.0\0"), prot_client_flag: SP_PROT_SSL3_CLIENT as DWORD, enabled: TRUE, disabled_by_default: FALSE },
        ProtocolConfigKey { key_name: key20(b"TLS 1.0\0"), prot_client_flag: SP_PROT_TLS1_0_CLIENT as DWORD, enabled: TRUE, disabled_by_default: FALSE },
        // NOTE: not enabled by default on Windows
        ProtocolConfigKey { key_name: key20(b"TLS 1.1\0"), prot_client_flag: SP_PROT_TLS1_1_CLIENT as DWORD, enabled: TRUE, disabled_by_default: FALSE },
        // NOTE: not enabled by default on Windows
        ProtocolConfigKey { key_name: key20(b"TLS 1.2\0"), prot_client_flag: SP_PROT_TLS1_2_CLIENT as DWORD, enabled: TRUE, disabled_by_default: FALSE },
    ];

    let mut enabled: DWORD = 0;
    let mut default_disabled: DWORD = 0;
    let mut protocols_key: HKEY = core::ptr::null_mut();
    let mut key: HKEY = core::ptr::null_mut();
    let mut subkey_name: [WCHAR; 64] = [0; 64];

    // No need for thread safety
    if config_read != 0 {
        return;
    }

    let mut res: DWORD = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        protocol_config_key_name.as_ptr(),
        0,
        KEY_READ as REGSAM,
        &mut protocols_key,
    ) as DWORD;
    if res == ERROR_SUCCESS as DWORD {
        let mut type_: DWORD = 0;
        let mut size: DWORD;
        let mut value: DWORD = 0;

        for k in protocol_config_keys.iter() {
            lstrcpyW(subkey_name.as_mut_ptr(), k.key_name.as_ptr());
            lstrcatW(subkey_name.as_mut_ptr(), clientW.as_ptr());
            res = RegOpenKeyExW(protocols_key, subkey_name.as_ptr(), 0, KEY_READ as REGSAM, &mut key)
                as DWORD;
            if res != ERROR_SUCCESS as DWORD {
                if k.enabled != 0 {
                    enabled |= k.prot_client_flag;
                }
                if k.disabled_by_default != 0 {
                    default_disabled |= k.prot_client_flag;
                }
                continue;
            }

            size = core::mem::size_of::<DWORD>() as DWORD;
            res = RegQueryValueExW(
                key,
                enabledW.as_ptr(),
                core::ptr::null_mut(),
                &mut type_,
                &mut value as *mut DWORD as *mut BYTE,
                &mut size,
            ) as DWORD;
            if res == ERROR_SUCCESS as DWORD {
                if type_ == REG_DWORD as DWORD && value != 0 {
                    enabled |= k.prot_client_flag;
                }
            } else if k.enabled != 0 {
                enabled |= k.prot_client_flag;
            }

            size = core::mem::size_of::<DWORD>() as DWORD;
            res = RegQueryValueExW(
                key,
                disabledbydefaultW.as_ptr(),
                core::ptr::null_mut(),
                &mut type_,
                &mut value as *mut DWORD as *mut BYTE,
                &mut size,
            ) as DWORD;
            if res == ERROR_SUCCESS as DWORD {
                if type_ != REG_DWORD as DWORD || value != 0 {
                    default_disabled |= k.prot_client_flag;
                }
            } else if k.disabled_by_default != 0 {
                default_disabled |= k.prot_client_flag;
            }

            RegCloseKey(key);
        }
    } else {
        // No config, enable all known protocols.
        for k in protocol_config_keys.iter() {
            if k.enabled != 0 {
                enabled |= k.prot_client_flag;
            }
            if k.disabled_by_default != 0 {
                default_disabled |= k.prot_client_flag;
            }
        }
    }

    // As in the C: closed even when the open failed. The C passes its uninitialised HKEY
    // there; ours is null, which advapi32 rejects with ERROR_INVALID_HANDLE.
    RegCloseKey(protocols_key);

    config_enabled_protocols = enabled & schan_imp_enabled_protocols();
    config_default_disabled_protocols = default_disabled;
    config_read = TRUE;

    TRACE!(
        "enabled %x, disabled by default %x\n",
        config_enabled_protocols,
        config_default_disabled_protocols
    );
}

#[no_mangle]
pub static mut schanTableA: SecurityFunctionTableA = unsafe {
    _SECURITY_FUNCTION_TABLE_A {
        dwVersion: 1 as ULONG,
        EnumerateSecurityPackagesA: Some(
            schan_EnumerateSecurityPackagesA
                as unsafe extern "C" fn(PULONG, *mut PSecPkgInfoA) -> SECURITY_STATUS,
        ),
        QueryCredentialsAttributesA: Some(
            schan_QueryCredentialsAttributesA
                as unsafe extern "C" fn(PCredHandle, ULONG, PVOID) -> SECURITY_STATUS,
        ),
        AcquireCredentialsHandleA: Some(
            schan_AcquireCredentialsHandleA
                as unsafe extern "C" fn(
                    *mut SEC_CHAR,
                    *mut SEC_CHAR,
                    ULONG,
                    PLUID,
                    PVOID,
                    SEC_GET_KEY_FN,
                    PVOID,
                    PCredHandle,
                    PTimeStamp,
                ) -> SECURITY_STATUS,
        ),
        FreeCredentialsHandle: Some(
            schan_FreeCredentialsHandle as unsafe extern "C" fn(PCredHandle) -> SECURITY_STATUS,
        ),
        Reserved2: NULL,
        InitializeSecurityContextA: Some(
            schan_InitializeSecurityContextA
                as unsafe extern "C" fn(
                    PCredHandle,
                    PCtxtHandle,
                    *mut SEC_CHAR,
                    ULONG,
                    ULONG,
                    ULONG,
                    PSecBufferDesc,
                    ULONG,
                    PCtxtHandle,
                    PSecBufferDesc,
                    *mut ULONG,
                    PTimeStamp,
                ) -> SECURITY_STATUS,
        ),
        AcceptSecurityContext: None,
        CompleteAuthToken: None,
        DeleteSecurityContext: Some(
            schan_DeleteSecurityContext as unsafe extern "C" fn(PCtxtHandle) -> SECURITY_STATUS,
        ),
        ApplyControlToken: None,
        QueryContextAttributesA: Some(
            schan_QueryContextAttributesA
                as unsafe extern "C" fn(PCtxtHandle, ULONG, PVOID) -> SECURITY_STATUS,
        ),
        ImpersonateSecurityContext: None,
        RevertSecurityContext: None,
        MakeSignature: None,
        VerifySignature: None,
        FreeContextBuffer: Some(
            schan_FreeContextBuffer as unsafe extern "C" fn(PVOID) -> SECURITY_STATUS,
        ),
        QuerySecurityPackageInfoA: None,
        Reserved3: NULL,
        Reserved4: NULL,
        ExportSecurityContext: None,
        ImportSecurityContextA: None,
        AddCredentialsA: None,
        Reserved8: NULL,
        QuerySecurityContextToken: None,
        EncryptMessage: Some(
            schan_EncryptMessage
                as unsafe extern "C" fn(
                    PCtxtHandle,
                    ULONG,
                    PSecBufferDesc,
                    ULONG,
                ) -> SECURITY_STATUS,
        ),
        DecryptMessage: Some(
            schan_DecryptMessage
                as unsafe extern "C" fn(
                    PCtxtHandle,
                    PSecBufferDesc,
                    ULONG,
                    PULONG,
                ) -> SECURITY_STATUS,
        ),
        SetContextAttributesA: None,
    }
};

#[no_mangle]
pub static mut schanTableW: SecurityFunctionTableW = unsafe {
    _SECURITY_FUNCTION_TABLE_W {
        dwVersion: 1 as ULONG,
        EnumerateSecurityPackagesW: Some(
            schan_EnumerateSecurityPackagesW
                as unsafe extern "C" fn(PULONG, *mut PSecPkgInfoW) -> SECURITY_STATUS,
        ),
        QueryCredentialsAttributesW: Some(
            schan_QueryCredentialsAttributesW
                as unsafe extern "C" fn(PCredHandle, ULONG, PVOID) -> SECURITY_STATUS,
        ),
        AcquireCredentialsHandleW: Some(
            schan_AcquireCredentialsHandleW
                as unsafe extern "C" fn(
                    *mut SEC_WCHAR,
                    *mut SEC_WCHAR,
                    ULONG,
                    PLUID,
                    PVOID,
                    SEC_GET_KEY_FN,
                    PVOID,
                    PCredHandle,
                    PTimeStamp,
                ) -> SECURITY_STATUS,
        ),
        FreeCredentialsHandle: Some(
            schan_FreeCredentialsHandle as unsafe extern "C" fn(PCredHandle) -> SECURITY_STATUS,
        ),
        Reserved2: NULL,
        InitializeSecurityContextW: Some(
            schan_InitializeSecurityContextW
                as unsafe extern "C" fn(
                    PCredHandle,
                    PCtxtHandle,
                    *mut SEC_WCHAR,
                    ULONG,
                    ULONG,
                    ULONG,
                    PSecBufferDesc,
                    ULONG,
                    PCtxtHandle,
                    PSecBufferDesc,
                    *mut ULONG,
                    PTimeStamp,
                ) -> SECURITY_STATUS,
        ),
        AcceptSecurityContext: None,
        CompleteAuthToken: None,
        DeleteSecurityContext: Some(
            schan_DeleteSecurityContext as unsafe extern "C" fn(PCtxtHandle) -> SECURITY_STATUS,
        ),
        ApplyControlToken: None,
        QueryContextAttributesW: Some(
            schan_QueryContextAttributesW
                as unsafe extern "C" fn(PCtxtHandle, ULONG, PVOID) -> SECURITY_STATUS,
        ),
        ImpersonateSecurityContext: None,
        RevertSecurityContext: None,
        MakeSignature: None,
        VerifySignature: None,
        FreeContextBuffer: Some(
            schan_FreeContextBuffer as unsafe extern "C" fn(PVOID) -> SECURITY_STATUS,
        ),
        QuerySecurityPackageInfoW: None,
        Reserved3: NULL,
        Reserved4: NULL,
        ExportSecurityContext: None,
        ImportSecurityContextW: None,
        AddCredentialsW: None,
        Reserved8: NULL,
        QuerySecurityContextToken: None,
        EncryptMessage: Some(
            schan_EncryptMessage
                as unsafe extern "C" fn(
                    PCtxtHandle,
                    ULONG,
                    PSecBufferDesc,
                    ULONG,
                ) -> SECURITY_STATUS,
        ),
        DecryptMessage: Some(
            schan_DecryptMessage
                as unsafe extern "C" fn(
                    PCtxtHandle,
                    PSecBufferDesc,
                    ULONG,
                    PULONG,
                ) -> SECURITY_STATUS,
        ),
        SetContextAttributesW: None,
    }
};

static mut schannelComment: [WCHAR; 26] = [
    'S' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut schannelDllName: [WCHAR; 13] = [
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// WINE_DEFAULT_DEBUG_CHANNEL(schannel): debug-channel macro expansion, no Rust declaration emitted here.

pub const SCHAN_INVALID_HANDLE: usize = !0u32 as usize;

pub const SCHAN_HANDLE_CRED: u32 = 0;
pub const SCHAN_HANDLE_CTX: u32 = 1;
pub const SCHAN_HANDLE_FREE: u32 = 2;

#[repr(C)]
pub struct schan_handle {
    pub object: *mut core::ffi::c_void,
    pub r#type: u32,
}

#[repr(C)]
pub struct schan_context {
    pub session: schan_imp_session,
    pub req_ctx_attr: ULONG,
    pub cert: *const CERT_CONTEXT,
}
unsafe extern "C" fn schan_alloc_handle(mut object: *mut ::core::ffi::c_void, mut type_0: schan_handle_type) -> ULONG_PTR {
    let mut handle: *mut schan_handle = ::core::ptr::null_mut::<schan_handle>();
    if !schan_free_handles.is_null() {
        let mut index: DWORD = schan_free_handles.offset_from(schan_handle_table) as ::core::ffi::c_longlong as DWORD;
        handle = schan_free_handles;
        if (*handle).type_ as ::core::ffi::c_uint != SCHAN_HANDLE_FREE as ::core::ffi::c_uint {
            ERR!(
                "Handle %d(%p) is in the free list, but has type %#x.\n",
                index,
                handle,
                (*handle).type_ as ::core::ffi::c_uint
            );
            return SCHAN_INVALID_HANDLE as ULONG_PTR;
        }
        schan_free_handles = (*handle).object as *mut schan_handle;
        (*handle).object = object;
        (*handle).type_ = type_0;
        return index as ULONG_PTR;
    }
    if !(schan_handle_count < schan_handle_table_size) {
        let mut new_size: SIZE_T = schan_handle_table_size.wrapping_add(schan_handle_table_size >> 1);
        let mut new_table: *mut schan_handle = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            schan_handle_table as PVOID,
            new_size.wrapping_mul(::core::mem::size_of::<schan_handle>() as SIZE_T),
        ) as *mut schan_handle;
        if new_table.is_null() {
            ERR!("Failed to grow the handle table\n");
            return SCHAN_INVALID_HANDLE as ULONG_PTR;
        }
        schan_handle_table = new_table;
        schan_handle_table_size = new_size;
    }
    let fresh = schan_handle_count;
    schan_handle_count = schan_handle_count.wrapping_add(1);
    handle = schan_handle_table.offset(fresh as isize) as *mut schan_handle;
    (*handle).object = object;
    (*handle).type_ = type_0;
    return handle.offset_from(schan_handle_table) as ::core::ffi::c_longlong as ULONG_PTR;
}

unsafe extern "C" fn schan_free_handle(handle_idx: ULONG_PTR, type_0: schan_handle_type) -> *mut core::ffi::c_void {
    let mut handle: *mut schan_handle = core::ptr::null_mut::<schan_handle>();
    let mut object: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();

    if handle_idx == SCHAN_INVALID_HANDLE as ULONG_PTR {
        return core::ptr::null_mut();
    }
    if handle_idx >= schan_handle_count {
        return core::ptr::null_mut();
    }
    handle = schan_handle_table.offset(handle_idx as isize) as *mut schan_handle;
    if (*handle).type_ as core::ffi::c_uint != type_0 as core::ffi::c_uint {
        ERR!(
            "Handle %ld(%p) is not of type %#x\n",
            handle_idx,
            handle,
            type_0 as core::ffi::c_uint
        );
        return core::ptr::null_mut();
    }

    object = (*handle).object;
    (*handle).object = schan_free_handles as *mut core::ffi::c_void;
    (*handle).type_ = SCHAN_HANDLE_FREE;
    schan_free_handles = handle;

    return object;
}

unsafe extern "C" fn schan_get_object(handle_idx: ULONG_PTR, type_0: schan_handle_type) -> *mut ::core::ffi::c_void {
    let mut handle: *mut schan_handle = core::ptr::null_mut();

    if handle_idx == SCHAN_INVALID_HANDLE as ULONG_PTR {
        return core::ptr::null_mut();
    }
    if handle_idx >= schan_handle_count {
        return core::ptr::null_mut();
    }
    handle = schan_handle_table.offset(handle_idx as isize);
    if (*handle).type_ as ::core::ffi::c_uint != type_0 as ::core::ffi::c_uint {
        ERR!(
            "Handle %ld(%p) is not of type %#x\n",
            handle_idx,
            handle,
            type_0 as ::core::ffi::c_uint
        );
        return core::ptr::null_mut();
    }

    (*handle).object
}

unsafe extern "C" fn schan_QueryCredentialsAttributes(
    phCredential: PCredHandle,
    ulAttribute: ULONG,
    pBuffer: *mut core::ffi::c_void,
) -> SECURITY_STATUS {
    let mut cred: *mut schan_credentials = core::ptr::null_mut();
    let mut ret: SECURITY_STATUS = 0;

    cred = schan_get_object((*phCredential).dwLower, SCHAN_HANDLE_CRED) as *mut schan_credentials;
    if cred.is_null() {
        return SEC_E_INVALID_HANDLE;
    }

    match ulAttribute {
        SECPKG_ATTR_SUPPORTED_ALGS => {
            if !pBuffer.is_null() {
                /* FIXME: get from CryptoAPI */
                FIXME!("SECPKG_ATTR_SUPPORTED_ALGS: stub\n");
                ret = SEC_E_UNSUPPORTED_FUNCTION;
            } else {
                ret = SEC_E_INTERNAL_ERROR;
            }
        }
        SECPKG_ATTR_CIPHER_STRENGTHS => {
            if !pBuffer.is_null() {
                let r: *mut SecPkgCred_CipherStrengths = pBuffer as *mut SecPkgCred_CipherStrengths;

                /* FIXME: get from CryptoAPI */
                FIXME!("SECPKG_ATTR_CIPHER_STRENGTHS: semi-stub\n");
                (*r).dwMinimumCipherStrength = 40 as DWORD;
                (*r).dwMaximumCipherStrength = 168 as DWORD;
                ret = SEC_E_OK;
            } else {
                ret = SEC_E_INTERNAL_ERROR;
            }
        }
        SECPKG_ATTR_SUPPORTED_PROTOCOLS => {
            if !pBuffer.is_null() {
                /* Regardless of MSDN documentation, tests show that this attribute takes into account
                 * what protocols are enabled for given credential. */
                (*(pBuffer as *mut SecPkgCred_SupportedProtocols)).grbitProtocol = (*cred).enabled_protocols;
                ret = SEC_E_OK;
            } else {
                ret = SEC_E_INTERNAL_ERROR;
            }
        }
        _ => {
            ret = SEC_E_UNSUPPORTED_FUNCTION;
        }
    }
    return ret;
}

unsafe extern "system" fn schan_QueryCredentialsAttributesA(
    phCredential: PCredHandle,
    ulAttribute: ULONG,
    pBuffer: PVOID,
) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS;

    TRACE!("(%p, %d, %p)\n", phCredential, ulAttribute, pBuffer);

    match ulAttribute {
        SECPKG_CRED_ATTR_NAMES => {
            FIXME!("SECPKG_CRED_ATTR_NAMES: stub\n");
            ret = SEC_E_UNSUPPORTED_FUNCTION;
        }
        _ => {
            ret = schan_QueryCredentialsAttributes(phCredential, ulAttribute, pBuffer);
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn schan_QueryCredentialsAttributesW(
    phCredential: PCredHandle,
    ulAttribute: ULONG,
    pBuffer: PVOID,
) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS = 0;

    TRACE!("(%p, %d, %p)\n", phCredential, ulAttribute, pBuffer);

    match ulAttribute {
        SECPKG_CRED_ATTR_NAMES => {
            FIXME!("SECPKG_CRED_ATTR_NAMES: stub\n");
            ret = SEC_E_UNSUPPORTED_FUNCTION;
        }
        _ => {
            ret = schan_QueryCredentialsAttributes(phCredential, ulAttribute, pBuffer);
        }
    }
    return ret;
}

unsafe extern "C" fn schan_CheckCreds(schanCred: *const SCHANNEL_CRED) -> SECURITY_STATUS {
    let mut st: SECURITY_STATUS;
    let mut i: DWORD;

    TRACE!("dwVersion = %d\n", (*schanCred).dwVersion);
    TRACE!("cCreds = %d\n", (*schanCred).cCreds);
    TRACE!("hRootStore = %p\n", (*schanCred).hRootStore);
    TRACE!("cMappers = %d\n", (*schanCred).cMappers);
    TRACE!("cSupportedAlgs = %d:\n", (*schanCred).cSupportedAlgs);
    i = 0;
    while i < (*schanCred).cSupportedAlgs {
        TRACE!("%08x\n", *(*schanCred).palgSupportedAlgs.offset(i as isize));
        i = i.wrapping_add(1);
    }
    TRACE!("grbitEnabledProtocols = %08x\n", (*schanCred).grbitEnabledProtocols);
    TRACE!("dwMinimumCipherStrength = %d\n", (*schanCred).dwMinimumCipherStrength);
    TRACE!("dwMaximumCipherStrength = %d\n", (*schanCred).dwMaximumCipherStrength);
    TRACE!("dwSessionLifespan = %d\n", (*schanCred).dwSessionLifespan);
    TRACE!("dwFlags = %08x\n", (*schanCred).dwFlags);
    TRACE!("dwCredFormat = %d\n", (*schanCred).dwCredFormat);

    match (*schanCred).dwVersion {
        SCH_CRED_V3 | SCHANNEL_CRED_VERSION => {}
        _ => return SEC_E_INTERNAL_ERROR,
    }

    if (*schanCred).cCreds == 0 {
        st = SEC_E_NO_CREDENTIALS;
    } else if (*schanCred).cCreds > 1 {
        st = SEC_E_UNKNOWN_CREDENTIALS;
    } else {
        let mut keySpec: DWORD = 0;
        let mut csp: HCRYPTPROV = 0;
        let mut ret: BOOL = 0;
        let mut freeCSP: BOOL = 0;

        ret = CryptAcquireCertificatePrivateKey(
            *(*schanCred).paCred.offset(0 as isize),
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(csp),
            core::ptr::addr_of_mut!(keySpec),
            core::ptr::addr_of_mut!(freeCSP),
        );
        if ret != 0 {
            st = SEC_E_OK;
            if freeCSP != 0 {
                CryptReleaseContext(csp, 0);
            }
        } else {
            st = SEC_E_UNKNOWN_CREDENTIALS;
        }
    }
    return st;
}

unsafe extern "C" fn schan_AcquireClientCredentials(
    schanCred: *const SCHANNEL_CRED,
    phCredential: PCredHandle,
    ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    let mut creds: *mut schan_credentials = core::ptr::null_mut();
    let mut enabled_protocols: u32 = 0;
    let mut handle: ULONG_PTR = 0;
    let mut st: SECURITY_STATUS = SEC_E_OK;

    if !schanCred.is_null() {
        st = schan_CheckCreds(schanCred);
        if st != SEC_E_OK && st != SEC_E_NO_CREDENTIALS {
            return st;
        }

        st = SEC_E_OK;
    }

    read_config();
    if !schanCred.is_null() && (*schanCred).grbitEnabledProtocols != 0 {
        enabled_protocols =
            ((*schanCred).grbitEnabledProtocols & config_enabled_protocols) as u32;
    } else {
        enabled_protocols =
            (config_enabled_protocols & !config_default_disabled_protocols) as u32;
    }
    if enabled_protocols == 0 {
        ERR!("Could not find matching protocol\n");
        return SEC_E_NO_AUTHENTICATING_AUTHORITY;
    }

    /* For now, the only thing I'm interested in is the direction of the
     * connection, so just store it.
     */
    creds = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<schan_credentials>() as SIZE_T,
    ) as *mut schan_credentials;
    if creds.is_null() {
        return SEC_E_INSUFFICIENT_MEMORY;
    }

    handle = schan_alloc_handle(creds as *mut core::ffi::c_void, SCHAN_HANDLE_CRED);
    'fail: {
        if handle == SCHAN_INVALID_HANDLE {
            break 'fail;
        }

        (*creds).credential_use = SECPKG_CRED_OUTBOUND;
        if schan_imp_allocate_certificate_credentials(creds as *mut schan_credentials) == 0 {
            schan_free_handle(handle, SCHAN_HANDLE_CRED);
            break 'fail;
        }

        (*creds).enabled_protocols = enabled_protocols as DWORD;
        (*phCredential).dwLower = handle;
        (*phCredential).dwUpper = 0;

        /* Outbound credentials have no expiry */
        if !ptsExpiry.is_null() {
            (*ptsExpiry).__bindgen_anon_1.LowPart = 0;
            (*ptsExpiry).__bindgen_anon_1.HighPart = 0;
        }

        return st;
    }

    HeapFree(GetProcessHeap(), 0, creds as PVOID);
    return SEC_E_INTERNAL_ERROR;
}

unsafe extern "C" fn schan_AcquireServerCredentials(schanCred: *const SCHANNEL_CRED, phCredential: PCredHandle, ptsExpiry: PTimeStamp) -> SECURITY_STATUS {
    let mut st: SECURITY_STATUS;

    if schanCred.is_null() { return SEC_E_NO_CREDENTIALS; }

    st = schan_CheckCreds(schanCred);
    if st == SEC_E_OK
    {
        let mut handle: ULONG_PTR;
        let mut creds: *mut schan_credentials;

        creds = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, core::mem::size_of::<schan_credentials>() as SIZE_T) as *mut schan_credentials;
        if creds.is_null() { return SEC_E_INSUFFICIENT_MEMORY; }
        (*creds).credential_use = SECPKG_CRED_INBOUND as ULONG;

        handle = schan_alloc_handle(creds as *mut core::ffi::c_void, SCHAN_HANDLE_CRED);
        if handle == SCHAN_INVALID_HANDLE as ULONG_PTR
        {
            HeapFree(GetProcessHeap(), 0 as DWORD, creds as PVOID);
            return SEC_E_INTERNAL_ERROR;
        }

        (*phCredential).dwLower = handle;
        (*phCredential).dwUpper = 0 as ULONG_PTR;

        /* FIXME: get expiry from cert */
    }
    return st;
}

unsafe extern "C" fn schan_AcquireCredentialsHandle(fCredentialUse: ULONG, schanCred: *const SCHANNEL_CRED, phCredential: PCredHandle, ptsExpiry: PTimeStamp) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS;

    if fCredentialUse == SECPKG_CRED_OUTBOUND {
        ret = schan_AcquireClientCredentials(schanCred, phCredential, ptsExpiry);
    } else {
        ret = schan_AcquireServerCredentials(schanCred, phCredential, ptsExpiry);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn schan_AcquireCredentialsHandleA(
    pszPrincipal: *mut SEC_CHAR,
    pszPackage: *mut SEC_CHAR,
    fCredentialUse: ULONG,
    pLogonID: PLUID,
    pAuthData: PVOID,
    pGetKeyFn: SEC_GET_KEY_FN,
    pGetKeyArgument: PVOID,
    phCredential: PCredHandle,
    ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    TRACE!(
        "(%s, %s, 0x%08x, %p, %p, %p, %p, %p, %p)\n",
        debugstr_a(pszPrincipal),
        debugstr_a(pszPackage),
        fCredentialUse,
        pLogonID,
        pAuthData,
        pGetKeyFn,
        pGetKeyArgument,
        phCredential,
        ptsExpiry
    );
    return schan_AcquireCredentialsHandle(
        fCredentialUse,
        pAuthData as *const SCHANNEL_CRED,
        phCredential,
        ptsExpiry,
    );
}

#[no_mangle]
pub unsafe extern "system" fn schan_AcquireCredentialsHandleW(
    pszPrincipal: *mut SEC_WCHAR,
    pszPackage: *mut SEC_WCHAR,
    fCredentialUse: ULONG,
    pLogonID: PLUID,
    pAuthData: PVOID,
    pGetKeyFn: SEC_GET_KEY_FN,
    pGetKeyArgument: PVOID,
    phCredential: PCredHandle,
    ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    TRACE!(
        "(%s, %s, 0x%08x, %p, %p, %p, %p, %p, %p)\n",
        debugstr_w(pszPrincipal),
        debugstr_w(pszPackage),
        fCredentialUse,
        pLogonID,
        pAuthData,
        pGetKeyFn,
        pGetKeyArgument,
        phCredential,
        ptsExpiry
    );
    return schan_AcquireCredentialsHandle(
        fCredentialUse,
        pAuthData as *const SCHANNEL_CRED,
        phCredential,
        ptsExpiry,
    );
}

#[no_mangle]
pub unsafe extern "system" fn schan_FreeCredentialsHandle(
    phCredential: PCredHandle,
) -> SECURITY_STATUS {
    let mut creds: *mut schan_credentials = core::ptr::null_mut();

    if phCredential.is_null() {
        return SEC_E_INVALID_HANDLE;
    }

    creds = schan_free_handle((*phCredential).dwLower, SCHAN_HANDLE_CRED) as *mut schan_credentials;
    if creds.is_null() {
        return SEC_E_INVALID_HANDLE;
    }

    if (*creds).credential_use == SECPKG_CRED_OUTBOUND {
        schan_imp_free_certificate_credentials(creds);
    }
    HeapFree(GetProcessHeap(), 0, creds as PVOID);

    return SEC_E_OK;
}

unsafe extern "C" fn init_schan_buffers(
    s: *mut schan_buffers,
    desc: PSecBufferDesc,
    get_next_buffer: Option<
        unsafe extern "C" fn(*const schan_transport, *mut schan_buffers) -> ::core::ffi::c_int,
    >,
) {
    (*s).offset = 0 as SIZE_T;
    (*s).limit = !(0 as ::core::ffi::c_ulong) as SIZE_T;
    (*s).desc = desc as *const SecBufferDesc;
    (*s).current_buffer_idx = -(1 as ::core::ffi::c_int);
    (*s).allow_buffer_resize = FALSE as BOOL;
    (*s).get_next_buffer = get_next_buffer;
}

unsafe extern "C" fn schan_find_sec_buffer_idx(desc: *const SecBufferDesc, start_idx: ::core::ffi::c_uint, buffer_type: ULONG) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_uint = 0;
    let mut buffer: PSecBuffer = core::ptr::null_mut();
    i = start_idx;
    while (i as ULONG) < (*desc).cBuffers {
        buffer = (*desc).pBuffers.offset(i as isize) as *mut _SecBuffer as PSecBuffer;
        if (*buffer).BufferType == buffer_type {
            return i as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return -1;
}

unsafe extern "C" fn schan_resize_current_buffer(s: *const schan_buffers, min_size: SIZE_T) {
    let b: *mut SecBuffer = (*(*s).desc).pBuffers.offset((*s).current_buffer_idx as isize) as *mut SecBuffer;
    let mut new_size: SIZE_T = if (*b).cbBuffer != 0 {
        (*b).cbBuffer.wrapping_mul(2) as SIZE_T
    } else {
        128 as SIZE_T
    };
    let mut new_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    if (*b).cbBuffer as SIZE_T >= min_size
        || (*s).allow_buffer_resize == 0
        || min_size > (UINT_MAX / 2) as SIZE_T
    {
        return;
    }

    while new_size < min_size {
        new_size = new_size.wrapping_mul(2 as SIZE_T);
    }

    if !(*b).pvBuffer.is_null() {
        new_data = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (*b).pvBuffer,
            new_size,
        ) as *mut ::core::ffi::c_void;
    } else {
        new_data = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            new_size,
        ) as *mut ::core::ffi::c_void;
    }

    if new_data.is_null() {
        return;
    }

    (*b).cbBuffer = new_size as ULONG;
    (*b).pvBuffer = new_data;
}
#[no_mangle]
pub unsafe extern "C" fn schan_get_buffer(t: *const schan_transport, s: *mut schan_buffers, count: *mut SIZE_T) -> *mut core::ffi::c_char {
    let mut max_count: SIZE_T = 0;
    let mut buffer: PSecBuffer = core::ptr::null_mut();

    if (*s).desc.is_null() {
        TRACE!("No desc\n");
        return core::ptr::null_mut();
    }

    if (*s).current_buffer_idx == -1 {
        /* Initial buffer */
        let mut buffer_idx: core::ffi::c_int = (*s).get_next_buffer.expect("non-null function pointer")(t, s);
        if buffer_idx == -1 {
            TRACE!("No next buffer\n");
            return core::ptr::null_mut();
        }
        (*s).current_buffer_idx = buffer_idx;
    }

    buffer = (*(*s).desc).pBuffers.offset((*s).current_buffer_idx as isize);
    TRACE!("Using buffer %d: cbBuffer %d, BufferType %#x, pvBuffer %p\n", (*s).current_buffer_idx, (*buffer).cbBuffer, (*buffer).BufferType, (*buffer).pvBuffer);

    schan_resize_current_buffer(s, (*s).offset.wrapping_add(*count));
    max_count = ((*buffer).cbBuffer as SIZE_T).wrapping_sub((*s).offset);
    if (*s).limit != !0 && (*s).limit < max_count {
        max_count = (*s).limit;
    }
    if max_count == 0 {
        let mut buffer_idx_0: core::ffi::c_int = 0;
        (*s).allow_buffer_resize = FALSE;
        buffer_idx_0 = (*s).get_next_buffer.expect("non-null function pointer")(t, s);
        if buffer_idx_0 == -1 {
            TRACE!("No next buffer\n");
            return core::ptr::null_mut();
        }
        (*s).current_buffer_idx = buffer_idx_0;
        (*s).offset = 0;
        return schan_get_buffer(t, s, count);
    }

    if *count > max_count {
        *count = max_count;
    }
    if (*s).limit != !0 {
        (*s).limit = (*s).limit.wrapping_sub(*count);
    }

    return ((*buffer).pvBuffer as *mut core::ffi::c_char).offset((*s).offset as isize);
}
#[no_mangle]
pub unsafe extern "C" fn schan_pull(
    t: *mut schan_transport,
    buff: *mut core::ffi::c_void,
    buff_len: *mut SIZE_T,
) -> i32 {
    let mut b: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut local_len: SIZE_T = *buff_len;

    *buff_len = 0;

    b = schan_get_buffer(
        t,
        core::ptr::addr_of_mut!((*t).in_),
        core::ptr::addr_of_mut!(local_len),
    );
    if b.is_null() {
        return EAGAIN;
    }
    memcpy(buff, b as *const core::ffi::c_void, local_len as usize);
    (*t).in_.offset = (*t).in_.offset.wrapping_add(local_len);

    *buff_len = local_len;
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn schan_push(
    t: *mut schan_transport,
    buff: *const ::core::ffi::c_void,
    buff_len: *mut usize,
) -> i32 {
    let mut b: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut local_len: usize = *buff_len;

    *buff_len = 0;

    b = schan_get_buffer(t, ::core::ptr::addr_of_mut!((*t).out), ::core::ptr::addr_of_mut!(local_len));
    if b.is_null() {
        return EAGAIN;
    }

    memcpy(b as *mut ::core::ffi::c_void, buff, local_len as usize);
    (*t).out.offset = (*t).out.offset.wrapping_add(local_len);

    *buff_len = local_len;
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn schan_session_for_transport(t: *mut schan_transport) -> schan_imp_session {
    return (*(*t).ctx).session;
}

unsafe extern "C" fn schan_init_sec_ctx_get_next_input_buffer(
    t: *const schan_transport,
    s: *mut schan_buffers,
) -> ::core::ffi::c_int {
    if (*s).current_buffer_idx != -1 {
        return -1;
    }
    return schan_find_sec_buffer_idx(
        (*s).desc,
        0,
        SECBUFFER_TOKEN,
    );
}

unsafe extern "C" fn schan_init_sec_ctx_get_next_output_buffer(
    t: *const schan_transport,
    s: *mut schan_buffers,
) -> ::core::ffi::c_int {
    if (*s).current_buffer_idx == -(1 as ::core::ffi::c_int) {
        let mut idx: ::core::ffi::c_int = schan_find_sec_buffer_idx(
            (*s).desc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_TOKEN as ULONG,
        );
        if ((*(*t).ctx).req_ctx_attr & (ISC_REQ_ALLOCATE_MEMORY as ULONG)) != 0 {
            if idx == -(1 as ::core::ffi::c_int) {
                idx = schan_find_sec_buffer_idx(
                    (*s).desc,
                    0 as ::core::ffi::c_uint,
                    SECBUFFER_EMPTY as ULONG,
                );
                if idx != -(1 as ::core::ffi::c_int) {
                    (*(*(*s).desc).pBuffers.offset(idx as isize)).BufferType =
                        SECBUFFER_TOKEN as ULONG;
                }
            }
            if idx != -(1 as ::core::ffi::c_int)
                && (*(*(*s).desc).pBuffers.offset(idx as isize))
                    .pvBuffer
                    .is_null()
            {
                (*(*(*s).desc).pBuffers.offset(idx as isize)).cbBuffer =
                    0 as ULONG;
                (*s).allow_buffer_resize = TRUE as BOOL;
            }
        }
        return idx;
    }
    return -(1 as ::core::ffi::c_int);
}

unsafe extern "C" fn dump_buffer_desc(desc: *mut SecBufferDesc) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    if desc.is_null() {
        return;
    }
    TRACE!("Buffer desc %p:\n", desc);
    while (i as ULONG) < (*desc).cBuffers {
        let mut b: *mut SecBuffer = (*desc).pBuffers.offset(i as isize) as *mut SecBuffer;
        TRACE!(
            "\tbuffer %u: cbBuffer %d, BufferType %#x pvBuffer %p\n",
            i,
            (*b).cbBuffer,
            (*b).BufferType,
            (*b).pvBuffer
        );
        i = i.wrapping_add(1);
    }
}

#[no_mangle]
pub unsafe extern "system" fn schan_InitializeSecurityContextW(
    mut phCredential: PCredHandle,
    mut phContext: PCtxtHandle,
    mut pszTargetName: *mut SEC_WCHAR,
    mut fContextReq: ULONG,
    mut Reserved1: ULONG,
    mut TargetDataRep: ULONG,
    mut pInput: PSecBufferDesc,
    mut Reserved2: ULONG,
    mut phNewContext: PCtxtHandle,
    mut pOutput: PSecBufferDesc,
    mut pfContextAttr: *mut ULONG,
    mut ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    let mut ctx: *mut schan_context = ::core::ptr::null_mut::<schan_context>();
    let mut out_buffers: *mut schan_buffers = ::core::ptr::null_mut::<schan_buffers>();
    let mut cred: *mut schan_credentials = ::core::ptr::null_mut::<schan_credentials>();
    let mut transport: schan_transport = schan_transport {
        ctx: ::core::ptr::null_mut::<schan_context>(),
        in_0: schan_buffers {
            offset: 0,
            limit: 0,
            desc: ::core::ptr::null::<SecBufferDesc>(),
            current_buffer_idx: 0,
            allow_buffer_resize: 0,
            get_next_buffer: None,
        },
        out: schan_buffers {
            offset: 0,
            limit: 0,
            desc: ::core::ptr::null::<SecBufferDesc>(),
            current_buffer_idx: 0,
            allow_buffer_resize: 0,
            get_next_buffer: None,
        },
    };
    let mut expected_size: SIZE_T = !(0 as ::core::ffi::c_ulong) as SIZE_T;
    let mut ret: SECURITY_STATUS = 0;

    TRACE!(
        "%p %p %s 0x%08x %d %d %p %d %p %p %p %p\n",
        phCredential,
        phContext,
        debugstr_w(pszTargetName),
        fContextReq,
        Reserved1,
        TargetDataRep,
        pInput,
        Reserved1,
        phNewContext,
        pOutput,
        pfContextAttr,
        ptsExpiry
    );

    dump_buffer_desc(pInput);
    dump_buffer_desc(pOutput);

    if phContext.is_null() {
        let mut handle: ULONG_PTR = 0;

        if phCredential.is_null() {
            return SEC_E_INVALID_HANDLE;
        }

        cred = schan_get_object((*phCredential).dwLower, SCHAN_HANDLE_CRED)
            as *mut schan_credentials;
        if cred.is_null() {
            return SEC_E_INVALID_HANDLE;
        }

        if ((*cred).credential_use & (SECPKG_CRED_OUTBOUND as ULONG)) == 0 {
            WARN!("Invalid credential use %#x\n", (*cred).credential_use);
            return SEC_E_INVALID_HANDLE;
        }

        ctx = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ::core::mem::size_of::<schan_context>() as SIZE_T,
        ) as *mut schan_context;
        if ctx.is_null() {
            return SEC_E_INSUFFICIENT_MEMORY;
        }

        (*ctx).cert = ::core::ptr::null::<CERT_CONTEXT>();
        handle = schan_alloc_handle(ctx as *mut ::core::ffi::c_void, SCHAN_HANDLE_CTX);
        if handle == (SCHAN_INVALID_HANDLE as ULONG_PTR) {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                ctx as PVOID,
            );
            return SEC_E_INTERNAL_ERROR;
        }

        if schan_imp_create_session(&raw mut (*ctx).session, cred as *mut schan_credentials) == 0 {
            schan_free_handle(handle, SCHAN_HANDLE_CTX);
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                ctx as PVOID,
            );
            return SEC_E_INTERNAL_ERROR;
        }

        if !pszTargetName.is_null() {
            let mut len: UINT = WideCharToMultiByte(
                CP_UNIXCP as UINT,
                0 as DWORD,
                pszTargetName as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as UINT;
            let mut target: *mut ::core::ffi::c_char = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                len as SIZE_T,
            ) as *mut ::core::ffi::c_char;

            if !target.is_null() {
                WideCharToMultiByte(
                    CP_UNIXCP as UINT,
                    0 as DWORD,
                    pszTargetName as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    target as LPSTR,
                    len as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                schan_imp_set_session_target((*ctx).session, target);
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    target as PVOID,
                );
            }
        }
        (*phNewContext).dwLower = handle;
        (*phNewContext).dwUpper = 0 as ULONG_PTR;
    } else {
        let mut record_size: SIZE_T = 0 as SIZE_T;
        let mut ptr: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        let mut buffer: *mut SecBuffer = ::core::ptr::null_mut::<SecBuffer>();
        let mut idx: ::core::ffi::c_int = 0;

        if pInput.is_null() {
            return SEC_E_INCOMPLETE_MESSAGE;
        }

        idx = schan_find_sec_buffer_idx(
            pInput as *const SecBufferDesc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_TOKEN as ULONG,
        );
        if idx == -(1 as ::core::ffi::c_int) {
            return SEC_E_INCOMPLETE_MESSAGE;
        }

        buffer = (*pInput).pBuffers.offset(idx as isize) as *mut _SecBuffer as *mut SecBuffer;
        ptr = (*buffer).pvBuffer as *mut ::core::ffi::c_uchar;
        expected_size = 0 as SIZE_T;

        while ((*buffer).cbBuffer as SIZE_T)
            > expected_size.wrapping_add(5 as SIZE_T)
        {
            record_size = (5 as ::core::ffi::c_int
                + ((((*ptr.offset(3 as isize)) as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_int))
                    | ((*ptr.offset(4 as isize)) as ::core::ffi::c_int)))
                as SIZE_T;

            if ((*buffer).cbBuffer as SIZE_T) < expected_size.wrapping_add(record_size) {
                break;
            }

            expected_size = expected_size.wrapping_add(record_size);
            ptr = ptr.offset(record_size as isize);
        }

        if expected_size == 0 {
            TRACE!(
                "Expected at least %lu bytes, but buffer only contains %u bytes.\n",
                if (6 as SIZE_T) > record_size { 6 as SIZE_T } else { record_size },
                (*buffer).cbBuffer
            );
            return SEC_E_INCOMPLETE_MESSAGE;
        }

        TRACE!("Using expected_size %lu.\n", expected_size);

        ctx = schan_get_object((*phContext).dwLower, SCHAN_HANDLE_CTX)
            as *mut schan_context;
    }

    (*ctx).req_ctx_attr = fContextReq;

    transport.ctx = ctx as *mut schan_context;
    init_schan_buffers(
        &raw mut transport.in_,
        pInput,
        Some(
            schan_init_sec_ctx_get_next_input_buffer
                as unsafe extern "C" fn(
                    *const schan_transport,
                    *mut schan_buffers,
                ) -> ::core::ffi::c_int,
        ),
    );
    transport.in_.limit = expected_size;
    init_schan_buffers(
        &raw mut transport.out,
        pOutput,
        Some(
            schan_init_sec_ctx_get_next_output_buffer
                as unsafe extern "C" fn(
                    *const schan_transport,
                    *mut schan_buffers,
                ) -> ::core::ffi::c_int,
        ),
    );
    schan_imp_set_session_transport((*ctx).session, &raw mut transport);

    /* Perform the TLS handshake */
    ret = schan_imp_handshake((*ctx).session);

    if transport.in_.offset != 0
        && transport.in_.offset
            != (*(*pInput).pBuffers.offset(0 as isize)).cbBuffer as SIZE_T
    {
        if (*pInput).cBuffers < (2 as ULONG)
            || (*(*pInput).pBuffers.offset(1 as isize)).BufferType
                != (SECBUFFER_EMPTY as ULONG)
        {
            return SEC_E_INVALID_TOKEN;
        }

        (*(*pInput).pBuffers.offset(1 as isize)).BufferType =
            SECBUFFER_EXTRA as ULONG;
        (*(*pInput).pBuffers.offset(1 as isize)).cbBuffer =
            ((*(*pInput).pBuffers.offset(0 as isize)).cbBuffer as SIZE_T)
                .wrapping_sub(transport.in_.offset) as ULONG;
    }

    out_buffers = &raw mut transport.out;
    if (*out_buffers).current_buffer_idx != -(1 as ::core::ffi::c_int) {
        let mut buffer: *mut SecBuffer = (*(*out_buffers).desc)
            .pBuffers
            .offset((*out_buffers).current_buffer_idx as isize)
            as *mut SecBuffer;
        (*buffer).cbBuffer = (*out_buffers).offset as ULONG;
    }

    *pfContextAttr = 0 as ULONG;
    if ((*ctx).req_ctx_attr & (ISC_REQ_ALLOCATE_MEMORY as ULONG)) != 0 {
        *pfContextAttr |= ISC_RET_ALLOCATED_MEMORY as ULONG;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn schan_InitializeSecurityContextA(
    phCredential: PCredHandle,
    phContext: PCtxtHandle,
    pszTargetName: *mut SEC_CHAR,
    fContextReq: ULONG,
    Reserved1: ULONG,
    TargetDataRep: ULONG,
    pInput: PSecBufferDesc,
    Reserved2: ULONG,
    phNewContext: PCtxtHandle,
    pOutput: PSecBufferDesc,
    pfContextAttr: *mut ULONG,
    ptsExpiry: PTimeStamp,
) -> SECURITY_STATUS {
    let mut ret: SECURITY_STATUS = 0;
    let mut target_name: *mut SEC_WCHAR = core::ptr::null_mut::<SEC_WCHAR>();

    TRACE!(
        "%p %p %s %d %d %d %p %d %p %p %p %p\n",
        phCredential,
        phContext,
        debugstr_a(pszTargetName),
        fContextReq,
        Reserved1,
        TargetDataRep,
        pInput,
        Reserved1,
        phNewContext,
        pOutput,
        pfContextAttr,
        ptsExpiry
    );

    if !pszTargetName.is_null() {
        let mut len: INT = MultiByteToWideChar(
            CP_ACP,
            0,
            pszTargetName as LPCSTR,
            -1,
            core::ptr::null_mut::<WCHAR>(),
            0,
        ) as INT;
        target_name = HeapAlloc(
            GetProcessHeap(),
            0,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<SEC_WCHAR>() as SIZE_T),
        ) as *mut SEC_WCHAR;
        MultiByteToWideChar(
            CP_ACP,
            0,
            pszTargetName as LPCSTR,
            -1,
            target_name as LPWSTR,
            len as core::ffi::c_int,
        );
    }

    ret = schan_InitializeSecurityContextW(
        phCredential,
        phContext,
        target_name,
        fContextReq,
        Reserved1,
        TargetDataRep,
        pInput,
        Reserved2,
        phNewContext,
        pOutput,
        pfContextAttr,
        ptsExpiry,
    );

    HeapFree(
        GetProcessHeap(),
        0,
        target_name as PVOID,
    );

    return ret;
}
unsafe extern "system" fn schan_QueryContextAttributesW(
    context_handle: PCtxtHandle,
    attribute: ULONG,
    buffer: PVOID,
) -> SECURITY_STATUS {
    let mut ctx: *mut schan_context = core::ptr::null_mut();

    TRACE!("context_handle %p, attribute %#x, buffer %p\n", context_handle, attribute, buffer);

    if context_handle.is_null() {
        return SEC_E_INVALID_HANDLE;
    }
    ctx = schan_get_object((*context_handle).dwLower, SCHAN_HANDLE_CTX) as *mut schan_context;

    match attribute {
        SECPKG_ATTR_STREAM_SIZES => {
            let mut info: SecPkgContext_ConnectionInfo = core::mem::zeroed();
            let mut status: SECURITY_STATUS =
                schan_imp_get_connection_info((*ctx).session, core::ptr::addr_of_mut!(info));
            if status == SEC_E_OK {
                let stream_sizes: *mut SecPkgContext_StreamSizes = buffer as *mut SecPkgContext_StreamSizes;
                let mac_size: SIZE_T = info.dwHashStrength as SIZE_T;
                let block_size: core::ffi::c_uint = schan_imp_get_session_cipher_block_size((*ctx).session);
                let message_size: core::ffi::c_uint = schan_imp_get_max_message_size((*ctx).session);

                TRACE!(
                    "Using %lu mac bytes, message size %u, block size %u\n",
                    mac_size,
                    message_size,
                    block_size
                );

                /* These are defined by the TLS RFC */
                (*stream_sizes).cbHeader = 5 as ULONG;
                (*stream_sizes).cbTrailer = mac_size.wrapping_add(256 as SIZE_T) as ULONG; /* Max 255 bytes padding + 1 for padding size */
                (*stream_sizes).cbMaximumMessage = message_size as ULONG;
                (*stream_sizes).cbBuffers = 4 as ULONG;
                (*stream_sizes).cbBlockSize = block_size as ULONG;
            }

            return status;
        }
        SECPKG_ATTR_REMOTE_CERT_CONTEXT => {
            let cert: *mut PCCERT_CONTEXT = buffer as *mut PCCERT_CONTEXT;

            if (*ctx).cert.is_null() {
                let mut cert_store: HCERTSTORE = core::ptr::null_mut();
                let mut status: SECURITY_STATUS;

                cert_store = CertOpenStore(
                    CERT_STORE_PROV_MEMORY,
                    0,
                    0,
                    CERT_STORE_CREATE_NEW_FLAG,
                    core::ptr::null(),
                );
                if cert_store.is_null() {
                    return GetLastError() as SECURITY_STATUS;
                }

                status = schan_imp_get_session_peer_certificate((*ctx).session, cert_store, core::ptr::addr_of_mut!((*ctx).cert));
                CertCloseStore(cert_store, 0);
                if status != SEC_E_OK {
                    return status;
                }
            }

            *cert = CertDuplicateCertificateContext((*ctx).cert as PCCERT_CONTEXT);
            return SEC_E_OK;
        }
        SECPKG_ATTR_CONNECTION_INFO => {
            let info: *mut SecPkgContext_ConnectionInfo = buffer as *mut SecPkgContext_ConnectionInfo;
            return schan_imp_get_connection_info((*ctx).session, info);
        }

        _ => {
            FIXME!("Unhandled attribute %#x\n", attribute);
            return SEC_E_UNSUPPORTED_FUNCTION;
        }
    }
}

unsafe extern "system" fn schan_QueryContextAttributesA(
    context_handle: PCtxtHandle,
    attribute: ULONG,
    buffer: PVOID,
) -> SECURITY_STATUS {
    match attribute {
        SECPKG_ATTR_STREAM_SIZES => return schan_QueryContextAttributesW(context_handle, attribute, buffer),
        SECPKG_ATTR_REMOTE_CERT_CONTEXT => return schan_QueryContextAttributesW(context_handle, attribute, buffer),
        SECPKG_ATTR_CONNECTION_INFO => return schan_QueryContextAttributesW(context_handle, attribute, buffer),
        _ => {
            FIXME!("Unhandled attribute %#x\n", attribute);
            return SEC_E_UNSUPPORTED_FUNCTION;
        }
    }
}

unsafe extern "C" fn schan_encrypt_message_get_next_buffer(t: *const schan_transport, s: *mut schan_buffers) -> ::core::ffi::c_int {
    let mut b: *mut SecBuffer = ::core::ptr::null_mut::<SecBuffer>();

    if (*s).current_buffer_idx == -1 {
        return schan_find_sec_buffer_idx((*s).desc, 0, SECBUFFER_STREAM_HEADER);
    }

    b = (*(*s).desc).pBuffers.offset((*s).current_buffer_idx as isize);

    if (*b).BufferType == SECBUFFER_STREAM_HEADER {
        return schan_find_sec_buffer_idx((*s).desc, 0, SECBUFFER_DATA);
    }

    if (*b).BufferType == SECBUFFER_DATA {
        return schan_find_sec_buffer_idx((*s).desc, 0, SECBUFFER_STREAM_TRAILER);
    }

    return -1;
}

unsafe extern "C" fn schan_encrypt_message_get_next_buffer_token(t: *const schan_transport, s: *mut schan_buffers) -> ::core::ffi::c_int {
    let mut b: *mut SecBuffer = ::core::ptr::null_mut::<SecBuffer>();

    if (*s).current_buffer_idx == -(1 as ::core::ffi::c_int) {
        return schan_find_sec_buffer_idx(
            (*s).desc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_TOKEN as ULONG,
        );
    }

    b = (*(*s).desc).pBuffers.offset((*s).current_buffer_idx as isize) as *mut SecBuffer;

    if (*b).BufferType == SECBUFFER_TOKEN as ULONG {
        let mut idx: ::core::ffi::c_int = schan_find_sec_buffer_idx(
            (*s).desc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_TOKEN as ULONG,
        );
        if idx != (*s).current_buffer_idx {
            return -(1 as ::core::ffi::c_int);
        }
        return schan_find_sec_buffer_idx(
            (*s).desc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_DATA as ULONG,
        );
    }

    if (*b).BufferType == SECBUFFER_DATA as ULONG {
        let mut idx_0: ::core::ffi::c_int = schan_find_sec_buffer_idx(
            (*s).desc,
            0 as ::core::ffi::c_uint,
            SECBUFFER_TOKEN as ULONG,
        );
        if idx_0 != -(1 as ::core::ffi::c_int) {
            idx_0 = schan_find_sec_buffer_idx(
                (*s).desc,
                (idx_0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                SECBUFFER_TOKEN as ULONG,
            );
        }
        return idx_0;
    }

    return -(1 as ::core::ffi::c_int);
}

unsafe extern "system" fn schan_EncryptMessage(
    context_handle: PCtxtHandle,
    quality: ULONG,
    message: PSecBufferDesc,
    message_seq_no: ULONG,
) -> SECURITY_STATUS {
    let mut transport: schan_transport = core::mem::zeroed();
    let mut ctx: *mut schan_context = core::ptr::null_mut();
    let mut b: *mut schan_buffers = core::ptr::null_mut();
    let mut status: SECURITY_STATUS = 0;
    let mut buffer: *mut SecBuffer = core::ptr::null_mut();
    let mut data_size: SIZE_T = 0;
    let mut length: SIZE_T = 0;
    let mut data: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut idx: core::ffi::c_int = 0;

    if context_handle.is_null() {
        return SEC_E_INVALID_HANDLE;
    }
    ctx = schan_get_object((*context_handle).dwLower, SCHAN_HANDLE_CTX) as *mut schan_context;

    dump_buffer_desc(message as *mut SecBufferDesc);

    idx = schan_find_sec_buffer_idx(
        message as *const SecBufferDesc,
        0 as core::ffi::c_uint,
        SECBUFFER_DATA as ULONG,
    );
    if idx == -(1 as core::ffi::c_int) {
        WARN!("No data buffer passed\n");
        return SEC_E_INTERNAL_ERROR;
    }
    buffer = (*message).pBuffers.offset(idx as isize);

    data_size = (*buffer).cbBuffer as SIZE_T;
    data = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        data_size,
    ) as *mut core::ffi::c_char;
    memcpy(
        data as *mut core::ffi::c_void,
        (*buffer).pvBuffer,
        data_size as size_t,
    );

    transport.ctx = ctx;
    init_schan_buffers(
        core::ptr::addr_of_mut!(transport.in_),
        core::ptr::null_mut(),
        None,
    );
    if schan_find_sec_buffer_idx(
        message as *const SecBufferDesc,
        0 as core::ffi::c_uint,
        SECBUFFER_STREAM_HEADER as ULONG,
    ) != -(1 as core::ffi::c_int)
    {
        init_schan_buffers(
            core::ptr::addr_of_mut!(transport.out),
            message,
            Some(
                schan_encrypt_message_get_next_buffer
                    as unsafe extern "C" fn(
                        *const schan_transport,
                        *mut schan_buffers,
                    ) -> core::ffi::c_int,
            ),
        );
    } else {
        init_schan_buffers(
            core::ptr::addr_of_mut!(transport.out),
            message,
            Some(
                schan_encrypt_message_get_next_buffer_token
                    as unsafe extern "C" fn(
                        *const schan_transport,
                        *mut schan_buffers,
                    ) -> core::ffi::c_int,
            ),
        );
    }
    schan_imp_set_session_transport((*ctx).session, core::ptr::addr_of_mut!(transport));

    length = data_size;
    status = schan_imp_send(
        (*ctx).session,
        data as *const core::ffi::c_void,
        core::ptr::addr_of_mut!(length),
    );

    if length != data_size {
        status = SEC_E_INTERNAL_ERROR as SECURITY_STATUS;
    }

    b = core::ptr::addr_of_mut!(transport.out);
    (*(*(*b).desc).pBuffers.offset((*b).current_buffer_idx as isize)).cbBuffer = (*b).offset as ULONG;
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        data as PVOID,
    );

    return status;
}

unsafe extern "C" fn schan_decrypt_message_get_next_buffer(t: *const schan_transport, s: *mut schan_buffers) -> ::core::ffi::c_int {
    if (*s).current_buffer_idx == -1 {
        return schan_find_sec_buffer_idx((*s).desc, 0, SECBUFFER_DATA);
    }

    return -1;
}

unsafe extern "C" fn schan_validate_decrypt_buffer_desc(message: PSecBufferDesc) -> ::core::ffi::c_int {
    let mut data_idx: ::core::ffi::c_int = -1;
    let mut empty_count: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint;

    if (*message).cBuffers < 4 as ULONG {
        WARN!("Less than four buffers passed\n");
        return -1;
    }

    i = 0;
    while (i as ULONG) < (*message).cBuffers {
        let mut b: *mut SecBuffer = (*message).pBuffers.offset(i as isize) as *mut SecBuffer;
        if (*b).BufferType == SECBUFFER_DATA as ULONG {
            if data_idx != -1 {
                WARN!("More than one data buffer passed\n");
                return -1;
            }
            data_idx = i as ::core::ffi::c_int;
        } else if (*b).BufferType == SECBUFFER_EMPTY as ULONG {
            empty_count = empty_count.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if data_idx == -1 {
        WARN!("No data buffer passed\n");
        return -1;
    }

    if empty_count < 3 as ::core::ffi::c_uint {
        WARN!("Less than three empty buffers passed\n");
        return -1;
    }

    return data_idx;
}

unsafe extern "C" fn schan_decrypt_fill_buffer(message: PSecBufferDesc, buffer_type: ULONG, data: *mut ::core::ffi::c_void, size: ULONG) {
    let mut idx: ::core::ffi::c_int;
    let mut buffer: *mut SecBuffer;

    idx = schan_find_sec_buffer_idx(message as *const SecBufferDesc, 0 as ::core::ffi::c_uint, SECBUFFER_EMPTY as ULONG);
    buffer = (*message).pBuffers.offset(idx as isize);

    (*buffer).BufferType = buffer_type;
    (*buffer).pvBuffer = data;
    (*buffer).cbBuffer = size;
}

unsafe extern "system" fn schan_DecryptMessage(
    context_handle: PCtxtHandle,
    message: PSecBufferDesc,
    message_seq_no: ULONG,
    quality: PULONG,
) -> SECURITY_STATUS {
    let mut transport: schan_transport = core::mem::zeroed();
    let mut ctx: *mut schan_context = core::ptr::null_mut();
    let mut buffer: *mut SecBuffer = core::ptr::null_mut();
    let mut data_size: SIZE_T = 0;
    let mut data: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut expected_size: core::ffi::c_uint = 0;
    let mut received: SSIZE_T = 0;
    let mut idx: core::ffi::c_int = 0;
    let mut buf_ptr: *mut core::ffi::c_uchar = core::ptr::null_mut();

    if context_handle.is_null() {
        return SEC_E_INVALID_HANDLE;
    }
    ctx = schan_get_object((*context_handle).dwLower, SCHAN_HANDLE_CTX) as *mut schan_context;

    dump_buffer_desc(message);

    idx = schan_validate_decrypt_buffer_desc(message);
    if idx == -1 {
        return SEC_E_INVALID_TOKEN;
    }
    buffer = (*message).pBuffers.offset(idx as isize) as *mut SecBuffer;
    buf_ptr = (*buffer).pvBuffer as *mut core::ffi::c_uchar;

    expected_size = (5 as core::ffi::c_uint)
        + (((*buf_ptr.offset(3 as isize)) as core::ffi::c_uint)
            << 8
            | ((*buf_ptr.offset(4 as isize)) as core::ffi::c_uint));
    if (*buffer).cbBuffer < expected_size as ULONG {
        TRACE!("Expected %u bytes, but buffer only contains %u bytes\n", expected_size, (*buffer).cbBuffer);
        (*buffer).BufferType = SECBUFFER_MISSING as ULONG;
        (*buffer).cbBuffer = (expected_size as ULONG).wrapping_sub((*buffer).cbBuffer);

        /* This is a bit weird, but windows does it too */
        idx = schan_find_sec_buffer_idx(message, 0, SECBUFFER_EMPTY as ULONG);
        buffer = (*message).pBuffers.offset(idx as isize) as *mut SecBuffer;
        (*buffer).BufferType = SECBUFFER_MISSING as ULONG;
        (*buffer).cbBuffer = (expected_size as ULONG).wrapping_sub((*buffer).cbBuffer);

        TRACE!("Returning SEC_E_INCOMPLETE_MESSAGE\n");
        return SEC_E_INCOMPLETE_MESSAGE;
    }

    data_size = expected_size.wrapping_sub(5 as core::ffi::c_uint) as SIZE_T;
    data = HeapAlloc(GetProcessHeap(), 0 as DWORD, data_size) as *mut core::ffi::c_char;

    transport.ctx = ctx as *mut schan_context;
    init_schan_buffers(
        core::ptr::addr_of_mut!(transport.in_),
        message,
        Some(
            schan_decrypt_message_get_next_buffer
                as unsafe extern "C" fn(
                    *const schan_transport,
                    *mut schan_buffers,
                ) -> core::ffi::c_int,
        ),
    );
    transport.in_.limit = expected_size as SIZE_T;
    init_schan_buffers(
        core::ptr::addr_of_mut!(transport.out),
        core::ptr::null_mut(),
        None,
    );
    schan_imp_set_session_transport((*ctx).session, core::ptr::addr_of_mut!(transport));

    while (received as SIZE_T) < data_size {
        let mut length: SIZE_T = data_size.wrapping_sub(received as SIZE_T);
        let mut status: SECURITY_STATUS = schan_imp_recv(
            (*ctx).session,
            data.offset(received as isize) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(length),
        );

        if status == SEC_I_CONTINUE_NEEDED {
            break;
        }

        if status != SEC_E_OK {
            HeapFree(GetProcessHeap(), 0 as DWORD, data as PVOID);
            ERR!("Returning %x\n", status);
            return status;
        }

        if length == 0 {
            break;
        }

        received = (received as SIZE_T).wrapping_add(length) as SSIZE_T;
    }

    TRACE!("Received %ld bytes\n", received);

    memcpy(
        buf_ptr.offset(5 as isize) as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        received as SIZE_T,
    );
    HeapFree(GetProcessHeap(), 0 as DWORD, data as PVOID);

    schan_decrypt_fill_buffer(
        message,
        SECBUFFER_DATA as ULONG,
        buf_ptr.offset(5 as isize) as *mut core::ffi::c_void,
        received as ULONG,
    );

    schan_decrypt_fill_buffer(
        message,
        SECBUFFER_STREAM_TRAILER as ULONG,
        buf_ptr
            .offset(5 as isize)
            .offset(received as isize) as *mut core::ffi::c_void,
        ((*buffer).cbBuffer.wrapping_sub(5 as ULONG) as SSIZE_T - received) as ULONG,
    );

    if (*buffer).cbBuffer > expected_size as ULONG {
        schan_decrypt_fill_buffer(
            message,
            SECBUFFER_EXTRA as ULONG,
            buf_ptr.offset(expected_size as isize) as *mut core::ffi::c_void,
            (*buffer).cbBuffer.wrapping_sub(expected_size as ULONG),
        );
    }

    (*buffer).BufferType = SECBUFFER_STREAM_HEADER as ULONG;
    (*buffer).cbBuffer = 5 as ULONG;

    return SEC_E_OK;
}

#[no_mangle]
pub unsafe extern "system" fn schan_DeleteSecurityContext(context_handle: PCtxtHandle) -> SECURITY_STATUS {
    let mut ctx: *mut schan_context = core::ptr::null_mut();

    TRACE!("context_handle %p\n", context_handle);

    if context_handle.is_null() {
        return SEC_E_INVALID_HANDLE;
    }

    ctx = schan_free_handle((*context_handle).dwLower, SCHAN_HANDLE_CTX) as *mut schan_context;
    if ctx.is_null() {
        return SEC_E_INVALID_HANDLE;
    }

    if !(*ctx).cert.is_null() {
        CertFreeCertificateContext((*ctx).cert as PCCERT_CONTEXT);
    }
    schan_imp_dispose_session((*ctx).session);
    HeapFree(GetProcessHeap(), 0, ctx as PVOID);

    return SEC_E_OK;
}

#[no_mangle]
pub unsafe extern "C" fn SECUR32_initSchannelSP() {
    static caps: LONG = SECPKG_FLAG_INTEGRITY as LONG
        | SECPKG_FLAG_PRIVACY as LONG
        | SECPKG_FLAG_CONNECTION as LONG
        | SECPKG_FLAG_MULTI_REQUIRED as LONG
        | SECPKG_FLAG_EXTENDED_ERROR as LONG
        | SECPKG_FLAG_IMPERSONATION as LONG
        | SECPKG_FLAG_ACCEPT_WIN32_NAME as LONG
        | SECPKG_FLAG_STREAM as LONG;
    static version: i16 = 1 as i16;
    static maxToken: LONG = 16384 as LONG;
    let mut uniSPName: *mut SEC_WCHAR = UNISP_NAME_W as *mut SEC_WCHAR;
    let mut schannel: *mut SEC_WCHAR = SCHANNEL_NAME_W as *mut SEC_WCHAR;
    let info: [SecPkgInfoW; 2] = [
        SecPkgInfoW {
            fCapabilities: caps as ULONG,
            wVersion: version as u16,
            wRPCID: UNISP_RPC_ID as u16,
            cbMaxToken: maxToken as ULONG,
            Name: uniSPName,
            Comment: uniSPName,
        },
        SecPkgInfoW {
            fCapabilities: caps as ULONG,
            wVersion: version as u16,
            wRPCID: UNISP_RPC_ID as u16,
            cbMaxToken: maxToken as ULONG,
            Name: schannel,
            Comment: core::ptr::addr_of!(schannelComment) as *const WCHAR as *mut SEC_WCHAR,
        },
    ];
    let mut provider: *mut SecureProvider = core::ptr::null_mut::<SecureProvider>();

    'fail: {
        if schan_imp_init() == 0 {
            return;
        }

        schan_handle_table = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (64 as SIZE_T)
                .wrapping_mul(core::mem::size_of::<schan_handle>() as SIZE_T),
        ) as *mut schan_handle;
        if schan_handle_table.is_null() {
            ERR!("Failed to allocate schannel handle table.\n");
            break 'fail;
        }
        schan_handle_table_size = 64 as SIZE_T;

        provider = SECUR32_addProvider(
            core::ptr::addr_of_mut!(schanTableA),
            core::ptr::addr_of_mut!(schanTableW),
            core::ptr::addr_of!(schannelDllName) as PCWSTR,
        );
        if provider.is_null() {
            ERR!("Failed to add schannel provider.\n");
            break 'fail;
        }

        SECUR32_addPackages(
            provider,
            (core::mem::size_of_val(&info)
                / core::mem::size_of_val(&info[0 as usize]))
                as ULONG,
            core::ptr::null::<SecPkgInfoA>(),
            core::ptr::addr_of!(info) as *const SecPkgInfoW,
        );

        return;
    }

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        schan_handle_table as PVOID,
    );
    schan_handle_table = core::ptr::null_mut::<schan_handle>();
    schan_imp_deinit();
    return;
}
#[no_mangle]
pub unsafe extern "C" fn SECUR32_deinitSchannelSP() {
    let mut i: SIZE_T = schan_handle_count;
    if schan_handle_table.is_null() {
        return;
    }
    loop {
        let fresh16 = i;
        i = i.wrapping_sub(1);
        if !(fresh16 != 0) {
            break;
        }
        if (*schan_handle_table.offset(i as isize)).type_ as ::core::ffi::c_uint
            == SCHAN_HANDLE_CTX as ::core::ffi::c_uint
        {
            let mut ctx: *mut schan_context =
                schan_free_handle(i as ULONG_PTR, SCHAN_HANDLE_CTX) as *mut schan_context;
            schan_imp_dispose_session((*ctx).session);
            HeapFree(GetProcessHeap(), 0 as DWORD, ctx as PVOID);
        }
    }
    i = schan_handle_count;
    loop {
        let fresh17 = i;
        i = i.wrapping_sub(1);
        if !(fresh17 != 0) {
            break;
        }
        if (*schan_handle_table.offset(i as isize)).type_ as ::core::ffi::c_uint
            != SCHAN_HANDLE_FREE as ::core::ffi::c_uint
        {
            let mut cred: *mut schan_credentials = ::core::ptr::null_mut::<schan_credentials>();
            cred = schan_free_handle(i as ULONG_PTR, SCHAN_HANDLE_CRED) as *mut schan_credentials;
            schan_imp_free_certificate_credentials(cred as *mut schan_credentials);
            HeapFree(GetProcessHeap(), 0 as DWORD, cred as PVOID);
        }
    }
    HeapFree(GetProcessHeap(), 0 as DWORD, schan_handle_table as PVOID);
    schan_imp_deinit();
}
