use crate::prelude::*;
use crate::rsaenh::handle::copy_handle;
use crate::rsaenh::handle::destroy_handle_table;
use crate::rsaenh::handle::init_handle_table;
use crate::rsaenh::handle::is_valid_handle;
use crate::rsaenh::handle::lookup_handle;
use crate::rsaenh::handle::new_object;
use crate::rsaenh::handle::release_handle;
use crate::rsaenh::implglue::decrypt_block_impl;
use crate::rsaenh::implglue::duplicate_key_impl;
use crate::rsaenh::implglue::encrypt_block_impl;
use crate::rsaenh::implglue::encrypt_stream_impl;
use crate::rsaenh::implglue::export_private_key_impl;
use crate::rsaenh::implglue::export_public_key_impl;
use crate::rsaenh::implglue::free_key_impl;
use crate::rsaenh::implglue::import_private_key_impl;
use crate::rsaenh::implglue::import_public_key_impl;
use crate::rsaenh::implglue::init_hash_impl;
use crate::rsaenh::implglue::new_key_impl;
use crate::rsaenh::implglue::setup_key_impl;
use crate::rsaenh::implglue::sign_hash_impl;
use crate::rsaenh::implglue::verify_signature_impl;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static MS_DEF_PROV_A: [::core::ffi::c_char; 43] = unsafe {
    ::core::mem::transmute::<[u8; 43], [::core::ffi::c_char; 43]>(
        *b"Microsoft Base Cryptographic Provider v1.0\0",
    )
};

pub static MS_ENHANCED_PROV_A: [::core::ffi::c_char; 47] = unsafe {
    ::core::mem::transmute::<[u8; 47], [::core::ffi::c_char; 47]>(
        *b"Microsoft Enhanced Cryptographic Provider v1.0\0",
    )
};

pub static MS_DEF_RSA_SCHANNEL_PROV_A: [::core::ffi::c_char; 46] = unsafe {
    ::core::mem::transmute::<[u8; 46], [::core::ffi::c_char; 46]>(
        *b"Microsoft RSA SChannel Cryptographic Provider\0",
    )
};

pub static MS_ENH_RSA_AES_PROV_A: [::core::ffi::c_char; 54] = unsafe {
    ::core::mem::transmute::<[u8; 54], [::core::ffi::c_char; 54]>(
        *b"Microsoft Enhanced RSA and AES Cryptographic Provider\0",
    )
};

pub static MS_ENH_RSA_AES_PROV_XP_A: [::core::ffi::c_char; 66] = unsafe {
    ::core::mem::transmute::<[u8; 66], [::core::ffi::c_char; 66]>(
        *b"Microsoft Enhanced RSA and AES Cryptographic Provider (Prototype)\0",
    )
};

pub static RSAENH_REGKEY: [::core::ffi::c_char; 28] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_char; 28]>(
        *b"Software\\Wine\\Crypto\\RSA\\%s\0",
    )
};

static mut aProvEnumAlgsEx: [[PROV_ENUMALGS_EX; 25]; 5] = unsafe {
    [
        [
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC2 as ALG_ID,
                dwDefaultLen: 40 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC4 as ALG_ID,
                dwDefaultLen: 40 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_DES as ALG_ID,
                dwDefaultLen: 56 as DWORD,
                dwMinLen: 56 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Data Encryption Standard (DES)\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA as ALG_ID,
                dwDefaultLen: 160 as DWORD,
                dwMinLen: 160 as DWORD,
                dwMaxLen: 160 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 30]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-1)\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 2 (MD2)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 4 (MD4)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD5 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 5 (MD5)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
                dwDefaultLen: 288 as DWORD,
                dwMinLen: 288 as DWORD,
                dwMaxLen: 288 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Authentication Code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_SIGN as ALG_ID,
                dwDefaultLen: 512 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_SIGN\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"RSA Signature\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_KEYX as ALG_ID,
                dwDefaultLen: 512 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 1024 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_KEYX\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Key Exchange\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_HMAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"HMAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Hugo's MAC (HMAC)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0 as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
        ],
        [
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_DES as ALG_ID,
                dwDefaultLen: 56 as DWORD,
                dwMinLen: 56 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Data Encryption Standard (DES)\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES_112 as ALG_ID,
                dwDefaultLen: 112 as DWORD,
                dwMinLen: 112 as DWORD,
                dwMaxLen: 112 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES TWO KEY\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 19]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Two Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES as ALG_ID,
                dwDefaultLen: 168 as DWORD,
                dwMinLen: 168 as DWORD,
                dwMaxLen: 168 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Three Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA as ALG_ID,
                dwDefaultLen: 160 as DWORD,
                dwMinLen: 160 as DWORD,
                dwMaxLen: 160 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 30]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-1)\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 2 (MD2)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 4 (MD4)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD5 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 5 (MD5)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
                dwDefaultLen: 288 as DWORD,
                dwMinLen: 288 as DWORD,
                dwMaxLen: 288 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Authentication Code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_SIGN as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_SIGN\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"RSA Signature\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_KEYX as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_KEYX\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Key Exchange\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_HMAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"HMAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Hugo's MAC (HMAC)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0 as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
        ],
        [
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_DES as ALG_ID,
                dwDefaultLen: 56 as DWORD,
                dwMinLen: 56 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Data Encryption Standard (DES)\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES_112 as ALG_ID,
                dwDefaultLen: 112 as DWORD,
                dwMinLen: 112 as DWORD,
                dwMaxLen: 112 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES TWO KEY\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 19]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Two Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES as ALG_ID,
                dwDefaultLen: 168 as DWORD,
                dwMinLen: 168 as DWORD,
                dwMaxLen: 168 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Three Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA as ALG_ID,
                dwDefaultLen: 160 as DWORD,
                dwMinLen: 160 as DWORD,
                dwMaxLen: 160 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 30]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-1)\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 2 (MD2)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 4 (MD4)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD5 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 5 (MD5)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
                dwDefaultLen: 288 as DWORD,
                dwMinLen: 288 as DWORD,
                dwMaxLen: 288 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Authentication Code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_SIGN as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_SIGN\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"RSA Signature\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_KEYX as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_KEYX\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Key Exchange\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_HMAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"HMAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Hugo's MAC (HMAC)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0 as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
        ],
        [
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: RSAENH_PCT1_SSL2_SSL3_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: RSAENH_PCT1_SSL2_SSL3_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_DES as ALG_ID,
                dwDefaultLen: 56 as DWORD,
                dwMinLen: 56 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: RSAENH_PCT1_SSL2_SSL3_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Data Encryption Standard (DES)\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES_112 as ALG_ID,
                dwDefaultLen: 112 as DWORD,
                dwMinLen: 112 as DWORD,
                dwMaxLen: 112 as DWORD,
                dwProtocols: RSAENH_PCT1_SSL2_SSL3_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES TWO KEY\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 19]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Two Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES as ALG_ID,
                dwDefaultLen: 168 as DWORD,
                dwMinLen: 168 as DWORD,
                dwMaxLen: 168 as DWORD,
                dwProtocols: RSAENH_PCT1_SSL2_SSL3_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Three Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA as ALG_ID,
                dwDefaultLen: 160 as DWORD,
                dwMinLen: 160 as DWORD,
                dwMaxLen: 160 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | RSAENH_PCT1_SSL2_SSL3_TLS1) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 30]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-1)\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD5 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | RSAENH_PCT1_SSL2_SSL3_TLS1) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 5 (MD5)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
                dwDefaultLen: 288 as DWORD,
                dwMinLen: 288 as DWORD,
                dwMaxLen: 288 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Authentication Code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_SIGN as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | RSAENH_PCT1_SSL2_SSL3_TLS1) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_SIGN\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"RSA Signature\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_KEYX as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | RSAENH_PCT1_SSL2_SSL3_TLS1) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_KEYX\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Key Exchange\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_HMAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"HMAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Hugo's MAC (HMAC)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_PCT1_MASTER as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_PCT1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"PCT1 MASTER\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"PCT1 Master\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL2_MASTER as ALG_ID,
                dwDefaultLen: 40 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 192 as DWORD,
                dwProtocols: CRYPT_FLAG_SSL2 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL2 MASTER\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL2 Master\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_MASTER as ALG_ID,
                dwDefaultLen: 384 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 384 as DWORD,
                dwProtocols: CRYPT_FLAG_SSL3 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 MASTER\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 Master\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_TLS1_MASTER as ALG_ID,
                dwDefaultLen: 384 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 384 as DWORD,
                dwProtocols: CRYPT_FLAG_TLS1 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"TLS1 MASTER\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"TLS1 Master\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SCHANNEL_MASTER_HASH as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: -(1 as ::core::ffi::c_int) as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SCH MASTER HASH\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"SChannel Master Hash\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SCHANNEL_MAC_KEY as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: -(1 as ::core::ffi::c_int) as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SCH MAC KEY\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"SChannel MAC Key\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SCHANNEL_ENC_KEY as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: -(1 as ::core::ffi::c_int) as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SCH ENC KEY\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"SChannel Encryption Key\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_TLS1PRF as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: -(1 as ::core::ffi::c_int) as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"TLS1 PRF\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"TLS1 Pseudo Random Function\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0 as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
        ],
        [
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RC4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 40 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Data Security's RC4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_DES as ALG_ID,
                dwDefaultLen: 56 as DWORD,
                dwMinLen: 56 as DWORD,
                dwMaxLen: 56 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Data Encryption Standard (DES)\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES_112 as ALG_ID,
                dwDefaultLen: 112 as DWORD,
                dwMinLen: 112 as DWORD,
                dwMaxLen: 112 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES TWO KEY\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 19]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Two Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_3DES as ALG_ID,
                dwDefaultLen: 168 as DWORD,
                dwMinLen: 168 as DWORD,
                dwMaxLen: 168 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"3DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Three Key Triple DES\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_AES_128 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"AES-128\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 39]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Advanced Encryption Standard (AES-128)\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_AES_192 as ALG_ID,
                dwDefaultLen: 192 as DWORD,
                dwMinLen: 192 as DWORD,
                dwMaxLen: 192 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"AES-192\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 39]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Advanced Encryption Standard (AES-192)\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_AES_256 as ALG_ID,
                dwDefaultLen: 256 as DWORD,
                dwMinLen: 256 as DWORD,
                dwMaxLen: 256 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"AES-256\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 39]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Advanced Encryption Standard (AES-256)\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA as ALG_ID,
                dwDefaultLen: 160 as DWORD,
                dwMinLen: 160 as DWORD,
                dwMaxLen: 160 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 30]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-1)\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA_256 as ALG_ID,
                dwDefaultLen: 256 as DWORD,
                dwMinLen: 256 as DWORD,
                dwMaxLen: 256 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-256\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-256)\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA_384 as ALG_ID,
                dwDefaultLen: 384 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 384 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-384\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-384)\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SHA_512 as ALG_ID,
                dwDefaultLen: 512 as DWORD,
                dwMinLen: 512 as DWORD,
                dwMaxLen: 512 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SHA-512\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Secure Hash Algorithm (SHA-512)\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD2 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 2 (MD2)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD4 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 4 (MD4)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MD5 as ALG_ID,
                dwDefaultLen: 128 as DWORD,
                dwMinLen: 128 as DWORD,
                dwMaxLen: 128 as DWORD,
                dwProtocols: CRYPT_FLAG_SIGNING as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 23]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Digest 5 (MD5)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
                dwDefaultLen: 288 as DWORD,
                dwMinLen: 288 as DWORD,
                dwMaxLen: 288 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"SSL3 SHAMD5\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_MAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"MAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Message Authentication Code\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_SIGN as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_SIGN\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"RSA Signature\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_RSA_KEYX as ALG_ID,
                dwDefaultLen: 1024 as DWORD,
                dwMinLen: 384 as DWORD,
                dwMaxLen: 16384 as DWORD,
                dwProtocols: (CRYPT_FLAG_SIGNING | CRYPT_FLAG_IPSEC) as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"RSA_KEYX\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"RSA Key Exchange\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: CALG_HMAC as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"HMAC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(*b"Hugo's MAC (HMAC)\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0 as ALG_ID,
                dwDefaultLen: 0 as DWORD,
                dwMinLen: 0 as DWORD,
                dwMaxLen: 0 as DWORD,
                dwProtocols: 0 as DWORD,
                dwNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as DWORD,
                szName: ::core::mem::transmute::<
                    [u8; 20],
                    [CHAR; 20],
                >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                dwLongNameLen: ::core::mem::size_of::<[::core::ffi::c_char; 1]>()
                    as DWORD,
                szLongName: ::core::mem::transmute::<
                    [u8; 40],
                    [CHAR; 40],
                >(
                    *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
                ),
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
            _PROV_ENUMALGS_EX {
                aiAlgid: 0,
                dwDefaultLen: 0,
                dwMinLen: 0,
                dwMaxLen: 0,
                dwProtocols: 0,
                dwNameLen: 0,
                szName: [0; 20],
                dwLongNameLen: 0,
                szLongName: [0; 40],
            },
        ],
    ]
};

static mut handle_table: handle_table = handle_table {
    iEntries: 0,
    iFirstFree: 0,
    paEntries: ::core::ptr::null::<handle_table_entry>() as *mut handle_table_entry,
    mutex: _RTL_CRITICAL_SECTION {
        DebugInfo: ::core::ptr::null::<_RTL_CRITICAL_SECTION_DEBUG>()
            as *mut _RTL_CRITICAL_SECTION_DEBUG,
        LockCount: 0,
        RecursionCount: 0,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0,
    },
};

// WINE_DEFAULT_DEBUG_CHANNEL(crypt): debug channel macro, handled by the crate's DPRINT/WARN/ERR macros.
// S(s) and RSAENH_MIN(a,b) are function-like macros and are inlined by the functions.

pub const RSAENH_MAGIC_KEY: u32 = 0x73620457;

pub const RSAENH_MAX_KEY_SIZE: usize = 64;

pub const RSAENH_MAX_BLOCK_SIZE: usize = 24;

pub const RSAENH_KEYSTATE_IDLE: u32 = 0;

pub const RSAENH_KEYSTATE_ENCRYPTING: u32 = 1;

pub const RSAENH_KEYSTATE_MASTERKEY: u32 = 2;

pub const RSAENH_MAGIC_HASH: u32 = 0x85938417;

pub const RSAENH_HASHSTATE_HASHING: u32 = 1;

pub const RSAENH_HASHSTATE_FINISHED: u32 = 2;

// Defined in the rsaenh header (not in this preamble); needed by CRYPTHASH.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _RSAENH_TLS1PRF_PARAMS {
    pub blobLabel: CRYPT_DATA_BLOB,
    pub blobSeed: CRYPT_DATA_BLOB,
}
pub type RSAENH_TLS1PRF_PARAMS = _RSAENH_TLS1PRF_PARAMS;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagCRYPTHASH {
    pub header: OBJECTHDR,
    pub aiAlgid: ALG_ID,
    pub hKey: HCRYPTKEY,
    pub hProv: HCRYPTPROV,
    pub dwHashSize: DWORD,
    pub dwState: DWORD,
    pub hash: hash,
    pub abHashValue: [BYTE; (RSAENH_MAX_HASH_SIZE as _)],
    pub pHMACInfo: PHMAC_INFO,
    pub tpPRFParams: RSAENH_TLS1PRF_PARAMS,
    pub buffered_hash_bytes: DWORD,
    pub key_alg_id: ALG_ID,
    pub key_context: KEY_CONTEXT,
    pub abChainVector: [BYTE; RSAENH_MAX_BLOCK_SIZE],
}
pub type CRYPTHASH = tagCRYPTHASH;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _RSAENH_SCHANNEL_INFO {
    pub saEncAlg: SCHANNEL_ALG,
    pub saMACAlg: SCHANNEL_ALG,
    pub blobClientRandom: CRYPT_DATA_BLOB,
    pub blobServerRandom: CRYPT_DATA_BLOB,
}
pub type RSAENH_SCHANNEL_INFO = _RSAENH_SCHANNEL_INFO;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagCRYPTKEY {
    pub header: OBJECTHDR,
    pub aiAlgid: ALG_ID,
    pub hProv: HCRYPTPROV,
    pub dwMode: DWORD,
    pub dwModeBits: DWORD,
    pub dwPermissions: DWORD,
    pub dwKeyLen: DWORD,
    pub dwEffectiveKeyLen: DWORD,
    pub dwSaltLen: DWORD,
    pub dwBlockLen: DWORD,
    pub dwState: DWORD,
    pub context: KEY_CONTEXT,
    pub abKeyValue: [BYTE; RSAENH_MAX_KEY_SIZE],
    pub abInitVector: [BYTE; RSAENH_MAX_BLOCK_SIZE],
    pub abChainVector: [BYTE; RSAENH_MAX_BLOCK_SIZE],
    pub siSChannelInfo: RSAENH_SCHANNEL_INFO,
    pub blobHmacKey: CRYPT_DATA_BLOB,
}
pub type CRYPTKEY = tagCRYPTKEY;

pub const RSAENH_PERSONALITY_BASE: u32 = 0;

pub const RSAENH_PERSONALITY_STRONG: u32 = 1;

pub const RSAENH_PERSONALITY_ENHANCED: u32 = 2;

pub const RSAENH_PERSONALITY_SCHANNEL: u32 = 3;

pub const RSAENH_PERSONALITY_AES: u32 = 4;

pub const RSAENH_MAGIC_CONTAINER: u32 = 0x26384993;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagKEYCONTAINER {
    pub header: OBJECTHDR,
    pub dwFlags: DWORD,
    pub dwPersonality: DWORD,
    pub dwEnumAlgsCtr: DWORD,
    pub dwEnumContainersCtr: DWORD,
    pub szName: [CHAR; MAX_PATH as usize],
    pub szProvName: [CHAR; MAX_PATH as usize],
    pub hKeyExchangeKeyPair: HCRYPTKEY,
    pub hSignatureKeyPair: HCRYPTKEY,
}
pub type KEYCONTAINER = tagKEYCONTAINER;

pub const RSAENH_HMAC_DEF_IPAD_CHAR: u32 = 0x36;

pub const RSAENH_HMAC_DEF_OPAD_CHAR: u32 = 0x5c;

pub const RSAENH_HMAC_DEF_PAD_LEN: u32 = 64;

pub const RSAENH_HMAC_BLOCK_LEN: u32 = 64;

pub const RSAENH_DES_EFFECTIVE_KEYLEN: u32 = 56;

pub const RSAENH_DES_STORAGE_KEYLEN: u32 = 64;

pub const RSAENH_3DES112_EFFECTIVE_KEYLEN: u32 = 112;

pub const RSAENH_3DES112_STORAGE_KEYLEN: u32 = 128;

pub const RSAENH_3DES_EFFECTIVE_KEYLEN: u32 = 168;

pub const RSAENH_3DES_STORAGE_KEYLEN: u32 = 192;

pub const RSAENH_MAGIC_RSA2: u32 = 0x32415352;

pub const RSAENH_MAGIC_RSA1: u32 = 0x31415352;

pub const RSAENH_PKC_BLOCKTYPE: u32 = 0x02;

pub const RSAENH_SSL3_VERSION_MAJOR: u32 = 3;

pub const RSAENH_SSL3_VERSION_MINOR: u32 = 0;

pub const RSAENH_TLS1_VERSION_MAJOR: u32 = 3;

pub const RSAENH_TLS1_VERSION_MINOR: u32 = 1;

pub const RSAENH_MAX_ENUMALGS: u32 = 24;

// CRYPT_FLAG_PCT1 | CRYPT_FLAG_SSL2 | CRYPT_FLAG_SSL3 | CRYPT_FLAG_TLS1
// (wincrypt.h values: PCT1=0x1, SSL2=0x2, SSL3=0x4, TLS1=0x8)
pub const RSAENH_PCT1_SSL2_SSL3_TLS1: u32 = 0x1 | 0x2 | 0x4 | 0x8;

// static struct handle_table handle_table;

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hInstance: HINSTANCE,
    fdwReason: DWORD,
    reserved: PVOID,
) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstance);
            init_handle_table(core::ptr::addr_of_mut!(handle_table));
            crate::rsaenh::implglue::SymCryptInit();
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
                // fall through to return
            } else {
                destroy_handle_table(core::ptr::addr_of_mut!(handle_table));
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

unsafe extern "C" fn copy_param(
    pbBuffer: *mut BYTE,
    pdwBufferSize: *mut DWORD,
    pbParam: *const BYTE,
    dwParamSize: DWORD,
) -> BOOL {
    if !pbBuffer.is_null() {
        if dwParamSize > *pdwBufferSize {
            SetLastError(ERROR_MORE_DATA);
            *pdwBufferSize = dwParamSize;
            return (FALSE) as BOOL;
        }
        memcpy((pbBuffer).cast(), (pbParam).cast(), dwParamSize as usize);
    }
    *pdwBufferSize = dwParamSize;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_key_container(hProv: HCRYPTPROV) -> *mut KEYCONTAINER {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut();
    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER as DWORD,
        core::ptr::addr_of_mut!(pKeyContainer) as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError(NTE_BAD_UID as DWORD);
        return core::ptr::null_mut();
    }
    return pKeyContainer;
}

unsafe extern "C" fn get_algid_info(hProv: HCRYPTPROV, algid: ALG_ID) -> *const PROV_ENUMALGS_EX {
    let mut iterator: *const PROV_ENUMALGS_EX = core::ptr::null::<PROV_ENUMALGS_EX>();
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut::<KEYCONTAINER>();

    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return core::ptr::null::<PROV_ENUMALGS_EX>();
    }

    // C: aProvEnumAlgsEx[personality] is a ROW of the 2-D table. Offsetting an
    // element pointer by `personality` landed inside row 0 (Base provider), so
    // every non-Base personality looked up the wrong algorithm list.
    iterator = (&raw const aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize])
        .cast::<PROV_ENUMALGS_EX>();
    while (*iterator).aiAlgid != 0 {
        if (*iterator).aiAlgid == algid {
            return iterator;
        }
        iterator = iterator.offset(1);
    }

    SetLastError((NTE_BAD_ALGID) as DWORD);
    return core::ptr::null::<PROV_ENUMALGS_EX>();
}

unsafe extern "C" fn copy_data_blob(dst: PCRYPT_DATA_BLOB, src: PCRYPT_DATA_BLOB) -> BOOL {
    (*dst).pbData = malloc((*src).cbData as size_t) as *mut BYTE;
    if (*dst).pbData.is_null() {
        SetLastError(NTE_NO_MEMORY as DWORD);
        return (FALSE) as BOOL;
    }
    (*dst).cbData = (*src).cbData;
    memcpy(
        (*dst).pbData as *mut ::core::ffi::c_void,
        (*src).pbData as *const ::core::ffi::c_void,
        (*src).cbData as size_t,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn concat_data_blobs(
    dst: PCRYPT_DATA_BLOB,
    src1: PCRYPT_DATA_BLOB,
    src2: PCRYPT_DATA_BLOB,
) -> BOOL {
    (*dst).cbData = (*src1).cbData.wrapping_add((*src2).cbData);
    (*dst).pbData = malloc((*dst).cbData as size_t) as *mut BYTE;
    if (*dst).pbData.is_null() {
        SetLastError(NTE_NO_MEMORY as DWORD);
        return (FALSE) as BOOL;
    }
    memcpy(
        (*dst).pbData as *mut ::core::ffi::c_void,
        (*src1).pbData as *const ::core::ffi::c_void,
        (*src1).cbData as size_t,
    );
    memcpy(
        (*dst).pbData.offset((*src1).cbData as isize) as *mut ::core::ffi::c_void,
        (*src2).pbData as *const ::core::ffi::c_void,
        (*src2).cbData as size_t,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn free_data_blob(pBlob: PCRYPT_DATA_BLOB) {
    free((*pBlob).pbData as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn init_data_blob(pBlob: PCRYPT_DATA_BLOB) {
    (*pBlob).pbData = core::ptr::null_mut();
    (*pBlob).cbData = 0;
}
#[no_mangle]
pub unsafe extern "C" fn block_encrypt(
    key: *mut CRYPTKEY,
    data: *mut BYTE,
    data_len: *mut DWORD,
    buf_len: DWORD,
    final_: BOOL,
    context: *mut KEY_CONTEXT,
    chain_vector: *mut BYTE,
) -> BOOL {
    let mut in_: *mut BYTE = core::ptr::null_mut();
    let mut out: [BYTE; RSAENH_MAX_BLOCK_SIZE] = [0; RSAENH_MAX_BLOCK_SIZE];
    let mut o: [BYTE; RSAENH_MAX_BLOCK_SIZE] = [0; RSAENH_MAX_BLOCK_SIZE];
    let mut encrypted_len: u32;
    let mut i: u32;
    let mut j: u32;
    let mut k: u32;

    if final_ == 0 && (*data_len) % (*key).dwBlockLen != 0 {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    encrypted_len =
        ((*data_len) / (*key).dwBlockLen + (if final_ != 0 { 1 } else { 0 })) * (*key).dwBlockLen;

    if data.is_null() {
        *data_len = encrypted_len;
        return (TRUE) as BOOL;
    }
    if encrypted_len > buf_len {
        *data_len = encrypted_len;
        SetLastError(ERROR_MORE_DATA);
        return (FALSE) as BOOL;
    }

    /* Pad final block with length bytes */
    i = *data_len;
    while i < encrypted_len {
        *data.offset(i as isize) = (encrypted_len - *data_len) as BYTE;
        i += 1;
    }
    *data_len = encrypted_len;

    i = 0;
    in_ = data;
    while i < *data_len {
        match (*key).dwMode {
            CRYPT_MODE_ECB => {
                encrypt_block_impl((*key).aiAlgid, context, in_, out.as_mut_ptr());
            }
            CRYPT_MODE_CBC => {
                j = 0;
                while j < (*key).dwBlockLen {
                    *in_.offset(j as isize) ^= *chain_vector.offset(j as isize);
                    j += 1;
                }
                encrypt_block_impl((*key).aiAlgid, context, in_, out.as_mut_ptr());
                memcpy(
                    (chain_vector).cast(),
                    (out.as_ptr()).cast(),
                    ((*key).dwBlockLen) as _,
                );
            }
            CRYPT_MODE_CFB => {
                j = 0;
                while j < (*key).dwBlockLen {
                    encrypt_block_impl((*key).aiAlgid, context, chain_vector, o.as_mut_ptr());
                    out[j as usize] = *in_.offset(j as isize) ^ o[0];
                    k = 0;
                    while k < (*key).dwBlockLen - 1 {
                        *chain_vector.offset(k as isize) = *chain_vector.offset((k + 1) as isize);
                        k += 1;
                    }
                    *chain_vector.offset(k as isize) = out[j as usize];
                    j += 1;
                }
            }
            _ => {
                SetLastError((NTE_BAD_ALGID) as DWORD);
                return (FALSE) as BOOL;
            }
        }
        memcpy(
            (in_).cast(),
            (out.as_ptr()).cast(),
            ((*key).dwBlockLen) as _,
        );
        i += (*key).dwBlockLen;
        in_ = in_.offset((*key).dwBlockLen as isize);
    }
    (TRUE as i32)
}

unsafe extern "C" fn free_hmac_info(hmac_info: PHMAC_INFO) {
    if hmac_info.is_null() {
        return;
    }
    free((*hmac_info).pbInnerString as *mut ::core::ffi::c_void);
    free((*hmac_info).pbOuterString as *mut ::core::ffi::c_void);
    free(hmac_info as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn copy_hmac_info(
    dst: *mut PHMAC_INFO,
    src: *const HMAC_INFO,
    block_len: DWORD,
) -> BOOL {
    if src.is_null() {
        return (FALSE) as BOOL;
    }
    *dst = malloc(core::mem::size_of::<HMAC_INFO>() as size_t) as PHMAC_INFO;
    if (*dst).is_null() {
        return (FALSE) as BOOL;
    }
    **dst = *src;
    (**dst).pbInnerString = core::ptr::null_mut();
    (**dst).pbOuterString = core::ptr::null_mut();
    if (**dst).cbInnerString == 0 {
        (**dst).cbInnerString = block_len;
    }
    (**dst).pbInnerString = malloc((**dst).cbInnerString as size_t) as *mut BYTE;
    if (**dst).pbInnerString.is_null() {
        free_hmac_info(*dst);
        return (FALSE) as BOOL;
    }
    if (*src).cbInnerString != 0 {
        memcpy(
            (**dst).pbInnerString as *mut core::ffi::c_void,
            (*src).pbInnerString as *const core::ffi::c_void,
            (*src).cbInnerString as size_t,
        );
    } else {
        memset(
            (**dst).pbInnerString as *mut core::ffi::c_void,
            (RSAENH_HMAC_DEF_IPAD_CHAR as i32),
            block_len as size_t,
        );
    }
    if (**dst).cbOuterString == 0 {
        (**dst).cbOuterString = block_len;
    }
    (**dst).pbOuterString = malloc((**dst).cbOuterString as size_t) as *mut BYTE;
    if (**dst).pbOuterString.is_null() {
        free_hmac_info(*dst);
        return (FALSE) as BOOL;
    }
    if (*src).cbOuterString != 0 {
        memcpy(
            (**dst).pbOuterString as *mut core::ffi::c_void,
            (*src).pbOuterString as *const core::ffi::c_void,
            (*src).cbOuterString as size_t,
        );
    } else {
        memset(
            (**dst).pbOuterString as *mut core::ffi::c_void,
            (RSAENH_HMAC_DEF_OPAD_CHAR as i32),
            block_len as size_t,
        );
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn destroy_hash(pObject: *mut OBJECTHDR) {
    let pCryptHash: *mut CRYPTHASH = pObject as *mut CRYPTHASH;
    free_hmac_info((*pCryptHash).pHMACInfo);
    free_data_blob(&raw mut (*pCryptHash).tpPRFParams.blobLabel);
    free_data_blob(&raw mut (*pCryptHash).tpPRFParams.blobSeed);
    if (*pCryptHash).aiAlgid == CALG_MAC {
        free_key_impl((*pCryptHash).key_alg_id, &raw mut (*pCryptHash).key_context);
    }
    free(pCryptHash as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn init_hash(pCryptHash: *mut CRYPTHASH) -> BOOL {
    let mut dwLen: DWORD = 0;
    match (*pCryptHash).aiAlgid {
        CALG_HMAC => {
            if !(*pCryptHash).pHMACInfo.is_null() {
                init_hash_impl(
                    (*(*pCryptHash).pHMACInfo).HashAlgid,
                    &raw mut (*pCryptHash).hash,
                );
                if (*pCryptHash).hash.desc.is_null() {
                    SetLastError((NTE_BAD_ALGID) as DWORD);
                    return (FALSE) as BOOL;
                }
                (*pCryptHash).dwHashSize = hash_len_impl(&raw mut (*pCryptHash).hash);
                update_hash_impl(
                    &raw mut (*pCryptHash).hash,
                    (*(*pCryptHash).pHMACInfo).pbInnerString,
                    (*(*pCryptHash).pHMACInfo).cbInnerString,
                );
            }
            return (TRUE) as BOOL;
        }
        CALG_MAC => {
            dwLen = ::core::mem::size_of::<DWORD>() as DWORD;
            RSAENH_CPGetKeyParam(
                (*pCryptHash).hProv,
                (*pCryptHash).hKey,
                KP_BLOCKLEN,
                &raw mut (*pCryptHash).dwHashSize as *mut BYTE,
                &raw mut dwLen,
                0,
            );
            (*pCryptHash).dwHashSize >>= 3;
            return (TRUE) as BOOL;
        }
        _ => return init_hash_impl((*pCryptHash).aiAlgid, &raw mut (*pCryptHash).hash),
    }
}

unsafe extern "C" fn update_hash(
    pCryptHash: *mut CRYPTHASH,
    pbData: *const BYTE,
    dwDataLen: DWORD,
) {
    let mut pbData = pbData;
    let mut dwDataLen = dwDataLen;
    let mut key: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    let mut pbTemp: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut len: DWORD = 0;

    match (*pCryptHash).aiAlgid {
        CALG_HMAC => {
            if !(*pCryptHash).pHMACInfo.is_null() {
                update_hash_impl(&raw mut (*pCryptHash).hash, pbData, dwDataLen);
            }
        }
        CALG_MAC => {
            if lookup_handle(
                &raw mut handle_table,
                (*pCryptHash).hKey,
                RSAENH_MAGIC_KEY,
                &raw mut key as *mut *mut OBJECTHDR,
            ) == 0
            {
                return;
            }
            if (*pCryptHash).buffered_hash_bytes != 0 {
                len = min!(
                    (*pCryptHash).dwHashSize - (*pCryptHash).buffered_hash_bytes,
                    dwDataLen,
                );
                memcpy(
                    ((&raw mut (*pCryptHash).abHashValue as *mut BYTE)
                        .offset((*pCryptHash).buffered_hash_bytes as isize))
                    .cast(),
                    (pbData).cast(),
                    (len) as _,
                );
                pbData = pbData.offset(len as isize);
                dwDataLen -= len;
                (*pCryptHash).buffered_hash_bytes += len;
                if (*pCryptHash).buffered_hash_bytes < (*pCryptHash).dwHashSize {
                    return;
                }
                (*pCryptHash).buffered_hash_bytes = 0;
                len = (*pCryptHash).dwHashSize;
                if block_encrypt(
                    key,
                    &raw mut (*pCryptHash).abHashValue as *mut BYTE,
                    &raw mut len,
                    len,
                    (FALSE) as BOOL,
                    &raw mut (*pCryptHash).key_context,
                    &raw mut (*pCryptHash).abChainVector as *mut BYTE,
                ) == 0
                {
                    return;
                }
            }
            len = dwDataLen - dwDataLen % (*pCryptHash).dwHashSize;
            if len != 0 {
                pbTemp = malloc(len as usize) as *mut BYTE;
                if pbTemp.is_null() {
                    ERR!("No memory.\n");
                    return;
                }
                memcpy(pbTemp as *mut _, pbData as *const _, len as usize);
                pbData = pbData.offset(len as isize);
                dwDataLen -= len;
                if block_encrypt(
                    key,
                    pbTemp,
                    &raw mut len,
                    len,
                    (FALSE) as BOOL,
                    &raw mut (*pCryptHash).key_context,
                    &raw mut (*pCryptHash).abChainVector as *mut BYTE,
                ) == 0
                {
                    return;
                }
                free(pbTemp as *mut _);
            }
            if dwDataLen != 0 {
                memcpy(
                    &raw mut (*pCryptHash).abHashValue as *mut BYTE as *mut _,
                    pbData as *const _,
                    dwDataLen as usize,
                );
                (*pCryptHash).buffered_hash_bytes = dwDataLen;
            }
        }
        _ => {
            update_hash_impl(&raw mut (*pCryptHash).hash, pbData, dwDataLen);
        }
    }
}

unsafe extern "C" fn finalize_hash(mut pCryptHash: *mut CRYPTHASH) {
    let mut dwDataLen: DWORD = 0;
    let mut key: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    match (*pCryptHash).aiAlgid {
        CALG_HMAC => {
            if !(*pCryptHash).pHMACInfo.is_null() {
                let mut abHashValue: [BYTE; (RSAENH_MAX_HASH_SIZE as _)] =
                    [0; (RSAENH_MAX_HASH_SIZE as _)];

                finalize_hash_impl(
                    &raw mut (*pCryptHash).hash,
                    &raw mut (*pCryptHash).abHashValue as *mut BYTE,
                    (*pCryptHash).dwHashSize,
                );
                memcpy(
                    &raw mut abHashValue as *mut BYTE as *mut core::ffi::c_void,
                    &raw mut (*pCryptHash).abHashValue as *mut BYTE as *const core::ffi::c_void,
                    (*pCryptHash).dwHashSize as size_t,
                );
                init_hash_impl(
                    (*(*pCryptHash).pHMACInfo).HashAlgid,
                    &raw mut (*pCryptHash).hash,
                );
                update_hash_impl(
                    &raw mut (*pCryptHash).hash,
                    (*(*pCryptHash).pHMACInfo).pbOuterString,
                    (*(*pCryptHash).pHMACInfo).cbOuterString,
                );
                update_hash_impl(
                    &raw mut (*pCryptHash).hash,
                    &raw mut abHashValue as *mut BYTE,
                    (*pCryptHash).dwHashSize,
                );
                finalize_hash_impl(
                    &raw mut (*pCryptHash).hash,
                    &raw mut (*pCryptHash).abHashValue as *mut BYTE,
                    (*pCryptHash).dwHashSize,
                );
                memset(
                    &raw mut (*pCryptHash).hash as *mut core::ffi::c_void,
                    0 as core::ffi::c_int,
                    core::mem::size_of::<hash>() as size_t,
                );
            }
        }
        CALG_MAC => {
            if lookup_handle(
                &raw mut handle_table,
                (*pCryptHash).hKey,
                RSAENH_MAGIC_KEY as DWORD,
                &raw mut key as *mut *mut OBJECTHDR,
            ) == 0
            {
                return;
            }
            dwDataLen = (*pCryptHash).buffered_hash_bytes;
            if block_encrypt(
                key,
                &raw mut (*pCryptHash).abHashValue as *mut BYTE,
                &raw mut dwDataLen,
                (*pCryptHash).dwHashSize,
                TRUE as BOOL,
                &raw mut (*pCryptHash).key_context,
                &raw mut (*pCryptHash).abChainVector as *mut BYTE,
            ) == 0
            {
                FIXME!("block_encrypt failed.\n");
            }
            // break
        }
        _ => {
            finalize_hash_impl(
                &raw mut (*pCryptHash).hash,
                &raw mut (*pCryptHash).abHashValue as *mut BYTE,
                (*pCryptHash).dwHashSize,
            );
            memset(
                &raw mut (*pCryptHash).hash as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<hash>() as size_t,
            );
        }
    }
}

unsafe extern "C" fn destroy_key(pObject: *mut OBJECTHDR) {
    let pCryptKey: *mut CRYPTKEY = pObject as *mut CRYPTKEY;
    free_key_impl(
        (*pCryptKey).aiAlgid,
        core::ptr::addr_of_mut!((*pCryptKey).context),
    );
    free_data_blob(core::ptr::addr_of_mut!(
        (*pCryptKey).siSChannelInfo.blobClientRandom
    ));
    free_data_blob(core::ptr::addr_of_mut!(
        (*pCryptKey).siSChannelInfo.blobServerRandom
    ));
    free_data_blob(core::ptr::addr_of_mut!((*pCryptKey).blobHmacKey));
    free(pCryptKey as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn setup_key(pCryptKey: *mut CRYPTKEY) {
    (*pCryptKey).dwState = RSAENH_KEYSTATE_IDLE;
    memcpy(
        core::ptr::addr_of_mut!((*pCryptKey).abChainVector) as *mut ::core::ffi::c_void,
        core::ptr::addr_of!((*pCryptKey).abInitVector) as *const ::core::ffi::c_void,
        core::mem::size_of::<[BYTE; 24]>(),
    );
    setup_key_impl(
        (*pCryptKey).aiAlgid,
        core::ptr::addr_of_mut!((*pCryptKey).context),
        (*pCryptKey).dwKeyLen,
        (*pCryptKey).dwEffectiveKeyLen,
        (*pCryptKey).dwSaltLen,
        core::ptr::addr_of_mut!((*pCryptKey).abKeyValue) as *mut BYTE,
    );
}

unsafe extern "C" fn alloc_key(
    hprov: HCRYPTPROV,
    alg_id: ALG_ID,
    flags: DWORD,
    key_len: DWORD,
    ret_key: *mut *mut CRYPTKEY,
) -> HCRYPTKEY {
    let key_container: *mut KEYCONTAINER = get_key_container(hprov);
    let mut hkey: HCRYPTKEY = 0;
    let mut key: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();

    hkey = new_object(
        core::ptr::addr_of_mut!(handle_table),
        core::mem::size_of::<CRYPTKEY>() as size_t,
        RSAENH_MAGIC_KEY,
        Some(destroy_key as unsafe extern "C" fn(*mut OBJECTHDR) -> ()),
        core::ptr::addr_of_mut!(key) as *mut *mut OBJECTHDR,
    );
    if hkey == INVALID_HANDLE_VALUE as HCRYPTKEY {
        return hkey;
    }

    (*key).aiAlgid = alg_id;
    (*key).hProv = hprov;
    (*key).dwModeBits = 0 as DWORD;
    (*key).dwPermissions =
        (CRYPT_ENCRYPT | CRYPT_DECRYPT | CRYPT_READ | CRYPT_WRITE | CRYPT_MAC) as DWORD;
    if flags & CRYPT_EXPORTABLE as DWORD != 0 {
        (*key).dwPermissions |= CRYPT_EXPORT as DWORD;
    }
    (*key).dwKeyLen = key_len >> 3;
    (*key).dwEffectiveKeyLen = 0 as DWORD;

    /*
     * For compatibility reasons a 40 bit key on the Enhanced
     * provider will not have salt
     */
    if (*key_container).dwPersonality == RSAENH_PERSONALITY_ENHANCED as DWORD
        && (alg_id == CALG_RC2 as ALG_ID || alg_id == CALG_RC4 as ALG_ID)
        && (flags & CRYPT_CREATE_SALT as DWORD) != 0
        && key_len == 40 as DWORD
    {
        (*key).dwSaltLen = 0 as DWORD;
    } else if (flags & CRYPT_CREATE_SALT as DWORD) != 0
        || (key_len == 40 as DWORD && (flags & CRYPT_NO_SALT as DWORD) == 0)
    {
        (*key).dwSaltLen = (16 as DWORD).wrapping_sub((*key).dwKeyLen); /*FIXME*/
    } else {
        (*key).dwSaltLen = 0 as DWORD;
    }

    memset(
        core::ptr::addr_of_mut!((*key).abKeyValue) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of_val(&(*key).abKeyValue) as size_t,
    );
    memset(
        core::ptr::addr_of_mut!((*key).abInitVector) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of_val(&(*key).abInitVector) as size_t,
    );
    memset(
        core::ptr::addr_of_mut!((*key).siSChannelInfo.saEncAlg) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of_val(&(*key).siSChannelInfo.saEncAlg) as size_t,
    );
    memset(
        core::ptr::addr_of_mut!((*key).siSChannelInfo.saMACAlg) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of_val(&(*key).siSChannelInfo.saMACAlg) as size_t,
    );
    init_data_blob(core::ptr::addr_of_mut!(
        (*key).siSChannelInfo.blobClientRandom
    ));
    init_data_blob(core::ptr::addr_of_mut!(
        (*key).siSChannelInfo.blobServerRandom
    ));
    init_data_blob(core::ptr::addr_of_mut!((*key).blobHmacKey));

    match alg_id {
        CALG_PCT1_MASTER | CALG_SSL2_MASTER | CALG_SSL3_MASTER | CALG_TLS1_MASTER | CALG_RC4 => {
            (*key).dwBlockLen = 0 as DWORD;
            (*key).dwMode = 0 as DWORD;
        }
        CALG_RC2 | CALG_DES | CALG_3DES_112 | CALG_3DES => {
            (*key).dwBlockLen = 8 as DWORD;
            (*key).dwMode = CRYPT_MODE_CBC as DWORD;
        }
        CALG_AES_128 | CALG_AES_192 | CALG_AES_256 => {
            (*key).dwBlockLen = 16 as DWORD;
            (*key).dwMode = CRYPT_MODE_CBC as DWORD;
        }
        CALG_RSA_KEYX | CALG_RSA_SIGN => {
            (*key).dwBlockLen = key_len >> 3;
            (*key).dwMode = 0 as DWORD;
        }
        CALG_HMAC => {
            (*key).dwBlockLen = 0 as DWORD;
            (*key).dwMode = 0 as DWORD;
        }
        _ => {}
    }

    *ret_key = key;
    hkey
}

unsafe extern "C" fn new_key(
    hProv: HCRYPTPROV,
    aiAlgid: ALG_ID,
    dwFlags: DWORD,
    ppCryptKey: *mut *mut CRYPTKEY,
) -> HCRYPTKEY {
    let mut dwKeyLen: DWORD = (HIWORD!(dwFlags)) as u32;
    let mut peaAlgidInfo: *const PROV_ENUMALGS_EX;

    *ppCryptKey = core::ptr::null_mut();

    peaAlgidInfo = get_algid_info(hProv, aiAlgid);
    if peaAlgidInfo.is_null() {
        return INVALID_HANDLE_VALUE as HCRYPTKEY;
    }

    if dwKeyLen == 0 {
        dwKeyLen = (*peaAlgidInfo).dwDefaultLen;
    }

    match aiAlgid {
        CALG_DES => {
            if dwKeyLen == RSAENH_DES_EFFECTIVE_KEYLEN {
                dwKeyLen = RSAENH_DES_STORAGE_KEYLEN;
            }
            if dwKeyLen != RSAENH_DES_STORAGE_KEYLEN {
                SetLastError((NTE_BAD_FLAGS) as DWORD);
                return INVALID_HANDLE_VALUE as HCRYPTKEY;
            }
        }

        CALG_3DES_112 => {
            if dwKeyLen == RSAENH_3DES112_EFFECTIVE_KEYLEN {
                dwKeyLen = RSAENH_3DES112_STORAGE_KEYLEN;
            }
            if dwKeyLen != RSAENH_3DES112_STORAGE_KEYLEN {
                SetLastError((NTE_BAD_FLAGS) as DWORD);
                return INVALID_HANDLE_VALUE as HCRYPTKEY;
            }
        }

        CALG_3DES => {
            if dwKeyLen == RSAENH_3DES_EFFECTIVE_KEYLEN {
                dwKeyLen = RSAENH_3DES_STORAGE_KEYLEN;
            }
            if dwKeyLen != RSAENH_3DES_STORAGE_KEYLEN {
                SetLastError((NTE_BAD_FLAGS) as DWORD);
                return INVALID_HANDLE_VALUE as HCRYPTKEY;
            }
        }

        CALG_HMAC => {
            // HMAC keys have unlimited length; skip the key length check.
        }

        _ => {
            if dwKeyLen % 8 != 0
                || dwKeyLen > (*peaAlgidInfo).dwMaxLen
                || dwKeyLen < (*peaAlgidInfo).dwMinLen
            {
                SetLastError((NTE_BAD_DATA) as DWORD);
                return INVALID_HANDLE_VALUE as HCRYPTKEY;
            }
        }
    }

    alloc_key(hProv, aiAlgid, dwFlags, dwKeyLen, ppCryptKey)
}

unsafe extern "C" fn map_key_spec_to_key_pair_name(mut dwKeySpec: DWORD) -> LPCSTR {
    let mut szValueName: LPCSTR;
    match dwKeySpec {
        AT_KEYEXCHANGE => {
            szValueName = b"KeyExchangeKeyPair\0".as_ptr() as *const CHAR;
        }
        AT_SIGNATURE => {
            szValueName = b"SignatureKeyPair\0".as_ptr() as *const CHAR;
        }
        _ => {
            WARN!("invalid key spec %ld\n", dwKeySpec);
            szValueName = core::ptr::null_mut();
        }
    }
    return szValueName;
}

unsafe extern "C" fn store_key_pair(
    mut hCryptKey: HCRYPTKEY,
    mut hKey: HKEY,
    mut dwKeySpec: DWORD,
    mut dwFlags: DWORD,
) {
    let mut szValueName: LPCSTR = core::ptr::null::<CHAR>();
    let mut blobIn: DATA_BLOB = _CRYPTOAPI_BLOB {
        cbData: 0,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut blobOut: DATA_BLOB = _CRYPTOAPI_BLOB {
        cbData: 0,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut pKey: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    let mut dwLen: DWORD = 0;
    let mut pbKey: *mut BYTE = core::ptr::null_mut::<BYTE>();

    szValueName = map_key_spec_to_key_pair_name(dwKeySpec);
    if szValueName.is_null() {
        return;
    }
    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hCryptKey,
        RSAENH_MAGIC_KEY,
        core::ptr::addr_of_mut!(pKey) as *mut *mut OBJECTHDR,
    ) != 0
    {
        if crypt_export_key(
            pKey,
            0,
            PRIVATEKEYBLOB,
            0,
            (TRUE) as BOOL,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(dwLen),
        ) != 0
        {
            pbKey = malloc(dwLen as size_t) as *mut BYTE;
            if !pbKey.is_null() {
                if crypt_export_key(
                    pKey,
                    0,
                    PRIVATEKEYBLOB,
                    0,
                    (TRUE) as BOOL,
                    pbKey,
                    core::ptr::addr_of_mut!(dwLen),
                ) != 0
                {
                    blobIn.pbData = pbKey;
                    blobIn.cbData = dwLen;

                    if CryptProtectData(
                        core::ptr::addr_of_mut!(blobIn),
                        core::ptr::null::<WCHAR>(),
                        core::ptr::null_mut::<DATA_BLOB>(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut::<CRYPTPROTECT_PROMPTSTRUCT>(),
                        dwFlags,
                        core::ptr::addr_of_mut!(blobOut),
                    ) != 0
                    {
                        RegSetValueExA(
                            hKey,
                            szValueName,
                            0,
                            REG_BINARY,
                            blobOut.pbData,
                            blobOut.cbData,
                        );
                        LocalFree(blobOut.pbData as HLOCAL);
                    }
                }
                free(pbKey as *mut ::core::ffi::c_void);
            }
        }
    }
}

unsafe extern "C" fn map_key_spec_to_permissions_name(dwKeySpec: DWORD) -> LPCSTR {
    let mut szValueName: LPCSTR;

    match dwKeySpec {
        AT_KEYEXCHANGE => {
            szValueName = b"KeyExchangePermissions\0".as_ptr() as LPCSTR;
        }
        AT_SIGNATURE => {
            szValueName = b"SignaturePermissions\0".as_ptr() as LPCSTR;
        }
        _ => {
            WARN!("invalid key spec %ld\n", dwKeySpec);
            szValueName = core::ptr::null_mut();
        }
    }
    return szValueName;
}

unsafe extern "C" fn store_key_permissions(
    mut hCryptKey: HCRYPTKEY,
    mut hKey: HKEY,
    mut dwKeySpec: DWORD,
) {
    let mut szValueName: LPCSTR = ::core::ptr::null::<CHAR>();
    let mut pKey: *mut CRYPTKEY = ::core::ptr::null_mut::<CRYPTKEY>();
    szValueName = map_key_spec_to_permissions_name(dwKeySpec);
    if szValueName.is_null() {
        return;
    }
    if lookup_handle(
        &raw mut handle_table,
        hCryptKey,
        RSAENH_MAGIC_KEY as DWORD,
        &raw mut pKey as *mut *mut OBJECTHDR,
    ) != 0
    {
        RegSetValueExA(
            hKey,
            szValueName,
            0 as DWORD,
            REG_DWORD as DWORD,
            &raw mut (*pKey).dwPermissions as *mut BYTE,
            ::core::mem::size_of::<DWORD>() as DWORD,
        );
    }
}

unsafe extern "C" fn create_container_key(
    pKeyContainer: *mut KEYCONTAINER,
    sam: REGSAM,
    phKey: *mut HKEY,
) -> BOOL {
    // C: CHAR szRSABase[sizeof(RSAENH_REGKEY) + MAX_PATH]; MAX_PATH alone overran by 27 bytes.
    let mut szRSABase: [CHAR; RSAENH_REGKEY.len() + MAX_PATH as usize] =
        [0; RSAENH_REGKEY.len() + MAX_PATH as usize];
    let mut hRootKey: HKEY;

    sprintf(
        szRSABase.as_mut_ptr(),
        (RSAENH_REGKEY).as_ptr(),
        (*pKeyContainer).szName.as_ptr(),
    );

    if (*pKeyContainer).dwFlags & CRYPT_MACHINE_KEYSET != 0 {
        hRootKey = HKEY_LOCAL_MACHINE;
    } else {
        hRootKey = HKEY_CURRENT_USER;
    }

    /* @@ Wine registry key: HKLM\Software\Wine\Crypto\RSA */
    /* @@ Wine registry key: HKCU\Software\Wine\Crypto\RSA */
    return (RegCreateKeyExA(
        hRootKey,
        szRSABase.as_ptr() as LPCSTR,
        0,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE,
        sam,
        core::ptr::null_mut(),
        phKey,
        core::ptr::null_mut(),
    ) == (ERROR_SUCCESS as i32)) as BOOL;
}

unsafe extern "C" fn open_container_key(
    pszContainerName: LPCSTR,
    dwFlags: DWORD,
    access: REGSAM,
    phKey: *mut HKEY,
) -> BOOL {
    // C: CHAR szRSABase[sizeof(RSAENH_REGKEY) + MAX_PATH]; MAX_PATH alone overran by 27 bytes.
    let mut szRSABase: [CHAR; RSAENH_REGKEY.len() + MAX_PATH as usize] =
        [0; RSAENH_REGKEY.len() + MAX_PATH as usize];
    let mut hRootKey: HKEY;

    sprintf(
        szRSABase.as_mut_ptr(),
        (RSAENH_REGKEY).as_ptr(),
        pszContainerName,
    );

    if dwFlags & CRYPT_MACHINE_KEYSET != 0 {
        hRootKey = HKEY_LOCAL_MACHINE;
    } else {
        hRootKey = HKEY_CURRENT_USER;
    }

    /* @@ Wine registry key: HKLM\Software\Wine\Crypto\RSA */
    /* @@ Wine registry key: HKCU\Software\Wine\Crypto\RSA */
    return (RegOpenKeyExA(hRootKey, szRSABase.as_ptr(), 0, access, phKey) == (ERROR_SUCCESS as i32))
        as BOOL;
}

unsafe extern "C" fn delete_container_key(pszContainerName: LPCSTR, dwFlags: DWORD) -> BOOL {
    // C: CHAR szRegKey[sizeof(RSAENH_REGKEY) + MAX_PATH]; MAX_PATH alone overran by 27 bytes.
    let mut szRegKey: [CHAR; RSAENH_REGKEY.len() + MAX_PATH as usize] =
        [0; RSAENH_REGKEY.len() + MAX_PATH as usize];
    let mut hRootKey: HKEY;

    sprintf(
        szRegKey.as_mut_ptr() as *mut i8,
        (RSAENH_REGKEY).as_ptr(),
        pszContainerName,
    );

    if dwFlags & CRYPT_MACHINE_KEYSET != 0 {
        hRootKey = HKEY_LOCAL_MACHINE;
    } else {
        hRootKey = HKEY_CURRENT_USER;
    }
    // C: `if (!RegDeleteKeyA(..))`: success is ERROR_SUCCESS (0). The test was inverted.
    if RegDeleteKeyA(hRootKey, szRegKey.as_ptr() as LPCSTR) == 0 {
        SetLastError(ERROR_SUCCESS);
        return (TRUE) as BOOL;
    } else {
        SetLastError((NTE_BAD_KEYSET) as DWORD);
        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn store_key_container_keys(pKeyContainer: *mut KEYCONTAINER) {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwFlags: DWORD;

    if (*pKeyContainer).dwFlags & CRYPT_MACHINE_KEYSET != 0 {
        dwFlags = CRYPTPROTECT_LOCAL_MACHINE;
    } else {
        dwFlags = 0;
    }

    if create_container_key(pKeyContainer, KEY_WRITE, &mut hKey) != 0 {
        store_key_pair(
            (*pKeyContainer).hKeyExchangeKeyPair,
            hKey,
            AT_KEYEXCHANGE,
            dwFlags,
        );
        store_key_pair(
            (*pKeyContainer).hSignatureKeyPair,
            hKey,
            AT_SIGNATURE,
            dwFlags,
        );
        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn store_key_container_permissions(pKeyContainer: *mut KEYCONTAINER) {
    let mut hKey: HKEY = core::ptr::null_mut();
    if create_container_key(pKeyContainer, KEY_WRITE, &mut hKey) != 0 {
        store_key_permissions((*pKeyContainer).hKeyExchangeKeyPair, hKey, AT_KEYEXCHANGE);
        store_key_permissions((*pKeyContainer).hSignatureKeyPair, hKey, AT_SIGNATURE);
        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn release_key_container_keys(pKeyContainer: *mut KEYCONTAINER) {
    release_handle(
        &raw mut handle_table,
        (*pKeyContainer).hKeyExchangeKeyPair,
        RSAENH_MAGIC_KEY,
    );
    release_handle(
        &raw mut handle_table,
        (*pKeyContainer).hSignatureKeyPair,
        RSAENH_MAGIC_KEY,
    );
}

unsafe extern "C" fn destroy_key_container(pObjectHdr: *mut OBJECTHDR) {
    let pKeyContainer: *mut KEYCONTAINER = pObjectHdr as *mut KEYCONTAINER;
    if (*pKeyContainer).dwFlags & CRYPT_VERIFYCONTEXT == 0 {
        store_key_container_keys(pKeyContainer);
        store_key_container_permissions(pKeyContainer);
        release_key_container_keys(pKeyContainer);
    } else {
        release_key_container_keys(pKeyContainer);
    }
    free(pKeyContainer as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn new_key_container(
    mut pszContainerName: PCCH,
    mut dwFlags: DWORD,
    mut pVTable: *const VTableProvStruc,
) -> HCRYPTPROV {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut::<KEYCONTAINER>();
    let mut hKeyContainer: HCRYPTPROV = 0;
    hKeyContainer = new_object(
        core::ptr::addr_of_mut!(handle_table),
        core::mem::size_of::<KEYCONTAINER>() as size_t,
        RSAENH_MAGIC_CONTAINER as DWORD,
        Some(destroy_key_container as unsafe extern "C" fn(*mut OBJECTHDR) -> ()),
        core::ptr::addr_of_mut!(pKeyContainer) as *mut *mut OBJECTHDR,
    ) as HCRYPTPROV;
    if hKeyContainer != INVALID_HANDLE_VALUE as HCRYPTPROV {
        lstrcpynA(
            (*pKeyContainer).szName.as_mut_ptr() as LPSTR,
            pszContainerName as LPCSTR,
            (MAX_PATH as size_t) as i32,
        );
        (*pKeyContainer).dwFlags = dwFlags;
        (*pKeyContainer).dwEnumAlgsCtr = 0 as DWORD;
        (*pKeyContainer).hKeyExchangeKeyPair = INVALID_HANDLE_VALUE as HCRYPTKEY;
        (*pKeyContainer).hSignatureKeyPair = INVALID_HANDLE_VALUE as HCRYPTKEY;
        if !pVTable.is_null() && !(*pVTable).pszProvName.is_null() {
            lstrcpynA(
                (*pKeyContainer).szProvName.as_mut_ptr() as LPSTR,
                (*pVTable).pszProvName as LPCSTR,
                (MAX_PATH as size_t) as i32,
            );
            if strcmp(
                (*pVTable).pszProvName as *const core::ffi::c_char,
                (MS_DEF_PROV_A).as_ptr() as *const core::ffi::c_char,
            ) == 0
            {
                (*pKeyContainer).dwPersonality = RSAENH_PERSONALITY_BASE as DWORD;
            } else if strcmp(
                (*pVTable).pszProvName as *const core::ffi::c_char,
                (MS_ENHANCED_PROV_A).as_ptr() as *const core::ffi::c_char,
            ) == 0
            {
                (*pKeyContainer).dwPersonality = RSAENH_PERSONALITY_ENHANCED as DWORD;
            } else if strcmp(
                (*pVTable).pszProvName as *const core::ffi::c_char,
                (MS_DEF_RSA_SCHANNEL_PROV_A).as_ptr() as *const core::ffi::c_char,
            ) == 0
            {
                (*pKeyContainer).dwPersonality = RSAENH_PERSONALITY_SCHANNEL as DWORD;
            } else if strcmp(
                (*pVTable).pszProvName as *const core::ffi::c_char,
                (MS_ENH_RSA_AES_PROV_A).as_ptr() as *const core::ffi::c_char,
            ) == 0
                || strcmp(
                    (*pVTable).pszProvName as *const core::ffi::c_char,
                    (MS_ENH_RSA_AES_PROV_XP_A).as_ptr() as *const core::ffi::c_char,
                ) == 0
            {
                (*pKeyContainer).dwPersonality = RSAENH_PERSONALITY_AES as DWORD;
            } else {
                (*pKeyContainer).dwPersonality = RSAENH_PERSONALITY_STRONG as DWORD;
            }
        }

        /* The new key container has to be inserted into the CSP immediately
         * after creation to be available for CPGetProvParam's PP_ENUMCONTAINERS. */
        if dwFlags & CRYPT_VERIFYCONTEXT as DWORD == 0 {
            let mut hKey: HKEY = core::ptr::null_mut::<HKEY__>();

            if create_container_key(
                pKeyContainer,
                KEY_WRITE as REGSAM,
                core::ptr::addr_of_mut!(hKey),
            ) != 0
            {
                RegCloseKey(hKey);
            }
        }
    }

    return hKeyContainer;
}

unsafe extern "C" fn read_key_value(
    hKeyContainer: HCRYPTPROV,
    hKey: HKEY,
    dwKeySpec: DWORD,
    dwFlags: DWORD,
    phCryptKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut szValueName: LPCSTR;
    let mut dwValueType: DWORD = 0;
    let mut dwLen: DWORD = 0;
    let mut pbKey: *mut BYTE;
    let mut blobIn: DATA_BLOB = DATA_BLOB {
        cbData: 0,
        pbData: core::ptr::null_mut(),
    };
    let mut blobOut: DATA_BLOB = DATA_BLOB {
        cbData: 0,
        pbData: core::ptr::null_mut(),
    };
    let mut ret: BOOL = (FALSE) as BOOL;

    szValueName = map_key_spec_to_key_pair_name(dwKeySpec);
    if szValueName.is_null() {
        return (FALSE) as BOOL;
    }
    if RegQueryValueExA(
        hKey,
        szValueName,
        core::ptr::null_mut(),
        &mut dwValueType,
        core::ptr::null_mut(),
        &mut dwLen,
    ) == (ERROR_SUCCESS as i32)
    {
        pbKey = malloc(dwLen as size_t) as *mut BYTE;
        if !pbKey.is_null() {
            if RegQueryValueExA(
                hKey,
                szValueName,
                core::ptr::null_mut(),
                &mut dwValueType,
                pbKey,
                &mut dwLen,
            ) == (ERROR_SUCCESS as i32)
            {
                blobIn.pbData = pbKey;
                blobIn.cbData = dwLen;

                if CryptUnprotectData(
                    &mut blobIn,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    dwFlags,
                    &mut blobOut,
                ) != 0
                {
                    ret = import_key(
                        hKeyContainer,
                        blobOut.pbData,
                        blobOut.cbData,
                        0,
                        0,
                        (FALSE) as BOOL,
                        phCryptKey,
                    );
                    LocalFree(blobOut.pbData as HLOCAL);
                }
            }
            free(pbKey as *mut core::ffi::c_void);
        }
    }
    if ret != 0 {
        let mut pKey: *mut CRYPTKEY = core::ptr::null_mut();

        if lookup_handle(
            core::ptr::addr_of_mut!(handle_table),
            *phCryptKey,
            RSAENH_MAGIC_KEY,
            &mut pKey as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
        ) != 0
        {
            szValueName = map_key_spec_to_permissions_name(dwKeySpec);
            if !szValueName.is_null() {
                dwLen = core::mem::size_of::<DWORD>() as DWORD;
                RegQueryValueExA(
                    hKey,
                    szValueName,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!((*pKey).dwPermissions) as *mut BYTE,
                    &mut dwLen,
                );
            }
        }
    }
    return ret;
}

unsafe extern "C" fn read_key_container(
    pszContainerName: PCHAR,
    dwFlags: DWORD,
    pVTable: *const VTableProvStruc,
) -> HCRYPTPROV {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut();
    let mut hKeyContainer: HCRYPTPROV;
    let mut hCryptKey: HCRYPTKEY = core::mem::zeroed();

    if open_container_key(
        pszContainerName as LPCSTR,
        dwFlags,
        KEY_READ as REGSAM,
        &raw mut hKey,
    ) == 0
    {
        SetLastError(NTE_BAD_KEYSET as DWORD);
        return INVALID_HANDLE_VALUE as HCRYPTPROV;
    }

    hKeyContainer = new_key_container(pszContainerName as PCCH, dwFlags, pVTable);
    if hKeyContainer != INVALID_HANDLE_VALUE as HCRYPTPROV {
        let dwProtectFlags: DWORD = (if dwFlags & CRYPT_MACHINE_KEYSET as DWORD != 0 {
            CRYPTPROTECT_LOCAL_MACHINE
        } else {
            0
        }) as DWORD;

        if lookup_handle(
            &raw mut handle_table,
            hKeyContainer as HCRYPTKEY,
            RSAENH_MAGIC_CONTAINER as DWORD,
            &raw mut pKeyContainer as *mut *mut OBJECTHDR,
        ) == 0
        {
            return INVALID_HANDLE_VALUE as HCRYPTPROV;
        }

        if read_key_value(
            hKeyContainer,
            hKey,
            AT_KEYEXCHANGE as DWORD,
            dwProtectFlags,
            &raw mut hCryptKey,
        ) != 0
        {
            release_handle(&raw mut handle_table, hCryptKey, RSAENH_MAGIC_KEY as DWORD);
        }
        if read_key_value(
            hKeyContainer,
            hKey,
            AT_SIGNATURE as DWORD,
            dwProtectFlags,
            &raw mut hCryptKey,
        ) != 0
        {
            release_handle(&raw mut handle_table, hCryptKey, RSAENH_MAGIC_KEY as DWORD);
        }
    }

    return hKeyContainer;
}

unsafe extern "C" fn build_hash_signature(
    pbSignature: *mut BYTE,
    dwLen: DWORD,
    aiAlgid: ALG_ID,
    abHashValue: *const BYTE,
    dwHashLen: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    #[allow(non_camel_case_types)]
    struct tagOIDDescriptor {
        aiAlgid: ALG_ID,
        dwLen: DWORD,
        abOID: [BYTE; 19],
    }
    static aOIDDescriptor: [tagOIDDescriptor; 9] = [
        tagOIDDescriptor {
            aiAlgid: CALG_MD2 as ALG_ID,
            dwLen: 18 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x20 as BYTE,
                0x30 as BYTE,
                0x0c as BYTE,
                0x06 as BYTE,
                0x08 as BYTE,
                0x2a as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x86 as BYTE,
                0xf7 as BYTE,
                0x0d as BYTE,
                0x02 as BYTE,
                0x02 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x10 as BYTE,
                0 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_MD4 as ALG_ID,
            dwLen: 18 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x20 as BYTE,
                0x30 as BYTE,
                0x0c as BYTE,
                0x06 as BYTE,
                0x08 as BYTE,
                0x2a as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x86 as BYTE,
                0xf7 as BYTE,
                0x0d as BYTE,
                0x02 as BYTE,
                0x04 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x10 as BYTE,
                0 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_MD5 as ALG_ID,
            dwLen: 18 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x20 as BYTE,
                0x30 as BYTE,
                0x0c as BYTE,
                0x06 as BYTE,
                0x08 as BYTE,
                0x2a as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x86 as BYTE,
                0xf7 as BYTE,
                0x0d as BYTE,
                0x02 as BYTE,
                0x05 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x10 as BYTE,
                0 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_SHA as ALG_ID,
            dwLen: 15 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x21 as BYTE,
                0x30 as BYTE,
                0x09 as BYTE,
                0x06 as BYTE,
                0x05 as BYTE,
                0x2b as BYTE,
                0x0e as BYTE,
                0x03 as BYTE,
                0x02 as BYTE,
                0x1a as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x14 as BYTE,
                0 as BYTE,
                0 as BYTE,
                0 as BYTE,
                0 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_SHA_256 as ALG_ID,
            dwLen: 19 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x31 as BYTE,
                0x30 as BYTE,
                0x0d as BYTE,
                0x06 as BYTE,
                0x09 as BYTE,
                0x60 as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x01 as BYTE,
                0x65 as BYTE,
                0x03 as BYTE,
                0x04 as BYTE,
                0x02 as BYTE,
                0x01 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x20 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_SHA_384 as ALG_ID,
            dwLen: 19 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x41 as BYTE,
                0x30 as BYTE,
                0x0d as BYTE,
                0x06 as BYTE,
                0x09 as BYTE,
                0x60 as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x01 as BYTE,
                0x65 as BYTE,
                0x03 as BYTE,
                0x04 as BYTE,
                0x02 as BYTE,
                0x02 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x30 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_SHA_512 as ALG_ID,
            dwLen: 19 as DWORD,
            abOID: [
                0x30 as BYTE,
                0x51 as BYTE,
                0x30 as BYTE,
                0x0d as BYTE,
                0x06 as BYTE,
                0x09 as BYTE,
                0x60 as BYTE,
                0x86 as BYTE,
                0x48 as BYTE,
                0x01 as BYTE,
                0x65 as BYTE,
                0x03 as BYTE,
                0x04 as BYTE,
                0x02 as BYTE,
                0x03 as BYTE,
                0x05 as BYTE,
                0x00 as BYTE,
                0x04 as BYTE,
                0x40 as BYTE,
            ],
        },
        tagOIDDescriptor {
            aiAlgid: CALG_SSL3_SHAMD5 as ALG_ID,
            dwLen: 0 as DWORD,
            abOID: unsafe { ::core::mem::zeroed() },
        },
        tagOIDDescriptor {
            aiAlgid: 0 as ALG_ID,
            dwLen: 0 as DWORD,
            abOID: unsafe { ::core::mem::zeroed() },
        },
    ];
    let mut dwIdxOID: DWORD = 0;
    let mut i: DWORD = 0;
    let mut j: DWORD = 0;

    dwIdxOID = 0 as DWORD;
    while aOIDDescriptor[dwIdxOID as usize].aiAlgid != 0 {
        if aOIDDescriptor[dwIdxOID as usize].aiAlgid == aiAlgid {
            break;
        }
        dwIdxOID = dwIdxOID.wrapping_add(1);
    }

    if aOIDDescriptor[dwIdxOID as usize].aiAlgid == 0 {
        SetLastError(NTE_BAD_ALGID as DWORD);
        return (FALSE) as BOOL;
    }

    /* Build the padded signature */
    if (dwFlags & (CRYPT_X931_FORMAT as DWORD)) != 0 {
        *pbSignature.offset(0 as isize) = 0x6b as BYTE;
        i = 1 as DWORD;
        while i < dwLen.wrapping_sub(dwHashLen).wrapping_sub(3 as DWORD) {
            *pbSignature.offset(i as isize) = 0xbb as BYTE;
            i = i.wrapping_add(1);
        }
        let fresh21 = i;
        i = i.wrapping_add(1);
        *pbSignature.offset(fresh21 as isize) = 0xba as BYTE;
        j = 0 as DWORD;
        while j < dwHashLen {
            *pbSignature.offset(i as isize) = *abHashValue.offset(j as isize);
            j = j.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        let fresh22 = i;
        i = i.wrapping_add(1);
        *pbSignature.offset(fresh22 as isize) = 0x33 as BYTE;
        let fresh23 = i;
        i = i.wrapping_add(1);
        *pbSignature.offset(fresh23 as isize) = 0xcc as BYTE;
    } else {
        *pbSignature.offset(0 as isize) = 0x00 as BYTE;
        *pbSignature.offset(1 as isize) = 0x01 as BYTE;
        if (dwFlags & (CRYPT_NOHASHOID as DWORD)) != 0 {
            i = 2 as DWORD;
            while i < dwLen.wrapping_sub(1 as DWORD).wrapping_sub(dwHashLen) {
                *pbSignature.offset(i as isize) = 0xff as BYTE;
                i = i.wrapping_add(1);
            }
            let fresh24 = i;
            i = i.wrapping_add(1);
            *pbSignature.offset(fresh24 as isize) = 0x00 as BYTE;
        } else {
            i = 2 as DWORD;
            while i < dwLen
                .wrapping_sub(1 as DWORD)
                .wrapping_sub(aOIDDescriptor[dwIdxOID as usize].dwLen)
                .wrapping_sub(dwHashLen)
            {
                *pbSignature.offset(i as isize) = 0xff as BYTE;
                i = i.wrapping_add(1);
            }
            let fresh25 = i;
            i = i.wrapping_add(1);
            *pbSignature.offset(fresh25 as isize) = 0x00 as BYTE;
            j = 0 as DWORD;
            while j < aOIDDescriptor[dwIdxOID as usize].dwLen {
                let fresh26 = i;
                i = i.wrapping_add(1);
                *pbSignature.offset(fresh26 as isize) =
                    aOIDDescriptor[dwIdxOID as usize].abOID[j as usize];
                j = j.wrapping_add(1);
            }
        }
        j = 0 as DWORD;
        while j < dwHashLen {
            let fresh27 = i;
            i = i.wrapping_add(1);
            *pbSignature.offset(fresh27 as isize) = *abHashValue.offset(j as isize);
            j = j.wrapping_add(1);
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn tls1_p(
    hHMAC: HCRYPTHASH,
    pblobSeed: PCRYPT_DATA_BLOB,
    pbBuffer: *mut BYTE,
    dwBufferLen: DWORD,
) -> BOOL {
    let mut pHMAC: *mut CRYPTHASH = core::ptr::null_mut();
    let mut abAi: [BYTE; (RSAENH_MAX_HASH_SIZE as _)] = [0; (RSAENH_MAX_HASH_SIZE as _)];
    let mut i: DWORD = 0;

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHMAC,
        RSAENH_MAGIC_HASH,
        &mut pHMAC as *mut *mut CRYPTHASH as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    /* compute A_1 = HMAC(seed) */
    init_hash(pHMAC);
    update_hash(pHMAC, (*pblobSeed).pbData, (*pblobSeed).cbData);
    finalize_hash(pHMAC);
    memcpy(
        (core::ptr::addr_of_mut!(abAi) as *mut BYTE).cast(),
        (core::ptr::addr_of!((*pHMAC).abHashValue) as *const BYTE).cast(),
        ((*pHMAC).dwHashSize) as _,
    );

    loop {
        /* compute HMAC(A_i + seed) */
        init_hash(pHMAC);
        update_hash(
            pHMAC,
            core::ptr::addr_of!(abAi) as *const BYTE,
            (*pHMAC).dwHashSize,
        );
        update_hash(pHMAC, (*pblobSeed).pbData, (*pblobSeed).cbData);
        finalize_hash(pHMAC);

        /* pseudo random stream := CONCAT_{i=1..n} ( HMAC(A_i + seed) ) */
        loop {
            if i >= dwBufferLen {
                break;
            }
            *pbBuffer.add(i as usize) ^= (*pHMAC).abHashValue[(i % (*pHMAC).dwHashSize) as usize];
            i += 1;
            if (i % (*pHMAC).dwHashSize) == 0 {
                break;
            }
        }

        /* compute A_{i+1} = HMAC(A_i) */
        init_hash(pHMAC);
        update_hash(
            pHMAC,
            core::ptr::addr_of!(abAi) as *const BYTE,
            (*pHMAC).dwHashSize,
        );
        finalize_hash(pHMAC);
        memcpy(
            (core::ptr::addr_of_mut!(abAi) as *mut BYTE).cast(),
            (core::ptr::addr_of!((*pHMAC).abHashValue) as *const BYTE).cast(),
            ((*pHMAC).dwHashSize) as _,
        );

        if !(i < dwBufferLen) {
            break;
        }
    }

    (TRUE as i32)
}

unsafe extern "C" fn tls1_prf(
    hProv: HCRYPTPROV,
    hSecret: HCRYPTPROV,
    pblobLabel: PCRYPT_DATA_BLOB,
    pblobSeed: PCRYPT_DATA_BLOB,
    pbBuffer: *mut BYTE,
    dwBufferLen: DWORD,
) -> BOOL {
    let mut hmacInfo: HMAC_INFO = HMAC_INFO {
        HashAlgid: 0 as ALG_ID,
        pbInnerString: core::ptr::null_mut(),
        cbInnerString: 0 as DWORD,
        pbOuterString: core::ptr::null_mut(),
        cbOuterString: 0 as DWORD,
    };
    let mut hHMAC: HCRYPTHASH = INVALID_HANDLE_VALUE as HCRYPTHASH;
    let mut hHalfSecret: HCRYPTKEY = INVALID_HANDLE_VALUE as HCRYPTKEY;
    let mut pHalfSecret: *mut CRYPTKEY = core::mem::zeroed();
    let mut pSecret: *mut CRYPTKEY = core::mem::zeroed();
    let mut dwHalfSecretLen: DWORD;
    let mut result: BOOL = (FALSE) as BOOL;
    let mut blobLabelSeed: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
        cbData: 0,
        pbData: core::ptr::null_mut(),
    };

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hSecret,
        RSAENH_MAGIC_KEY,
        &mut pSecret as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }

    dwHalfSecretLen = ((*pSecret).dwKeyLen + 1) / 2;

    /* concatenation of the label and the seed */
    if concat_data_blobs(&mut blobLabelSeed, pblobLabel, pblobSeed) == 0 {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }

    /* zero out the buffer, since two random streams will be xor'ed into it. */
    memset(pbBuffer as *mut core::ffi::c_void, 0, dwBufferLen as usize);

    /* build a 0x66616B65 /* 'fake' */ key, to hold the secret. CALG_SSL2_MASTER is used since it provides
     * the biggest range of valid key lengths. */
    hHalfSecret = new_key(
        hProv,
        CALG_SSL2_MASTER as ALG_ID,
        MAKELONG!(0, dwHalfSecretLen * 8) as DWORD,
        &mut pHalfSecret,
    );
    if hHalfSecret == INVALID_HANDLE_VALUE as HCRYPTKEY {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }

    /* Derive an HMAC_MD5 hash and call the helper function. */
    memcpy(
        (*pHalfSecret).abKeyValue.as_mut_ptr() as *mut core::ffi::c_void,
        (*pSecret).abKeyValue.as_ptr() as *const core::ffi::c_void,
        dwHalfSecretLen as usize,
    );
    if RSAENH_CPCreateHash(
        hProv,
        CALG_HMAC as ALG_ID,
        hHalfSecret,
        0 as DWORD,
        &mut hHMAC,
    ) == 0
    {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }
    hmacInfo.HashAlgid = CALG_MD5 as ALG_ID;
    if RSAENH_CPSetHashParam(
        hProv,
        hHMAC,
        HP_HMAC_INFO as DWORD,
        &mut hmacInfo as *mut HMAC_INFO as *mut BYTE,
        0 as DWORD,
    ) == 0
    {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }
    if tls1_p(hHMAC, &mut blobLabelSeed, pbBuffer, dwBufferLen) == 0 {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }

    /* Reconfigure to HMAC_SHA hash and call helper function again. */
    memcpy(
        (*pHalfSecret).abKeyValue.as_mut_ptr() as *mut core::ffi::c_void,
        (*pSecret)
            .abKeyValue
            .as_ptr()
            .add(((*pSecret).dwKeyLen / 2) as usize) as *const core::ffi::c_void,
        dwHalfSecretLen as usize,
    );
    hmacInfo.HashAlgid = CALG_SHA as ALG_ID;
    if RSAENH_CPSetHashParam(
        hProv,
        hHMAC,
        HP_HMAC_INFO as DWORD,
        &mut hmacInfo as *mut HMAC_INFO as *mut BYTE,
        0 as DWORD,
    ) == 0
    {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }
    if tls1_p(hHMAC, &mut blobLabelSeed, pbBuffer, dwBufferLen) == 0 {
        return exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result);
    }

    result = (TRUE) as BOOL;
    exit_label(hHalfSecret, hHMAC, &mut blobLabelSeed, hProv, result)
}

/// Shared `exit:` tail of `tls1_prf`: release the half-secret key, destroy the
/// HMAC hash if it was created, free the label/seed blob, and return `result`.
unsafe fn exit_label(
    hHalfSecret: HCRYPTKEY,
    hHMAC: HCRYPTHASH,
    blobLabelSeed: *mut CRYPT_DATA_BLOB,
    hProv: HCRYPTPROV,
    result: BOOL,
) -> BOOL {
    release_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHalfSecret,
        RSAENH_MAGIC_KEY,
    );
    if hHMAC != INVALID_HANDLE_VALUE as HCRYPTHASH {
        RSAENH_CPDestroyHash(hProv, hHMAC);
    }
    free_data_blob(blobLabelSeed);
    result
}

unsafe extern "C" fn pad_data_pkcs1(
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut i: DWORD;

    /* Ensure there is enough space for PKCS1 #2 padding */
    if dwDataLen > dwBufferLen - 11 {
        SetLastError((NTE_BAD_LEN) as DWORD);
        return (FALSE) as BOOL;
    }

    memmove(
        abBuffer.offset((dwBufferLen - dwDataLen) as isize) as *mut ::core::ffi::c_void,
        abData as *const ::core::ffi::c_void,
        dwDataLen as usize,
    );

    *abBuffer.offset(0 as isize) = 0x00;
    *abBuffer.offset(1 as isize) = (RSAENH_PKC_BLOCKTYPE as u8);
    i = 2;
    while i < dwBufferLen - dwDataLen - 1 {
        loop {
            RtlGenRandom(abBuffer.offset(i as isize) as *mut BYTE as PVOID, 1);
            if !(*abBuffer.offset(i as isize) == 0) {
                break;
            }
        }
        i += 1;
    }
    if dwFlags & CRYPT_SSL2_FALLBACK != 0 {
        i -= 8;
        while i < dwBufferLen - dwDataLen - 1 {
            *abBuffer.offset(i as isize) = 0x03;
            i += 1;
        }
    }
    *abBuffer.offset(i as isize) = 0x00;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn pkcs1_mgf1(
    hProv: HCRYPTPROV,
    pbSeed: *const BYTE,
    dwSeedLength: DWORD,
    dwLength: DWORD,
    pbMask: PCRYPT_DATA_BLOB,
) -> BOOL {
    let mut hHash: HCRYPTHASH = 0;
    let mut pbHashInput: *mut BYTE = core::ptr::null_mut();
    let mut pbCounter: *mut BYTE = core::ptr::null_mut();
    let mut dwCounter: DWORD;
    let mut dwLen: DWORD;
    let mut dwHashLen: DWORD = 0;

    RSAENH_CPCreateHash(hProv, CALG_SHA1, 0, 0, &mut hHash);
    RSAENH_CPHashData(hProv, hHash, core::ptr::null(), 0, 0);
    dwLen = core::mem::size_of::<DWORD>() as DWORD;
    RSAENH_CPGetHashParam(
        hProv,
        hHash,
        HP_HASHSIZE,
        &mut dwHashLen as *mut DWORD as *mut BYTE,
        &mut dwLen,
        0,
    );
    RSAENH_CPDestroyHash(hProv, hHash);

    /* Allocate multiples of hash value */
    (*pbMask).pbData = malloc(
        (dwLength.wrapping_add(dwHashLen).wrapping_sub(1) / dwHashLen * dwHashLen) as size_t,
    ) as *mut BYTE;
    if (*pbMask).pbData.is_null() {
        SetLastError((NTE_NO_MEMORY) as DWORD);
        return (FALSE) as BOOL;
    }
    (*pbMask).cbData = dwLength;

    pbHashInput =
        malloc((dwSeedLength as usize).wrapping_add(core::mem::size_of::<DWORD>()) as size_t)
            as *mut BYTE;
    if pbHashInput.is_null() {
        free_data_blob(pbMask);
        SetLastError((NTE_NO_MEMORY) as DWORD);
        return (FALSE) as BOOL;
    }

    dwLen = dwHashLen;
    memcpy(
        pbHashInput as *mut core::ffi::c_void,
        pbSeed as *const core::ffi::c_void,
        dwSeedLength as size_t,
    );
    pbCounter = pbHashInput.add(dwSeedLength as usize);
    dwCounter = 0;
    while dwCounter < (dwLength.wrapping_add(dwHashLen).wrapping_sub(1)) / dwHashLen {
        *pbCounter = ((dwCounter >> 24) & 0xff) as BYTE;
        *pbCounter.add(1) = ((dwCounter >> 16) & 0xff) as BYTE;
        *pbCounter.add(2) = ((dwCounter >> 8) & 0xff) as BYTE;
        *pbCounter.add(3) = (dwCounter & 0xff) as BYTE;
        RSAENH_CPCreateHash(hProv, CALG_SHA1, 0, 0, &mut hHash);
        RSAENH_CPHashData(
            hProv,
            hHash,
            pbHashInput,
            (dwSeedLength as usize).wrapping_add(core::mem::size_of::<DWORD>()) as DWORD,
            0,
        );
        /* pbMask->pbData = old pbMask->pbData || Hash(Seed || Counter) */
        RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_HASHVAL,
            (*pbMask)
                .pbData
                .add(dwCounter.wrapping_mul(dwHashLen) as usize),
            &mut dwLen,
            0,
        );
        RSAENH_CPDestroyHash(hProv, hHash);
        dwCounter = dwCounter.wrapping_add(1);
    }

    free(pbHashInput as *mut core::ffi::c_void);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn pad_data_oaep(
    hProv: HCRYPTPROV,
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut blobDbMask: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
        cbData: 0 as DWORD,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut blobSeedMask: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
        cbData: 0 as DWORD,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut hHash: HCRYPTHASH = 0;
    let mut pbPadded: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut pbDb: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut pbSeed: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut dwLen: DWORD = 0;
    let mut dwHashLen: DWORD = 0;
    let mut dwDbLen: DWORD = 0;
    let mut dwSeedLen: DWORD = 0;
    let mut result: BOOL = 0;
    let mut ret: BOOL = FALSE as BOOL;
    let mut i: DWORD = 0;

    'done: {
        RSAENH_CPCreateHash(
            hProv,
            CALG_SHA1 as ALG_ID,
            0 as HCRYPTKEY,
            0 as DWORD,
            core::ptr::addr_of_mut!(hHash),
        );
        /* Empty label */
        RSAENH_CPHashData(
            hProv,
            hHash,
            core::ptr::null::<BYTE>(),
            0 as DWORD,
            0 as DWORD,
        );
        dwLen = core::mem::size_of::<DWORD>() as DWORD;
        RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_HASHSIZE as DWORD,
            core::ptr::addr_of_mut!(dwHashLen) as *mut BYTE,
            core::ptr::addr_of_mut!(dwLen),
            0 as DWORD,
        );

        if dwDataLen
            > dwBufferLen
                .wrapping_sub((2 as DWORD).wrapping_mul(dwHashLen))
                .wrapping_sub(2 as DWORD)
        {
            SetLastError(NTE_BAD_LEN as DWORD);
            break 'done;
        }

        if dwBufferLen
            < (2 as DWORD)
                .wrapping_mul(dwHashLen)
                .wrapping_add(2 as DWORD)
        {
            SetLastError(ERROR_MORE_DATA as DWORD);
            break 'done;
        }

        pbPadded = malloc(dwBufferLen as usize) as *mut BYTE;
        if pbPadded.is_null() {
            SetLastError(NTE_NO_MEMORY as DWORD);
            break 'done;
        }

        /* EM = 00 || maskedSeed || maskedDB */
        *pbPadded.add(0 as usize) = 0 as BYTE;
        pbSeed = pbPadded.add(1 as usize);
        dwSeedLen = dwHashLen;
        pbDb = pbPadded.add(1 as usize).add(dwHashLen as usize);
        dwDbLen = dwBufferLen.wrapping_sub(dwSeedLen).wrapping_sub(1 as DWORD);

        /* DB = pHash || PS || 01 || M */
        /* Set pHash in DB */
        dwLen = dwHashLen;
        RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_HASHVAL as DWORD,
            pbDb,
            core::ptr::addr_of_mut!(dwLen),
            0 as DWORD,
        );
        /* Set PS(zeros) in DB */
        memset(
            pbDb.add(dwHashLen as usize) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            dwDbLen
                .wrapping_sub(dwHashLen)
                .wrapping_sub(1 as DWORD)
                .wrapping_sub(dwDataLen) as usize,
        );
        /* Set 01 in DB */
        *pbDb.add(dwDbLen.wrapping_sub(dwDataLen).wrapping_sub(1 as DWORD) as usize) = 1 as BYTE;
        /* Set M in DB */
        memcpy(
            pbDb.add(dwDbLen.wrapping_sub(dwDataLen) as usize) as *mut core::ffi::c_void,
            abData as *const core::ffi::c_void,
            dwDataLen as usize,
        );

        /* Get seed */
        RtlGenRandom(pbSeed as PVOID, dwHashLen as ULONG);
        /* Get masked DB */
        result = pkcs1_mgf1(
            hProv,
            pbSeed,
            dwHashLen,
            dwDbLen,
            core::ptr::addr_of_mut!(blobDbMask),
        );
        if result == 0 {
            break 'done;
        }
        i = 0 as DWORD;
        while i < dwDbLen {
            let fresh19 = pbDb.add(i as usize);
            *fresh19 = (*fresh19 as core::ffi::c_int
                ^ *blobDbMask.pbData.add(i as usize) as core::ffi::c_int)
                as BYTE;
            i = i.wrapping_add(1);
        }

        /* Get masked seed */
        result = pkcs1_mgf1(
            hProv,
            pbDb,
            dwDbLen,
            dwHashLen,
            core::ptr::addr_of_mut!(blobSeedMask),
        );
        if result == 0 {
            break 'done;
        }
        i = 0 as DWORD;
        while i < dwHashLen {
            let fresh20 = pbSeed.add(i as usize);
            *fresh20 = (*fresh20 as core::ffi::c_int
                ^ *blobSeedMask.pbData.add(i as usize) as core::ffi::c_int)
                as BYTE;
            i = i.wrapping_add(1);
        }

        memcpy(
            abBuffer as *mut core::ffi::c_void,
            pbPadded as *const core::ffi::c_void,
            dwBufferLen as usize,
        );
        ret = TRUE as BOOL;
    }
    RSAENH_CPDestroyHash(hProv, hHash);
    free(pbPadded as *mut core::ffi::c_void);
    free_data_blob(core::ptr::addr_of_mut!(blobDbMask));
    free_data_blob(core::ptr::addr_of_mut!(blobSeedMask));
    return ret;
}

unsafe extern "C" fn pad_data(
    hProv: HCRYPTPROV,
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    if dwFlags == CRYPT_OAEP {
        return pad_data_oaep(hProv, abData, dwDataLen, abBuffer, dwBufferLen, dwFlags);
    } else {
        return pad_data_pkcs1(abData, dwDataLen, abBuffer, dwBufferLen, dwFlags);
    }
}

unsafe extern "C" fn unpad_data_pkcs1(
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut i: DWORD;

    if dwDataLen < 3 {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }
    i = 2;
    while i < dwDataLen {
        if *abData.offset(i as isize) == 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i == dwDataLen
        || *dwBufferLen < dwDataLen.wrapping_sub(i).wrapping_sub(1)
        || *abData.offset(0 as isize) != 0x00
        || *abData.offset(1 as isize) != (RSAENH_PKC_BLOCKTYPE as u8)
    {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    *dwBufferLen = dwDataLen.wrapping_sub(i).wrapping_sub(1);
    memmove(
        abBuffer as *mut core::ffi::c_void,
        abData.offset(i as isize).offset(1 as isize) as *const core::ffi::c_void,
        *dwBufferLen as usize,
    );
    (TRUE as i32)
}

unsafe extern "C" fn unpad_data_oaep(
    hProv: HCRYPTPROV,
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut blobDbMask: CRYPT_DATA_BLOB = _CRYPTOAPI_BLOB {
        cbData: 0 as DWORD,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut blobSeedMask: CRYPT_DATA_BLOB = _CRYPTOAPI_BLOB {
        cbData: 0 as DWORD,
        pbData: core::ptr::null_mut::<BYTE>(),
    };
    let mut hHash: HCRYPTHASH = 0;
    let mut pbBuffer: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut pbHashValue: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut pbPaddedSeed: *const BYTE = core::ptr::null::<BYTE>();
    let mut pbPaddedDb: *const BYTE = core::ptr::null::<BYTE>();
    let mut pbUnpaddedSeed: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut pbUnpaddedDb: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut dwLen: DWORD = 0;
    let mut dwHashLen: DWORD = 0;
    let mut dwSeedLen: DWORD = 0;
    let mut dwDbLen: DWORD = 0;
    let mut dwZeroCount: DWORD = 0;
    let mut dwMsgCount: DWORD = 0;
    let mut result: BOOL = 0;
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut i: DWORD = 0;

    'done: {
        RSAENH_CPCreateHash(hProv, CALG_SHA1, 0, 0, &raw mut hHash);
        RSAENH_CPHashData(hProv, hHash, core::ptr::null(), 0, 0);
        dwLen = core::mem::size_of::<DWORD>() as DWORD;
        RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_HASHSIZE,
            &raw mut dwHashLen as *mut BYTE,
            &raw mut dwLen,
            0,
        );
        if dwDataLen < 2 * dwHashLen + 2 {
            SetLastError((NTE_BAD_DATA) as DWORD);
            break 'done;
        }

        /* Get default hash value */
        pbHashValue = malloc(dwHashLen as size_t) as *mut BYTE;
        if pbHashValue.is_null() {
            SetLastError((NTE_NO_MEMORY) as DWORD);
            break 'done;
        }
        dwLen = dwHashLen;
        RSAENH_CPGetHashParam(hProv, hHash, HP_HASHVAL, pbHashValue, &raw mut dwLen, 0);

        /* Store seed and DB */
        pbBuffer = malloc((dwDataLen - 1) as size_t) as *mut BYTE;
        if pbBuffer.is_null() {
            SetLastError((NTE_NO_MEMORY) as DWORD);
            break 'done;
        }

        pbPaddedSeed = abData.offset(1 as isize);
        pbPaddedDb = abData.offset((1 + dwHashLen) as isize);
        pbUnpaddedSeed = pbBuffer;
        pbUnpaddedDb = pbBuffer.offset(dwHashLen as isize);
        dwSeedLen = dwHashLen;
        dwDbLen = dwDataLen - dwHashLen - 1;

        /* Get unpadded seed */
        result = pkcs1_mgf1(hProv, pbPaddedDb, dwDbLen, dwSeedLen, &raw mut blobSeedMask);
        if result == 0 {
            break 'done;
        }
        i = 0;
        while i < dwSeedLen {
            *pbUnpaddedSeed.offset(i as isize) =
                *pbPaddedSeed.offset(i as isize) ^ *blobSeedMask.pbData.offset(i as isize);
            i += 1;
        }

        /* Get unpadded DB */
        result = pkcs1_mgf1(
            hProv,
            pbUnpaddedSeed,
            dwSeedLen,
            dwDbLen,
            &raw mut blobDbMask,
        );
        if result == 0 {
            break 'done;
        }
        i = 0;
        while i < dwDbLen {
            *pbUnpaddedDb.offset(i as isize) =
                *pbPaddedDb.offset(i as isize) ^ *blobDbMask.pbData.offset(i as isize);
            i += 1;
        }

        /* Compare hash in DB */
        result = memcmp(
            (pbUnpaddedDb).cast_const().cast(),
            (pbHashValue).cast_const().cast(),
            (dwHashLen) as _,
        );

        /* Get count of zero paddings(PS) */
        dwZeroCount = 0;
        while dwHashLen + dwZeroCount + 1 <= dwDbLen
            && *pbUnpaddedDb.offset((dwHashLen + dwZeroCount) as isize) == 0
        {
            dwZeroCount += 1;
        }
        dwMsgCount = dwDbLen - dwHashLen - dwZeroCount - 1;

        if dwHashLen + dwZeroCount + 1 > dwDbLen
            || *abData.offset(0 as isize) != 0
            || result != 0
            || *pbUnpaddedDb.offset((dwHashLen + dwZeroCount) as isize) != 1
            || *dwBufferLen < dwMsgCount
        {
            SetLastError((NTE_BAD_DATA) as DWORD);
            break 'done;
        }

        *dwBufferLen = dwMsgCount;
        memcpy(
            (abBuffer).cast(),
            (pbUnpaddedDb.offset((dwHashLen + dwZeroCount + 1) as isize))
                .cast_const()
                .cast(),
            dwMsgCount as size_t,
        );
        ret = (TRUE) as BOOL;
    }
    RSAENH_CPDestroyHash(hProv, hHash);
    free(pbHashValue as *mut core::ffi::c_void);
    free(pbBuffer as *mut core::ffi::c_void);
    free_data_blob(&raw mut blobDbMask);
    free_data_blob(&raw mut blobSeedMask);
    ret
}

unsafe extern "C" fn unpad_data(
    hProv: HCRYPTPROV,
    abData: *const BYTE,
    dwDataLen: DWORD,
    abBuffer: *mut BYTE,
    dwBufferLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    if dwFlags == CRYPT_OAEP {
        return unpad_data_oaep(hProv, abData, dwDataLen, abBuffer, dwBufferLen, dwFlags);
    } else {
        return unpad_data_pkcs1(abData, dwDataLen, abBuffer, dwBufferLen, dwFlags);
    }
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPAcquireContext(
    mut phProv: *mut HCRYPTPROV,
    mut pszContainer: LPSTR,
    mut dwFlags: DWORD,
    mut pVTable: PVTableProvStruc,
) -> BOOL {
    let mut szKeyContainerName: [CHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    WINE_TRACE!(
        "(phProv=%p, pszContainer=%s, dwFlags=%08lx, pVTable=%p)\n",
        phProv,
        debugstr_a(pszContainer as *const ::core::ffi::c_char),
        dwFlags,
        pVTable
    );
    if !pszContainer.is_null() && *pszContainer as ::core::ffi::c_int != 0 {
        lstrcpynA(
            &raw mut szKeyContainerName as LPSTR,
            pszContainer as LPCSTR,
            (MAX_PATH as i32),
        );
    } else {
        let mut dwLen: DWORD = core::mem::size_of::<[CHAR; (MAX_PATH) as _]>() as DWORD;
        if GetUserNameA(&raw mut szKeyContainerName as LPSTR, &raw mut dwLen) == 0 {
            return (FALSE) as BOOL;
        }
    }
    let __flags_masked: DWORD =
        dwFlags & (CRYPT_NEWKEYSET | CRYPT_VERIFYCONTEXT | CRYPT_DELETEKEYSET) as DWORD;
    match __flags_masked {
        x if x == 0 as DWORD => {
            *phProv = read_key_container(
                &raw mut szKeyContainerName as PCHAR,
                dwFlags,
                pVTable as *const VTableProvStruc,
            );
        }
        x if x == CRYPT_DELETEKEYSET as DWORD => {
            return delete_container_key(
                &raw mut szKeyContainerName as *mut CHAR as LPCSTR,
                dwFlags,
            );
        }
        x if x == CRYPT_NEWKEYSET as DWORD => {
            *phProv = read_key_container(
                &raw mut szKeyContainerName as PCHAR,
                dwFlags,
                pVTable as *const VTableProvStruc,
            );
            if *phProv != (INVALID_HANDLE_VALUE as HCRYPTPROV) {
                release_handle(
                    &raw mut handle_table,
                    *phProv,
                    RSAENH_MAGIC_CONTAINER as DWORD,
                );
                WINE_TRACE!("Can't create new keyset, already exists\n");
                SetLastError(NTE_EXISTS as DWORD);
                return (FALSE) as BOOL;
            }
            *phProv = new_key_container(
                &raw mut szKeyContainerName as *mut CHAR as PCCH,
                dwFlags,
                pVTable as *const VTableProvStruc,
            );
        }
        x if x == (CRYPT_VERIFYCONTEXT | CRYPT_NEWKEYSET) as DWORD
            || x == CRYPT_VERIFYCONTEXT as DWORD =>
        {
            if !pszContainer.is_null() && *pszContainer as ::core::ffi::c_int != 0 {
                WINE_TRACE!("pszContainer should be empty\n");
                SetLastError(NTE_BAD_FLAGS as DWORD);
                return (FALSE) as BOOL;
            }
            *phProv = new_key_container(
                b"\0" as *const u8 as PCCH,
                dwFlags,
                pVTable as *const VTableProvStruc,
            );
        }
        _ => {
            *phProv = INVALID_HANDLE_VALUE as HCRYPTPROV;
            SetLastError(NTE_BAD_FLAGS as DWORD);
            return (FALSE) as BOOL;
        }
    }
    if *phProv != (INVALID_HANDLE_VALUE as HCRYPTPROV) {
        SetLastError(ERROR_SUCCESS as DWORD);
        return (TRUE) as BOOL;
    } else {
        return (FALSE) as BOOL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPCreateHash(
    mut hProv: HCRYPTPROV,
    mut Algid: ALG_ID,
    mut hKey: HCRYPTKEY,
    mut dwFlags: DWORD,
    mut phHash: *mut HCRYPTHASH,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    let mut pCryptHash: *mut CRYPTHASH = core::ptr::null_mut::<CRYPTHASH>();
    let mut peaAlgidInfo: *const PROV_ENUMALGS_EX = core::ptr::null::<PROV_ENUMALGS_EX>();
    WINE_TRACE!(
        "(hProv=%08Ix, Algid=%08x, hKey=%08Ix, dwFlags=%08lx, phHash=%p)\n",
        hProv,
        Algid,
        hKey,
        dwFlags,
        phHash
    );

    peaAlgidInfo = get_algid_info(hProv, Algid);
    if peaAlgidInfo.is_null() {
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError(NTE_BAD_FLAGS as DWORD);
        return (FALSE) as BOOL;
    }

    if Algid == CALG_MAC as ALG_ID
        || Algid == CALG_HMAC as ALG_ID
        || Algid == CALG_SCHANNEL_MASTER_HASH as ALG_ID
        || Algid == CALG_TLS1PRF as ALG_ID
    {
        if lookup_handle(
            &raw mut handle_table,
            hKey,
            RSAENH_MAGIC_KEY as DWORD,
            &raw mut pCryptKey as *mut *mut OBJECTHDR,
        ) == 0
        {
            SetLastError(NTE_BAD_KEY as DWORD);
            return (FALSE) as BOOL;
        }

        if (Algid == CALG_MAC as ALG_ID)
            && (GET_ALG_TYPE!((*pCryptKey).aiAlgid) != ALG_TYPE_BLOCK as DWORD)
        {
            SetLastError(NTE_BAD_KEY as DWORD);
            return (FALSE) as BOOL;
        }

        if (Algid == CALG_SCHANNEL_MASTER_HASH as ALG_ID || Algid == CALG_TLS1PRF as ALG_ID)
            && ((*pCryptKey).aiAlgid != CALG_TLS1_MASTER as ALG_ID)
        {
            SetLastError(NTE_BAD_KEY as DWORD);
            return (FALSE) as BOOL;
        }
        if Algid == CALG_SCHANNEL_MASTER_HASH as ALG_ID
            && (((*pCryptKey).siSChannelInfo.blobClientRandom.cbData == 0)
                || ((*pCryptKey).siSChannelInfo.blobServerRandom.cbData == 0))
        {
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }

        if (Algid == CALG_TLS1PRF as ALG_ID)
            && ((*pCryptKey).dwState != RSAENH_KEYSTATE_MASTERKEY as DWORD)
        {
            SetLastError(NTE_BAD_KEY_STATE as DWORD);
            return (FALSE) as BOOL;
        }
    }

    *phHash = new_object(
        &raw mut handle_table,
        core::mem::size_of::<CRYPTHASH>() as size_t,
        RSAENH_MAGIC_HASH as DWORD,
        Some(destroy_hash as unsafe extern "C" fn(*mut OBJECTHDR) -> ()),
        &raw mut pCryptHash as *mut *mut OBJECTHDR,
    ) as HCRYPTHASH;
    if pCryptHash.is_null() {
        return (FALSE) as BOOL;
    }

    (*pCryptHash).aiAlgid = Algid;
    (*pCryptHash).hKey = hKey;
    if Algid == CALG_MAC as ALG_ID {
        (*pCryptHash).key_alg_id = (*pCryptKey).aiAlgid;
        setup_key(pCryptKey);
        duplicate_key_impl(
            (*pCryptKey).aiAlgid,
            &raw mut (*pCryptKey).context,
            &raw mut (*pCryptHash).key_context,
        );
        memcpy(
            &raw mut (*pCryptHash).abChainVector as *mut BYTE as *mut ::core::ffi::c_void,
            &raw mut (*pCryptKey).abChainVector as *mut BYTE as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[BYTE; 24]>() as size_t,
        );
    }
    (*pCryptHash).hProv = hProv;
    (*pCryptHash).dwState = RSAENH_HASHSTATE_HASHING as DWORD;
    (*pCryptHash).pHMACInfo = core::ptr::null_mut::<_HMAC_INFO>();
    memset(
        &raw mut (*pCryptHash).hash as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hash>() as size_t,
    );
    (*pCryptHash).dwHashSize = (*peaAlgidInfo).dwDefaultLen >> (3 as DWORD);
    (*pCryptHash).buffered_hash_bytes = 0 as DWORD;
    init_data_blob(&raw mut (*pCryptHash).tpPRFParams.blobLabel);
    init_data_blob(&raw mut (*pCryptHash).tpPRFParams.blobSeed);

    if Algid == CALG_SCHANNEL_MASTER_HASH as ALG_ID {
        static keyex: [::core::ffi::c_char; 14] = unsafe {
            ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"key expansion\0")
        };
        let mut key_expansion: [BYTE; 14] = [0; 14];
        let mut blobRandom: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
            cbData: 0,
            pbData: core::ptr::null_mut::<BYTE>(),
        };
        let mut blobKeyExpansion: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
            cbData: 13 as DWORD,
            pbData: &raw mut key_expansion as *mut BYTE,
        };

        memcpy(
            &raw mut key_expansion as *mut BYTE as *mut ::core::ffi::c_void,
            &raw const keyex as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t,
        );

        if (*pCryptKey).dwState != RSAENH_KEYSTATE_MASTERKEY as DWORD {
            static msec: [::core::ffi::c_char; 14] = unsafe {
                ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"master secret\0")
            };
            let mut master_secret: [BYTE; 14] = [0; 14];
            let mut blobLabel: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
                cbData: 13 as DWORD,
                pbData: &raw mut master_secret as *mut BYTE,
            };
            let mut abKeyValue: [BYTE; 48] = [0; 48];

            memcpy(
                &raw mut master_secret as *mut BYTE as *mut ::core::ffi::c_void,
                &raw const msec as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t,
            );

            /* See RFC 2246, chapter 8.1 */
            if concat_data_blobs(
                &raw mut blobRandom,
                &raw mut (*pCryptKey).siSChannelInfo.blobClientRandom,
                &raw mut (*pCryptKey).siSChannelInfo.blobServerRandom,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            tls1_prf(
                hProv,
                hKey,
                &raw mut blobLabel,
                &raw mut blobRandom,
                &raw mut abKeyValue as *mut BYTE,
                48 as DWORD,
            );
            (*pCryptKey).dwState = RSAENH_KEYSTATE_MASTERKEY as DWORD;
            memcpy(
                &raw mut (*pCryptKey).abKeyValue as *mut BYTE as *mut ::core::ffi::c_void,
                &raw mut abKeyValue as *mut BYTE as *const ::core::ffi::c_void,
                48 as size_t,
            );
            free_data_blob(&raw mut blobRandom);
        }

        /* See RFC 2246, chapter 6.3 */
        if concat_data_blobs(
            &raw mut blobRandom,
            &raw mut (*pCryptKey).siSChannelInfo.blobServerRandom,
            &raw mut (*pCryptKey).siSChannelInfo.blobClientRandom,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        tls1_prf(
            hProv,
            hKey,
            &raw mut blobKeyExpansion,
            &raw mut blobRandom,
            &raw mut (*pCryptHash).abHashValue as *mut BYTE,
            RSAENH_MAX_HASH_SIZE as DWORD,
        );
        free_data_blob(&raw mut blobRandom);
    }

    return init_hash(pCryptHash);
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDestroyHash(hProv: HCRYPTPROV, hHash: HCRYPTHASH) -> BOOL {
    if ((is_valid_handle(&raw mut handle_table, hProv, RSAENH_MAGIC_CONTAINER)) == 0) {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if ((release_handle(&raw mut handle_table, hHash, RSAENH_MAGIC_HASH)) == 0) {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDestroyKey(hProv: HCRYPTPROV, hKey: HCRYPTKEY) -> BOOL {
    if ((is_valid_handle(&raw mut handle_table, hProv, RSAENH_MAGIC_CONTAINER)) == 0) {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if ((release_handle(&raw mut handle_table, hKey, RSAENH_MAGIC_KEY)) == 0) {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDuplicateHash(
    hUID: HCRYPTPROV,
    hHash: HCRYPTHASH,
    pdwReserved: *mut DWORD,
    dwFlags: DWORD,
    phHash: *mut HCRYPTHASH,
) -> BOOL {
    let mut pSrcHash: *mut CRYPTHASH = core::ptr::null_mut();
    let mut pDestHash: *mut CRYPTHASH = core::ptr::null_mut();

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hUID as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER as DWORD,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash as HCRYPTKEY,
        RSAENH_MAGIC_HASH as DWORD,
        &mut pSrcHash as *mut *mut CRYPTHASH as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    if phHash.is_null() || !pdwReserved.is_null() || dwFlags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    *phHash = new_object(
        core::ptr::addr_of_mut!(handle_table),
        core::mem::size_of::<CRYPTHASH>() as size_t,
        RSAENH_MAGIC_HASH as DWORD,
        Some(destroy_hash),
        &mut pDestHash as *mut *mut CRYPTHASH as *mut *mut OBJECTHDR,
    ) as HCRYPTHASH;
    if *phHash != INVALID_HANDLE_VALUE as HCRYPTHASH {
        *pDestHash = *pSrcHash;
        copy_hmac_info(
            core::ptr::addr_of_mut!((*pDestHash).pHMACInfo),
            (*pSrcHash).pHMACInfo as *const HMAC_INFO,
            0 as DWORD,
        );
        copy_data_blob(
            core::ptr::addr_of_mut!((*pDestHash).tpPRFParams.blobLabel),
            core::ptr::addr_of_mut!((*pSrcHash).tpPRFParams.blobLabel),
        );
        copy_data_blob(
            core::ptr::addr_of_mut!((*pDestHash).tpPRFParams.blobSeed),
            core::ptr::addr_of_mut!((*pSrcHash).tpPRFParams.blobSeed),
        );
    }

    (*phHash != INVALID_HANDLE_VALUE as HCRYPTHASH) as BOOL
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDuplicateKey(
    hUID: HCRYPTPROV,
    hKey: HCRYPTKEY,
    pdwReserved: *mut DWORD,
    dwFlags: DWORD,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pSrcKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut pDestKey: *mut CRYPTKEY = core::ptr::null_mut();

    if is_valid_handle(
        &raw mut handle_table,
        hUID as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        &raw mut handle_table,
        hKey,
        RSAENH_MAGIC_KEY,
        &raw mut pSrcKey as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    if phKey.is_null() || !pdwReserved.is_null() || dwFlags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    *phKey = new_object(
        &raw mut handle_table,
        core::mem::size_of::<CRYPTKEY>() as size_t,
        RSAENH_MAGIC_KEY,
        Some(destroy_key as unsafe extern "C" fn(*mut OBJECTHDR) -> ()),
        &raw mut pDestKey as *mut *mut OBJECTHDR,
    );
    if *phKey != INVALID_HANDLE_VALUE as HCRYPTKEY {
        *pDestKey = *pSrcKey;
        copy_data_blob(
            &raw mut (*pDestKey).siSChannelInfo.blobServerRandom,
            &raw mut (*pSrcKey).siSChannelInfo.blobServerRandom,
        );
        copy_data_blob(
            &raw mut (*pDestKey).siSChannelInfo.blobClientRandom,
            &raw mut (*pSrcKey).siSChannelInfo.blobClientRandom,
        );
        duplicate_key_impl(
            (*pSrcKey).aiAlgid,
            &raw mut (*pSrcKey).context,
            &raw mut (*pDestKey).context,
        );
        return (TRUE) as BOOL;
    } else {
        return (FALSE) as BOOL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPEncrypt(
    hProv: HCRYPTPROV,
    hKey: HCRYPTKEY,
    hHash: HCRYPTHASH,
    Final: BOOL,
    dwFlags: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
    dwBufLen: DWORD,
) -> BOOL {
    let mut Final = Final;
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 && dwFlags != CRYPT_OAEP {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hKey,
        RSAENH_MAGIC_KEY,
        &mut pCryptKey as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    if (*pCryptKey).aiAlgid == CALG_RC2 {
        let mut info: *const PROV_ENUMALGS_EX;

        info = get_algid_info(hProv, (*pCryptKey).aiAlgid);
        if info.is_null() {
            SetLastError((NTE_BAD_KEY) as DWORD);
            return (FALSE) as BOOL;
        }
        if (*pCryptKey).dwKeyLen > (*info).dwMaxLen / 8 {
            SetLastError((NTE_BAD_KEY) as DWORD);
            return (FALSE) as BOOL;
        }
    }

    if (*pCryptKey).dwState == RSAENH_KEYSTATE_IDLE {
        (*pCryptKey).dwState = RSAENH_KEYSTATE_ENCRYPTING;
    }

    if (*pCryptKey).dwState != RSAENH_KEYSTATE_ENCRYPTING {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash,
        RSAENH_MAGIC_HASH,
    ) != 0
    {
        if RSAENH_CPHashData(hProv, hHash, pbData, *pdwDataLen, 0) == 0 {
            return (FALSE) as BOOL;
        }
    }

    if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_BLOCK {
        if block_encrypt(
            pCryptKey,
            pbData,
            pdwDataLen,
            dwBufLen,
            Final,
            core::ptr::addr_of_mut!((*pCryptKey).context),
            core::ptr::addr_of_mut!((*pCryptKey).abChainVector) as *mut BYTE,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        if pbData.is_null() {
            return (TRUE) as BOOL;
        }
    } else if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_STREAM {
        if pbData.is_null() {
            *pdwDataLen = dwBufLen;
            return (TRUE) as BOOL;
        }
        encrypt_stream_impl(
            (*pCryptKey).aiAlgid,
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pbData,
            *pdwDataLen,
        );
    } else if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_RSA {
        if (*pCryptKey).aiAlgid == CALG_RSA_SIGN {
            SetLastError((NTE_BAD_KEY) as DWORD);
            return (FALSE) as BOOL;
        }
        if pbData.is_null() {
            *pdwDataLen = (*pCryptKey).dwBlockLen;
            return (TRUE) as BOOL;
        }
        if dwBufLen < (*pCryptKey).dwBlockLen {
            SetLastError(ERROR_MORE_DATA);
            return (FALSE) as BOOL;
        }
        if pad_data(
            hProv,
            pbData,
            *pdwDataLen,
            pbData,
            (*pCryptKey).dwBlockLen,
            dwFlags,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        encrypt_block_impl(
            (*pCryptKey).aiAlgid,
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pbData,
            pbData,
        );
        *pdwDataLen = (*pCryptKey).dwBlockLen;
        Final = (TRUE as i32);
    } else {
        SetLastError((NTE_BAD_TYPE) as DWORD);
        return (FALSE) as BOOL;
    }

    if Final != 0 {
        setup_key(pCryptKey);
    }

    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDecrypt(
    hProv: HCRYPTPROV,
    hKey: HCRYPTKEY,
    hHash: HCRYPTHASH,
    Final: BOOL,
    dwFlags: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut in_: *mut BYTE = core::ptr::null_mut();
    let mut out: [BYTE; RSAENH_MAX_BLOCK_SIZE] = [0; RSAENH_MAX_BLOCK_SIZE];
    let mut o: [BYTE; RSAENH_MAX_BLOCK_SIZE] = [0; RSAENH_MAX_BLOCK_SIZE];
    let mut i: DWORD;
    let mut j: DWORD;
    let mut k: DWORD;
    let mut dwMax: DWORD;
    let mut Final = Final;

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 && dwFlags != CRYPT_OAEP {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hKey,
        RSAENH_MAGIC_KEY,
        core::ptr::addr_of_mut!(pCryptKey) as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    if (*pCryptKey).dwState == RSAENH_KEYSTATE_IDLE {
        (*pCryptKey).dwState = RSAENH_KEYSTATE_ENCRYPTING;
    }

    if (*pCryptKey).dwState != RSAENH_KEYSTATE_ENCRYPTING {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    if Final != 0 && *pdwDataLen == 0 {
        SetLastError((NTE_BAD_LEN) as DWORD);
        return (FALSE) as BOOL;
    }

    dwMax = *pdwDataLen;

    if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_BLOCK {
        i = 0;
        in_ = pbData;
        while i < *pdwDataLen {
            match (*pCryptKey).dwMode {
                CRYPT_MODE_ECB => {
                    decrypt_block_impl(
                        (*pCryptKey).aiAlgid,
                        core::ptr::addr_of_mut!((*pCryptKey).context),
                        in_,
                        out.as_mut_ptr(),
                    );
                }
                CRYPT_MODE_CBC => {
                    decrypt_block_impl(
                        (*pCryptKey).aiAlgid,
                        core::ptr::addr_of_mut!((*pCryptKey).context),
                        in_,
                        out.as_mut_ptr(),
                    );
                    j = 0;
                    while j < (*pCryptKey).dwBlockLen {
                        out[j as usize] ^= (*pCryptKey).abChainVector[j as usize];
                        j += 1;
                    }
                    memcpy(
                        (core::ptr::addr_of_mut!((*pCryptKey).abChainVector) as *mut BYTE).cast(),
                        (in_).cast_const().cast(),
                        ((*pCryptKey).dwBlockLen) as _,
                    );
                }
                CRYPT_MODE_CFB => {
                    j = 0;
                    while j < (*pCryptKey).dwBlockLen {
                        encrypt_block_impl(
                            (*pCryptKey).aiAlgid,
                            core::ptr::addr_of_mut!((*pCryptKey).context),
                            core::ptr::addr_of_mut!((*pCryptKey).abChainVector) as *mut BYTE,
                            o.as_mut_ptr(),
                        );
                        out[j as usize] = *in_.add(j as usize) ^ o[0 as usize];
                        k = 0;
                        while k < (*pCryptKey).dwBlockLen - 1 {
                            (*pCryptKey).abChainVector[k as usize] =
                                (*pCryptKey).abChainVector[(k + 1) as usize];
                            k += 1;
                        }
                        (*pCryptKey).abChainVector[k as usize] = *in_.add(j as usize);
                        j += 1;
                    }
                }
                _ => {
                    SetLastError((NTE_BAD_ALGID) as DWORD);
                    return (FALSE) as BOOL;
                }
            }
            memcpy(
                (in_).cast(),
                (out.as_mut_ptr()).cast_const().cast(),
                ((*pCryptKey).dwBlockLen) as _,
            );
            i += (*pCryptKey).dwBlockLen;
            in_ = in_.add((*pCryptKey).dwBlockLen as usize);
        }
        if Final != 0 {
            if *pbData.add((*pdwDataLen - 1) as usize) != 0
                && *pbData.add((*pdwDataLen - 1) as usize) as DWORD <= (*pCryptKey).dwBlockLen
                && *pbData.add((*pdwDataLen - 1) as usize) as DWORD <= *pdwDataLen
            {
                let mut padOkay: BOOL = (TRUE) as BOOL;

                /* check that every pad byte has the same value */
                i = 1;
                while padOkay != 0 && i < *pbData.add((*pdwDataLen - 1) as usize) as DWORD {
                    if *pbData.add((*pdwDataLen - i - 1) as usize)
                        != *pbData.add((*pdwDataLen - 1) as usize)
                    {
                        padOkay = (FALSE) as BOOL;
                    }
                    i += 1;
                }
                if padOkay != 0 {
                    *pdwDataLen -= *pbData.add((*pdwDataLen - 1) as usize) as DWORD;
                } else {
                    SetLastError((NTE_BAD_DATA) as DWORD);
                    setup_key(pCryptKey);
                    return (FALSE) as BOOL;
                }
            } else {
                SetLastError((NTE_BAD_DATA) as DWORD);
                setup_key(pCryptKey);
                return (FALSE) as BOOL;
            }
        }
    } else if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_STREAM {
        encrypt_stream_impl(
            (*pCryptKey).aiAlgid,
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pbData,
            *pdwDataLen,
        );
    } else if GET_ALG_TYPE!((*pCryptKey).aiAlgid) == ALG_TYPE_RSA {
        if (*pCryptKey).aiAlgid == CALG_RSA_SIGN {
            SetLastError((NTE_BAD_KEY) as DWORD);
            return (FALSE) as BOOL;
        }
        decrypt_block_impl(
            (*pCryptKey).aiAlgid,
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pbData,
            pbData,
        );
        if unpad_data(
            hProv,
            pbData,
            (*pCryptKey).dwBlockLen,
            pbData,
            pdwDataLen,
            dwFlags,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        Final = (TRUE as i32);
    } else {
        SetLastError((NTE_BAD_TYPE) as DWORD);
        return (FALSE) as BOOL;
    }

    if Final != 0 {
        setup_key(pCryptKey);
    }

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash as HCRYPTKEY,
        RSAENH_MAGIC_HASH,
    ) != 0
    {
        if *pdwDataLen > dwMax || RSAENH_CPHashData(hProv, hHash, pbData, *pdwDataLen, 0) == 0 {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn crypt_export_simple(
    pCryptKey: *mut CRYPTKEY,
    pPubKey: *mut CRYPTKEY,
    dwFlags: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let pBlobHeader: *mut BLOBHEADER = pbData as *mut BLOBHEADER;
    let pAlgid: *mut ALG_ID = pBlobHeader.offset(1 as isize) as *mut ALG_ID;
    let mut dwDataLen: DWORD;

    if !((GET_ALG_CLASS!((*pCryptKey).aiAlgid) & (ALG_CLASS_DATA_ENCRYPT | ALG_CLASS_MSG_ENCRYPT))
        != 0)
    {
        SetLastError((NTE_BAD_KEY) as DWORD); /* FIXME: error code? */
        return (FALSE) as BOOL;
    }

    dwDataLen = (core::mem::size_of::<BLOBHEADER>()
        + core::mem::size_of::<ALG_ID>()
        + (*pPubKey).dwBlockLen as usize) as DWORD;
    if !pbData.is_null() {
        if *pdwDataLen < dwDataLen {
            SetLastError(ERROR_MORE_DATA);
            *pdwDataLen = dwDataLen;
            return (FALSE) as BOOL;
        }

        (*pBlobHeader).bType = (SIMPLEBLOB as u8);
        (*pBlobHeader).bVersion = (CUR_BLOB_VERSION as u8);
        (*pBlobHeader).reserved = 0;
        (*pBlobHeader).aiKeyAlg = (*pCryptKey).aiAlgid;

        *pAlgid = (*pPubKey).aiAlgid;

        if pad_data(
            (*pCryptKey).hProv,
            (*pCryptKey).abKeyValue.as_mut_ptr(),
            (*pCryptKey).dwKeyLen,
            pAlgid.offset(1 as isize) as *mut BYTE,
            (*pPubKey).dwBlockLen,
            dwFlags,
        ) == 0
        {
            return (FALSE) as BOOL;
        }

        encrypt_block_impl(
            (*pPubKey).aiAlgid,
            core::ptr::addr_of_mut!((*pPubKey).context),
            pAlgid.offset(1 as isize) as *mut BYTE,
            pAlgid.offset(1 as isize) as *mut BYTE,
        );
    }
    *pdwDataLen = dwDataLen;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn crypt_export_public_key(
    pCryptKey: *mut CRYPTKEY,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let pBlobHeader: *mut BLOBHEADER = pbData as *mut BLOBHEADER;
    let pRSAPubKey: *mut RSAPUBKEY = pBlobHeader.offset(1 as isize) as *mut RSAPUBKEY;
    let mut dwDataLen: DWORD;

    if ((*pCryptKey).aiAlgid != CALG_RSA_KEYX as ALG_ID)
        && ((*pCryptKey).aiAlgid != CALG_RSA_SIGN as ALG_ID)
    {
        SetLastError(NTE_BAD_KEY as DWORD);
        return (FALSE) as BOOL;
    }

    dwDataLen = (core::mem::size_of::<BLOBHEADER>() as DWORD)
        .wrapping_add(core::mem::size_of::<RSAPUBKEY>() as DWORD)
        .wrapping_add((*pCryptKey).dwKeyLen);
    if !pbData.is_null() {
        if *pdwDataLen < dwDataLen {
            SetLastError(ERROR_MORE_DATA as DWORD);
            *pdwDataLen = dwDataLen;
            return (FALSE) as BOOL;
        }

        (*pBlobHeader).bType = PUBLICKEYBLOB as BYTE;
        (*pBlobHeader).bVersion = CUR_BLOB_VERSION as BYTE;
        (*pBlobHeader).reserved = 0 as WORD;
        (*pBlobHeader).aiKeyAlg = (*pCryptKey).aiAlgid;

        (*pRSAPubKey).magic = RSAENH_MAGIC_RSA1 as DWORD;
        (*pRSAPubKey).bitlen = (*pCryptKey).dwKeyLen << 3;

        export_public_key_impl(
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pRSAPubKey.offset(1 as isize) as *mut BYTE,
            core::ptr::addr_of_mut!((*pRSAPubKey).pubexp),
        );
    }
    *pdwDataLen = dwDataLen;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn crypt_export_private_key(
    pCryptKey: *mut CRYPTKEY,
    force: BOOL,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let pBlobHeader: *mut BLOBHEADER = pbData as *mut BLOBHEADER;
    let pRSAPubKey: *mut RSAPUBKEY = pBlobHeader.offset(1 as isize) as *mut RSAPUBKEY;
    let mut dwDataLen: DWORD;

    if (*pCryptKey).aiAlgid != CALG_RSA_KEYX as ALG_ID
        && (*pCryptKey).aiAlgid != CALG_RSA_SIGN as ALG_ID
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }
    if force == 0 && !((*pCryptKey).dwPermissions & CRYPT_EXPORT != 0) {
        SetLastError((NTE_BAD_KEY_STATE) as DWORD);
        return (FALSE) as BOOL;
    }

    dwDataLen = (core::mem::size_of::<BLOBHEADER>() as DWORD)
        .wrapping_add(core::mem::size_of::<RSAPUBKEY>() as DWORD)
        .wrapping_add(2u32.wrapping_mul((*pCryptKey).dwKeyLen))
        .wrapping_add(5u32.wrapping_mul(((*pCryptKey).dwKeyLen.wrapping_add(1)) >> 1));
    if !pbData.is_null() {
        if *pdwDataLen < dwDataLen {
            SetLastError(ERROR_MORE_DATA);
            *pdwDataLen = dwDataLen;
            return (FALSE) as BOOL;
        }

        (*pBlobHeader).bType = (PRIVATEKEYBLOB as u8);
        (*pBlobHeader).bVersion = (CUR_BLOB_VERSION as u8);
        (*pBlobHeader).reserved = 0;
        (*pBlobHeader).aiKeyAlg = (*pCryptKey).aiAlgid;

        (*pRSAPubKey).magic = RSAENH_MAGIC_RSA2;
        (*pRSAPubKey).bitlen = (*pCryptKey).dwKeyLen << 3;
        export_private_key_impl(
            &raw mut (*pCryptKey).context,
            pRSAPubKey.offset(1 as isize) as *mut BYTE,
            &raw mut (*pRSAPubKey).pubexp,
        );
    }
    *pdwDataLen = dwDataLen;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn crypt_export_plaintext_key(
    mut pCryptKey: *mut CRYPTKEY,
    mut pbData: *mut BYTE,
    mut pdwDataLen: *mut DWORD,
) -> BOOL {
    let mut pBlobHeader: *mut BLOBHEADER = pbData as *mut BLOBHEADER;
    let mut pKeyLen: *mut DWORD = pBlobHeader.offset(1 as isize) as *mut DWORD;
    let mut pbKey: *mut BYTE = pKeyLen.offset(1 as isize) as *mut BYTE;
    let mut dwDataLen: DWORD = 0;

    dwDataLen = (::core::mem::size_of::<BLOBHEADER>() as usize)
        .wrapping_add(::core::mem::size_of::<DWORD>() as usize)
        .wrapping_add((*pCryptKey).dwKeyLen as usize) as DWORD;
    if !pbData.is_null() {
        if *pdwDataLen < dwDataLen {
            SetLastError(ERROR_MORE_DATA as DWORD);
            *pdwDataLen = dwDataLen;
            return FALSE as BOOL;
        }

        (*pBlobHeader).bType = PLAINTEXTKEYBLOB as BYTE;
        (*pBlobHeader).bVersion = CUR_BLOB_VERSION as BYTE;
        (*pBlobHeader).reserved = 0 as WORD;
        (*pBlobHeader).aiKeyAlg = (*pCryptKey).aiAlgid;

        *pKeyLen = (*pCryptKey).dwKeyLen;
        memcpy(
            pbKey as *mut ::core::ffi::c_void,
            &raw mut (*pCryptKey).abKeyValue as *mut BYTE as *const ::core::ffi::c_void,
            (*pCryptKey).dwKeyLen as usize,
        );
    }
    *pdwDataLen = dwDataLen;
    return TRUE as BOOL;
}

unsafe extern "C" fn crypt_export_key(
    pCryptKey: *mut CRYPTKEY,
    hPubKey: HCRYPTKEY,
    dwBlobType: DWORD,
    dwFlags: DWORD,
    force: BOOL,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let mut pPubKey: *mut CRYPTKEY = core::ptr::null_mut();

    if dwFlags & CRYPT_SSL2_FALLBACK != 0 {
        if (*pCryptKey).aiAlgid != CALG_SSL2_MASTER {
            SetLastError((NTE_BAD_KEY) as DWORD);
            return (FALSE) as BOOL;
        }
    }

    match (dwBlobType as BYTE) as u32 {
        SIMPLEBLOB => {
            if lookup_handle(
                &raw mut handle_table,
                hPubKey,
                RSAENH_MAGIC_KEY,
                &raw mut pPubKey as *mut *mut OBJECTHDR,
            ) == 0
            {
                SetLastError((NTE_BAD_PUBLIC_KEY) as DWORD);
                return (FALSE) as BOOL;
            }
            crypt_export_simple(pCryptKey, pPubKey, dwFlags, pbData, pdwDataLen)
        }

        PUBLICKEYBLOB => {
            if is_valid_handle(&raw mut handle_table, hPubKey, RSAENH_MAGIC_KEY) != 0 {
                SetLastError((NTE_BAD_KEY) as DWORD);
                return (FALSE) as BOOL;
            }
            crypt_export_public_key(pCryptKey, pbData, pdwDataLen)
        }

        PRIVATEKEYBLOB => crypt_export_private_key(pCryptKey, force, pbData, pdwDataLen),

        PLAINTEXTKEYBLOB => crypt_export_plaintext_key(pCryptKey, pbData, pdwDataLen),

        _ => {
            SetLastError((NTE_BAD_TYPE) as DWORD);
            (FALSE as i32)
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPExportKey(
    hProv: HCRYPTPROV,
    hKey: HCRYPTKEY,
    hPubKey: HCRYPTKEY,
    dwBlobType: DWORD,
    dwFlags: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();

    if ((is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv,
        RSAENH_MAGIC_CONTAINER,
    )) == 0)
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if ((lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hKey,
        RSAENH_MAGIC_KEY,
        &mut pCryptKey as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
    )) == 0)
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    return crypt_export_key(
        pCryptKey,
        hPubKey,
        dwBlobType,
        dwFlags,
        (FALSE) as BOOL,
        pbData,
        pdwDataLen,
    );
}

unsafe extern "C" fn release_and_install_key(
    mut hProv: HCRYPTPROV,
    mut src: HCRYPTKEY,
    mut dest: *mut HCRYPTKEY,
    mut fStoreKey: DWORD,
) {
    RSAENH_CPDestroyKey(hProv, *dest);
    copy_handle(&raw mut handle_table, src, RSAENH_MAGIC_KEY as DWORD, dest);
    if fStoreKey != 0 {
        let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut::<KEYCONTAINER>();
        pKeyContainer = get_key_container(hProv);
        if !pKeyContainer.is_null() {
            store_key_container_keys(pKeyContainer);
            store_key_container_permissions(pKeyContainer);
        }
    }
}

unsafe extern "C" fn import_private_key(
    hProv: HCRYPTPROV,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    dwFlags: DWORD,
    fStoreKey: BOOL,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut();
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let pBlobHeader: *const BLOBHEADER = pbData as *const BLOBHEADER;
    let pRSAPubKey: *const RSAPUBKEY = pBlobHeader.offset(1 as isize) as *const RSAPUBKEY;
    let mut ret: BOOL;

    if dwFlags & CRYPT_IPSEC_HMAC_KEY != 0 {
        WINE_FIXME!("unimplemented for CRYPT_IPSEC_HMAC_KEY\n");
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }
    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }

    if (dwDataLen as usize)
        < (core::mem::size_of::<BLOBHEADER>()).wrapping_add(core::mem::size_of::<RSAPUBKEY>())
    {
        WINE_ERR!(
            "datalen %ld not long enough for a BLOBHEADER + RSAPUBKEY\n",
            dwDataLen
        );
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }
    if (*pRSAPubKey).magic != RSAENH_MAGIC_RSA2 {
        WINE_ERR!("unexpected magic %08lx\n", (*pRSAPubKey).magic);
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }
    if (dwDataLen as usize)
        < (core::mem::size_of::<BLOBHEADER>())
            .wrapping_add(core::mem::size_of::<RSAPUBKEY>())
            .wrapping_add(((*pRSAPubKey).bitlen >> 3) as usize)
            .wrapping_add(
                (5 as DWORD).wrapping_mul(((*pRSAPubKey).bitlen.wrapping_add(8)) >> 4) as usize,
            )
    {
        let expectedLen: DWORD = (core::mem::size_of::<BLOBHEADER>())
            .wrapping_add(core::mem::size_of::<RSAPUBKEY>())
            .wrapping_add(((*pRSAPubKey).bitlen >> 3) as usize)
            .wrapping_add(
                (5 as DWORD).wrapping_mul(((*pRSAPubKey).bitlen.wrapping_add(8)) >> 4) as usize,
            ) as DWORD;
        WINE_ERR!(
            "blob too short for pub key: expect %ld, got %ld\n",
            expectedLen,
            dwDataLen
        );
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    *phKey = new_key(
        hProv,
        (*pBlobHeader).aiKeyAlg,
        ((0 as DWORD_PTR & 0xffff) as WORD as DWORD
            | (((*pRSAPubKey).bitlen as DWORD_PTR & 0xffff) as WORD as DWORD) << 16) as LONG
            as DWORD,
        &mut pCryptKey,
    );
    if *phKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
        return (FALSE) as BOOL;
    }
    setup_key(pCryptKey);
    ret = import_private_key_impl(
        (*pBlobHeader).aiKeyAlg,
        (pRSAPubKey.offset(1 as isize)) as *const BYTE,
        (*pRSAPubKey).bitlen / 8,
        (*pRSAPubKey).pubexp,
        &mut (*pCryptKey).context,
    );
    if ret != 0 {
        if dwFlags & CRYPT_EXPORTABLE != 0 {
            (*pCryptKey).dwPermissions |= CRYPT_EXPORT;
        }
        match (*pBlobHeader).aiKeyAlg {
            AT_SIGNATURE | CALG_RSA_SIGN => {
                WINE_TRACE!("installing signing key\n");
                release_and_install_key(
                    hProv,
                    *phKey,
                    &mut (*pKeyContainer).hSignatureKeyPair,
                    fStoreKey as DWORD,
                );
            }
            AT_KEYEXCHANGE | CALG_RSA_KEYX => {
                WINE_TRACE!("installing key exchange key\n");
                release_and_install_key(
                    hProv,
                    *phKey,
                    &mut (*pKeyContainer).hKeyExchangeKeyPair,
                    fStoreKey as DWORD,
                );
            }
            _ => {}
        }
    }
    return ret;
}

unsafe extern "C" fn import_public_key(
    hProv: HCRYPTPROV,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    dwFlags: DWORD,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let pBlobHeader: *const BLOBHEADER = pbData as *const BLOBHEADER;
    let pRSAPubKey: *const RSAPUBKEY = (pBlobHeader.offset(1 as isize)) as *const RSAPUBKEY;
    let mut algID: ALG_ID;
    let mut ret: BOOL;

    if dwFlags & CRYPT_IPSEC_HMAC_KEY != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if (dwDataLen as usize)
        < (core::mem::size_of::<BLOBHEADER>()).wrapping_add(core::mem::size_of::<RSAPUBKEY>())
        || (*pRSAPubKey).magic != RSAENH_MAGIC_RSA1
        || (dwDataLen as usize)
            < (core::mem::size_of::<BLOBHEADER>())
                .wrapping_add(core::mem::size_of::<RSAPUBKEY>())
                .wrapping_add(((*pRSAPubKey).bitlen >> 3) as usize)
    {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }

    algID = (*pBlobHeader).aiKeyAlg;
    *phKey = new_key(
        hProv,
        algID,
        (MAKELONG!(0, (*pRSAPubKey).bitlen)) as DWORD,
        &mut pCryptKey,
    );
    if *phKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
        return (FALSE) as BOOL;
    }
    setup_key(pCryptKey);
    ret = import_public_key_impl(
        algID,
        (pRSAPubKey.offset(1 as isize)) as *const BYTE,
        (*pRSAPubKey).bitlen / 8,
        (*pRSAPubKey).pubexp,
        &mut (*pCryptKey).context,
    );
    if ret != 0 {
        if dwFlags & CRYPT_EXPORTABLE != 0 {
            (*pCryptKey).dwPermissions |= CRYPT_EXPORT;
        }
    }
    ret
}

unsafe extern "C" fn import_symmetric_key(
    hProv: HCRYPTPROV,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    hPubKey: HCRYPTKEY,
    dwFlags: DWORD,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut pPubKey: *mut CRYPTKEY = core::ptr::null_mut();
    let pBlobHeader: *const BLOBHEADER = pbData as *const BLOBHEADER;
    let pAlgid: *const ALG_ID = pBlobHeader.offset(1 as isize) as *const ALG_ID;
    let pbKeyStream: *const BYTE = pAlgid.offset(1 as isize) as *const BYTE;
    let mut pbDecrypted: *mut BYTE = core::ptr::null_mut();
    let mut dwKeyLen: DWORD = 0;

    if (dwFlags & (CRYPT_IPSEC_HMAC_KEY as DWORD)) != 0 {
        SetLastError(NTE_BAD_FLAGS as DWORD);
        return (FALSE) as BOOL;
    }
    if lookup_handle(
        &raw mut handle_table,
        hPubKey,
        RSAENH_MAGIC_KEY as DWORD,
        &raw mut pPubKey as *mut *mut OBJECTHDR,
    ) == 0
        || (*pPubKey).aiAlgid != CALG_RSA_KEYX as ALG_ID
    {
        SetLastError(NTE_BAD_PUBLIC_KEY as DWORD); /* FIXME: error code? */
        return (FALSE) as BOOL;
    }

    if (dwDataLen as usize)
        < core::mem::size_of::<BLOBHEADER>()
            + core::mem::size_of::<ALG_ID>()
            + (*pPubKey).dwBlockLen as usize
    {
        SetLastError(NTE_BAD_DATA as DWORD); /* FIXME: error code */
        return (FALSE) as BOOL;
    }

    pbDecrypted = malloc((*pPubKey).dwBlockLen as usize) as *mut BYTE;
    if pbDecrypted.is_null() {
        return (FALSE) as BOOL;
    }
    decrypt_block_impl(
        (*pPubKey).aiAlgid,
        &raw mut (*pPubKey).context,
        pbKeyStream,
        pbDecrypted,
    );

    dwKeyLen = RSAENH_MAX_KEY_SIZE as DWORD;
    if unpad_data(
        hProv,
        pbDecrypted,
        (*pPubKey).dwBlockLen,
        pbDecrypted,
        &raw mut dwKeyLen,
        dwFlags,
    ) == 0
    {
        free(pbDecrypted as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    if (*pBlobHeader).aiKeyAlg == CALG_RC2 as ALG_ID {
        let info: *const PROV_ENUMALGS_EX;

        info = get_algid_info(hProv, CALG_RC2 as ALG_ID);
        assert!(!info.is_null());
        if dwKeyLen == 0 {
            dwKeyLen = (*info).dwDefaultLen;
        }
        if dwKeyLen < (*info).dwMinLen / (8 as DWORD) || dwKeyLen > 128 as DWORD {
            WARN!("Invalid RC2 key, len %ld.\n", dwKeyLen);
            *phKey = INVALID_HANDLE_VALUE as HCRYPTKEY;
            SetLastError(NTE_BAD_DATA as DWORD);
        } else {
            *phKey = alloc_key(
                hProv,
                (*pBlobHeader).aiKeyAlg,
                0 as DWORD,
                dwKeyLen << 3,
                &raw mut pCryptKey,
            );
            if *phKey != (INVALID_HANDLE_VALUE as HCRYPTKEY)
                && (*info).dwDefaultLen == 40 as DWORD
                && dwKeyLen > (*info).dwMaxLen / (8 as DWORD)
            {
                (*pCryptKey).dwEffectiveKeyLen = 40 as DWORD;
            }
        }
    } else {
        *phKey = new_key(
            hProv,
            (*pBlobHeader).aiKeyAlg,
            dwKeyLen << 19,
            &raw mut pCryptKey,
        );
    }
    if *phKey == (INVALID_HANDLE_VALUE as HCRYPTKEY) {
        free(pbDecrypted as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    memcpy(
        &raw mut (*pCryptKey).abKeyValue as *mut BYTE as *mut core::ffi::c_void,
        pbDecrypted as *const core::ffi::c_void,
        dwKeyLen as usize,
    );
    free(pbDecrypted as *mut core::ffi::c_void);
    setup_key(pCryptKey);
    if (dwFlags & (CRYPT_EXPORTABLE as DWORD)) != 0 {
        (*pCryptKey).dwPermissions |= CRYPT_EXPORT as DWORD;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn import_plaintext_key(
    mut hProv: HCRYPTPROV,
    mut pbData: *const BYTE,
    mut dwDataLen: DWORD,
    mut dwFlags: DWORD,
    mut phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    let mut pBlobHeader: *const BLOBHEADER = pbData as *const BLOBHEADER;
    let mut pKeyLen: *const DWORD = pBlobHeader.add(1 as usize) as *const DWORD;
    let mut pbKeyStream: *const BYTE = pKeyLen.add(1 as usize) as *const BYTE;

    if (dwDataLen as usize)
        < (core::mem::size_of::<BLOBHEADER>() + core::mem::size_of::<DWORD>() + (*pKeyLen) as usize)
    {
        SetLastError(NTE_BAD_DATA as DWORD); /* FIXME: error code */
        return FALSE as BOOL;
    }

    if (dwFlags & (CRYPT_IPSEC_HMAC_KEY as DWORD)) != 0 {
        *phKey = new_key(hProv, CALG_HMAC as ALG_ID, 0 as DWORD, &raw mut pCryptKey);
        if *phKey == (INVALID_HANDLE_VALUE as HCRYPTKEY) {
            return FALSE as BOOL;
        }
        if ((*pKeyLen) as usize)
            <= RSAENH_MIN!(
                core::mem::size_of_val(&(*pCryptKey).abKeyValue),
                RSAENH_HMAC_BLOCK_LEN as usize,
            )
        {
            memcpy(
                &raw mut (*pCryptKey).abKeyValue as *mut BYTE as *mut core::ffi::c_void,
                pbKeyStream as *const core::ffi::c_void,
                (*pKeyLen) as usize,
            );
            (*pCryptKey).dwKeyLen = *pKeyLen;
        } else {
            let mut blobHmacKey: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
                cbData: *pKeyLen,
                pbData: pbKeyStream as *mut BYTE,
            };

            /* In order to initialize an HMAC key, the key material is hashed,
             * and the output of the hash function is used as the key material.
             * Unfortunately, the way the Crypto API is designed, we don't know
             * the hash algorithm yet, so we have to copy the entire key
             * material.
             */
            if copy_data_blob(&raw mut (*pCryptKey).blobHmacKey, &raw mut blobHmacKey) == 0 {
                release_handle(&raw mut handle_table, *phKey, RSAENH_MAGIC_KEY as DWORD);
                *phKey = INVALID_HANDLE_VALUE as HCRYPTKEY;
                return FALSE as BOOL;
            }
        }
        setup_key(pCryptKey);
        if (dwFlags & (CRYPT_EXPORTABLE as DWORD)) != 0 {
            (*pCryptKey).dwPermissions |= CRYPT_EXPORT as DWORD;
        }
    } else {
        *phKey = new_key(
            hProv,
            (*pBlobHeader).aiKeyAlg,
            *pKeyLen << (19 as u32),
            &raw mut pCryptKey,
        );
        if *phKey == (INVALID_HANDLE_VALUE as HCRYPTKEY) {
            return FALSE as BOOL;
        }
        memcpy(
            &raw mut (*pCryptKey).abKeyValue as *mut BYTE as *mut core::ffi::c_void,
            pbKeyStream as *const core::ffi::c_void,
            (*pKeyLen) as usize,
        );
        setup_key(pCryptKey);
        if (dwFlags & (CRYPT_EXPORTABLE as DWORD)) != 0 {
            (*pCryptKey).dwPermissions |= CRYPT_EXPORT as DWORD;
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn import_key(
    hProv: HCRYPTPROV,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    hPubKey: HCRYPTKEY,
    dwFlags: DWORD,
    mut fStoreKey: BOOL,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER;
    let pBlobHeader: *const BLOBHEADER = pbData as *const BLOBHEADER;

    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }

    if (dwDataLen as usize) < ::core::mem::size_of::<BLOBHEADER>()
        || (*pBlobHeader).bVersion as ::core::ffi::c_int != (CUR_BLOB_VERSION as i32)
    {
        SetLastError((NTE_BAD_DATA) as DWORD);
        return (FALSE) as BOOL;
    }
    if (*pBlobHeader).reserved as ::core::ffi::c_int != 0 {
        WARN!(
            "reserved != 0: %d\n",
            (*pBlobHeader).reserved as ::core::ffi::c_int
        );
    }

    /* If this is a verify-only context, the key is not persisted regardless of
     * fStoreKey's original value.
     */
    fStoreKey =
        (fStoreKey != 0 && dwFlags & CRYPT_VERIFYCONTEXT == 0) as ::core::ffi::c_int as BOOL;

    match ((*pBlobHeader).bType as ::core::ffi::c_int) as u32 {
        PRIVATEKEYBLOB => {
            return import_private_key(hProv, pbData, dwDataLen, dwFlags, fStoreKey, phKey);
        }
        PUBLICKEYBLOB => {
            return import_public_key(hProv, pbData, dwDataLen, dwFlags, phKey);
        }
        SIMPLEBLOB => {
            return import_symmetric_key(hProv, pbData, dwDataLen, hPubKey, dwFlags, phKey);
        }
        PLAINTEXTKEYBLOB => {
            return import_plaintext_key(hProv, pbData, dwDataLen, dwFlags, phKey);
        }
        _ => {
            SetLastError((NTE_BAD_TYPE) as DWORD); /* FIXME: error code? */
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPImportKey(
    hProv: HCRYPTPROV,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    hPubKey: HCRYPTKEY,
    dwFlags: DWORD,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    return import_key(
        hProv,
        pbData,
        dwDataLen,
        hPubKey,
        dwFlags,
        (TRUE) as BOOL,
        phKey,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGenKey(
    mut hProv: HCRYPTPROV,
    mut Algid: ALG_ID,
    mut dwFlags: DWORD,
    mut phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut::<KEYCONTAINER>();
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut::<CRYPTKEY>();
    WINE_TRACE!(
        "(hProv=%08Ix, aiAlgid=%d, dwFlags=%08lx, phKey=%p)\n",
        hProv,
        Algid,
        dwFlags,
        phKey
    );
    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }
    match Algid {
        AT_SIGNATURE | CALG_RSA_SIGN => {
            *phKey = new_key(hProv, CALG_RSA_SIGN as ALG_ID, dwFlags, &raw mut pCryptKey);
            if !pCryptKey.is_null() {
                new_key_impl(
                    (*pCryptKey).aiAlgid,
                    &raw mut (*pCryptKey).context,
                    (*pCryptKey).dwKeyLen,
                );
                setup_key(pCryptKey);
                release_and_install_key(
                    hProv,
                    *phKey,
                    &raw mut (*pKeyContainer).hSignatureKeyPair,
                    FALSE as DWORD,
                );
            }
        }
        AT_KEYEXCHANGE | CALG_RSA_KEYX => {
            *phKey = new_key(hProv, CALG_RSA_KEYX as ALG_ID, dwFlags, &raw mut pCryptKey);
            if !pCryptKey.is_null() {
                new_key_impl(
                    (*pCryptKey).aiAlgid,
                    &raw mut (*pCryptKey).context,
                    (*pCryptKey).dwKeyLen,
                );
                setup_key(pCryptKey);
                release_and_install_key(
                    hProv,
                    *phKey,
                    &raw mut (*pKeyContainer).hKeyExchangeKeyPair,
                    FALSE as DWORD,
                );
            }
        }
        CALG_RC2 | CALG_RC4 | CALG_DES | CALG_3DES_112 | CALG_3DES | CALG_AES_128
        | CALG_AES_192 | CALG_AES_256 | CALG_PCT1_MASTER | CALG_SSL2_MASTER | CALG_SSL3_MASTER
        | CALG_TLS1_MASTER => {
            *phKey = new_key(hProv, Algid, dwFlags, &raw mut pCryptKey);
            if !pCryptKey.is_null() {
                RtlGenRandom(
                    &raw mut (*pCryptKey).abKeyValue as *mut BYTE as PVOID,
                    RSAENH_MAX_KEY_SIZE as ULONG,
                );
                match Algid {
                    CALG_SSL3_MASTER => {
                        (*pCryptKey).abKeyValue[0 as usize] = RSAENH_SSL3_VERSION_MAJOR as BYTE;
                        (*pCryptKey).abKeyValue[1 as usize] = RSAENH_SSL3_VERSION_MINOR as BYTE;
                    }
                    CALG_TLS1_MASTER => {
                        (*pCryptKey).abKeyValue[0 as usize] = RSAENH_TLS1_VERSION_MAJOR as BYTE;
                        (*pCryptKey).abKeyValue[1 as usize] = RSAENH_TLS1_VERSION_MINOR as BYTE;
                    }
                    CALG_RC4 => {
                        if (dwFlags & CRYPT_CREATE_SALT as DWORD) == 0 {
                            memset(
                                (&raw mut (*pCryptKey).abKeyValue as *mut BYTE)
                                    .offset((*pCryptKey).dwKeyLen as isize)
                                    as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                (*pCryptKey).dwSaltLen as size_t,
                            );
                        }
                    }
                    _ => {}
                }
                setup_key(pCryptKey);
            }
        }
        _ => {
            SetLastError(NTE_BAD_ALGID as DWORD);
            return (FALSE) as BOOL;
        }
    }
    return (*phKey != INVALID_HANDLE_VALUE as HCRYPTKEY) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGenRandom(
    hProv: HCRYPTPROV,
    dwLen: DWORD,
    pbBuffer: *mut BYTE,
) -> BOOL {
    if ((is_valid_handle(&raw mut handle_table, hProv, RSAENH_MAGIC_CONTAINER)) == 0) {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    return (RtlGenRandom((pbBuffer).cast(), dwLen)) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGetHashParam(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    dwParam: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut pCryptHash: *mut CRYPTHASH = core::ptr::null_mut();

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER as DWORD,
    ) == 0
    {
        SetLastError(NTE_BAD_UID as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError(NTE_BAD_FLAGS as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash as HCRYPTKEY,
        RSAENH_MAGIC_HASH as DWORD,
        core::ptr::addr_of_mut!(pCryptHash) as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError(NTE_BAD_HASH as DWORD);
        return (FALSE) as BOOL;
    }

    if pdwDataLen.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    match dwParam {
        HP_ALGID => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptHash).aiAlgid) as *const BYTE,
                core::mem::size_of::<ALG_ID>() as DWORD,
            );
        }
        HP_HASHSIZE => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptHash).dwHashSize) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        HP_HASHVAL => {
            if (*pCryptHash).aiAlgid == CALG_TLS1PRF as ALG_ID {
                return tls1_prf(
                    hProv,
                    (*pCryptHash).hKey as HCRYPTPROV,
                    core::ptr::addr_of_mut!((*pCryptHash).tpPRFParams.blobLabel),
                    core::ptr::addr_of_mut!((*pCryptHash).tpPRFParams.blobSeed),
                    pbData,
                    *pdwDataLen,
                );
            }

            if (*pCryptHash).aiAlgid == CALG_HMAC as ALG_ID && (*pCryptHash).hash.desc.is_null() {
                SetLastError(NTE_BAD_ALGID as DWORD);
                return (FALSE) as BOOL;
            }

            if pbData.is_null() {
                *pdwDataLen = (*pCryptHash).dwHashSize;
                return (TRUE) as BOOL;
            }

            if (*pCryptHash).dwState != RSAENH_HASHSTATE_FINISHED as DWORD {
                finalize_hash(pCryptHash);
                (*pCryptHash).dwState = RSAENH_HASHSTATE_FINISHED as DWORD;
            }

            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptHash).abHashValue) as *mut BYTE,
                (*pCryptHash).dwHashSize,
            );
        }
        _ => {
            SetLastError(NTE_BAD_TYPE as DWORD);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPSetKeyParam(
    hProv: HCRYPTPROV,
    hKey: HCRYPTKEY,
    dwParam: DWORD,
    pbData: *mut BYTE,
    dwFlags: DWORD,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();

    if is_valid_handle(
        &raw mut handle_table,
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError(NTE_BAD_UID as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError(NTE_BAD_FLAGS as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        &raw mut handle_table,
        hKey,
        RSAENH_MAGIC_KEY as DWORD,
        &raw mut pCryptKey as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError(NTE_BAD_KEY as DWORD);
        return (FALSE) as BOOL;
    }

    if pbData.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    match dwParam {
        KP_PADDING => {
            /* The MS providers only support PKCS5_PADDING */
            if *(pbData as *mut DWORD) != PKCS5_PADDING {
                SetLastError(NTE_BAD_DATA as DWORD);
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
        }

        KP_MODE => {
            (*pCryptKey).dwMode = *(pbData as *mut DWORD);
            return (TRUE) as BOOL;
        }

        KP_MODE_BITS => {
            (*pCryptKey).dwModeBits = *(pbData as *mut DWORD);
            return (TRUE) as BOOL;
        }

        KP_PERMISSIONS => {
            let mut perms: DWORD = *(pbData as *mut DWORD);

            if (perms & CRYPT_EXPORT) != 0 && ((*pCryptKey).dwPermissions & CRYPT_EXPORT) == 0 {
                SetLastError(NTE_BAD_DATA as DWORD);
                return (FALSE) as BOOL;
            } else if (perms & CRYPT_EXPORT) == 0
                && ((*pCryptKey).dwPermissions & CRYPT_EXPORT) != 0
            {
                /* Clearing the export permission appears to be ignored,
                 * see tests.
                 */
                perms |= CRYPT_EXPORT;
            }
            (*pCryptKey).dwPermissions = perms;
            return (TRUE) as BOOL;
        }

        KP_IV => {
            memcpy(
                (&raw mut (*pCryptKey).abInitVector) as *mut BYTE as *mut core::ffi::c_void,
                pbData as *const core::ffi::c_void,
                (*pCryptKey).dwBlockLen as usize,
            );
            setup_key(pCryptKey);
            return (TRUE) as BOOL;
        }

        KP_SALT => {
            match (*pCryptKey).aiAlgid {
                CALG_RC2 | CALG_RC4 => {
                    let pKeyContainer: *mut KEYCONTAINER = get_key_container((*pCryptKey).hProv);
                    if pKeyContainer.is_null() {
                        SetLastError(NTE_BAD_UID as DWORD);
                        return (FALSE) as BOOL;
                    }
                    if pbData.is_null() {
                        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                        return (FALSE) as BOOL;
                    }
                    /* MSDN: the base provider always sets eleven bytes of
                     * salt value.
                     */
                    memcpy(
                        ((&raw mut (*pCryptKey).abKeyValue) as *mut BYTE)
                            .offset((*pCryptKey).dwKeyLen as isize)
                            as *mut core::ffi::c_void,
                        pbData as *const core::ffi::c_void,
                        11 as usize,
                    );
                    (*pCryptKey).dwSaltLen = 11;
                    setup_key(pCryptKey);
                    /* After setting the salt value if the provider is not base or
                     * strong the salt length will be reset. */
                    if (*pKeyContainer).dwPersonality != RSAENH_PERSONALITY_BASE
                        && (*pKeyContainer).dwPersonality != RSAENH_PERSONALITY_STRONG
                    {
                        (*pCryptKey).dwSaltLen = 0;
                    }
                }
                _ => {
                    SetLastError(NTE_BAD_KEY as DWORD);
                    return (FALSE) as BOOL;
                }
            }
            return (TRUE) as BOOL;
        }

        KP_SALT_EX => {
            let blob: *mut CRYPT_INTEGER_BLOB = pbData as *mut CRYPT_INTEGER_BLOB;

            /* salt length can't be greater than 184 bits = 24 bytes */
            if (*blob).cbData > 24 {
                SetLastError(NTE_BAD_DATA as DWORD);
                return (FALSE) as BOOL;
            }
            memcpy(
                ((&raw mut (*pCryptKey).abKeyValue) as *mut BYTE)
                    .offset((*pCryptKey).dwKeyLen as isize)
                    as *mut core::ffi::c_void,
                (*blob).pbData as *const core::ffi::c_void,
                (*blob).cbData as usize,
            );
            (*pCryptKey).dwSaltLen = (*blob).cbData;
            setup_key(pCryptKey);
            return (TRUE) as BOOL;
        }

        KP_EFFECTIVE_KEYLEN => {
            match (*pCryptKey).aiAlgid {
                CALG_RC2 => {
                    let mut keylen: DWORD;
                    let deflen: DWORD;
                    let mut ret: BOOL = (TRUE) as BOOL;
                    let pKeyContainer: *mut KEYCONTAINER = get_key_container((*pCryptKey).hProv);
                    if pKeyContainer.is_null() {
                        SetLastError(NTE_BAD_UID as DWORD);
                        return (FALSE) as BOOL;
                    }
                    if pbData.is_null() {
                        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                        return (FALSE) as BOOL;
                    }
                    keylen = *(pbData as *mut DWORD);
                    if keylen == 0 || keylen > 1024 {
                        SetLastError(NTE_BAD_DATA as DWORD);
                        return (FALSE) as BOOL;
                    }

                    /*
                     * The Base provider will force the key length to default
                     * and set an error state if a key length different from
                     * the default is tried.
                     */
                    // C: aProvEnumAlgsEx[p]->dwDefaultLen is row p, element 0.
                    deflen =
                        aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize][0].dwDefaultLen;
                    if (*pKeyContainer).dwPersonality == RSAENH_PERSONALITY_BASE && keylen != deflen
                    {
                        keylen = deflen;
                        SetLastError(NTE_BAD_DATA as DWORD);
                        ret = (FALSE) as BOOL;
                    }
                    (*pCryptKey).dwEffectiveKeyLen = keylen;
                    setup_key(pCryptKey);
                    return ret;
                }
                _ => {
                    SetLastError(NTE_BAD_TYPE as DWORD);
                    return (FALSE) as BOOL;
                }
            }
            #[allow(unreachable_code)]
            return (TRUE) as BOOL;
        }

        KP_SCHANNEL_ALG => {
            match (*(pbData as PSCHANNEL_ALG)).dwUse {
                SCHANNEL_ENC_KEY => {
                    memcpy(
                        &raw mut (*pCryptKey).siSChannelInfo.saEncAlg as *mut core::ffi::c_void,
                        pbData as *const core::ffi::c_void,
                        core::mem::size_of::<SCHANNEL_ALG>(),
                    );
                }
                SCHANNEL_MAC_KEY => {
                    memcpy(
                        &raw mut (*pCryptKey).siSChannelInfo.saMACAlg as *mut core::ffi::c_void,
                        pbData as *const core::ffi::c_void,
                        core::mem::size_of::<SCHANNEL_ALG>(),
                    );
                }
                _ => {
                    SetLastError(NTE_FAIL as DWORD); /* FIXME: error code */
                    return (FALSE) as BOOL;
                }
            }
            return (TRUE) as BOOL;
        }

        KP_CLIENT_RANDOM => {
            return copy_data_blob(
                &raw mut (*pCryptKey).siSChannelInfo.blobClientRandom,
                pbData as PCRYPT_DATA_BLOB,
            );
        }

        KP_SERVER_RANDOM => {
            return copy_data_blob(
                &raw mut (*pCryptKey).siSChannelInfo.blobServerRandom,
                pbData as PCRYPT_DATA_BLOB,
            );
        }

        _ => {
            SetLastError(NTE_BAD_TYPE as DWORD);
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGetKeyParam(
    hProv: HCRYPTPROV,
    hKey: HCRYPTKEY,
    dwParam: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut dwValue: DWORD = 0;

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hKey,
        RSAENH_MAGIC_KEY,
        &mut pCryptKey as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    match dwParam {
        KP_IV => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptKey).abInitVector) as *mut BYTE,
                (*pCryptKey).dwBlockLen,
            );
        }
        KP_SALT => match (*pCryptKey).aiAlgid {
            CALG_RC2 | CALG_RC4 => {
                return copy_param(
                    pbData,
                    pdwDataLen,
                    (core::ptr::addr_of_mut!((*pCryptKey).abKeyValue) as *mut BYTE)
                        .offset((*pCryptKey).dwKeyLen as isize),
                    (*pCryptKey).dwSaltLen,
                );
            }
            _ => {
                SetLastError((NTE_BAD_KEY) as DWORD);
                return (FALSE) as BOOL;
            }
        },
        KP_PADDING => {
            dwValue = PKCS5_PADDING;
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!(dwValue) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_KEYLEN => {
            dwValue = (*pCryptKey).dwKeyLen << 3;
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!(dwValue) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_EFFECTIVE_KEYLEN => {
            if (*pCryptKey).dwEffectiveKeyLen != 0 {
                dwValue = (*pCryptKey).dwEffectiveKeyLen;
            } else {
                dwValue = (*pCryptKey).dwKeyLen << 3;
            }
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!(dwValue) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_BLOCKLEN => {
            dwValue = (*pCryptKey).dwBlockLen << 3;
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!(dwValue) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_MODE => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptKey).dwMode) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_MODE_BITS => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptKey).dwModeBits) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_PERMISSIONS => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptKey).dwPermissions) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        KP_ALGID => {
            return copy_param(
                pbData,
                pdwDataLen,
                core::ptr::addr_of_mut!((*pCryptKey).aiAlgid) as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        _ => {
            SetLastError((NTE_BAD_TYPE) as DWORD);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGetProvParam(
    hProv: HCRYPTPROV,
    dwParam: DWORD,
    pbData: *mut BYTE,
    pdwDataLen: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER;
    let mut provEnumalgs: PROV_ENUMALGS = core::mem::zeroed();
    let mut dwTemp: DWORD;
    let mut hKey: HKEY = core::mem::zeroed();

    static abWTF: [BYTE; 96] = [
        0xb0, 0x25, 0x63, 0x86, 0x9c, 0xab, 0xb6, 0x37, 0xe8, 0x82, 0x00, 0x72, 0x06, 0xb2, 0x00,
        0x3b, 0x60, 0x35, 0x00, 0x3b, 0x88, 0xce, 0x00, 0x82, 0xbc, 0x7a, 0x00, 0xb7, 0x4f, 0x7e,
        0x00, 0xde, 0x92, 0xf1, 0x00, 0x83, 0xea, 0x5e, 0x00, 0xc8, 0x12, 0x1e, 0xd4, 0x06, 0xf7,
        0x66, 0x00, 0x01, 0x29, 0xa4, 0x00, 0xf8, 0x24, 0x0c, 0x00, 0x33, 0x06, 0x80, 0x00, 0x02,
        0x46, 0x0b, 0x00, 0x6d, 0x5b, 0xca, 0x00, 0x9a, 0x10, 0xf0, 0x00, 0x05, 0x19, 0xd0, 0x00,
        0x2c, 0xf6, 0x27, 0x00, 0xaa, 0x7c, 0x6f, 0x00, 0xb9, 0xd8, 0x72, 0x00, 0x03, 0xf3, 0x81,
        0x00, 0xfa, 0xe8, 0x26, 0x00, 0xca,
    ];

    if pdwDataLen.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }

    match dwParam {
        PP_CONTAINER | PP_UNIQUE_CONTAINER => {
            return copy_param(
                pbData,
                pdwDataLen,
                (&raw const (*pKeyContainer).szName) as *const BYTE,
                strlen((&raw const (*pKeyContainer).szName) as *const CHAR) as DWORD + 1,
            );
        }
        PP_NAME => {
            return copy_param(
                pbData,
                pdwDataLen,
                (&raw const (*pKeyContainer).szProvName) as *const BYTE,
                strlen((&raw const (*pKeyContainer).szProvName) as *const CHAR) as DWORD + 1,
            );
        }
        PP_PROVTYPE => {
            match (*pKeyContainer).dwPersonality {
                RSAENH_PERSONALITY_SCHANNEL => {
                    dwTemp = PROV_RSA_SCHANNEL;
                }
                RSAENH_PERSONALITY_AES => {
                    dwTemp = PROV_RSA_AES;
                }
                _ => {
                    dwTemp = PROV_RSA_FULL;
                }
            }
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_KEYSPEC => {
            dwTemp = AT_SIGNATURE | AT_KEYEXCHANGE;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_KEYSET_TYPE => {
            dwTemp = (*pKeyContainer).dwFlags & CRYPT_MACHINE_KEYSET;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_KEYSTORAGE => {
            dwTemp = CRYPT_SEC_DESCR;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_SIG_KEYSIZE_INC | PP_KEYX_KEYSIZE_INC => {
            dwTemp = 8;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_IMPTYPE => {
            dwTemp = CRYPT_IMPL_SOFTWARE;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_VERSION => {
            dwTemp = 0x00000200;
            return copy_param(
                pbData,
                pdwDataLen,
                &dwTemp as *const DWORD as *const BYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        PP_ENUMCONTAINERS => {
            if (dwFlags & CRYPT_FIRST) == CRYPT_FIRST {
                (*pKeyContainer).dwEnumContainersCtr = 0;
            }

            if pbData.is_null() {
                *pdwDataLen = (MAX_PATH as DWORD) + 1;
                return (TRUE) as BOOL;
            }

            if open_container_key(b"\0".as_ptr() as LPCSTR, dwFlags, KEY_READ, &mut hKey) == 0 {
                SetLastError(ERROR_NO_MORE_ITEMS);
                return (FALSE) as BOOL;
            }

            dwTemp = *pdwDataLen;
            match RegEnumKeyExA(
                hKey,
                (*pKeyContainer).dwEnumContainersCtr,
                pbData as LPSTR,
                &mut dwTemp,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as DWORD
            {
                ERROR_MORE_DATA => {
                    *pdwDataLen = (MAX_PATH as DWORD) + 1;
                    // fall through
                    (*pKeyContainer).dwEnumContainersCtr =
                        (*pKeyContainer).dwEnumContainersCtr.wrapping_add(1);
                    RegCloseKey(hKey);
                    return (TRUE) as BOOL;
                }
                ERROR_SUCCESS => {
                    (*pKeyContainer).dwEnumContainersCtr =
                        (*pKeyContainer).dwEnumContainersCtr.wrapping_add(1);
                    RegCloseKey(hKey);
                    return (TRUE) as BOOL;
                }
                ERROR_NO_MORE_ITEMS | _ => {
                    SetLastError(ERROR_NO_MORE_ITEMS);
                    RegCloseKey(hKey);
                    return (FALSE) as BOOL;
                }
            }
        }
        PP_ENUMALGS | PP_ENUMALGS_EX => {
            if ((*pKeyContainer).dwEnumAlgsCtr >= (RSAENH_MAX_ENUMALGS - 1) as DWORD
                || aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                    [((*pKeyContainer).dwEnumAlgsCtr + 1) as usize]
                    .aiAlgid
                    == 0)
                && (dwFlags & CRYPT_FIRST) != CRYPT_FIRST
            {
                SetLastError(ERROR_NO_MORE_ITEMS);
                return (FALSE) as BOOL;
            }

            if dwParam == PP_ENUMALGS {
                if !pbData.is_null()
                    && (*pdwDataLen as usize) >= core::mem::size_of::<PROV_ENUMALGS>()
                {
                    (*pKeyContainer).dwEnumAlgsCtr = if (dwFlags & CRYPT_FIRST) == CRYPT_FIRST {
                        0
                    } else {
                        (*pKeyContainer).dwEnumAlgsCtr + 1
                    };
                }

                provEnumalgs.aiAlgid = aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                    [(*pKeyContainer).dwEnumAlgsCtr as usize]
                    .aiAlgid;
                provEnumalgs.dwBitLen = aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                    [(*pKeyContainer).dwEnumAlgsCtr as usize]
                    .dwDefaultLen;
                provEnumalgs.dwNameLen = aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                    [(*pKeyContainer).dwEnumAlgsCtr as usize]
                    .dwNameLen;
                memcpy(
                    provEnumalgs.szName.as_mut_ptr() as *mut core::ffi::c_void,
                    aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                        [(*pKeyContainer).dwEnumAlgsCtr as usize]
                        .szName
                        .as_ptr() as *const core::ffi::c_void,
                    20 * core::mem::size_of::<CHAR>(),
                );

                return copy_param(
                    pbData,
                    pdwDataLen,
                    &provEnumalgs as *const PROV_ENUMALGS as *const BYTE,
                    core::mem::size_of::<PROV_ENUMALGS>() as DWORD,
                );
            } else {
                if !pbData.is_null()
                    && (*pdwDataLen as usize) >= core::mem::size_of::<PROV_ENUMALGS_EX>()
                {
                    (*pKeyContainer).dwEnumAlgsCtr = if (dwFlags & CRYPT_FIRST) == CRYPT_FIRST {
                        0
                    } else {
                        (*pKeyContainer).dwEnumAlgsCtr + 1
                    };
                }

                return copy_param(
                    pbData,
                    pdwDataLen,
                    &aProvEnumAlgsEx[(*pKeyContainer).dwPersonality as usize]
                        [(*pKeyContainer).dwEnumAlgsCtr as usize] as *const _
                        as *const BYTE,
                    core::mem::size_of::<PROV_ENUMALGS_EX>() as DWORD,
                );
            }
        }
        PP_CRYPT_COUNT_KEY_USE => {
            return copy_param(
                pbData,
                pdwDataLen,
                abWTF.as_ptr(),
                core::mem::size_of_val(&abWTF) as DWORD,
            );
        }
        PP_KEYSET_SEC_DESCR => {
            let mut sd: *mut _SECURITY_DESCRIPTOR = core::ptr::null_mut();
            let mut err: DWORD;
            let mut len: DWORD;
            let flags: DWORD = (*pKeyContainer).dwFlags & CRYPT_MACHINE_KEYSET;

            if open_container_key(
                (&raw const (*pKeyContainer).szName) as LPCSTR,
                flags,
                KEY_READ,
                &mut hKey,
            ) == 0
            {
                SetLastError((NTE_BAD_KEYSET) as DWORD);
                return (FALSE) as BOOL;
            }

            err = GetSecurityInfo(
                (hKey).cast(),
                SE_REGISTRY_KEY,
                dwFlags,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                &mut sd as *mut _ as *mut _,
            );
            RegCloseKey(hKey);
            if err != 0 {
                SetLastError(err);
                return (FALSE) as BOOL;
            }

            len = GetSecurityDescriptorLength(sd as *mut _);
            if *pdwDataLen >= len {
                memcpy(
                    pbData as *mut core::ffi::c_void,
                    sd as *const core::ffi::c_void,
                    len as usize,
                );
            } else {
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
            }
            *pdwDataLen = len;

            LocalFree(sd as *mut _);
            return (TRUE) as BOOL;
        }
        _ => {
            SetLastError((NTE_BAD_TYPE) as DWORD);
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPDeriveKey(
    hProv: HCRYPTPROV,
    Algid: ALG_ID,
    hBaseData: HCRYPTHASH,
    dwFlags: DWORD,
    phKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut pMasterKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut pCryptHash: *mut CRYPTHASH = core::ptr::null_mut();
    let mut abHashValue: [BYTE; (RSAENH_MAX_HASH_SIZE * 2) as _] =
        [0; (RSAENH_MAX_HASH_SIZE * 2) as _];
    let mut dwLen: DWORD;

    if ((is_valid_handle(&raw mut handle_table, hProv, RSAENH_MAGIC_CONTAINER)) == 0) {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if ((lookup_handle(
        &raw mut handle_table,
        hBaseData,
        RSAENH_MAGIC_HASH,
        &raw mut pCryptHash as *mut *mut OBJECTHDR,
    )) == 0)
    {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    if phKey.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    match GET_ALG_CLASS!(Algid) {
        ALG_CLASS_DATA_ENCRYPT => {
            let mut need_padding: i32;
            let mut copy_len: i32;
            *phKey = new_key(hProv, Algid, dwFlags, &raw mut pCryptKey);
            if *phKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
                return (FALSE) as BOOL;
            }

            /*
             * We derive the key material from the hash.
             * If the hash value is not large enough for the claimed key, we have to construct
             * a larger binary value based on the hash. This is documented in MSDN: CryptDeriveKey.
             */
            dwLen = RSAENH_MAX_HASH_SIZE;
            RSAENH_CPGetHashParam(
                (*pCryptHash).hProv,
                hBaseData,
                HP_HASHVAL,
                abHashValue.as_mut_ptr(),
                &raw mut dwLen,
                0,
            );

            /*
             * The usage of padding seems to vary from algorithm to algorithm.
             * For now the only different case found was for AES with 128 bit key.
             */
            match Algid {
                CALG_AES_128 => {
                    /* To reduce the chance of regressions we will only deviate
                     * from the old behavior for the tested hash lengths */
                    if dwLen == 16 || dwLen == 20 {
                        need_padding = 1;
                    } else {
                        need_padding = (dwLen < (*pCryptKey).dwKeyLen) as i32;
                    }
                }
                _ => {
                    need_padding = (dwLen < (*pCryptKey).dwKeyLen) as i32;
                }
            }

            copy_len = (*pCryptKey).dwKeyLen as i32;
            if need_padding != 0 {
                let mut pad1: [BYTE; (RSAENH_HMAC_DEF_PAD_LEN as _)] =
                    [0; (RSAENH_HMAC_DEF_PAD_LEN as _)];
                let mut pad2: [BYTE; (RSAENH_HMAC_DEF_PAD_LEN as _)] =
                    [0; (RSAENH_HMAC_DEF_PAD_LEN as _)];
                let mut old_hashval: [BYTE; (RSAENH_MAX_HASH_SIZE as _)] =
                    [0; (RSAENH_MAX_HASH_SIZE as _)];
                let mut i: DWORD;

                memcpy(
                    (old_hashval.as_mut_ptr()).cast(),
                    ((*pCryptHash).abHashValue.as_ptr()).cast(),
                    (RSAENH_MAX_HASH_SIZE as _),
                );

                i = 0;
                while i < RSAENH_HMAC_DEF_PAD_LEN {
                    pad1[i as usize] = (RSAENH_HMAC_DEF_IPAD_CHAR
                        ^ (if i < dwLen {
                            abHashValue[i as usize] as i32
                        } else {
                            0
                        }) as u32) as BYTE;
                    pad2[i as usize] = (RSAENH_HMAC_DEF_OPAD_CHAR
                        ^ (if i < dwLen {
                            abHashValue[i as usize] as i32
                        } else {
                            0
                        }) as u32) as BYTE;
                    i += 1;
                }

                init_hash(pCryptHash);
                update_hash(pCryptHash, pad1.as_mut_ptr(), RSAENH_HMAC_DEF_PAD_LEN);
                finalize_hash(pCryptHash);
                memcpy(
                    (abHashValue.as_mut_ptr()).cast(),
                    ((*pCryptHash).abHashValue.as_ptr()).cast(),
                    ((*pCryptHash).dwHashSize) as _,
                );

                init_hash(pCryptHash);
                update_hash(pCryptHash, pad2.as_mut_ptr(), RSAENH_HMAC_DEF_PAD_LEN);
                finalize_hash(pCryptHash);
                memcpy(
                    (abHashValue
                        .as_mut_ptr()
                        .add((*pCryptHash).dwHashSize as usize))
                    .cast(),
                    ((*pCryptHash).abHashValue.as_ptr()).cast(),
                    ((*pCryptHash).dwHashSize) as _,
                );

                memcpy(
                    ((*pCryptHash).abHashValue.as_mut_ptr()).cast(),
                    (old_hashval.as_ptr()).cast(),
                    (RSAENH_MAX_HASH_SIZE as _),
                );
            }
            /*
             * Padding was not required, we have more hash than needed.
             * Do we need to use the remaining hash as salt?
             */
            else if (dwFlags & CRYPT_CREATE_SALT) != 0 && (Algid == CALG_RC2 || Algid == CALG_RC4)
            {
                copy_len += (*pCryptKey).dwSaltLen as i32;
            }

            memcpy(
                ((*pCryptKey).abKeyValue.as_mut_ptr()).cast(),
                (abHashValue.as_ptr()).cast(),
                RSAENH_MIN!(
                    copy_len as usize,
                    core::mem::size_of_val(&(*pCryptKey).abKeyValue)
                ),
            );
        }
        ALG_CLASS_MSG_ENCRYPT => {
            if ((lookup_handle(
                &raw mut handle_table,
                (*pCryptHash).hKey,
                RSAENH_MAGIC_KEY,
                &raw mut pMasterKey as *mut *mut OBJECTHDR,
            )) == 0)
            {
                SetLastError((NTE_FAIL) as DWORD); /* FIXME error code */
                return (FALSE) as BOOL;
            }

            match Algid {
                /* See RFC 2246, chapter 6.3 Key calculation */
                CALG_SCHANNEL_ENC_KEY => {
                    if (*pMasterKey).siSChannelInfo.saEncAlg.Algid == 0
                        || (*pMasterKey).siSChannelInfo.saEncAlg.cBits == 0
                    {
                        SetLastError((NTE_BAD_FLAGS) as DWORD);
                        return (FALSE) as BOOL;
                    }
                    *phKey = new_key(
                        hProv,
                        (*pMasterKey).siSChannelInfo.saEncAlg.Algid,
                        (MAKELONG!(
                            LOWORD!(dwFlags),
                            (*pMasterKey).siSChannelInfo.saEncAlg.cBits
                        )) as DWORD,
                        &raw mut pCryptKey,
                    );
                    if *phKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
                        return (FALSE) as BOOL;
                    }
                    memcpy(
                        ((*pCryptKey).abKeyValue.as_mut_ptr()).cast(),
                        ((*pCryptHash).abHashValue.as_ptr().add(
                            (2 * ((*pMasterKey).siSChannelInfo.saMACAlg.cBits / 8)
                                + (if (dwFlags & CRYPT_SERVER) != 0 {
                                    (*pMasterKey).siSChannelInfo.saEncAlg.cBits / 8
                                } else {
                                    0
                                })) as usize,
                        ))
                        .cast(),
                        ((*pMasterKey).siSChannelInfo.saEncAlg.cBits / 8) as _,
                    );
                    memcpy(
                        ((*pCryptKey).abInitVector.as_mut_ptr()).cast(),
                        ((*pCryptHash).abHashValue.as_ptr().add(
                            (2 * ((*pMasterKey).siSChannelInfo.saMACAlg.cBits / 8)
                                + 2 * ((*pMasterKey).siSChannelInfo.saEncAlg.cBits / 8)
                                + (if (dwFlags & CRYPT_SERVER) != 0 {
                                    (*pCryptKey).dwBlockLen
                                } else {
                                    0
                                })) as usize,
                        ))
                        .cast(),
                        ((*pCryptKey).dwBlockLen) as _,
                    );
                }

                CALG_SCHANNEL_MAC_KEY => {
                    *phKey = new_key(
                        hProv,
                        Algid,
                        (MAKELONG!(
                            LOWORD!(dwFlags),
                            (*pMasterKey).siSChannelInfo.saMACAlg.cBits
                        )) as DWORD,
                        &raw mut pCryptKey,
                    );
                    if *phKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
                        return (FALSE) as BOOL;
                    }
                    memcpy(
                        ((*pCryptKey).abKeyValue.as_mut_ptr()).cast(),
                        ((*pCryptHash).abHashValue.as_ptr().add(
                            (if (dwFlags & CRYPT_SERVER) != 0 {
                                (*pMasterKey).siSChannelInfo.saMACAlg.cBits / 8
                            } else {
                                0
                            }) as usize,
                        ))
                        .cast(),
                        ((*pMasterKey).siSChannelInfo.saMACAlg.cBits / 8) as _,
                    );
                }

                _ => {
                    SetLastError((NTE_BAD_ALGID) as DWORD);
                    return (FALSE) as BOOL;
                }
            }
        }

        _ => {
            SetLastError((NTE_BAD_ALGID) as DWORD);
            return (FALSE) as BOOL;
        }
    }

    setup_key(pCryptKey);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPGetUserKey(
    mut hProv: HCRYPTPROV,
    mut dwKeySpec: DWORD,
    mut phUserKey: *mut HCRYPTKEY,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut::<KEYCONTAINER>();

    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }

    match dwKeySpec {
        AT_KEYEXCHANGE => {
            copy_handle(
                &raw mut handle_table,
                (*pKeyContainer).hKeyExchangeKeyPair,
                RSAENH_MAGIC_KEY as DWORD,
                phUserKey,
            );
        }
        AT_SIGNATURE => {
            copy_handle(
                &raw mut handle_table,
                (*pKeyContainer).hSignatureKeyPair,
                RSAENH_MAGIC_KEY as DWORD,
                phUserKey,
            );
        }
        _ => {
            *phUserKey = INVALID_HANDLE_VALUE as HCRYPTKEY;
        }
    }

    if *phUserKey == INVALID_HANDLE_VALUE as HCRYPTKEY {
        SetLastError(NTE_NO_KEY as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPHashData(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    pbData: *const BYTE,
    dwDataLen: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    let mut pCryptHash: *mut CRYPTHASH = core::ptr::null_mut();

    if dwFlags & !CRYPT_USERDATA != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash,
        RSAENH_MAGIC_HASH,
        core::ptr::addr_of_mut!(pCryptHash) as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    if get_algid_info(hProv, (*pCryptHash).aiAlgid).is_null()
        || (*pCryptHash).aiAlgid == CALG_SSL3_SHAMD5
    {
        SetLastError((NTE_BAD_ALGID) as DWORD);
        return (FALSE) as BOOL;
    }

    if (*pCryptHash).aiAlgid == CALG_HMAC && (*pCryptHash).hash.desc.is_null() {
        SetLastError((NTE_BAD_ALGID) as DWORD);
        return (FALSE) as BOOL;
    }

    if (*pCryptHash).dwState != RSAENH_HASHSTATE_HASHING {
        SetLastError((NTE_BAD_HASH_STATE) as DWORD);
        return (FALSE) as BOOL;
    }

    update_hash(pCryptHash, pbData, dwDataLen);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPHashSessionKey(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    hKey: HCRYPTKEY,
    dwFlags: DWORD,
) -> BOOL {
    let mut abKeyValue: [BYTE; RSAENH_MAX_KEY_SIZE] = [0; RSAENH_MAX_KEY_SIZE];
    let mut bTemp: BYTE;
    let mut pKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut i: DWORD;

    if (lookup_handle(
        &raw mut handle_table,
        hKey,
        RSAENH_MAGIC_KEY,
        &raw mut pKey as *mut *mut OBJECTHDR,
    ) == 0)
        || (GET_ALG_CLASS!((*pKey).aiAlgid) != ALG_CLASS_DATA_ENCRYPT)
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags & !CRYPT_LITTLE_ENDIAN != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    memcpy(
        &raw mut abKeyValue as *mut BYTE as *mut core::ffi::c_void,
        &raw mut (*pKey).abKeyValue as *mut BYTE as *const core::ffi::c_void,
        (*pKey).dwKeyLen as usize,
    );
    if dwFlags & CRYPT_LITTLE_ENDIAN == 0 {
        i = 0;
        while i < (*pKey).dwKeyLen / 2 {
            bTemp = abKeyValue[i as usize];
            abKeyValue[i as usize] = abKeyValue[((*pKey).dwKeyLen - i - 1) as usize];
            abKeyValue[((*pKey).dwKeyLen - i - 1) as usize] = bTemp;
            i += 1;
        }
    }

    RSAENH_CPHashData(
        hProv,
        hHash,
        &raw mut abKeyValue as *mut BYTE,
        (*pKey).dwKeyLen,
        0,
    )
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPReleaseContext(
    mut hProv: HCRYPTPROV,
    mut dwFlags: DWORD,
) -> BOOL {
    if release_handle(
        &raw mut handle_table,
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError(NTE_BAD_UID as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError(NTE_BAD_FLAGS as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPSetHashParam(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    dwParam: DWORD,
    pbData: *mut BYTE,
    dwFlags: DWORD,
) -> BOOL {
    let mut pCryptHash: *mut CRYPTHASH = core::ptr::null_mut();
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut inner: hash = core::mem::zeroed();
    let mut block_len: DWORD = 0;
    let mut i: DWORD = 0;

    if is_valid_handle(
        core::ptr::addr_of_mut!(handle_table),
        hProv as HCRYPTKEY,
        RSAENH_MAGIC_CONTAINER,
    ) == 0
    {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if dwFlags != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        core::ptr::addr_of_mut!(handle_table),
        hHash as HCRYPTKEY,
        RSAENH_MAGIC_HASH,
        core::ptr::addr_of_mut!(pCryptHash) as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_HASH) as DWORD);
        return (FALSE) as BOOL;
    }

    match dwParam {
        HP_HMAC_INFO => {
            init_hash_impl(
                (*(pbData as *const HMAC_INFO)).HashAlgid,
                core::ptr::addr_of_mut!(inner),
            );
            if inner.desc.is_null() {
                SetLastError((NTE_BAD_ALGID) as DWORD);
                return (FALSE) as BOOL;
            }

            block_len = hash_block_len_impl(core::ptr::addr_of_mut!(inner));

            free_hmac_info((*pCryptHash).pHMACInfo);
            if copy_hmac_info(
                core::ptr::addr_of_mut!((*pCryptHash).pHMACInfo),
                pbData as PHMAC_INFO as *const HMAC_INFO,
                block_len,
            ) == 0
            {
                return (FALSE) as BOOL;
            }

            if lookup_handle(
                core::ptr::addr_of_mut!(handle_table),
                (*pCryptHash).hKey,
                RSAENH_MAGIC_KEY,
                core::ptr::addr_of_mut!(pCryptKey) as *mut *mut OBJECTHDR,
            ) == 0
            {
                SetLastError((NTE_FAIL) as DWORD);
                return (FALSE) as BOOL;
            }

            if (*pCryptKey).aiAlgid == CALG_HMAC && (*pCryptKey).dwKeyLen == 0 {
                update_hash_impl(
                    core::ptr::addr_of_mut!(inner),
                    (*pCryptKey).blobHmacKey.pbData,
                    (*pCryptKey).blobHmacKey.cbData,
                );
                (*pCryptKey).dwKeyLen = hash_len_impl(core::ptr::addr_of_mut!(inner));
                finalize_hash_impl(
                    core::ptr::addr_of_mut!(inner),
                    core::ptr::addr_of_mut!((*pCryptKey).abKeyValue) as *mut BYTE,
                    (*pCryptKey).dwKeyLen,
                );
            }

            i = 0;
            while i < RSAENH_MIN!(
                (*pCryptKey).dwKeyLen,
                (*(*pCryptHash).pHMACInfo).cbInnerString,
            ) {
                *(*(*pCryptHash).pHMACInfo).pbInnerString.offset(i as isize) ^=
                    (*pCryptKey).abKeyValue[i as usize];
                i = i.wrapping_add(1);
            }

            i = 0;
            while i < RSAENH_MIN!(
                (*pCryptKey).dwKeyLen,
                (*(*pCryptHash).pHMACInfo).cbOuterString,
            ) {
                *(*(*pCryptHash).pHMACInfo).pbOuterString.offset(i as isize) ^=
                    (*pCryptKey).abKeyValue[i as usize];
                i = i.wrapping_add(1);
            }

            init_hash(pCryptHash);
            return (TRUE) as BOOL;
        }

        HP_HASHVAL => {
            memcpy(
                core::ptr::addr_of_mut!((*pCryptHash).abHashValue) as *mut core::ffi::c_void,
                pbData as *const core::ffi::c_void,
                (*pCryptHash).dwHashSize as usize,
            );
            (*pCryptHash).dwState = RSAENH_HASHSTATE_FINISHED;
            return (TRUE) as BOOL;
        }

        HP_TLS1PRF_SEED => {
            return copy_data_blob(
                core::ptr::addr_of_mut!((*pCryptHash).tpPRFParams.blobSeed),
                pbData as PCRYPT_DATA_BLOB,
            );
        }

        HP_TLS1PRF_LABEL => {
            return copy_data_blob(
                core::ptr::addr_of_mut!((*pCryptHash).tpPRFParams.blobLabel),
                pbData as PCRYPT_DATA_BLOB,
            );
        }

        _ => {
            SetLastError((NTE_BAD_TYPE) as DWORD);
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPSetProvParam(
    hProv: HCRYPTPROV,
    dwParam: DWORD,
    pbData: *mut BYTE,
    dwFlags: DWORD,
) -> BOOL {
    let mut pKeyContainer: *mut KEYCONTAINER = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();

    pKeyContainer = get_key_container(hProv);
    if pKeyContainer.is_null() {
        return (FALSE) as BOOL;
    }

    match dwParam {
        PP_KEYSET_SEC_DESCR => {
            let sd: *mut _SECURITY_DESCRIPTOR = pbData as *mut _SECURITY_DESCRIPTOR;
            let mut err: DWORD = 0;
            let mut flags: DWORD = (*pKeyContainer).dwFlags & CRYPT_MACHINE_KEYSET;
            let mut def: BOOL = 0;
            let mut present: BOOL = 0;
            let access: REGSAM = WRITE_DAC | WRITE_OWNER | ACCESS_SYSTEM_SECURITY;
            let mut owner: PSID = core::ptr::null_mut();
            let mut group: PSID = core::ptr::null_mut();
            let mut dacl: PACL = core::ptr::null_mut();
            let mut sacl: PACL = core::ptr::null_mut();

            if open_container_key(
                (*pKeyContainer).szName.as_ptr() as LPCSTR,
                flags,
                access,
                &mut hKey,
            ) == 0
            {
                SetLastError((NTE_BAD_KEYSET) as DWORD);
                return (FALSE) as BOOL;
            }

            if (dwFlags & OWNER_SECURITY_INFORMATION != 0
                && GetSecurityDescriptorOwner(sd as PSECURITY_DESCRIPTOR, &mut owner, &mut def)
                    == 0)
                || (dwFlags & GROUP_SECURITY_INFORMATION != 0
                    && GetSecurityDescriptorGroup(sd as PSECURITY_DESCRIPTOR, &mut group, &mut def)
                        == 0)
                || (dwFlags & DACL_SECURITY_INFORMATION != 0
                    && GetSecurityDescriptorDacl(
                        sd as PSECURITY_DESCRIPTOR,
                        &mut present,
                        &mut dacl,
                        &mut def,
                    ) == 0)
                || (dwFlags & SACL_SECURITY_INFORMATION != 0
                    && GetSecurityDescriptorSacl(
                        sd as PSECURITY_DESCRIPTOR,
                        &mut present,
                        &mut sacl,
                        &mut def,
                    ) == 0)
            {
                RegCloseKey(hKey);
                return (FALSE) as BOOL;
            }

            err = SetSecurityInfo(
                hKey as HANDLE,
                SE_REGISTRY_KEY,
                dwFlags,
                owner,
                group,
                dacl,
                sacl,
            );
            RegCloseKey(hKey);
            if err != 0 {
                SetLastError(err);
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
        }
        _ => {
            ERR!("unimplemented parameter %08lx\n", dwParam);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPSignHash(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    dwKeySpec: DWORD,
    sDescription: LPCWSTR,
    dwFlags: DWORD,
    pbSignature: *mut BYTE,
    pdwSigLen: *mut DWORD,
) -> BOOL {
    let mut hCryptKey: HCRYPTKEY = INVALID_HANDLE_VALUE as HCRYPTKEY;
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut dwHashLen: DWORD;
    let mut abHashValue: [BYTE; (RSAENH_MAX_HASH_SIZE as _)] = [0; (RSAENH_MAX_HASH_SIZE as _)];
    let mut aiAlgid: ALG_ID = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;

    if dwFlags & !(CRYPT_NOHASHOID | CRYPT_X931_FORMAT) != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if RSAENH_CPGetUserKey(hProv, dwKeySpec, &mut hCryptKey) == 0 {
        return (FALSE) as BOOL;
    }

    'out: {
        if lookup_handle(
            core::ptr::addr_of_mut!(handle_table),
            hCryptKey,
            RSAENH_MAGIC_KEY,
            &mut pCryptKey as *mut *mut CRYPTKEY as *mut *mut OBJECTHDR,
        ) == 0
        {
            SetLastError((NTE_NO_KEY) as DWORD);
            break 'out;
        }

        if pbSignature.is_null() {
            *pdwSigLen = (*pCryptKey).dwKeyLen;
            ret = (TRUE) as BOOL;
            break 'out;
        }
        if (*pCryptKey).dwKeyLen > *pdwSigLen {
            SetLastError(ERROR_MORE_DATA);
            *pdwSigLen = (*pCryptKey).dwKeyLen;
            break 'out;
        }
        *pdwSigLen = (*pCryptKey).dwKeyLen;

        if !sDescription.is_null() {
            if RSAENH_CPHashData(
                hProv,
                hHash,
                sDescription as *const BYTE,
                (lstrlenW(sDescription) as DWORD)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
                0,
            ) == 0
            {
                break 'out;
            }
        }

        dwHashLen = core::mem::size_of::<DWORD>() as DWORD;
        if RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_ALGID,
            &mut aiAlgid as *mut ALG_ID as *mut BYTE,
            &mut dwHashLen,
            0,
        ) == 0
        {
            break 'out;
        }

        dwHashLen = RSAENH_MAX_HASH_SIZE;
        if RSAENH_CPGetHashParam(
            hProv,
            hHash,
            HP_HASHVAL,
            abHashValue.as_mut_ptr(),
            &mut dwHashLen,
            0,
        ) == 0
        {
            break 'out;
        }

        if build_hash_signature(
            pbSignature,
            *pdwSigLen,
            aiAlgid,
            abHashValue.as_mut_ptr(),
            dwHashLen,
            dwFlags,
        ) == 0
        {
            break 'out;
        }

        ret = sign_hash_impl(
            core::ptr::addr_of_mut!((*pCryptKey).context),
            pbSignature,
            pbSignature,
        );
    }
    RSAENH_CPDestroyKey(hProv, hCryptKey);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn RSAENH_CPVerifySignature(
    hProv: HCRYPTPROV,
    hHash: HCRYPTHASH,
    pbSignature: *const BYTE,
    dwSigLen: DWORD,
    hPubKey: HCRYPTKEY,
    sDescription: LPCWSTR,
    dwFlags: DWORD,
) -> BOOL {
    let mut pbConstructed: *mut BYTE = core::ptr::null_mut();
    let mut pbDecrypted: *mut BYTE = core::ptr::null_mut();
    let mut pCryptKey: *mut CRYPTKEY = core::ptr::null_mut();
    let mut dwHashLen: DWORD;
    let mut aiAlgid: ALG_ID = core::mem::zeroed();
    let mut abHashValue: [BYTE; (RSAENH_MAX_HASH_SIZE as _)] = [0; (RSAENH_MAX_HASH_SIZE as _)];
    let mut res: BOOL = (FALSE) as BOOL;

    TRACE!(
        "(hProv=%08Ix, hHash=%08Ix, pbSignature=%p, dwSigLen=%ld, hPubKey=%08Ix, sDescription=%s, dwFlags=%08lx)\n",
        hProv,
        hHash,
        pbSignature,
        dwSigLen,
        hPubKey,
        debugstr_w(sDescription),
        dwFlags
    );

    if dwFlags & !(CRYPT_NOHASHOID | CRYPT_X931_FORMAT) != 0 {
        SetLastError((NTE_BAD_FLAGS) as DWORD);
        return (FALSE) as BOOL;
    }

    if is_valid_handle(&raw mut handle_table, hProv, RSAENH_MAGIC_CONTAINER) == 0 {
        SetLastError((NTE_BAD_UID) as DWORD);
        return (FALSE) as BOOL;
    }

    if lookup_handle(
        &raw mut handle_table,
        hPubKey,
        RSAENH_MAGIC_KEY,
        &raw mut pCryptKey as *mut *mut OBJECTHDR,
    ) == 0
    {
        SetLastError((NTE_BAD_KEY) as DWORD);
        return (FALSE) as BOOL;
    }

    // in Microsoft implementation, the signature length is checked before
    // the signature pointer.
    if dwSigLen != (*pCryptKey).dwKeyLen {
        SetLastError((NTE_BAD_SIGNATURE) as DWORD);
        return (FALSE) as BOOL;
    }

    if hHash == 0 || pbSignature.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if !sDescription.is_null() {
        if RSAENH_CPHashData(
            hProv,
            hHash,
            sDescription as *const BYTE,
            (lstrlenW(sDescription) as DWORD as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                as DWORD,
            0,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    }

    dwHashLen = core::mem::size_of::<DWORD>() as DWORD;
    if RSAENH_CPGetHashParam(
        hProv,
        hHash,
        HP_ALGID,
        &raw mut aiAlgid as *mut BYTE,
        &raw mut dwHashLen,
        0,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    dwHashLen = RSAENH_MAX_HASH_SIZE;
    if RSAENH_CPGetHashParam(
        hProv,
        hHash,
        HP_HASHVAL,
        abHashValue.as_mut_ptr(),
        &raw mut dwHashLen,
        0,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    pbConstructed = malloc(dwSigLen as usize) as *mut BYTE;
    if pbConstructed.is_null() {
        SetLastError((NTE_NO_MEMORY) as DWORD);
        free((pbConstructed).cast());
        free((pbDecrypted).cast());
        return res;
    }

    pbDecrypted = malloc(dwSigLen as usize) as *mut BYTE;
    if pbDecrypted.is_null() {
        SetLastError((NTE_NO_MEMORY) as DWORD);
        free((pbConstructed).cast());
        free((pbDecrypted).cast());
        return res;
    }

    if verify_signature_impl(&raw mut (*pCryptKey).context, pbSignature, pbDecrypted) == 0 {
        free((pbConstructed).cast());
        free((pbDecrypted).cast());
        return res;
    }

    if build_hash_signature(
        pbConstructed,
        dwSigLen,
        aiAlgid,
        abHashValue.as_ptr(),
        dwHashLen,
        dwFlags,
    ) != 0
        && memcmp(
            pbDecrypted as *const core::ffi::c_void,
            pbConstructed as *const core::ffi::c_void,
            dwSigLen as usize,
        ) == 0
    {
        res = (TRUE) as BOOL;
        free((pbConstructed).cast());
        free((pbDecrypted).cast());
        return res;
    }

    if dwFlags & CRYPT_NOHASHOID == 0
        && build_hash_signature(
            pbConstructed,
            dwSigLen,
            aiAlgid,
            abHashValue.as_ptr(),
            dwHashLen,
            dwFlags | CRYPT_NOHASHOID,
        ) != 0
        && memcmp(
            pbDecrypted as *const core::ffi::c_void,
            pbConstructed as *const core::ffi::c_void,
            dwSigLen as usize,
        ) == 0
    {
        res = (TRUE) as BOOL;
        free((pbConstructed).cast());
        free((pbDecrypted).cast());
        return res;
    }

    SetLastError((NTE_BAD_SIGNATURE) as DWORD);

    // cleanup:
    free((pbConstructed).cast());
    free((pbDecrypted).cast());
    res
}
