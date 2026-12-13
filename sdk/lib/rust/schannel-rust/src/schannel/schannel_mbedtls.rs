use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(schannel)
pub static __wine_dbch_default: [u8; 9] = *b"schannel\0";

// ROS_SCHAN_IS_BLOCKING, ROS_SCHAN_IS_BLOCKING_MARSHALL, ROS_SCHAN_IS_BLOCKING_RETRIEVE:
// function-like macros, inlined at their use sites.

#[repr(C)]
pub struct MBEDTLS_SESSION {
    pub ssl: mbedtls_ssl_context,
    pub conf: mbedtls_ssl_config,
    pub entropy: mbedtls_entropy_context,
    pub ctr_drbg: mbedtls_ctr_drbg_context,
    pub transport: *mut schan_transport,
    pub endpoint: i32,
    pub ca_chain: *const mbedtls_x509_crt,
}
pub type PMBEDTLS_SESSION = *mut MBEDTLS_SESSION;

unsafe extern "C" fn schan_pull_adapter(session: *mut ::core::ffi::c_void, buff: *mut u8, mut buff_len: usize) -> i32 {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let requested: usize = buff_len;
    let status: i32;

    status = schan_pull((*s).transport, buff as *mut ::core::ffi::c_void, core::ptr::addr_of_mut!(buff_len));

    if status == NO_ERROR {
        /* great, no more data left */
        if buff_len == 0 {
            return 0;
        }
        /* there's still some bytes that need pulling */
        else if buff_len < requested {
            return ROS_SCHAN_IS_BLOCKING_MARSHALL(buff_len) as i32;
        } else {
            return buff_len as i32;
        }
    } else if status == EAGAIN {
        return ROS_SCHAN_IS_BLOCKING_MARSHALL(buff_len) as i32;
    } else {
        ERR!("Unknown status code from schan_pull: %d\n", status);
        return MBEDTLS_ERR_NET_RECV_FAILED;
    }

    /* this should be unreachable */
    #[allow(unreachable_code)]
    return MBEDTLS_ERR_NET_CONNECT_FAILED;
}

unsafe extern "C" fn schan_push_adapter(session: *mut core::ffi::c_void, buff: *const u8, buff_len: usize) -> i32 {
    let mut buff_len = buff_len;
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let mut status: i32;

    status = schan_push((*s).transport, buff, core::ptr::addr_of_mut!(buff_len));

    if status == NO_ERROR {
        return buff_len as i32;
    } else if status == EAGAIN {
        return ROS_SCHAN_IS_BLOCKING_MARSHALL(buff_len) as i32;
    } else {
        ERR!("Unknown status code from schan_push: %d\n", status);
        return MBEDTLS_ERR_NET_SEND_FAILED;
    }

    /* this should be unreachable */
    #[allow(unreachable_code)]
    return MBEDTLS_ERR_NET_CONNECT_FAILED;
}

#[no_mangle]
pub unsafe extern "C" fn schan_imp_enabled_protocols() -> DWORD {
    // TRACE("MBEDTLS schan_imp_enabled_protocols()\n");
    0 | SP_PROT_TLS1_2_CLIENT | SP_PROT_TLS1_2_SERVER
}

unsafe extern "C" fn schan_imp_debug(
    ctx: *mut core::ffi::c_void,
    level: i32,
    file: *const i8,
    line: i32,
    str: *const i8,
) {
    WARN!("MBEDTLS schan_imp_debug: %s:%04d: %s\n", file, line, str);
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_create_session(session: *mut schan_imp_session, cred: *mut schan_credentials) -> BOOL {
    let mut s: *mut MBEDTLS_SESSION = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY as DWORD, core::mem::size_of::<MBEDTLS_SESSION>() as SIZE_T) as *mut MBEDTLS_SESSION;

    WARN!("MBEDTLS schan_imp_create_session: %p %p %p\n", session, *session, cred);

    *session = s as schan_imp_session;
    if (*session).is_null() {
        ERR!("Not enough memory to create session\n");
        return FALSE;
    }

    mbedtls_entropy_init(core::ptr::addr_of_mut!((*s).entropy));

    mbedtls_ctr_drbg_init(core::ptr::addr_of_mut!((*s).ctr_drbg));
    mbedtls_ctr_drbg_seed(core::ptr::addr_of_mut!((*s).ctr_drbg), Some(mbedtls_entropy_func), core::ptr::addr_of_mut!((*s).entropy) as *mut core::ffi::c_void, core::ptr::null(), 0);

    WARN!("MBEDTLS init ssl\n");
    mbedtls_ssl_init(core::ptr::addr_of_mut!((*s).ssl));

    WARN!("MBEDTLS init conf\n");
    mbedtls_ssl_config_init(core::ptr::addr_of_mut!((*s).conf));
    mbedtls_ssl_config_defaults(core::ptr::addr_of_mut!((*s).conf), MBEDTLS_SSL_IS_CLIENT, MBEDTLS_SSL_TRANSPORT_STREAM, MBEDTLS_SSL_PRESET_DEFAULT);

    mbedtls_ssl_set_bio(core::ptr::addr_of_mut!((*s).ssl), s as *mut core::ffi::c_void, Some(schan_push_adapter), Some(schan_pull_adapter), None);

    (*s).endpoint = if ((*cred).credential_use & (SECPKG_CRED_INBOUND as ULONG)) != 0 {
        MBEDTLS_SSL_IS_SERVER
    } else {
        MBEDTLS_SSL_IS_CLIENT
    };
    mbedtls_ssl_conf_endpoint(core::ptr::addr_of_mut!((*s).conf), (*s).endpoint);

    mbedtls_ssl_conf_authmode(core::ptr::addr_of_mut!((*s).conf), MBEDTLS_SSL_VERIFY_NONE);

    mbedtls_ssl_conf_rng(core::ptr::addr_of_mut!((*s).conf), Some(mbedtls_ctr_drbg_random), core::ptr::addr_of_mut!((*s).ctr_drbg) as *mut core::ffi::c_void);

    mbedtls_ssl_conf_dbg(core::ptr::addr_of_mut!((*s).conf), Some(schan_imp_debug), (core::ptr::addr_of_mut!(_iob) as *mut FILE).offset(1) as *mut FILE as *mut core::ffi::c_void);

    mbedtls_ssl_setup(core::ptr::addr_of_mut!((*s).ssl), core::ptr::addr_of_mut!((*s).conf));

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_dispose_session(session: schan_imp_session) {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    WARN!("MBEDTLS schan_imp_dispose_session: %p\n", session);

    /* tell the other peer (a server) that we are going away */
    //ssl_close_notify(&s->ssl);

    mbedtls_ssl_free(core::ptr::addr_of_mut!((*s).ssl));
    mbedtls_ctr_drbg_free(core::ptr::addr_of_mut!((*s).ctr_drbg));
    mbedtls_entropy_free(core::ptr::addr_of_mut!((*s).entropy));
    mbedtls_ssl_config_free(core::ptr::addr_of_mut!((*s).conf));

    /* safely overwrite the freed context with zeroes */
    HeapFree(GetProcessHeap(), HEAP_ZERO_MEMORY, s as PVOID);
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_set_session_transport(
    mut session: schan_imp_session,
    mut t: *mut schan_transport,
) {
    let mut s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/schannel_mbedtls.c\0"
                as *const u8 as *const i8,
            b"schan_imp_set_session_transport\0" as *const u8 as *const i8,
            276 as i32,
            b"MBEDTLS schan_imp_set_session_transport: %p %p\n\0" as *const u8 as *const i8,
            session,
            t,
        );
    }
    (*s).transport = t;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_set_session_target(session: schan_imp_session, target: *const core::ffi::c_char) {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;

    /* FIXME: WINE tests do not pass when we set the hostname because in the test cases
     * contacting 'www.winehq.org' the hostname is defined as 'localhost' so the server
     * sends a non-fatal alert which preemptively forces mbedTLS to close connection. */

    mbedtls_ssl_set_hostname(core::ptr::addr_of_mut!((*s).ssl), target);
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_handshake(session: schan_imp_session) -> SECURITY_STATUS {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;

    let err: i32 = mbedtls_ssl_handshake(core::ptr::addr_of_mut!((*s).ssl));

    if ROS_SCHAN_IS_BLOCKING(err) != 0 {
        return SEC_I_CONTINUE_NEEDED;
    } else if err == MBEDTLS_ERR_SSL_FEATURE_UNAVAILABLE {
        ERR!("schan_imp_handshake: SSL Feature unavailable...\n");
        return SEC_E_UNSUPPORTED_FUNCTION;
    } else if err != 0 {
        ERR!("schan_imp_handshake: Oops! mbedtls_ssl_handshake returned the following error code: -%#x...\n", -err);
        return SEC_E_INTERNAL_ERROR;
    }

    WARN!("schan_imp_handshake: Handshake completed!\n");
    let protocol_name = mbedtls_ssl_get_version(core::ptr::addr_of_mut!((*s).ssl));
    let cipher_suite_name = mbedtls_ssl_get_ciphersuite(core::ptr::addr_of_mut!((*s).ssl));
    WARN!("schan_imp_handshake: Protocol is %s, Cipher suite is %s\n", protocol_name, cipher_suite_name);
    return SEC_E_OK;
}

unsafe extern "C" fn schannel_get_cipher_key_size(ciphersuite_id: core::ffi::c_int) -> core::ffi::c_uint {
    let ssl_cipher_suite: *const mbedtls_ssl_ciphersuite_t = mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);

    let key_bitlen: core::ffi::c_uint = mbedtls_ssl_ciphersuite_get_cipher_key_bitlen(ssl_cipher_suite) as core::ffi::c_uint;

    return key_bitlen;
}

unsafe extern "C" fn schannel_get_mac_key_size(ciphersuite_id: ::core::ffi::c_int) -> ::core::ffi::c_uint {
    let ssl_cipher_suite: *const mbedtls_ssl_ciphersuite_t =
        mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);
    let md_info: *const mbedtls_md_info_t =
        mbedtls_md_info_from_type((*ssl_cipher_suite).mac as mbedtls_md_type_t);

    let md_size: ::core::ffi::c_int =
        (mbedtls_md_get_size(md_info) as ::core::ffi::c_int) * CHAR_BIT; /* return the size in bits, as the secur32:schannel winetest shows */

    return md_size as ::core::ffi::c_uint;
}

unsafe extern "C" fn schannel_get_kx_key_size(s: *const MBEDTLS_SESSION, ciphersuite_id: ::core::ffi::c_int) -> ::core::ffi::c_uint {
    let ssl_ciphersuite: *const mbedtls_ssl_ciphersuite_t = mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);

    /* if we are the server take ca_chain, if we are the client take the proper x509 peer certificate */
    /* The endpoint comes from our own session now -- we are the ones who set it, so
     * there is no reason to read it back out of a private mbedTLS field. The server
     * arm is dead either way: nothing in this file ever calls
     * mbedtls_ssl_conf_ca_chain, so ca_chain is always NULL, and our mbedTLS is built
     * without MBEDTLS_SSL_SRV_C. Kept rather than deleted so the port changes nothing
     * it does not have to. */
    let server_cert: *const mbedtls_x509_crt = if (*s).endpoint == MBEDTLS_SSL_IS_SERVER {
        (*s).ca_chain
    } else {
        mbedtls_ssl_get_peer_cert(core::ptr::addr_of!((*s).ssl))
    };

    if ((*ssl_ciphersuite).key_exchange as ::core::ffi::c_int) != MBEDTLS_KEY_EXCHANGE_NONE {
        return mbedtls_pk_get_len(core::ptr::addr_of!((*server_cert).pk)) as ::core::ffi::c_uint;
    }

    return 0;
}

unsafe extern "C" fn schannel_get_protocol(s: *const MBEDTLS_SESSION) -> DWORD {
    let __v = mbedtls_ssl_get_version_number(core::ptr::addr_of!((*s).ssl));
    match __v {
        x if x == MBEDTLS_SSL_VERSION_TLS1_2 => {
            return if (*s).endpoint == MBEDTLS_SSL_IS_CLIENT {
                SP_PROT_TLS1_2_CLIENT
            } else {
                SP_PROT_TLS1_2_SERVER
            };
        }
        _ => {
            return 0;
        }
    }
}

unsafe extern "C" fn schannel_get_cipher_algid(mut ciphersuite_id: ::core::ffi::c_int) -> ALG_ID {
    let mut cipher_suite: *const mbedtls_ssl_ciphersuite_t =
        mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);
    match (*cipher_suite).cipher as ::core::ffi::c_int {
        MBEDTLS_CIPHER_NONE | MBEDTLS_CIPHER_NULL => {
            return 0 as ALG_ID;
        }
        /* ARC4 */
        MBEDTLS_CIPHER_ARC4_128 => {
            return CALG_RC4 as ALG_ID;
        }
        /* DES */
        MBEDTLS_CIPHER_DES_ECB | MBEDTLS_CIPHER_DES_CBC | MBEDTLS_CIPHER_DES_EDE_ECB | MBEDTLS_CIPHER_DES_EDE_CBC => {
            return CALG_DES as ALG_ID;
        }
        MBEDTLS_CIPHER_DES_EDE3_ECB | MBEDTLS_CIPHER_DES_EDE3_CBC => {
            return CALG_3DES as ALG_ID;
        }
        /* BLOWFISH */
        MBEDTLS_CIPHER_BLOWFISH_ECB | MBEDTLS_CIPHER_BLOWFISH_CBC | MBEDTLS_CIPHER_BLOWFISH_CFB64 | MBEDTLS_CIPHER_BLOWFISH_CTR => {
            // (as schannel does not support it fake it as RC4, which has a
            //  similar profile of low footprint and medium-high security) CALG_BLOWFISH;
            return CALG_RC4 as ALG_ID;
        }
        /* CAMELLIA */
        MBEDTLS_CIPHER_CAMELLIA_128_ECB | MBEDTLS_CIPHER_CAMELLIA_192_ECB | MBEDTLS_CIPHER_CAMELLIA_256_ECB | MBEDTLS_CIPHER_CAMELLIA_128_CBC
        | MBEDTLS_CIPHER_CAMELLIA_192_CBC | MBEDTLS_CIPHER_CAMELLIA_256_CBC | MBEDTLS_CIPHER_CAMELLIA_128_CFB128 | MBEDTLS_CIPHER_CAMELLIA_192_CFB128
        | MBEDTLS_CIPHER_CAMELLIA_256_CFB128 | MBEDTLS_CIPHER_CAMELLIA_128_CTR | MBEDTLS_CIPHER_CAMELLIA_192_CTR | MBEDTLS_CIPHER_CAMELLIA_256_CTR
        | MBEDTLS_CIPHER_CAMELLIA_128_GCM | MBEDTLS_CIPHER_CAMELLIA_192_GCM | MBEDTLS_CIPHER_CAMELLIA_256_GCM => {
            // (as schannel does not support it fake it as AES, which has a
            //  similar profile, offering modern high security) CALG_CAMELLIA;
            return CALG_AES_256 as ALG_ID;
        }
        /* AES 128 */
        MBEDTLS_CIPHER_AES_128_ECB | MBEDTLS_CIPHER_AES_128_CBC | MBEDTLS_CIPHER_AES_128_CFB128 | MBEDTLS_CIPHER_AES_128_CTR
        | MBEDTLS_CIPHER_AES_128_GCM | MBEDTLS_CIPHER_AES_128_CCM => {
            return CALG_AES_128 as ALG_ID;
        }
        MBEDTLS_CIPHER_AES_192_ECB | MBEDTLS_CIPHER_AES_192_CBC | MBEDTLS_CIPHER_AES_192_CFB128 | MBEDTLS_CIPHER_AES_192_CTR
        | MBEDTLS_CIPHER_AES_192_GCM | MBEDTLS_CIPHER_AES_192_CCM => {
            return CALG_AES_192 as ALG_ID;
        }
        MBEDTLS_CIPHER_AES_256_ECB | MBEDTLS_CIPHER_AES_256_CBC | MBEDTLS_CIPHER_AES_256_CFB128 | MBEDTLS_CIPHER_AES_256_CTR
        | MBEDTLS_CIPHER_AES_256_GCM | MBEDTLS_CIPHER_AES_256_CCM => {
            return CALG_AES_256 as ALG_ID;
        }
        /* nothing to show? fall through */
        _ => {
            return 0 as ALG_ID;
        }
    }
}

unsafe extern "C" fn schannel_get_mac_algid(mut ciphersuite_id: ::core::ffi::c_int) -> ALG_ID {
    let mut cipher_suite: *const mbedtls_ssl_ciphersuite_t =
        mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);
    match (*cipher_suite).mac as ::core::ffi::c_int {
        MBEDTLS_MD_NONE => return 0 as ALG_ID,
        MBEDTLS_MD_MD5 => return CALG_MD5 as ALG_ID,
        MBEDTLS_MD_SHA1 => return CALG_SHA1 as ALG_ID,
        MBEDTLS_MD_SHA224 => return CALG_SHA as ALG_ID,
        MBEDTLS_MD_SHA256 => return CALG_SHA_256 as ALG_ID,
        MBEDTLS_MD_SHA384 => return CALG_SHA_384 as ALG_ID,
        MBEDTLS_MD_SHA512 => return CALG_SHA_512 as ALG_ID,
        MBEDTLS_MD_RIPEMD160 => {
            // there's no CALG_RIPEMD or CALG_RIPEMD160 defined in <wincrypt.h> yet
            return (ALG_CLASS_HASH | ALG_TYPE_ANY | ALG_SID_RIPEMD160)
                as ALG_ID;
        }
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/schannel/schannel_mbedtls.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"schannel_get_mac_algid\0" as *const u8
                        as *const ::core::ffi::c_char,
                    515 as ::core::ffi::c_int,
                    b"MBEDTLS schannel_get_mac_algid: unknown algorithm %d\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*cipher_suite).mac as ::core::ffi::c_int,
                );
            }
            return 0 as ALG_ID;
        }
    }
}

unsafe extern "C" fn schannel_get_kx_algid(mut ciphersuite_id: ::core::ffi::c_int) -> ALG_ID {
    let cipher_suite: *const mbedtls_ssl_ciphersuite_t = mbedtls_ssl_ciphersuite_from_id(ciphersuite_id);

    match (*cipher_suite).key_exchange as ::core::ffi::c_int {
        MBEDTLS_KEY_EXCHANGE_NONE | MBEDTLS_KEY_EXCHANGE_PSK => {
            /* the original implementation does not support    */
            return 0; /* any PSK, and does not define any `CALG_PSK` :)  */
        }
        MBEDTLS_KEY_EXCHANGE_RSA | MBEDTLS_KEY_EXCHANGE_RSA_PSK => {
            return CALG_RSA_KEYX;
        }
        MBEDTLS_KEY_EXCHANGE_DHE_RSA | MBEDTLS_KEY_EXCHANGE_DHE_PSK => {
            return CALG_DH_EPHEM;
        }
        MBEDTLS_KEY_EXCHANGE_ECDH_RSA | MBEDTLS_KEY_EXCHANGE_ECDH_ECDSA => {
            return CALG_ECDH;
        }
        MBEDTLS_KEY_EXCHANGE_ECDHE_RSA | MBEDTLS_KEY_EXCHANGE_ECDHE_ECDSA | MBEDTLS_KEY_EXCHANGE_ECDHE_PSK => {
            return CALG_ECDH_EPHEM;
        }
        _ => {
            return 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_get_session_cipher_block_size(
    session: schan_imp_session,
) -> ::core::ffi::c_uint {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;

    let ciphersuite: *const mbedtls_ssl_ciphersuite_t = mbedtls_ssl_ciphersuite_from_id(
        mbedtls_ssl_get_ciphersuite_id(mbedtls_ssl_get_ciphersuite(core::ptr::addr_of_mut!((*s).ssl))),
    );
    let cipher_info: *const mbedtls_cipher_info_t =
        mbedtls_cipher_info_from_type((*ciphersuite).cipher as mbedtls_cipher_type_t);

    let cipher_block_size: ::core::ffi::c_uint = if !cipher_info.is_null() {
        mbedtls_cipher_info_get_block_size(cipher_info) as ::core::ffi::c_uint
    } else {
        0
    };

    return cipher_block_size;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_get_max_message_size(session: schan_imp_session) -> ::core::ffi::c_uint {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let max_frag_len: ::core::ffi::c_uint = mbedtls_ssl_get_max_out_record_payload(&raw mut (*s).ssl) as ::core::ffi::c_uint;

    return max_frag_len;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_get_connection_info(
    mut session: schan_imp_session,
    mut info: *mut SecPkgContext_ConnectionInfo,
) -> SECURITY_STATUS {
    let mut s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let mut ciphersuite_id: ::core::ffi::c_int =
        mbedtls_ssl_get_ciphersuite_id(mbedtls_ssl_get_ciphersuite(core::ptr::addr_of_mut!((*s).ssl)));
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/schannel_mbedtls.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"schan_imp_get_connection_info\0" as *const u8
                as *const ::core::ffi::c_char,
            601 as ::core::ffi::c_int,
            b"MBEDTLS schan_imp_get_connection_info %p %p.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            session,
            info,
        );
    }
    (*info).dwProtocol = schannel_get_protocol(s);
    (*info).aiCipher = schannel_get_cipher_algid(ciphersuite_id);
    (*info).dwCipherStrength = schannel_get_cipher_key_size(ciphersuite_id) as DWORD;
    (*info).aiHash = schannel_get_mac_algid(ciphersuite_id);
    (*info).dwHashStrength = schannel_get_mac_key_size(ciphersuite_id) as DWORD;
    (*info).aiExch = schannel_get_kx_algid(ciphersuite_id);
    (*info).dwExchStrength = schannel_get_kx_key_size(s, ciphersuite_id) as DWORD;
    return SEC_E_OK;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_get_session_peer_certificate(
    mut session: schan_imp_session,
    mut store: HCERTSTORE,
    mut ret: *mut PCCERT_CONTEXT,
) -> SECURITY_STATUS {
    let mut s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let mut cert_context: PCCERT_CONTEXT = core::ptr::null_mut::<CERT_CONTEXT>();
    let mut next_cert: *const mbedtls_x509_crt = core::ptr::null::<mbedtls_x509_crt>();
    let mut peer_cert: *const mbedtls_x509_crt =
        mbedtls_ssl_get_peer_cert(core::ptr::addr_of_mut!((*s).ssl));
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/schannel_mbedtls.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"schan_imp_get_session_peer_certificate\0" as *const u8
                as *const core::ffi::c_char,
            623 as core::ffi::c_int,
            b"MBEDTLS schan_imp_get_session_peer_certificate %p %p %p %p.\n\0"
                as *const u8 as *const core::ffi::c_char,
            session,
            store,
            ret,
            if !ret.is_null() { *ret } else { core::ptr::null::<CERT_CONTEXT>() },
        );
    }
    if peer_cert.is_null() {
        return SEC_E_INTERNAL_ERROR;
    }
    next_cert = peer_cert;
    while !next_cert.is_null() {
        if CertAddEncodedCertificateToStore(
            store,
            X509_ASN_ENCODING as DWORD,
            (*next_cert).raw.p,
            (*next_cert).raw.len as DWORD,
            CERT_STORE_ADD_REPLACE_EXISTING as DWORD,
            if next_cert != peer_cert {
                core::ptr::null_mut::<PCCERT_CONTEXT>()
            } else {
                core::ptr::addr_of_mut!(cert_context)
            },
        ) == 0
        {
            if next_cert != peer_cert {
                CertFreeCertificateContext(cert_context);
            }
            return GetLastError() as SECURITY_STATUS;
        }
        next_cert = (*next_cert).next;
    }
    *ret = cert_context;
    return SEC_E_OK;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_send(session: schan_imp_session, buffer: *const ::core::ffi::c_void, length: *mut SIZE_T) -> SECURITY_STATUS {
    let s: *mut MBEDTLS_SESSION = session as *mut MBEDTLS_SESSION;
    let mut ret: ::core::ffi::c_int;

    ret = mbedtls_ssl_write(core::ptr::addr_of_mut!((*s).ssl), buffer as *mut ::core::ffi::c_uchar, *length);

    if ret >= 0
    {
        *length = ret as SIZE_T;
    }
    else if ROS_SCHAN_IS_BLOCKING(ret) != 0
    {
        *length = ROS_SCHAN_IS_BLOCKING_RETRIEVE(ret) as SIZE_T;

        if *length == 0
        {
            return SEC_I_CONTINUE_NEEDED;
        }
        else
        {
            return SEC_E_OK;
        }
    }
    else
    {
        ERR!("MBEDTLS schan_imp_send: mbedtls_ssl_write failed with -%x\n", -ret);
        return SEC_E_INTERNAL_ERROR;
    }

    return SEC_E_OK;
}

#[no_mangle]
pub unsafe extern "C" fn schan_imp_recv(session: schan_imp_session, buffer: *mut ::core::ffi::c_void, length: *mut SIZE_T) -> SECURITY_STATUS {
    let s: PMBEDTLS_SESSION = session as PMBEDTLS_SESSION;
    let mut ret: ::core::ffi::c_int;

    ret = mbedtls_ssl_read(core::ptr::addr_of_mut!((*s).ssl), buffer as *mut ::core::ffi::c_uchar, *length) as ::core::ffi::c_int;

    if ret >= 0 {
        *length = ret as SIZE_T;
    } else if ROS_SCHAN_IS_BLOCKING(ret) != 0 {
        *length = ROS_SCHAN_IS_BLOCKING_RETRIEVE(ret) as SIZE_T;

        if *length == 0 {
            return SEC_I_CONTINUE_NEEDED;
        } else {
            return SEC_E_OK;
        }
    } else if ret == MBEDTLS_ERR_SSL_PEER_CLOSE_NOTIFY {
        *length = 0 as SIZE_T;
        return SEC_E_OK;
    } else {
        ERR!("MBEDTLS schan_imp_recv: mbedtls_ssl_read failed with -%x\n", -ret);
        return SEC_E_INTERNAL_ERROR;
    }

    return SEC_E_OK;
}
#[no_mangle]
pub unsafe extern "C" fn schan_imp_allocate_certificate_credentials(mut c: *mut schan_credentials) -> BOOL {
    (*c).credentials = core::ptr::null_mut();
    return TRUE;
}

#[no_mangle]
pub unsafe extern "C" fn schan_imp_free_certificate_credentials(
    c: *mut schan_credentials,
) {
    // TRACE("MBEDTLS schan_imp_free_certificate_credentials %p %p %d\n", c, c->credentials, c->credential_use);
}

#[no_mangle]
pub unsafe extern "C" fn schan_imp_init() -> BOOL {
    // TRACE("Schannel MBEDTLS schan_imp_init\n");
    TRUE
}

#[no_mangle]
pub unsafe extern "C" fn schan_imp_deinit() {
    WARN!("Schannel MBEDTLS schan_imp_deinit\n");
}
