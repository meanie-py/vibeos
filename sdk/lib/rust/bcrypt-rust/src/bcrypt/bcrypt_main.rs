use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub name: *const WCHAR,
    pub class: ULONG,
    pub object_length: ULONG,
    pub hash_length: ULONG,
    pub hash_block_length: ULONG,
    pub curve_id: ecc_curve_id,
    pub chain_mode: chain_mode,
}

pub const BCRYPT_ALGORITHM_NAME: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"A\0l\0g\0o\0r\0i\0t\0h\0m\0N\0a\0m\0e\0\0\0",
    )
};

pub const BCRYPT_AUTH_TAG_LENGTH: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"A\0u\0t\0h\0T\0a\0g\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_BLOCK_LENGTH: [::core::ffi::c_ushort; 12] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
        *b"B\0l\0o\0c\0k\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_CHAINING_MODE: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0\0\0",
    )
};

pub const BCRYPT_HASH_BLOCK_LENGTH: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"H\0a\0s\0h\0B\0l\0o\0c\0k\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_HASH_LENGTH: [::core::ffi::c_ushort; 17] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
        *b"H\0a\0s\0h\0D\0i\0g\0e\0s\0t\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_INITIALIZATION_VECTOR: [::core::ffi::c_ushort; 3] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_ushort; 3]>(*b"I\0V\0\0\0") };

pub const BCRYPT_KEY_LENGTH: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"K\0e\0y\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_KEY_LENGTHS: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"K\0e\0y\0L\0e\0n\0g\0t\0h\0s\0\0\0",
    )
};

pub const BCRYPT_KEY_STRENGTH: [::core::ffi::c_ushort; 12] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
        *b"K\0e\0y\0S\0t\0r\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_OBJECT_LENGTH: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"O\0b\0j\0e\0c\0t\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_PADDING_SCHEMES: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"P\0a\0d\0d\0i\0n\0g\0S\0c\0h\0e\0m\0e\0s\0\0\0",
    )
};

pub const BCRYPT_SIGNATURE_LENGTH: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"S\0i\0g\0n\0a\0t\0u\0r\0e\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub const BCRYPT_OPAQUE_KEY_BLOB: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"O\0p\0a\0q\0u\0e\0K\0e\0y\0B\0l\0o\0b\0\0\0",
    )
};

pub const BCRYPT_KEY_DATA_BLOB: [::core::ffi::c_ushort; 12] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
        *b"K\0e\0y\0D\0a\0t\0a\0B\0l\0o\0b\0\0\0",
    )
};

pub const BCRYPT_AES_WRAP_KEY_BLOB: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"R\0f\0c\x003\x005\x006\x005\0K\0e\0y\0W\0r\0a\0p\0B\0l\0o\0b\0\0\0",
    )
};

pub const BCRYPT_ECCPUBLIC_BLOB: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"E\0C\0C\0P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_ECCPRIVATE_BLOB: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"E\0C\0C\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_RSAPUBLIC_BLOB: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"R\0S\0A\0P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_RSAPRIVATE_BLOB: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"R\0S\0A\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_RSAFULLPRIVATE_BLOB: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"R\0S\0A\0F\0U\0L\0L\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_DSA_PUBLIC_BLOB: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"D\0S\0A\0P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_DSA_PRIVATE_BLOB: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"D\0S\0A\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_PUBLIC_KEY_BLOB: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_DH_PUBLIC_BLOB: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"D\0H\0P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const BCRYPT_DH_PRIVATE_BLOB: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"D\0H\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const LEGACY_DSA_V2_PUBLIC_BLOB: [::core::ffi::c_ushort; 20] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_ushort; 20]>(
        *b"V\x002\0C\0A\0P\0I\0D\0S\0A\0P\0U\0B\0L\0I\0C\0B\0L\0O\0B\0\0\0",
    )
};

pub const LEGACY_DSA_V2_PRIVATE_BLOB: [::core::ffi::c_ushort; 21] = unsafe {
    ::core::mem::transmute::<[u8; 42], [::core::ffi::c_ushort; 21]>(
        *b"V\x002\0C\0A\0P\0I\0D\0S\0A\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const LEGACY_RSAPRIVATE_BLOB: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0A\0P\0I\0P\0R\0I\0V\0A\0T\0E\0B\0L\0O\0B\0\0\0",
    )
};

pub const MS_PRIMITIVE_PROVIDER: [::core::ffi::c_ushort; 29] = unsafe {
    ::core::mem::transmute::<
        [u8; 58],
        [::core::ffi::c_ushort; 29],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0P\0r\0i\0m\0i\0t\0i\0v\0e\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

pub static BCRYPT_3DES_ALGORITHM: [::core::ffi::c_ushort; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"3\0D\0E\0S\0\0\0") };

pub static BCRYPT_AES_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"A\0E\0S\0\0\0") };

pub static BCRYPT_AES_GMAC_ALGORITHM: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"A\0E\0S\0-\0G\0M\0A\0C\0\0\0")
};

pub static BCRYPT_CHACHA20_POLY1305_ALGORITHM: [::core::ffi::c_ushort; 18] = unsafe {
    ::core::mem::transmute::<[u8; 36], [::core::ffi::c_ushort; 18]>(
        *b"C\0H\0A\0C\0H\0A\x002\x000\0_\0P\0O\0L\0Y\x001\x003\x000\x005\0\0\0",
    )
};

pub static BCRYPT_DH_ALGORITHM: [::core::ffi::c_ushort; 3] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_ushort; 3]>(*b"D\0H\0\0\0") };

pub static BCRYPT_DSA_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"D\0S\0A\0\0\0") };

pub static BCRYPT_ECDH_ALGORITHM: [::core::ffi::c_ushort; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"E\0C\0D\0H\0\0\0") };

pub static BCRYPT_ECDH_P256_ALGORITHM: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"E\0C\0D\0H\0_\0P\x002\x005\x006\0\0\0",
    )
};

pub static BCRYPT_ECDH_P384_ALGORITHM: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"E\0C\0D\0H\0_\0P\x003\08\x004\0\0\0",
    )
};

pub static BCRYPT_ECDH_P521_ALGORITHM: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"E\0C\0D\0H\0_\0P\x005\x002\x001\0\0\0",
    )
};

pub static BCRYPT_ECDSA_ALGORITHM: [::core::ffi::c_ushort; 6] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(*b"E\0C\0D\0S\0A\0\0\0")
};

pub static BCRYPT_ECDSA_P256_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"E\0C\0D\0S\0A\0_\0P\x002\x005\x006\0\0\0",
    )
};

pub static BCRYPT_ECDSA_P384_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"E\0C\0D\0S\0A\0_\0P\x003\08\x004\0\0\0",
    )
};

pub static BCRYPT_ECDSA_P521_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"E\0C\0D\0S\0A\0_\0P\x005\x002\x001\0\0\0",
    )
};

pub static BCRYPT_MD2_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"M\0D\x002\0\0\0") };

pub static BCRYPT_MD4_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"M\0D\x004\0\0\0") };

pub static BCRYPT_MD5_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"M\0D\x005\0\0\0") };

pub static BCRYPT_PBKDF2_ALGORITHM: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"P\0B\0K\0D\0F\x002\0\0\0")
};

pub static BCRYPT_RC4_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"R\0C\x004\0\0\0") };

pub static BCRYPT_RNG_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"R\0N\0G\0\0\0") };

pub static BCRYPT_RSA_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"R\0S\0A\0\0\0") };

pub static BCRYPT_RSA_SIGN_ALGORITHM: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"R\0S\0A\0_\0S\0I\0G\0N\0\0\0")
};

pub static BCRYPT_SHA1_ALGORITHM: [::core::ffi::c_ushort; 5] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"S\0H\0A\x001\0\0\0")
};

pub static BCRYPT_SHA256_ALGORITHM: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"S\0H\0A\x002\x005\x006\0\0\0")
};

pub static BCRYPT_SHA384_ALGORITHM: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"S\0H\0A\x003\08\x004\0\0\0")
};

pub static BCRYPT_SHA512_ALGORITHM: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"S\0H\0A\x005\x001\x002\0\0\0")
};

pub static BCRYPT_TLS1_1_KDF_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"T\0L\0S\x001\0_\x001\0_\0K\0D\0F\0\0\0",
    )
};

pub static BCRYPT_TLS1_2_KDF_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"T\0L\0S\x001\0_\x002\0_\0K\0D\0F\0\0\0",
    )
};

pub static BCRYPT_HKDF_ALGORITHM: [::core::ffi::c_ushort; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"H\0K\0D\0F\0\0\0") };

pub const BCRYPT_HKDF_HASH_ALGORITHM: [::core::ffi::c_ushort; 18] = unsafe {
    ::core::mem::transmute::<[u8; 36], [::core::ffi::c_ushort; 18]>(
        *b"H\0k\0d\0f\0H\0a\0s\0h\0A\0l\0g\0o\0r\0i\0t\0h\0m\0\0\0",
    )
};

pub const BCRYPT_HKDF_SALT_AND_FINALIZE: [::core::ffi::c_ushort; 20] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_ushort; 20]>(
        *b"H\0k\0d\0f\0S\0a\0l\0t\0A\0n\0d\0F\0i\0n\0a\0l\0i\0z\0e\0\0\0",
    )
};

pub const BCRYPT_HKDF_PRK_AND_FINALIZE: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"H\0k\0d\0f\0P\0r\0k\0A\0n\0d\0F\0i\0n\0a\0l\0i\0z\0e\0\0\0",
    )
};

pub const BCRYPT_CHAIN_MODE_NA: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0N\0/\0A\0\0\0",
    )
};

pub const BCRYPT_CHAIN_MODE_CBC: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0C\0B\0C\0\0\0",
    )
};

pub const BCRYPT_CHAIN_MODE_ECB: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0E\0C\0B\0\0\0",
    )
};

pub const BCRYPT_CHAIN_MODE_CFB: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0C\0F\0B\0\0\0",
    )
};

pub const BCRYPT_CHAIN_MODE_GCM: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"C\0h\0a\0i\0n\0i\0n\0g\0M\0o\0d\0e\0G\0C\0M\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_NAME: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"E\0C\0C\0C\0u\0r\0v\0e\0N\0a\0m\0e\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_25519: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"c\0u\0r\0v\0e\x002\x005\x005\x001\09\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_BRAINPOOLP256R1: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"b\0r\0a\0i\0n\0p\0o\0o\0l\0P\x002\x005\x006\0r\x001\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_BRAINPOOLP384R1: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"b\0r\0a\0i\0n\0p\0o\0o\0l\0P\x003\08\x004\0r\x001\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_SECP256R1: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"s\0e\0c\0P\x002\x005\x006\0r\x001\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_SECP384R1: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"s\0e\0c\0P\x003\08\x004\0r\x001\0\0\0",
    )
};

pub const BCRYPT_ECC_CURVE_SECP521R1: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"s\0e\0c\0P\x005\x002\x001\0r\x001\0\0\0",
    )
};

pub const BCRYPT_KDF_HASH: [::core::ffi::c_ushort; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"H\0A\0S\0H\0\0\0") };

pub const BCRYPT_KDF_RAW_SECRET: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"T\0R\0U\0N\0C\0A\0T\0E\0\0\0")
};

pub const BCRYPT_DH_PARAMETERS: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"D\0H\0P\0a\0r\0a\0m\0e\0t\0e\0r\0s\0\0\0",
    )
};

pub const BCRYPT_MESSAGE_BLOCK_LENGTH: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"M\0e\0s\0s\0a\0g\0e\0B\0l\0o\0c\0k\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

#[no_mangle]
pub static mut g_SymCryptFipsSelftestsPerformed: UINT32 = 0;

// SYMCRYPT_ENVIRONMENT_DEFS( WindowsUsermodeWin8_1nLater ) (bcrypt_main.c:40), hand-ported
// from its expansion (symcrypt_internal.h:3219), as rsaenh's implglue.rs does. The translator
// saw only a macro invocation, but it DEFINES SymCryptInit (bcrypt's DllMain calls it) and
// SymCryptFatal/SymCryptCpuFeaturesNeverPresent/SymCryptInjectError, which libsymcrypt.a
// imports. SYMCRYPT_CALL is empty on every arch here (no __WINE_PE_BUILD, so
// SYMCRYPT_IGNORE_PLATFORM): all cdecl, and the SAVEXMM/SAVEYMM/CPUIDEX forwarders expand
// to nothing.
pub type SYMCRYPT_CPU_FEATURES = UINT32;

extern "C" {
    fn SymCryptInitEnvWindowsUsermodeWin8_1nLater(version: UINT32);
    fn SymCryptFatalEnvWindowsUsermodeWin8_1nLater(fatalCode: UINT32);
    fn SymCryptCpuFeaturesNeverPresentEnvWindowsUsermodeWin8_1nLater() -> SYMCRYPT_CPU_FEATURES;
    fn SymCryptTestInjectErrorEnvWindowsUsermodeWin8_1nLater(pbBuf: PBYTE, cbBuf: SIZE_T);
}

/// SYMCRYPT_API_VERSION: `(SYMCRYPT_CODE_VERSION_API << 16) | SYMCRYPT_CODE_VERSION_MINOR`,
/// 103 and 11 in vendor/symcrypt/inc/symcrypt_internal_shared.inc.
const SYMCRYPT_API_VERSION: UINT32 = (103 << 16) | 11;

#[no_mangle]
pub unsafe extern "C" fn SymCryptInit() {
    SymCryptInitEnvWindowsUsermodeWin8_1nLater(SYMCRYPT_API_VERSION);
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptFatal(fatalCode: UINT32) {
    SymCryptFatalEnvWindowsUsermodeWin8_1nLater(fatalCode);
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptCpuFeaturesNeverPresent() -> SYMCRYPT_CPU_FEATURES {
    SymCryptCpuFeaturesNeverPresentEnvWindowsUsermodeWin8_1nLater()
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptInjectError(pbBuf: PBYTE, cbBuf: SIZE_T) {
    SymCryptTestInjectErrorEnvWindowsUsermodeWin8_1nLater(pbBuf, cbBuf);
}

// symcrypt_internal.h:1088-1103: `extern const SYMCRYPT_OID SymCrypt<H>OidList[SYMCRYPT_<H>_OID_COUNT]`,
// data libsymcrypt.a defines. symcrypt_internal.h is outside the island (depth 2), so they
// are declared here; every *_OID_COUNT is 2.
extern "C" {
    pub static SymCryptMd5OidList: [SYMCRYPT_OID; 2];
    pub static SymCryptSha1OidList: [SYMCRYPT_OID; 2];
    pub static SymCryptSha256OidList: [SYMCRYPT_OID; 2];
    pub static SymCryptSha384OidList: [SYMCRYPT_OID; 2];
    pub static SymCryptSha512OidList: [SYMCRYPT_OID; 2];
}

static mut builtin_algorithms: [C2RustUnnamed_16; 29] = [
    C2RustUnnamed_16 {
        name: BCRYPT_3DES_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_CIPHER_INTERFACE as ULONG,
        object_length: 522 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_CHACHA20_POLY1305_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_CIPHER_INTERFACE as ULONG,
        object_length: 166 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_AES_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_CIPHER_INTERFACE as ULONG,
        object_length: 654 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_AES_GMAC_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_CIPHER_INTERFACE as ULONG,
        object_length: 654 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_GCM,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_RC4_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_CIPHER_INTERFACE as ULONG,
        object_length: 654 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_SHA256_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 286 as ULONG,
        hash_length: 32 as ULONG,
        hash_block_length: 64 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_SHA384_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 382 as ULONG,
        hash_length: 48 as ULONG,
        hash_block_length: 128 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_SHA512_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 382 as ULONG,
        hash_length: 64 as ULONG,
        hash_block_length: 128 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_SHA1_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 278 as ULONG,
        hash_length: 20 as ULONG,
        hash_block_length: 64 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_MD5_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 274 as ULONG,
        hash_length: 16 as ULONG,
        hash_block_length: 64 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_MD4_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 270 as ULONG,
        hash_length: 16 as ULONG,
        hash_block_length: 64 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_MD2_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_HASH_INTERFACE as ULONG,
        object_length: 270 as ULONG,
        hash_length: 16 as ULONG,
        hash_block_length: 16 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_RSA_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_ASYMMETRIC_ENCRYPTION_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_DH_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SECRET_AGREEMENT_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDH_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SECRET_AGREEMENT_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDH_P256_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SECRET_AGREEMENT_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P256R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDH_P384_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SECRET_AGREEMENT_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P384R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDH_P521_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SECRET_AGREEMENT_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P521R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_RSA_SIGN_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDSA_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDSA_P256_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P256R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDSA_P384_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P384R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_ECDSA_P521_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_P521R1,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_DSA_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_SIGNATURE_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_RNG_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_RNG_INTERFACE as ULONG,
        object_length: 0 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_PBKDF2_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_KEY_DERIVATION_INTERFACE as ULONG,
        object_length: 618 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_TLS1_1_KDF_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_KEY_DERIVATION_INTERFACE as ULONG,
        object_length: 702 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_TLS1_2_KDF_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_KEY_DERIVATION_INTERFACE as ULONG,
        object_length: 702 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
    C2RustUnnamed_16 {
        name: BCRYPT_HKDF_ALGORITHM.as_ptr() as *const WCHAR,
        class: BCRYPT_KEY_DERIVATION_INTERFACE as ULONG,
        object_length: 702 as ULONG,
        hash_length: 0 as ULONG,
        hash_block_length: 0 as ULONG,
        curve_id: ECC_CURVE_NONE,
        chain_mode: CHAIN_MODE_CBC,
    },
];

static mut pseudo_algorithms: [algorithm; 59] = [
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD2,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD4,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD5,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA1,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA256,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA384,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA512,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_RC4,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_RNG,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD5,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA1,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA256,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA384,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_SHA512,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_RSA,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDSA,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES_GMAC,
        chain_mode: CHAIN_MODE_GCM,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD2,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_MD4,
        chain_mode: CHAIN_MODE_CBC,
        flags: BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_ECB,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CFB,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES,
        chain_mode: CHAIN_MODE_ECB,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES,
        chain_mode: CHAIN_MODE_CFB,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES,
        chain_mode: CHAIN_MODE_CCM,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_AES,
        chain_mode: CHAIN_MODE_GCM,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_DH,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDH,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDH_P256,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P256R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDH_P384,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P384R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDH_P521,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P521R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_DSA,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDSA_P256,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P256R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDSA_P384,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P384R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_ECDSA_P521,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0 as ULONG,
        curve_id: ECC_CURVE_P521R1,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_RSA_SIGN,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_PBKDF2,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_TLS1_1_KDF,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_TLS1_2_KDF,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object { magic: 0 as ULONG },
        id: ALG_ID_3DES,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_HKDF,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
    algorithm {
        hdr: object {
            magic: MAGIC_ALG as ULONG,
        },
        id: ALG_ID_CHACHA20_POLY1305,
        chain_mode: CHAIN_MODE_CBC,
        flags: 0,
        curve_id: ECC_CURVE_NONE,
    },
];

static mut brainpoolP256r1: [BYTE; 221] = [
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x20 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x20 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xa9 as ::core::ffi::c_int as BYTE,
    0xfb as ::core::ffi::c_int as BYTE,
    0x57 as ::core::ffi::c_int as BYTE,
    0xdb as ::core::ffi::c_int as BYTE,
    0xa1 as ::core::ffi::c_int as BYTE,
    0xee as ::core::ffi::c_int as BYTE,
    0xa9 as ::core::ffi::c_int as BYTE,
    0xbc as ::core::ffi::c_int as BYTE,
    0x3e as ::core::ffi::c_int as BYTE,
    0x66 as ::core::ffi::c_int as BYTE,
    0xa as ::core::ffi::c_int as BYTE,
    0x90 as ::core::ffi::c_int as BYTE,
    0x9d as ::core::ffi::c_int as BYTE,
    0x83 as ::core::ffi::c_int as BYTE,
    0x8d as ::core::ffi::c_int as BYTE,
    0x72 as ::core::ffi::c_int as BYTE,
    0x6e as ::core::ffi::c_int as BYTE,
    0x3b as ::core::ffi::c_int as BYTE,
    0xf6 as ::core::ffi::c_int as BYTE,
    0x23 as ::core::ffi::c_int as BYTE,
    0xd5 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0x20 as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0x20 as ::core::ffi::c_int as BYTE,
    0x13 as ::core::ffi::c_int as BYTE,
    0x48 as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0x1f as ::core::ffi::c_int as BYTE,
    0x6e as ::core::ffi::c_int as BYTE,
    0x53 as ::core::ffi::c_int as BYTE,
    0x77 as ::core::ffi::c_int as BYTE,
    0x7d as ::core::ffi::c_int as BYTE,
    0x5a as ::core::ffi::c_int as BYTE,
    0x9 as ::core::ffi::c_int as BYTE,
    0x75 as ::core::ffi::c_int as BYTE,
    0xfc as ::core::ffi::c_int as BYTE,
    0x2c as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0x57 as ::core::ffi::c_int as BYTE,
    0xee as ::core::ffi::c_int as BYTE,
    0xf6 as ::core::ffi::c_int as BYTE,
    0x75 as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0x41 as ::core::ffi::c_int as BYTE,
    0x7a as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xe7 as ::core::ffi::c_int as BYTE,
    0xfb as ::core::ffi::c_int as BYTE,
    0x80 as ::core::ffi::c_int as BYTE,
    0x55 as ::core::ffi::c_int as BYTE,
    0xc1 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0xdc as ::core::ffi::c_int as BYTE,
    0x5c as ::core::ffi::c_int as BYTE,
    0x6c as ::core::ffi::c_int as BYTE,
    0xe9 as ::core::ffi::c_int as BYTE,
    0x4a as ::core::ffi::c_int as BYTE,
    0x4b as ::core::ffi::c_int as BYTE,
    0x44 as ::core::ffi::c_int as BYTE,
    0xf3 as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0xb5 as ::core::ffi::c_int as BYTE,
    0xd9 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0xdc as ::core::ffi::c_int as BYTE,
    0x5c as ::core::ffi::c_int as BYTE,
    0x6c as ::core::ffi::c_int as BYTE,
    0xe9 as ::core::ffi::c_int as BYTE,
    0x4a as ::core::ffi::c_int as BYTE,
    0x4b as ::core::ffi::c_int as BYTE,
    0x44 as ::core::ffi::c_int as BYTE,
    0xf3 as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0xb5 as ::core::ffi::c_int as BYTE,
    0xd9 as ::core::ffi::c_int as BYTE,
    0xbb as ::core::ffi::c_int as BYTE,
    0xd7 as ::core::ffi::c_int as BYTE,
    0x7c as ::core::ffi::c_int as BYTE,
    0xbf as ::core::ffi::c_int as BYTE,
    0x95 as ::core::ffi::c_int as BYTE,
    0x84 as ::core::ffi::c_int as BYTE,
    0x16 as ::core::ffi::c_int as BYTE,
    0x29 as ::core::ffi::c_int as BYTE,
    0x5c as ::core::ffi::c_int as BYTE,
    0xf7 as ::core::ffi::c_int as BYTE,
    0xe1 as ::core::ffi::c_int as BYTE,
    0xce as ::core::ffi::c_int as BYTE,
    0x6b as ::core::ffi::c_int as BYTE,
    0xcc as ::core::ffi::c_int as BYTE,
    0xdc as ::core::ffi::c_int as BYTE,
    0x18 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0x8c as ::core::ffi::c_int as BYTE,
    0x7 as ::core::ffi::c_int as BYTE,
    0xb6 as ::core::ffi::c_int as BYTE,
    0x8b as ::core::ffi::c_int as BYTE,
    0xd2 as ::core::ffi::c_int as BYTE,
    0xae as ::core::ffi::c_int as BYTE,
    0xb9 as ::core::ffi::c_int as BYTE,
    0xcb as ::core::ffi::c_int as BYTE,
    0x7e as ::core::ffi::c_int as BYTE,
    0x57 as ::core::ffi::c_int as BYTE,
    0xcb as ::core::ffi::c_int as BYTE,
    0x2c as ::core::ffi::c_int as BYTE,
    0x4b as ::core::ffi::c_int as BYTE,
    0x48 as ::core::ffi::c_int as BYTE,
    0x2f as ::core::ffi::c_int as BYTE,
    0xfc as ::core::ffi::c_int as BYTE,
    0x81 as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0xaf as ::core::ffi::c_int as BYTE,
    0xb9 as ::core::ffi::c_int as BYTE,
    0xde as ::core::ffi::c_int as BYTE,
    0x27 as ::core::ffi::c_int as BYTE,
    0xe1 as ::core::ffi::c_int as BYTE,
    0xe3 as ::core::ffi::c_int as BYTE,
    0xbd as ::core::ffi::c_int as BYTE,
    0x23 as ::core::ffi::c_int as BYTE,
    0xc2 as ::core::ffi::c_int as BYTE,
    0x3a as ::core::ffi::c_int as BYTE,
    0x44 as ::core::ffi::c_int as BYTE,
    0x53 as ::core::ffi::c_int as BYTE,
    0xbd as ::core::ffi::c_int as BYTE,
    0x9a as ::core::ffi::c_int as BYTE,
    0xce as ::core::ffi::c_int as BYTE,
    0x32 as ::core::ffi::c_int as BYTE,
    0x62 as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0x7e as ::core::ffi::c_int as BYTE,
    0xf8 as ::core::ffi::c_int as BYTE,
    0x35 as ::core::ffi::c_int as BYTE,
    0xc3 as ::core::ffi::c_int as BYTE,
    0xda as ::core::ffi::c_int as BYTE,
    0xc4 as ::core::ffi::c_int as BYTE,
    0xfd as ::core::ffi::c_int as BYTE,
    0x97 as ::core::ffi::c_int as BYTE,
    0xf8 as ::core::ffi::c_int as BYTE,
    0x46 as ::core::ffi::c_int as BYTE,
    0x1a as ::core::ffi::c_int as BYTE,
    0x14 as ::core::ffi::c_int as BYTE,
    0x61 as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0xc9 as ::core::ffi::c_int as BYTE,
    0xc2 as ::core::ffi::c_int as BYTE,
    0x77 as ::core::ffi::c_int as BYTE,
    0x45 as ::core::ffi::c_int as BYTE,
    0x13 as ::core::ffi::c_int as BYTE,
    0x2d as ::core::ffi::c_int as BYTE,
    0xed as ::core::ffi::c_int as BYTE,
    0x8e as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0x5c as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0xc7 as ::core::ffi::c_int as BYTE,
    0x2f as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
    0x69 as ::core::ffi::c_int as BYTE,
    0x97 as ::core::ffi::c_int as BYTE,
    0xa9 as ::core::ffi::c_int as BYTE,
    0xfb as ::core::ffi::c_int as BYTE,
    0x57 as ::core::ffi::c_int as BYTE,
    0xdb as ::core::ffi::c_int as BYTE,
    0xa1 as ::core::ffi::c_int as BYTE,
    0xee as ::core::ffi::c_int as BYTE,
    0xa9 as ::core::ffi::c_int as BYTE,
    0xbc as ::core::ffi::c_int as BYTE,
    0x3e as ::core::ffi::c_int as BYTE,
    0x66 as ::core::ffi::c_int as BYTE,
    0xa as ::core::ffi::c_int as BYTE,
    0x90 as ::core::ffi::c_int as BYTE,
    0x9d as ::core::ffi::c_int as BYTE,
    0x83 as ::core::ffi::c_int as BYTE,
    0x8d as ::core::ffi::c_int as BYTE,
    0x71 as ::core::ffi::c_int as BYTE,
    0x8c as ::core::ffi::c_int as BYTE,
    0x39 as ::core::ffi::c_int as BYTE,
    0x7a as ::core::ffi::c_int as BYTE,
    0xa3 as ::core::ffi::c_int as BYTE,
    0xb5 as ::core::ffi::c_int as BYTE,
    0x61 as ::core::ffi::c_int as BYTE,
    0xa6 as ::core::ffi::c_int as BYTE,
    0xf7 as ::core::ffi::c_int as BYTE,
    0x90 as ::core::ffi::c_int as BYTE,
    0x1e as ::core::ffi::c_int as BYTE,
    0xe as ::core::ffi::c_int as BYTE,
    0x82 as ::core::ffi::c_int as BYTE,
    0x97 as ::core::ffi::c_int as BYTE,
    0x48 as ::core::ffi::c_int as BYTE,
    0x56 as ::core::ffi::c_int as BYTE,
    0xa7 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
];

#[no_mangle]
pub static mut SymCryptEcurveParamsBrainpoolP256r1: *const SYMCRYPT_ECURVE_PARAMS =
    unsafe { &raw const brainpoolP256r1 as *const BYTE as *const SYMCRYPT_ECURVE_PARAMS };

static mut brainpoolP384r1: [BYTE; 317] = [
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x30 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x8c as ::core::ffi::c_int as BYTE,
    0xb9 as ::core::ffi::c_int as BYTE,
    0x1e as ::core::ffi::c_int as BYTE,
    0x82 as ::core::ffi::c_int as BYTE,
    0xa3 as ::core::ffi::c_int as BYTE,
    0x38 as ::core::ffi::c_int as BYTE,
    0x6d as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0xf as ::core::ffi::c_int as BYTE,
    0x5d as ::core::ffi::c_int as BYTE,
    0x6f as ::core::ffi::c_int as BYTE,
    0x7e as ::core::ffi::c_int as BYTE,
    0x50 as ::core::ffi::c_int as BYTE,
    0xe6 as ::core::ffi::c_int as BYTE,
    0x41 as ::core::ffi::c_int as BYTE,
    0xdf as ::core::ffi::c_int as BYTE,
    0x15 as ::core::ffi::c_int as BYTE,
    0x2f as ::core::ffi::c_int as BYTE,
    0x71 as ::core::ffi::c_int as BYTE,
    0x9 as ::core::ffi::c_int as BYTE,
    0xed as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0x56 as ::core::ffi::c_int as BYTE,
    0xb4 as ::core::ffi::c_int as BYTE,
    0x12 as ::core::ffi::c_int as BYTE,
    0xb1 as ::core::ffi::c_int as BYTE,
    0xda as ::core::ffi::c_int as BYTE,
    0x19 as ::core::ffi::c_int as BYTE,
    0x7f as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0x11 as ::core::ffi::c_int as BYTE,
    0x23 as ::core::ffi::c_int as BYTE,
    0xac as ::core::ffi::c_int as BYTE,
    0xd3 as ::core::ffi::c_int as BYTE,
    0xa7 as ::core::ffi::c_int as BYTE,
    0x29 as ::core::ffi::c_int as BYTE,
    0x90 as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0x1a as ::core::ffi::c_int as BYTE,
    0x71 as ::core::ffi::c_int as BYTE,
    0x87 as ::core::ffi::c_int as BYTE,
    0x47 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x13 as ::core::ffi::c_int as BYTE,
    0x31 as ::core::ffi::c_int as BYTE,
    0x7 as ::core::ffi::c_int as BYTE,
    0xec as ::core::ffi::c_int as BYTE,
    0x53 as ::core::ffi::c_int as BYTE,
    0x7b as ::core::ffi::c_int as BYTE,
    0xc3 as ::core::ffi::c_int as BYTE,
    0x82 as ::core::ffi::c_int as BYTE,
    0xc6 as ::core::ffi::c_int as BYTE,
    0x3d as ::core::ffi::c_int as BYTE,
    0x8c as ::core::ffi::c_int as BYTE,
    0x15 as ::core::ffi::c_int as BYTE,
    0xc as ::core::ffi::c_int as BYTE,
    0x3c as ::core::ffi::c_int as BYTE,
    0x72 as ::core::ffi::c_int as BYTE,
    0x8 as ::core::ffi::c_int as BYTE,
    0xa as ::core::ffi::c_int as BYTE,
    0xce as ::core::ffi::c_int as BYTE,
    0x5 as ::core::ffi::c_int as BYTE,
    0xaf as ::core::ffi::c_int as BYTE,
    0xa0 as ::core::ffi::c_int as BYTE,
    0xc2 as ::core::ffi::c_int as BYTE,
    0xbe as ::core::ffi::c_int as BYTE,
    0xa2 as ::core::ffi::c_int as BYTE,
    0x8e as ::core::ffi::c_int as BYTE,
    0x4f as ::core::ffi::c_int as BYTE,
    0xb2 as ::core::ffi::c_int as BYTE,
    0x27 as ::core::ffi::c_int as BYTE,
    0x87 as ::core::ffi::c_int as BYTE,
    0x13 as ::core::ffi::c_int as BYTE,
    0x91 as ::core::ffi::c_int as BYTE,
    0x65 as ::core::ffi::c_int as BYTE,
    0xef as ::core::ffi::c_int as BYTE,
    0xba as ::core::ffi::c_int as BYTE,
    0x91 as ::core::ffi::c_int as BYTE,
    0xf9 as ::core::ffi::c_int as BYTE,
    0xf as ::core::ffi::c_int as BYTE,
    0x8a as ::core::ffi::c_int as BYTE,
    0xa5 as ::core::ffi::c_int as BYTE,
    0x81 as ::core::ffi::c_int as BYTE,
    0x4a as ::core::ffi::c_int as BYTE,
    0x50 as ::core::ffi::c_int as BYTE,
    0x3a as ::core::ffi::c_int as BYTE,
    0xd4 as ::core::ffi::c_int as BYTE,
    0xeb as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
    0xa8 as ::core::ffi::c_int as BYTE,
    0xc7 as ::core::ffi::c_int as BYTE,
    0xdd as ::core::ffi::c_int as BYTE,
    0x22 as ::core::ffi::c_int as BYTE,
    0xce as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
    0xa8 as ::core::ffi::c_int as BYTE,
    0xc7 as ::core::ffi::c_int as BYTE,
    0xdd as ::core::ffi::c_int as BYTE,
    0x22 as ::core::ffi::c_int as BYTE,
    0xce as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0x8b as ::core::ffi::c_int as BYTE,
    0x39 as ::core::ffi::c_int as BYTE,
    0xb5 as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0x16 as ::core::ffi::c_int as BYTE,
    0xf0 as ::core::ffi::c_int as BYTE,
    0x44 as ::core::ffi::c_int as BYTE,
    0x7c as ::core::ffi::c_int as BYTE,
    0x2f as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0x7d as ::core::ffi::c_int as BYTE,
    0xe1 as ::core::ffi::c_int as BYTE,
    0x7 as ::core::ffi::c_int as BYTE,
    0xdc as ::core::ffi::c_int as BYTE,
    0xd2 as ::core::ffi::c_int as BYTE,
    0xa6 as ::core::ffi::c_int as BYTE,
    0x2e as ::core::ffi::c_int as BYTE,
    0x88 as ::core::ffi::c_int as BYTE,
    0xe as ::core::ffi::c_int as BYTE,
    0xa5 as ::core::ffi::c_int as BYTE,
    0x3e as ::core::ffi::c_int as BYTE,
    0xeb as ::core::ffi::c_int as BYTE,
    0x62 as ::core::ffi::c_int as BYTE,
    0xd5 as ::core::ffi::c_int as BYTE,
    0x7c as ::core::ffi::c_int as BYTE,
    0xb4 as ::core::ffi::c_int as BYTE,
    0x39 as ::core::ffi::c_int as BYTE,
    0x2 as ::core::ffi::c_int as BYTE,
    0x95 as ::core::ffi::c_int as BYTE,
    0xdb as ::core::ffi::c_int as BYTE,
    0xc9 as ::core::ffi::c_int as BYTE,
    0x94 as ::core::ffi::c_int as BYTE,
    0x3a as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0x86 as ::core::ffi::c_int as BYTE,
    0x96 as ::core::ffi::c_int as BYTE,
    0xfa as ::core::ffi::c_int as BYTE,
    0x50 as ::core::ffi::c_int as BYTE,
    0x4c as ::core::ffi::c_int as BYTE,
    0x11 as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0x1c as ::core::ffi::c_int as BYTE,
    0x64 as ::core::ffi::c_int as BYTE,
    0xf0 as ::core::ffi::c_int as BYTE,
    0x68 as ::core::ffi::c_int as BYTE,
    0xcf as ::core::ffi::c_int as BYTE,
    0x45 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xa2 as ::core::ffi::c_int as BYTE,
    0xa6 as ::core::ffi::c_int as BYTE,
    0x3a as ::core::ffi::c_int as BYTE,
    0x81 as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0xc1 as ::core::ffi::c_int as BYTE,
    0x3f as ::core::ffi::c_int as BYTE,
    0x6b as ::core::ffi::c_int as BYTE,
    0x88 as ::core::ffi::c_int as BYTE,
    0x47 as ::core::ffi::c_int as BYTE,
    0xa3 as ::core::ffi::c_int as BYTE,
    0xe7 as ::core::ffi::c_int as BYTE,
    0x7e as ::core::ffi::c_int as BYTE,
    0xf1 as ::core::ffi::c_int as BYTE,
    0x4f as ::core::ffi::c_int as BYTE,
    0xe3 as ::core::ffi::c_int as BYTE,
    0xdb as ::core::ffi::c_int as BYTE,
    0x7f as ::core::ffi::c_int as BYTE,
    0xca as ::core::ffi::c_int as BYTE,
    0xfe as ::core::ffi::c_int as BYTE,
    0xc as ::core::ffi::c_int as BYTE,
    0xbd as ::core::ffi::c_int as BYTE,
    0x10 as ::core::ffi::c_int as BYTE,
    0xe8 as ::core::ffi::c_int as BYTE,
    0xe8 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0xe0 as ::core::ffi::c_int as BYTE,
    0x34 as ::core::ffi::c_int as BYTE,
    0x36 as ::core::ffi::c_int as BYTE,
    0xd6 as ::core::ffi::c_int as BYTE,
    0x46 as ::core::ffi::c_int as BYTE,
    0xaa as ::core::ffi::c_int as BYTE,
    0xef as ::core::ffi::c_int as BYTE,
    0x87 as ::core::ffi::c_int as BYTE,
    0xb2 as ::core::ffi::c_int as BYTE,
    0xe2 as ::core::ffi::c_int as BYTE,
    0x47 as ::core::ffi::c_int as BYTE,
    0xd4 as ::core::ffi::c_int as BYTE,
    0xaf as ::core::ffi::c_int as BYTE,
    0x1e as ::core::ffi::c_int as BYTE,
    0x8a as ::core::ffi::c_int as BYTE,
    0xbe as ::core::ffi::c_int as BYTE,
    0x1d as ::core::ffi::c_int as BYTE,
    0x75 as ::core::ffi::c_int as BYTE,
    0x20 as ::core::ffi::c_int as BYTE,
    0xf9 as ::core::ffi::c_int as BYTE,
    0xc2 as ::core::ffi::c_int as BYTE,
    0xa4 as ::core::ffi::c_int as BYTE,
    0x5c as ::core::ffi::c_int as BYTE,
    0xb1 as ::core::ffi::c_int as BYTE,
    0xeb as ::core::ffi::c_int as BYTE,
    0x8e as ::core::ffi::c_int as BYTE,
    0x95 as ::core::ffi::c_int as BYTE,
    0xcf as ::core::ffi::c_int as BYTE,
    0xd5 as ::core::ffi::c_int as BYTE,
    0x52 as ::core::ffi::c_int as BYTE,
    0x62 as ::core::ffi::c_int as BYTE,
    0xb7 as ::core::ffi::c_int as BYTE,
    0xb as ::core::ffi::c_int as BYTE,
    0x29 as ::core::ffi::c_int as BYTE,
    0xfe as ::core::ffi::c_int as BYTE,
    0xec as ::core::ffi::c_int as BYTE,
    0x58 as ::core::ffi::c_int as BYTE,
    0x64 as ::core::ffi::c_int as BYTE,
    0xe1 as ::core::ffi::c_int as BYTE,
    0x9c as ::core::ffi::c_int as BYTE,
    0x5 as ::core::ffi::c_int as BYTE,
    0x4f as ::core::ffi::c_int as BYTE,
    0xf9 as ::core::ffi::c_int as BYTE,
    0x91 as ::core::ffi::c_int as BYTE,
    0x29 as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0xe as ::core::ffi::c_int as BYTE,
    0x46 as ::core::ffi::c_int as BYTE,
    0x46 as ::core::ffi::c_int as BYTE,
    0x21 as ::core::ffi::c_int as BYTE,
    0x77 as ::core::ffi::c_int as BYTE,
    0x91 as ::core::ffi::c_int as BYTE,
    0x81 as ::core::ffi::c_int as BYTE,
    0x11 as ::core::ffi::c_int as BYTE,
    0x42 as ::core::ffi::c_int as BYTE,
    0x82 as ::core::ffi::c_int as BYTE,
    0x3 as ::core::ffi::c_int as BYTE,
    0x41 as ::core::ffi::c_int as BYTE,
    0x26 as ::core::ffi::c_int as BYTE,
    0x3c as ::core::ffi::c_int as BYTE,
    0x53 as ::core::ffi::c_int as BYTE,
    0x15 as ::core::ffi::c_int as BYTE,
    0x8c as ::core::ffi::c_int as BYTE,
    0xb9 as ::core::ffi::c_int as BYTE,
    0x1e as ::core::ffi::c_int as BYTE,
    0x82 as ::core::ffi::c_int as BYTE,
    0xa3 as ::core::ffi::c_int as BYTE,
    0x38 as ::core::ffi::c_int as BYTE,
    0x6d as ::core::ffi::c_int as BYTE,
    0x28 as ::core::ffi::c_int as BYTE,
    0xf as ::core::ffi::c_int as BYTE,
    0x5d as ::core::ffi::c_int as BYTE,
    0x6f as ::core::ffi::c_int as BYTE,
    0x7e as ::core::ffi::c_int as BYTE,
    0x50 as ::core::ffi::c_int as BYTE,
    0xe6 as ::core::ffi::c_int as BYTE,
    0x41 as ::core::ffi::c_int as BYTE,
    0xdf as ::core::ffi::c_int as BYTE,
    0x15 as ::core::ffi::c_int as BYTE,
    0x2f as ::core::ffi::c_int as BYTE,
    0x71 as ::core::ffi::c_int as BYTE,
    0x9 as ::core::ffi::c_int as BYTE,
    0xed as ::core::ffi::c_int as BYTE,
    0x54 as ::core::ffi::c_int as BYTE,
    0x56 as ::core::ffi::c_int as BYTE,
    0xb3 as ::core::ffi::c_int as BYTE,
    0x1f as ::core::ffi::c_int as BYTE,
    0x16 as ::core::ffi::c_int as BYTE,
    0x6e as ::core::ffi::c_int as BYTE,
    0x6c as ::core::ffi::c_int as BYTE,
    0xac as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
    0x25 as ::core::ffi::c_int as BYTE,
    0xa7 as ::core::ffi::c_int as BYTE,
    0xcf as ::core::ffi::c_int as BYTE,
    0x3a as ::core::ffi::c_int as BYTE,
    0xb6 as ::core::ffi::c_int as BYTE,
    0xaf as ::core::ffi::c_int as BYTE,
    0x6b as ::core::ffi::c_int as BYTE,
    0x7f as ::core::ffi::c_int as BYTE,
    0xc3 as ::core::ffi::c_int as BYTE,
    0x10 as ::core::ffi::c_int as BYTE,
    0x3b as ::core::ffi::c_int as BYTE,
    0x88 as ::core::ffi::c_int as BYTE,
    0x32 as ::core::ffi::c_int as BYTE,
    0x2 as ::core::ffi::c_int as BYTE,
    0xe9 as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
    0x65 as ::core::ffi::c_int as BYTE,
    0x65 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
];

#[no_mangle]
pub static mut SymCryptEcurveParamsBrainpoolP384r1: *const SYMCRYPT_ECURVE_PARAMS =
    unsafe { &raw const brainpoolP384r1 as *const BYTE as *const SYMCRYPT_ECURVE_PARAMS };

pub const MAGIC_DSS1: u32 = (b'D' as u32) | ((b'S' as u32) << 8) | ((b'S' as u32) << 16) | ((b'1' as u32) << 24);
pub const MAGIC_DSS2: u32 = (b'D' as u32) | ((b'S' as u32) << 8) | ((b'S' as u32) << 16) | ((b'2' as u32) << 24);
pub const MAGIC_ALG: u32 = ((b'A' as u32) << 24) | ((b'L' as u32) << 16) | ((b'G' as u32) << 8) | (b'0' as u32);
pub const MAGIC_HASH: u32 = ((b'H' as u32) << 24) | ((b'A' as u32) << 16) | ((b'S' as u32) << 8) | (b'H' as u32);
pub const MAGIC_KEY: u32 = ((b'K' as u32) << 24) | ((b'E' as u32) << 16) | ((b'Y' as u32) << 8) | (b'0' as u32);
pub const MAGIC_SECRET: u32 = ((b'S' as u32) << 24) | ((b'C' as u32) << 16) | ((b'R' as u32) << 8) | (b'T' as u32);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct object {
    pub magic: ULONG,
}
pub type POBJECT = *mut object;

pub type alg_id = ::core::ffi::c_uint;
pub const ALG_ID_3DES: alg_id = 0;
pub const ALG_ID_CHACHA20_POLY1305: alg_id = ALG_ID_3DES + 1;
pub const ALG_ID_AES: alg_id = ALG_ID_CHACHA20_POLY1305 + 1;
pub const ALG_ID_AES_GMAC: alg_id = ALG_ID_AES + 1;
pub const ALG_ID_RC4: alg_id = ALG_ID_AES_GMAC + 1;
pub const ALG_ID_SHA256: alg_id = ALG_ID_RC4 + 1;
pub const ALG_ID_SHA384: alg_id = ALG_ID_SHA256 + 1;
pub const ALG_ID_SHA512: alg_id = ALG_ID_SHA384 + 1;
pub const ALG_ID_SHA1: alg_id = ALG_ID_SHA512 + 1;
pub const ALG_ID_MD5: alg_id = ALG_ID_SHA1 + 1;
pub const ALG_ID_MD4: alg_id = ALG_ID_MD5 + 1;
pub const ALG_ID_MD2: alg_id = ALG_ID_MD4 + 1;
pub const ALG_ID_RSA: alg_id = ALG_ID_MD2 + 1;
pub const ALG_ID_DH: alg_id = ALG_ID_RSA + 1;
pub const ALG_ID_ECDH: alg_id = ALG_ID_DH + 1;
pub const ALG_ID_ECDH_P256: alg_id = ALG_ID_ECDH + 1;
pub const ALG_ID_ECDH_P384: alg_id = ALG_ID_ECDH_P256 + 1;
pub const ALG_ID_ECDH_P521: alg_id = ALG_ID_ECDH_P384 + 1;
pub const ALG_ID_RSA_SIGN: alg_id = ALG_ID_ECDH_P521 + 1;
pub const ALG_ID_ECDSA: alg_id = ALG_ID_RSA_SIGN + 1;
pub const ALG_ID_ECDSA_P256: alg_id = ALG_ID_ECDSA + 1;
pub const ALG_ID_ECDSA_P384: alg_id = ALG_ID_ECDSA_P256 + 1;
pub const ALG_ID_ECDSA_P521: alg_id = ALG_ID_ECDSA_P384 + 1;
pub const ALG_ID_DSA: alg_id = ALG_ID_ECDSA_P521 + 1;
pub const ALG_ID_RNG: alg_id = ALG_ID_DSA + 1;
pub const ALG_ID_PBKDF2: alg_id = ALG_ID_RNG + 1;
pub const ALG_ID_TLS1_1_KDF: alg_id = ALG_ID_PBKDF2 + 1;
pub const ALG_ID_TLS1_2_KDF: alg_id = ALG_ID_TLS1_1_KDF + 1;
pub const ALG_ID_HKDF: alg_id = ALG_ID_TLS1_2_KDF + 1;

pub const HASH_FLAG_HMAC: u32 = 0x01;
pub const HASH_FLAG_REUSABLE: u32 = 0x02;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hash {
    pub hdr: object,
    pub alg_id: alg_id,
    pub len: ULONG,
    pub flags: ULONG,
    pub secret: *mut UCHAR,
    pub secret_len: ULONG,

    pub desc: *const SYMCRYPT_HASH,
    pub state: SYMCRYPT_HASH_STATE,
    pub hmac: SYMCRYPT_HMAC_EXPANDED_KEY,
    pub hmac_state: SYMCRYPT_HMAC_STATE,
}

pub type chain_mode = ::core::ffi::c_uint;
pub const CHAIN_MODE_CBC: chain_mode = 0;
pub const CHAIN_MODE_ECB: chain_mode = CHAIN_MODE_CBC + 1;
pub const CHAIN_MODE_CFB: chain_mode = CHAIN_MODE_ECB + 1;
pub const CHAIN_MODE_CCM: chain_mode = CHAIN_MODE_CFB + 1;
pub const CHAIN_MODE_GCM: chain_mode = CHAIN_MODE_CCM + 1;

pub type ecc_curve_id = ::core::ffi::c_int;
pub const ECC_CURVE_INVALID: ecc_curve_id = -1;
pub const ECC_CURVE_NONE: ecc_curve_id = 0;
pub const ECC_CURVE_25519: ecc_curve_id = ECC_CURVE_NONE + 1;
pub const ECC_CURVE_BRAINPOOLP256R1: ecc_curve_id = ECC_CURVE_25519 + 1;
pub const ECC_CURVE_BRAINPOOLP384R1: ecc_curve_id = ECC_CURVE_BRAINPOOLP256R1 + 1;
pub const ECC_CURVE_P256R1: ecc_curve_id = ECC_CURVE_BRAINPOOLP384R1 + 1;
pub const ECC_CURVE_P384R1: ecc_curve_id = ECC_CURVE_P256R1 + 1;
pub const ECC_CURVE_P521R1: ecc_curve_id = ECC_CURVE_P384R1 + 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct algorithm {
    pub hdr: object,
    pub id: alg_id,
    pub chain_mode: chain_mode,
    pub flags: ULONG,
    pub curve_id: ecc_curve_id,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct aes_key {
    pub handle: SYMCRYPT_AES_EXPANDED_KEY,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct gcm_key {
    pub handle: SYMCRYPT_GCM_EXPANDED_KEY,
    pub state: SYMCRYPT_GCM_STATE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hkdf_key {
    pub handle: SYMCRYPT_HKDF_EXPANDED_KEY,
    pub hmac: *const SYMCRYPT_MAC,
}

pub const BLOCK_LENGTH_RC4: u32 = 1;
pub const BLOCK_LENGTH_CHACHA20_POLY1305: u32 = 1;
pub const BLOCK_LENGTH_3DES: u32 = 8;
pub const BLOCK_LENGTH_AES: u32 = 16;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct symmetric_key {
    pub mode: chain_mode,
    pub block_size: ULONG,
    pub secret: *mut UCHAR,
    pub secret_len: ULONG,
    pub vector: [UCHAR; BLOCK_LENGTH_AES as usize],
    pub cs: CRITICAL_SECTION,
    // C: an ANONYMOUS union; bindgen's spelling, so `.aes` routes through it.
    pub __bindgen_anon_1: symmetric_key_union,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union symmetric_key_union {
    pub aes: aes_key,
    pub gcm: gcm_key,
    pub hkdf: hkdf_key,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct rsa_key {
    pub handle: *mut SYMCRYPT_RSAKEY,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ecc_key {
    pub handle: *mut SYMCRYPT_ECKEY,
    pub curve: *mut SYMCRYPT_ECURVE,
    pub curve_id: ecc_curve_id,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsa_key {
    pub handle: *mut SYMCRYPT_DLKEY,
    pub group: *mut SYMCRYPT_DLGROUP,
    pub seed: [UCHAR; 20],
    pub count: UINT32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct asymmetric_key {
    pub bitlen: ULONG, /* key strength for ECC keys */
    // C: an ANONYMOUS union; bindgen's spelling, so `.rsa` routes through it.
    pub __bindgen_anon_1: asymmetric_key_union,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union asymmetric_key_union {
    pub rsa: rsa_key,
    pub ecc: ecc_key,
    pub dsa: dsa_key,
}

pub const KEY_FLAG_PRIVATE: u32 = 0x00000001;
pub const KEY_FLAG_FINALIZED: u32 = 0x00000002;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct key {
    pub hdr: object,
    pub alg_id: alg_id,
    pub flags: ULONG,
    // C: an ANONYMOUS union; bindgen's spelling, so `.s`/`.a` route through it.
    pub __bindgen_anon_1: key_union,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union key_union {
    pub s: symmetric_key,
    pub a: asymmetric_key,
}

pub const KEY_EXPORT_FLAG_PRIVATE: u32 = 0x00000001;
pub const KEY_EXPORT_FLAG_RSA_FULL: u32 = 0x00000002;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct secret {
    pub hdr: object,
    pub derived_key: *mut UCHAR,
    pub derived_key_len: ULONG,
}

pub const MAX_HASH_OUTPUT_BYTES: u32 = 64;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct builtin_algorithm_desc {
    pub name: *const WCHAR,
    pub class: ULONG,
    pub object_length: ULONG,
    pub hash_length: ULONG,
    pub hash_block_length: ULONG,
    pub curve_id: ecc_curve_id,
    pub chain_mode: chain_mode,
}

pub const HMAC_PAD_LEN: u32 = 64;
#[no_mangle]
pub unsafe extern "C" fn SymCryptCallbackAlloc(size: SIZE_T) -> PVOID {
    return _aligned_malloc((size) as _, (SYMCRYPT_ASYM_ALIGN_VALUE as _));
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptCallbackFree(ptr: *mut core::ffi::c_void) {
    _aligned_free(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn SymCryptCallbackRandom(buf: *mut BYTE, size: SIZE_T) -> SYMCRYPT_ERROR {
    return if RtlGenRandom(buf as PVOID, size as ULONG) != 0 {
        SYMCRYPT_NO_ERROR
    } else {
        SYMCRYPT_EXTERNAL_FAILURE
    };
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptRsaSignVerifyPct(
    key: *const SYMCRYPT_RSAKEY,
) -> SYMCRYPT_ERROR {
    SYMCRYPT_NO_ERROR
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptDsaPct(key: *const SYMCRYPT_DLKEY) -> SYMCRYPT_ERROR {
    SYMCRYPT_NO_ERROR
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptRsaSelftest() {}

#[no_mangle]
pub unsafe extern "C" fn SymCryptEcDsaPct(key: *const SYMCRYPT_ECKEY) -> SYMCRYPT_ERROR {
    SYMCRYPT_NO_ERROR
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptDsaSelftest() {}

#[no_mangle]
pub unsafe extern "C" fn SymCryptEcDsaSelftest() {}

#[no_mangle]
pub unsafe extern "C" fn SymCryptDhSecretAgreementSelftest() {}

#[no_mangle]
pub unsafe extern "C" fn SymCryptEcDhSecretAgreementSelftest() {}

unsafe extern "C" fn len_from_bitlen(bitlen: ULONG) -> ULONG {
    return (bitlen + 7) / 8;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptAddContextFunction(
    table: ULONG,
    ctx: *const WCHAR,
    iface: ULONG,
    func: *const WCHAR,
    pos: ULONG,
) -> NTSTATUS {
    FIXME!("%#lx, %s, %#lx, %s, %lu: stub\n", table, debugstr_w(ctx), iface, debugstr_w(func), pos);
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptAddContextFunctionProvider(
    table: ULONG,
    ctx: *const WCHAR,
    iface: ULONG,
    func: *const WCHAR,
    provider: *const WCHAR,
    pos: ULONG,
) -> NTSTATUS {
    FIXME!("%#lx, %s, %#lx, %s, %s, %lu: stub\n", table, debugstr_w(ctx), iface, debugstr_w(func), debugstr_w(provider), pos);
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptRemoveContextFunction(
    table: ULONG,
    ctx: *const WCHAR,
    iface: ULONG,
    func: *const WCHAR,
) -> NTSTATUS {
    FIXME!("%#lx, %s, %#lx, %s: stub\n", table, debugstr_w(ctx), iface, debugstr_w(func));
    STATUS_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn BCryptRemoveContextFunctionProvider(
    table: ULONG,
    ctx: *const WCHAR,
    iface: ULONG,
    func: *const WCHAR,
    provider: *const WCHAR,
) -> NTSTATUS {
    FIXME!("%#lx, %s, %#lx, %s, %s: stub\n", table, debugstr_w(ctx), iface, debugstr_w(func), debugstr_w(provider));
    STATUS_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn BCryptEnumContextFunctions(
    table: ULONG,
    ctx: *const WCHAR,
    iface: ULONG,
    buflen: *mut ULONG,
    buffer: *mut *mut CRYPT_CONTEXT_FUNCTIONS,
) -> NTSTATUS {
    FIXME!("%#lx, %s, %#lx, %p, %p\n", table, debugstr_w(ctx), iface, buflen, buffer);
    STATUS_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn BCryptFreeBuffer(buffer: *mut core::ffi::c_void) {
    free(buffer);
}

#[no_mangle]
pub unsafe extern "system" fn BCryptRegisterProvider(
    provider: *const WCHAR,
    flags: ULONG,
    reg: *mut CRYPT_PROVIDER_REG,
) -> NTSTATUS {
    FIXME!("%s, %#lx, %p: stub\n", debugstr_w(provider), flags, reg);
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptUnregisterProvider(provider: *const WCHAR) -> NTSTATUS {
    FIXME!("%s: stub\n", debugstr_w(provider));
    STATUS_NOT_IMPLEMENTED
}

unsafe extern "C" fn is_symmetric_alg(alg: *const algorithm) -> BOOL {
    return (builtin_algorithms[(*alg).id as usize].class == BCRYPT_CIPHER_INTERFACE
        || builtin_algorithms[(*alg).id as usize].class == BCRYPT_KEY_DERIVATION_INTERFACE) as BOOL;
}

unsafe extern "C" fn is_symmetric_key(key: *const key) -> BOOL {
    return (builtin_algorithms[(*key).alg_id as usize].class == BCRYPT_CIPHER_INTERFACE
        || builtin_algorithms[(*key).alg_id as usize].class == BCRYPT_KEY_DERIVATION_INTERFACE) as BOOL;
}

unsafe extern "C" fn match_operation_type(type_0: ULONG, class: ULONG) -> BOOL {
    if type_0 == 0 {
        return (TRUE) as BOOL;
    }
    match class {
        BCRYPT_CIPHER_INTERFACE => return (type_0 & BCRYPT_CIPHER_OPERATION as ULONG) as BOOL,
        BCRYPT_HASH_INTERFACE => return (type_0 & BCRYPT_HASH_OPERATION as ULONG) as BOOL,
        BCRYPT_ASYMMETRIC_ENCRYPTION_INTERFACE => return (type_0 & BCRYPT_ASYMMETRIC_ENCRYPTION_OPERATION as ULONG) as BOOL,
        BCRYPT_SECRET_AGREEMENT_INTERFACE => return (type_0 & BCRYPT_SECRET_AGREEMENT_OPERATION as ULONG) as BOOL,
        BCRYPT_SIGNATURE_INTERFACE => return (type_0 & BCRYPT_SIGNATURE_OPERATION as ULONG) as BOOL,
        BCRYPT_RNG_INTERFACE => return (type_0 & BCRYPT_RNG_OPERATION as ULONG) as BOOL,
        BCRYPT_KEY_DERIVATION_INTERFACE => return (type_0 & BCRYPT_KEY_DERIVATION_OPERATION as ULONG) as BOOL,
        _ => {}
    }
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptEnumAlgorithms(
    type_: ULONG,
    ret_count: *mut ULONG,
    ret_list: *mut *mut BCRYPT_ALGORITHM_IDENTIFIER,
    flags: ULONG,
) -> NTSTATUS {
    static supported: ULONG = BCRYPT_CIPHER_OPERATION | BCRYPT_HASH_OPERATION | BCRYPT_ASYMMETRIC_ENCRYPTION_OPERATION | BCRYPT_SECRET_AGREEMENT_OPERATION | BCRYPT_SIGNATURE_OPERATION | BCRYPT_RNG_OPERATION | BCRYPT_KEY_DERIVATION_OPERATION;
    let mut list: *mut BCRYPT_ALGORITHM_IDENTIFIER;
    let mut i: ULONG;
    let mut j: ULONG;
    let mut count: ULONG = 0;

    if ret_count.is_null() || ret_list.is_null() || (type_ & !supported) != 0 {
        return STATUS_INVALID_PARAMETER;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(builtin_algorithms) as usize {
        if match_operation_type(type_, builtin_algorithms[i as usize].class) != 0 {
            count += 1;
        }
        i += 1;
    }

    list = malloc(count as usize * core::mem::size_of::<BCRYPT_ALGORITHM_IDENTIFIER>()) as *mut BCRYPT_ALGORITHM_IDENTIFIER;
    if list.is_null() {
        return STATUS_NO_MEMORY;
    }

    i = 0;
    j = 0;
    while (i as usize) < ARRAY_SIZE!(builtin_algorithms) as usize {
        if match_operation_type(type_, builtin_algorithms[i as usize].class) == 0 {
            i += 1;
            continue;
        }
        (*list.add(j as usize)).pszName = builtin_algorithms[i as usize].name as *mut WCHAR;
        (*list.add(j as usize)).dwClass = builtin_algorithms[i as usize].class;
        (*list.add(j as usize)).dwFlags = 0;
        j += 1;
        i += 1;
    }

    *ret_count = count;
    *ret_list = list;
    STATUS_SUCCESS
}

unsafe extern "C" fn is_alg_pseudo_handle(handle: BCRYPT_ALG_HANDLE) -> BOOL {
    return ((handle as ULONG_PTR & 1 as ULONG_PTR) == 1 as ULONG_PTR) as BOOL;
}

unsafe extern "C" fn get_object(mut handle: BCRYPT_HANDLE, mut magic: ULONG) -> *mut object {
    let mut idx: ULONG;

    if handle.is_null() {
        return core::ptr::null_mut();
    }

    if is_alg_pseudo_handle(handle as BCRYPT_ALG_HANDLE) == 0 {
        let obj: *mut object = handle as *mut object;
        if magic != 0 && (*obj).magic != magic {
            return core::ptr::null_mut();
        }
        return obj;
    }

    idx = ((handle as ULONG_PTR) >> 4) as ULONG;
    if idx as usize >= ARRAY_SIZE!(pseudo_algorithms) as usize || pseudo_algorithms[idx as usize].hdr.magic == 0
    {
        return core::ptr::null_mut();
    }
    return (&raw const pseudo_algorithms as *const algorithm).offset(idx as isize) as *const algorithm
        as *mut object;
}

unsafe extern "C" fn get_alg_object(handle: BCRYPT_ALG_HANDLE) -> *mut algorithm {
    return get_object(handle as BCRYPT_HANDLE, MAGIC_ALG as ULONG) as *mut algorithm;
}

unsafe extern "C" fn get_hash_object(handle: BCRYPT_HASH_HANDLE) -> *mut hash {
    return get_object(handle as BCRYPT_HANDLE, MAGIC_HASH as ULONG) as *mut hash;
}
unsafe extern "C" fn get_key_object(handle: BCRYPT_KEY_HANDLE) -> *mut key {
    return get_object(handle as BCRYPT_HANDLE, MAGIC_KEY) as *mut key;
}
unsafe extern "C" fn get_secret_object(handle: BCRYPT_SECRET_HANDLE) -> *mut secret {
    return get_object(handle as BCRYPT_HANDLE, MAGIC_SECRET as ULONG) as *mut secret;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptGenRandom(
    handle: BCRYPT_ALG_HANDLE,
    buffer: *mut UCHAR,
    count: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let supported_flags: DWORD = BCRYPT_USE_SYSTEM_PREFERRED_RNG;
    let alg: *const algorithm = get_alg_object(handle);

    if handle.is_null() {
        if (flags & BCRYPT_USE_SYSTEM_PREFERRED_RNG) == 0 {
            return STATUS_INVALID_HANDLE;
        }
    } else if is_alg_pseudo_handle(handle) != 0 && handle != BCRYPT_RNG_ALG_HANDLE {
        return STATUS_NOT_IMPLEMENTED;
    } else if alg.is_null() || (*alg).id as u32 != ALG_ID_RNG as u32 {
        return STATUS_INVALID_HANDLE;
    }

    if buffer.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    if (flags & !supported_flags) != 0 {
        FIXME!("unsupported flags %#lx\n", flags & !supported_flags);
    }

    if !alg.is_null() {
        FIXME!("ignoring selected algorithm\n");
    }

    if count == 0 {
        return STATUS_SUCCESS;
    }

    if !alg.is_null() || (flags & BCRYPT_USE_SYSTEM_PREFERRED_RNG) != 0 {
        if RtlGenRandom((buffer).cast(), count) != 0 {
            return STATUS_SUCCESS;
        }
    }

    STATUS_NOT_IMPLEMENTED
}

unsafe extern "C" fn create_algorithm(id: alg_id, flags: DWORD) -> *mut algorithm {
    let mut ret: *mut algorithm = core::ptr::null_mut::<algorithm>();
    ret = calloc(
        1 as size_t,
        core::mem::size_of::<algorithm>() as size_t,
    ) as *mut algorithm;
    if ret.is_null() {
        return core::ptr::null_mut::<algorithm>();
    }
    (*ret).hdr.magic = MAGIC_ALG as ULONG;
    (*ret).id = id;
    (*ret).flags = flags as ULONG;
    (*ret).curve_id = builtin_algorithms[id as usize].curve_id;
    (*ret).chain_mode = builtin_algorithms[id as usize].chain_mode;
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptOpenAlgorithmProvider(
    handle: *mut BCRYPT_ALG_HANDLE,
    id: *const WCHAR,
    implementation: *const WCHAR,
    flags: DWORD,
) -> NTSTATUS {
    TRACE!("%p, %s, %s, %#lx\n", handle, wine_dbgstr_w(id), wine_dbgstr_w(implementation), flags);
    let supported_flags: DWORD = BCRYPT_ALG_HANDLE_HMAC_FLAG | BCRYPT_HASH_REUSABLE_FLAG;
    let mut alg: *mut algorithm;
    let mut alg_id: alg_id = core::mem::zeroed();
    let mut i: ULONG;

    if handle.is_null() || id.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if flags & !supported_flags != 0 {
        return STATUS_NOT_IMPLEMENTED;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(builtin_algorithms) as usize {
        if wcscmp(id, builtin_algorithms[i as usize].name) == 0 {
            alg_id = i as alg_id;
            break;
        }
        i = i.wrapping_add(1);
    }
    if i as usize == ARRAY_SIZE!(builtin_algorithms) as usize {
        return STATUS_NOT_IMPLEMENTED;
    }

    if !implementation.is_null()
        && wcscmp(implementation, (MS_PRIMITIVE_PROVIDER).as_ptr()) != 0
    {
        return STATUS_NOT_IMPLEMENTED;
    }

    alg = create_algorithm(alg_id, flags);
    if alg.is_null() {
        return STATUS_NO_MEMORY;
    }
    *handle = alg as BCRYPT_ALG_HANDLE;

    return STATUS_SUCCESS;
}

unsafe extern "C" fn secure_zero(ptr: *mut core::ffi::c_void, size: SIZE_T) {
    if !ptr.is_null() {
        SecureZeroMemory(ptr as PVOID, size);
    }
}

unsafe extern "C" fn destroy_object(obj: *mut object) {
    secure_zero(
        core::ptr::addr_of_mut!((*obj).magic) as *mut core::ffi::c_void,
        core::mem::size_of::<ULONG>() as SIZE_T,
    );
    free(obj as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "system" fn BCryptCloseAlgorithmProvider(handle: BCRYPT_ALG_HANDLE, flags: DWORD) -> NTSTATUS {
    TRACE!("%p, %#lx\n", handle, flags);
    let alg: *mut algorithm = handle as *mut algorithm;

    if handle.is_null() || is_alg_pseudo_handle(handle) != 0 || (*alg).hdr.magic != MAGIC_ALG {
        return STATUS_INVALID_HANDLE;
    }

    destroy_object(&raw mut (*alg).hdr);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptGetFipsAlgorithmMode(enabled: *mut BOOLEAN) -> NTSTATUS {
    FIXME!("%p - semi-stub\n", enabled);
    if enabled.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    *enabled = (FALSE as u8);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_dword_property(
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
    value: DWORD,
) -> NTSTATUS {
    *ret_size = core::mem::size_of::<DWORD>() as ULONG;
    if (size as usize) < core::mem::size_of::<DWORD>() {
        return STATUS_BUFFER_TOO_SMALL;
    }
    if !buf.is_null() {
        *(buf as *mut DWORD) = value;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_generic_alg_property(
    mut id: alg_id,
    mut prop: *const WCHAR,
    mut buf: *mut UCHAR,
    mut size: ULONG,
    mut ret_size: *mut ULONG,
) -> NTSTATUS {
    if wcscmp(prop as *const wchar_t, (BCRYPT_OBJECT_LENGTH).as_ptr() as *const wchar_t) == 0 {
        if builtin_algorithms[id as usize].object_length == 0 {
            return STATUS_NOT_SUPPORTED;
        }
        return get_dword_property(
            buf,
            size,
            ret_size,
            builtin_algorithms[id as usize].object_length as DWORD,
        );
    }
    if wcscmp(prop as *const wchar_t, (BCRYPT_HASH_LENGTH).as_ptr() as *const wchar_t) == 0 {
        if builtin_algorithms[id as usize].hash_length == 0 {
            return STATUS_NOT_SUPPORTED;
        }
        return get_dword_property(
            buf,
            size,
            ret_size,
            builtin_algorithms[id as usize].hash_length as DWORD,
        );
    }
    if wcscmp(prop as *const wchar_t, (BCRYPT_HASH_BLOCK_LENGTH).as_ptr() as *const wchar_t) == 0 {
        if builtin_algorithms[id as usize].hash_block_length == 0 {
            return STATUS_NOT_SUPPORTED;
        }
        return get_dword_property(
            buf,
            size,
            ret_size,
            builtin_algorithms[id as usize].hash_block_length as DWORD,
        );
    }
    if wcscmp(prop as *const wchar_t, (BCRYPT_ALGORITHM_NAME).as_ptr() as *const wchar_t) == 0 {
        *ret_size = ((lstrlenW(builtin_algorithms[id as usize].name as LPCWSTR)
            + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as ULONG;
        if size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !buf.is_null() {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                builtin_algorithms[id as usize].name as *const ::core::ffi::c_void,
                *ret_size as size_t,
            );
        }
        return STATUS_SUCCESS;
    }
    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_3des_property(
    mode: chain_mode,
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    if !(wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr()) != 0) {
        return get_dword_property(buf, size, ret_size, BLOCK_LENGTH_3DES);
    }

    if !(wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) != 0) {
        let str_: *const WCHAR;
        match mode {
            CHAIN_MODE_CBC => {
                str_ = (BCRYPT_CHAIN_MODE_CBC).as_ptr();
            }
            _ => return STATUS_NOT_IMPLEMENTED,
        }

        *ret_size = (wcslen(str_).wrapping_add(1))
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
            .wrapping_mul(2) as ULONG; /* quirk */
        if size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        memcpy(
            (buf).cast(),
            (str_).cast(),
            (wcslen(str_).wrapping_add(1))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        );
        return STATUS_SUCCESS;
    }
    if !(wcscmp(prop, (BCRYPT_KEY_LENGTHS).as_ptr()) != 0) {
        let key_lengths: *mut BCRYPT_KEY_LENGTHS_STRUCT = buf as *mut BCRYPT_KEY_LENGTHS_STRUCT;
        *ret_size = ::core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG;
        if !key_lengths.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !key_lengths.is_null() {
            (*key_lengths).dwMinLength = 192;
            (*key_lengths).dwMaxLength = 192;
            (*key_lengths).dwIncrement = 0;
        }
        return STATUS_SUCCESS;
    }

    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_aes_property(
    mode: chain_mode,
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr()) == 0 {
        return get_dword_property(buf, size, ret_size, BLOCK_LENGTH_AES);
    }

    if wcscmp(prop, (BCRYPT_MESSAGE_BLOCK_LENGTH).as_ptr()) == 0 {
        return get_dword_property(buf, size, ret_size, 1);
    }

    if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
        let str: *const WCHAR;
        match mode as ::core::ffi::c_uint {
            CHAIN_MODE_ECB => {
                str = (BCRYPT_CHAIN_MODE_ECB).as_ptr();
            }
            CHAIN_MODE_CBC => {
                str = (BCRYPT_CHAIN_MODE_CBC).as_ptr();
            }
            CHAIN_MODE_GCM => {
                str = (BCRYPT_CHAIN_MODE_GCM).as_ptr();
            }
            CHAIN_MODE_CFB => {
                str = (BCRYPT_CHAIN_MODE_CFB).as_ptr();
            }
            _ => return STATUS_NOT_IMPLEMENTED,
        }

        *ret_size = (wcslen(str as *const wchar_t) as usize)
            .wrapping_add(1 as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
            .wrapping_mul(2 as usize) as ULONG; /* quirk */
        if size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        memcpy(
            buf as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            (wcslen(str as *const wchar_t) as usize)
                .wrapping_add(1 as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        );
        return STATUS_SUCCESS;
    }
    if wcscmp(prop, (BCRYPT_KEY_LENGTHS).as_ptr()) == 0 {
        let key_lengths: *mut BCRYPT_KEY_LENGTHS_STRUCT =
            buf as *mut ::core::ffi::c_void as *mut BCRYPT_KEY_LENGTHS_STRUCT;
        *ret_size = ::core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG;
        if !key_lengths.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !key_lengths.is_null() {
            (*key_lengths).dwMinLength = 128;
            (*key_lengths).dwMaxLength = 256;
            (*key_lengths).dwIncrement = 64;
        }
        return STATUS_SUCCESS;
    }
    if wcscmp(prop, (BCRYPT_AUTH_TAG_LENGTH).as_ptr()) == 0 {
        let tag_length: *mut BCRYPT_AUTH_TAG_LENGTHS_STRUCT =
            buf as *mut ::core::ffi::c_void as *mut BCRYPT_AUTH_TAG_LENGTHS_STRUCT;
        if mode as ::core::ffi::c_uint != CHAIN_MODE_GCM as ::core::ffi::c_uint {
            return STATUS_NOT_SUPPORTED;
        }
        *ret_size = ::core::mem::size_of::<BCRYPT_AUTH_TAG_LENGTHS_STRUCT>() as ULONG;
        if !tag_length.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !tag_length.is_null() {
            (*tag_length).dwMinLength = 12;
            (*tag_length).dwMaxLength = 16;
            (*tag_length).dwIncrement = 1;
        }
        return STATUS_SUCCESS;
    }

    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_rc4_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr()) == 0 {
        return get_dword_property(buf, size, ret_size, BLOCK_LENGTH_RC4);
    }
    STATUS_NOT_IMPLEMENTED
}

unsafe extern "C" fn get_rsa_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_PADDING_SCHEMES).as_ptr()) == 0 {
        return get_dword_property(buf, size, ret_size, BCRYPT_SUPPORTED_PAD_PKCS1_SIG | BCRYPT_SUPPORTED_PAD_OAEP);
    }
    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_dsa_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if !(wcscmp(prop, (BCRYPT_PADDING_SCHEMES).as_ptr()) != 0) { return STATUS_NOT_SUPPORTED; }

    STATUS_NOT_IMPLEMENTED
}

unsafe extern "C" fn get_pbkdf2_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if ((wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr())) == 0) {
        return STATUS_NOT_SUPPORTED;
    }
    if ((wcscmp(prop, (BCRYPT_KEY_LENGTHS).as_ptr())) == 0) {
        let key_lengths: *mut BCRYPT_KEY_LENGTHS_STRUCT = buf as *mut BCRYPT_KEY_LENGTHS_STRUCT;
        *ret_size = core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG;
        if !key_lengths.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !key_lengths.is_null() {
            (*key_lengths).dwMinLength = 0;
            (*key_lengths).dwMaxLength = 16384;
            (*key_lengths).dwIncrement = 8;
        }
        return STATUS_SUCCESS;
    }
    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_tls_kdf_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if wcscmp(prop as *const wchar_t, (BCRYPT_BLOCK_LENGTH).as_ptr() as *const wchar_t) == 0 {
        return STATUS_NOT_SUPPORTED;
    }
    if wcscmp(prop as *const wchar_t, (BCRYPT_KEY_LENGTHS).as_ptr() as *const wchar_t) == 0 {
        let key_lengths: *mut BCRYPT_KEY_LENGTHS_STRUCT = buf as *mut BCRYPT_KEY_LENGTHS_STRUCT;
        *ret_size = core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG;
        if !key_lengths.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !key_lengths.is_null() {
            (*key_lengths).dwMinLength = 0;
            (*key_lengths).dwMaxLength = 16384;
            (*key_lengths).dwIncrement = 8;
        }
        return STATUS_SUCCESS;
    }
    STATUS_NOT_IMPLEMENTED
}

unsafe extern "C" fn get_hkdf_property(prop: *const WCHAR, buf: *mut UCHAR, size: ULONG, ret_size: *mut ULONG) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr()) == 0 {
        return STATUS_NOT_SUPPORTED;
    }
    if wcscmp(prop, (BCRYPT_KEY_LENGTHS).as_ptr()) == 0 {
        let key_lengths: *mut BCRYPT_KEY_LENGTHS_STRUCT = buf as *mut BCRYPT_KEY_LENGTHS_STRUCT;
        *ret_size = core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG;
        if !key_lengths.is_null() && size < *ret_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if !key_lengths.is_null() {
            (*key_lengths).dwMinLength = 0;
            (*key_lengths).dwMaxLength = 16384;
            (*key_lengths).dwIncrement = 8;
        }
        return STATUS_SUCCESS;
    }
    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_chacha20_poly1305_property(
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_BLOCK_LENGTH).as_ptr()) == 0 {
        return get_dword_property(buf, size, ret_size, BLOCK_LENGTH_CHACHA20_POLY1305);
    }

    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_alg_property(
    alg: *const algorithm,
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    let mut status: NTSTATUS;

    status = get_generic_alg_property((*alg).id, prop, buf, size, ret_size);
    if status != STATUS_NOT_IMPLEMENTED {
        return status;
    }

    match (*alg).id {
        ALG_ID_3DES => {
            return get_3des_property((*alg).chain_mode, prop, buf, size, ret_size);
        }
        ALG_ID_CHACHA20_POLY1305 => {
            return get_chacha20_poly1305_property(prop, buf, size, ret_size);
        }
        ALG_ID_AES | ALG_ID_AES_GMAC => {
            return get_aes_property((*alg).chain_mode, prop, buf, size, ret_size);
        }
        ALG_ID_RC4 => {
            return get_rc4_property(prop, buf, size, ret_size);
        }
        ALG_ID_RSA => {
            return get_rsa_property(prop, buf, size, ret_size);
        }
        ALG_ID_DSA => {
            return get_dsa_property(prop, buf, size, ret_size);
        }
        ALG_ID_PBKDF2 => {
            return get_pbkdf2_property(prop, buf, size, ret_size);
        }
        ALG_ID_TLS1_1_KDF | ALG_ID_TLS1_2_KDF => {
            return get_tls_kdf_property(prop, buf, size, ret_size);
        }
        ALG_ID_HKDF => {
            return get_hkdf_property(prop, buf, size, ret_size);
        }
        _ => {}
    }

    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn set_alg_property(alg: *mut algorithm, prop: *const WCHAR, value: *mut UCHAR, size: ULONG, flags: ULONG) -> NTSTATUS {
    match (*alg).id as u32 {
        ALG_ID_3DES => {
            if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
                if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_CBC).as_ptr()) == 0 {
                    (*alg).chain_mode = CHAIN_MODE_CBC;
                    return STATUS_SUCCESS;
                } else {
                    return STATUS_NOT_SUPPORTED;
                }
            }
            return STATUS_NOT_IMPLEMENTED;
        }
        ALG_ID_CHACHA20_POLY1305 => {
            if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
                if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_NA).as_ptr()) == 0 {
                    return STATUS_SUCCESS;
                }
                return STATUS_NOT_IMPLEMENTED;
            }
            return STATUS_NOT_IMPLEMENTED;
        }
        ALG_ID_AES => {
            if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
                if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_ECB).as_ptr()) == 0 {
                    (*alg).chain_mode = CHAIN_MODE_ECB;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_CBC).as_ptr()) == 0 {
                    (*alg).chain_mode = CHAIN_MODE_CBC;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_GCM).as_ptr()) == 0 {
                    (*alg).chain_mode = CHAIN_MODE_GCM;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_CFB).as_ptr()) == 0 {
                    (*alg).chain_mode = CHAIN_MODE_CFB;
                    return STATUS_SUCCESS;
                } else {
                    return STATUS_NOT_IMPLEMENTED;
                }
            } else if wcscmp(prop as *mut WCHAR, (BCRYPT_MESSAGE_BLOCK_LENGTH).as_ptr()) == 0 {
                return STATUS_INVALID_PARAMETER;
            }
            return STATUS_NOT_IMPLEMENTED;
        }
        ALG_ID_RC4 => {
            if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
                if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_NA).as_ptr()) == 0 {
                    return STATUS_SUCCESS;
                }
                return STATUS_NOT_IMPLEMENTED;
            }
            return STATUS_NOT_IMPLEMENTED;
        }
        ALG_ID_ECDH | ALG_ID_ECDSA => {
            if wcscmp(prop, (BCRYPT_ECC_CURVE_NAME).as_ptr()) == 0 {
                if wcscmp(value as *const WCHAR, (BCRYPT_ECC_CURVE_25519).as_ptr()) == 0 {
                    if (*alg).id != ALG_ID_ECDH {
                        return STATUS_NOT_SUPPORTED;
                    }
                    (*alg).curve_id = ECC_CURVE_25519;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_ECC_CURVE_SECP256R1).as_ptr()) == 0 {
                    (*alg).curve_id = ECC_CURVE_P256R1;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_ECC_CURVE_SECP384R1).as_ptr()) == 0 {
                    (*alg).curve_id = ECC_CURVE_P384R1;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_ECC_CURVE_SECP521R1).as_ptr()) == 0 {
                    (*alg).curve_id = ECC_CURVE_P521R1;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_ECC_CURVE_BRAINPOOLP256R1).as_ptr()) == 0 {
                    (*alg).curve_id = ECC_CURVE_BRAINPOOLP256R1;
                    return STATUS_SUCCESS;
                } else if wcscmp(value as *mut WCHAR, (BCRYPT_ECC_CURVE_BRAINPOOLP384R1).as_ptr()) == 0 {
                    (*alg).curve_id = ECC_CURVE_BRAINPOOLP384R1;
                    return STATUS_SUCCESS;
                }
                return STATUS_NOT_IMPLEMENTED;
            }
            return STATUS_NOT_IMPLEMENTED;
        }
        _ => {
            FIXME!("unsupported algorithm %u\n", (*alg).id);
            return STATUS_NOT_IMPLEMENTED;
        }
    }
}

unsafe extern "C" fn set_dh_parameters(key: *mut key, buf: *const UCHAR, size: ULONG) -> NTSTATUS {
    let hdr: *mut BCRYPT_DH_PARAMETER_HEADER = buf as *mut BCRYPT_DH_PARAMETER_HEADER;
    let mut prime: *mut UCHAR = core::ptr::null_mut();
    let mut generator: *mut UCHAR = core::ptr::null_mut();
    let key_size: ULONG = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen);

    if (*key).alg_id != ALG_ID_DH || ((*key).flags & KEY_FLAG_FINALIZED) != 0 {
        return STATUS_INVALID_HANDLE;
    }

    if (size as usize) < core::mem::size_of::<BCRYPT_DH_PARAMETER_HEADER>()
        || (*hdr).dwMagic != BCRYPT_DH_PARAMETERS_MAGIC
        || (*hdr).cbKeyLength != key_size
        || (*hdr).cbLength as usize
            != core::mem::size_of::<BCRYPT_DH_PARAMETER_HEADER>()
                .wrapping_add((key_size as usize).wrapping_mul(2))
        || size != (*hdr).cbLength
    {
        return STATUS_INVALID_PARAMETER;
    }

    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group = SymCryptDlgroupAllocate(
            key_size.wrapping_mul(8),
            0,
        ) as *mut SYMCRYPT_DLGROUP;
        if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
            return STATUS_NO_MEMORY;
        }
    }

    prime = hdr.offset(1) as *mut UCHAR;
    generator = prime.add(key_size as usize);

    if SymCryptDlgroupSetValue(
        prime,
        (key_size) as SIZE_T,
        core::ptr::null_mut(),
        0,
        generator,
        (key_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.count,
        SYMCRYPT_DLGROUP_FIPS_NONE,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    STATUS_SUCCESS
}

unsafe extern "C" fn get_hmac_from_hash(alg: *const WCHAR) -> *const SYMCRYPT_MAC {
    if alg.is_null() {
        return core::ptr::null();
    }
    if wcscmp(alg, (BCRYPT_SHA1_ALGORITHM).as_ptr()) == 0 {
        return SymCryptHmacSha1Algorithm as *const SYMCRYPT_MAC;
    }
    if wcscmp(alg, (BCRYPT_SHA256_ALGORITHM).as_ptr()) == 0 {
        return SymCryptHmacSha256Algorithm as *const SYMCRYPT_MAC;
    }
    if wcscmp(alg, (BCRYPT_SHA384_ALGORITHM).as_ptr()) == 0 {
        return SymCryptHmacSha384Algorithm as *const SYMCRYPT_MAC;
    }
    if wcscmp(alg, (BCRYPT_SHA512_ALGORITHM).as_ptr()) == 0 {
        return SymCryptHmacSha512Algorithm as *const SYMCRYPT_MAC;
    }
    core::ptr::null()
}
unsafe extern "C" fn hkdf_finalize(key: *mut key, salt: *mut UCHAR, salt_len: ULONG) -> NTSTATUS {
    let mut error: SYMCRYPT_ERROR = SYMCRYPT_NO_ERROR;
    if !salt.is_null() {
        error = SymCryptHkdfExpandKey(
            core::ptr::addr_of_mut!((*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.handle),
            (*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.hmac as PCSYMCRYPT_MAC,
            (*key).__bindgen_anon_1.s.secret as PCBYTE,
            (*key).__bindgen_anon_1.s.secret_len as SIZE_T,
            salt as PCBYTE,
            salt_len as SIZE_T,
        );
    } else {
        error = SymCryptHkdfPrkExpandKey(
            core::ptr::addr_of_mut!((*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.handle),
            (*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.hmac as PCSYMCRYPT_MAC,
            (*key).__bindgen_anon_1.s.secret as PCBYTE,
            (*key).__bindgen_anon_1.s.secret_len as SIZE_T,
        );
    }
    if error as u64 != 0 {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn set_key_property(key: *mut key, prop: *const WCHAR, value: *mut UCHAR, size: ULONG, flags: ULONG) -> NTSTATUS {
    if wcscmp(prop, (BCRYPT_CHAINING_MODE).as_ptr()) == 0 {
        if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_ECB).as_ptr()) == 0 {
            (*key).__bindgen_anon_1.s.mode = CHAIN_MODE_ECB;
            return STATUS_SUCCESS;
        } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_CBC).as_ptr()) == 0 {
            (*key).__bindgen_anon_1.s.mode = CHAIN_MODE_CBC;
            return STATUS_SUCCESS;
        } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_GCM).as_ptr()) == 0 {
            (*key).__bindgen_anon_1.s.mode = CHAIN_MODE_GCM;
            return STATUS_SUCCESS;
        } else if wcscmp(value as *mut WCHAR, (BCRYPT_CHAIN_MODE_CFB).as_ptr()) == 0 {
            (*key).__bindgen_anon_1.s.mode = CHAIN_MODE_CFB;
            return STATUS_SUCCESS;
        } else {
            return STATUS_NOT_IMPLEMENTED;
        }
    } else if wcscmp(prop, (BCRYPT_INITIALIZATION_VECTOR).as_ptr()) == 0 {
        if is_symmetric_key(key) == 0 {
            return STATUS_INVALID_HANDLE;
        }
        if size != (*key).__bindgen_anon_1.s.block_size || size as usize > ::core::mem::size_of::<[UCHAR; 16]>() {
            return STATUS_INVALID_PARAMETER;
        }
        EnterCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
        memcpy((&raw mut (*key).__bindgen_anon_1.s.vector) as *mut UCHAR as *mut core::ffi::c_void, value as *const core::ffi::c_void, size as usize);
        LeaveCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
        return STATUS_SUCCESS;
    } else if wcscmp(prop, (BCRYPT_KEY_LENGTH).as_ptr()) == 0 {
        if (size as usize) < ::core::mem::size_of::<DWORD>() {
            return STATUS_INVALID_PARAMETER;
        }
        (*key).__bindgen_anon_1.a.bitlen = *(value as *mut DWORD) as ULONG;
        return STATUS_SUCCESS;
    } else if wcscmp(prop, (BCRYPT_DH_PARAMETERS).as_ptr()) == 0 {
        return set_dh_parameters(key, value, size);
    } else if wcscmp(prop, (BCRYPT_HKDF_HASH_ALGORITHM).as_ptr()) == 0 {
        (*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.hmac = get_hmac_from_hash(value as *const WCHAR);
        if (*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.hmac.is_null() {
            return STATUS_INVALID_PARAMETER;
        }
        return STATUS_SUCCESS;
    } else if wcscmp(prop, (BCRYPT_HKDF_SALT_AND_FINALIZE).as_ptr()) == 0 {
        return hkdf_finalize(key, value, size);
    } else if wcscmp(prop, (BCRYPT_HKDF_PRK_AND_FINALIZE).as_ptr()) == 0 {
        return hkdf_finalize(key, ::core::ptr::null_mut::<UCHAR>(), 0);
    }
    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptSetProperty(
    handle: BCRYPT_HANDLE,
    prop: *const WCHAR,
    value: *mut UCHAR,
    size: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let object: *mut object = get_object(handle, 0);

    if handle.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if is_alg_pseudo_handle(handle as BCRYPT_ALG_HANDLE) != 0 {
        return STATUS_ACCESS_DENIED;
    }

    match (*object).magic {
        MAGIC_ALG => {
            let alg: *mut algorithm = object as *mut algorithm;
            return set_alg_property(alg, prop, value, size, flags);
        }
        MAGIC_KEY => {
            let key: *mut key = object as *mut key;
            return set_key_property(key, prop, value, size, flags);
        }
        _ => {
            WARN!("unknown magic %#lx\n", (*object).magic);
            return STATUS_INVALID_HANDLE;
        }
    }
}

unsafe extern "C" fn get_hash_property(
    hash: *const hash,
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    let mut status: NTSTATUS;
    status = get_generic_alg_property((*hash).alg_id, prop, buf, size, ret_size);
    if status == STATUS_NOT_IMPLEMENTED {
        FIXME!("unsupported property %s\n", debugstr_w(prop));
    }
    return status;
}

unsafe extern "C" fn get_dh_parameters(
    key: *const key,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    let hdr: *mut BCRYPT_DH_PARAMETER_HEADER = buf as *mut BCRYPT_DH_PARAMETER_HEADER;
    let mut prime: *mut UCHAR = core::ptr::null_mut();
    let mut generator: *mut UCHAR;
    let key_size: UINT32 = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) as UINT32;
    let required_size: UINT32 = (core::mem::size_of::<BCRYPT_DH_PARAMETER_HEADER>() as UINT32)
        .wrapping_add(key_size.wrapping_mul(2));

    if !((*key).flags & KEY_FLAG_FINALIZED != 0) {
        return STATUS_INVALID_HANDLE;
    }

    *ret_size = required_size as ULONG;
    if buf.is_null() {
        return STATUS_SUCCESS;
    } else if size < required_size as ULONG {
        return STATUS_BUFFER_TOO_SMALL;
    }

    prime = hdr.offset(1 as isize) as *mut UCHAR;
    generator = prime.offset(key_size as isize);

    if SymCryptDlgroupGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
        prime,
        (key_size) as SIZE_T,
        core::ptr::null_mut(),
        0,
        generator,
        (key_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null_mut(),
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.seed.as_ptr() as *mut BYTE,
        (core::mem::size_of_val(&(*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.seed) as UINT32) as SIZE_T,
        &(*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.count as *const UINT32 as *mut UINT32,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    (*hdr).cbLength = (core::mem::size_of::<BCRYPT_DH_PARAMETER_HEADER>() as UINT32)
        .wrapping_add(key_size.wrapping_mul(2)) as ULONG;
    (*hdr).dwMagic = BCRYPT_DH_PARAMETERS_MAGIC;
    (*hdr).cbKeyLength = key_size as ULONG;

    STATUS_SUCCESS
}

unsafe extern "C" fn get_key_property(
    key: *const key,
    prop: *const WCHAR,
    buf: *mut UCHAR,
    size: ULONG,
    ret_size: *mut ULONG,
) -> NTSTATUS {
    if !(wcscmp(prop, (BCRYPT_KEY_STRENGTH).as_ptr()) != 0) {
        let value: DWORD = if is_symmetric_key(key) != 0 {
            ((*key).__bindgen_anon_1.s.block_size as DWORD) * 8
        } else {
            (*key).__bindgen_anon_1.a.bitlen as DWORD
        };
        return get_dword_property(buf, size, ret_size, value);
    }

    match (*key).alg_id {
        ALG_ID_3DES => {
            return get_3des_property((*key).__bindgen_anon_1.s.mode, prop, buf, size, ret_size);
        }
        ALG_ID_AES | ALG_ID_AES_GMAC => {
            if wcscmp(prop, (BCRYPT_AUTH_TAG_LENGTH).as_ptr()) == 0 {
                return STATUS_NOT_SUPPORTED;
            }
            return get_aes_property((*key).__bindgen_anon_1.s.mode, prop, buf, size, ret_size);
        }
        ALG_ID_DH => {
            if wcscmp(prop, (BCRYPT_DH_PARAMETERS).as_ptr()) != 0 {
                return STATUS_NOT_SUPPORTED;
            }
            return get_dh_parameters(key, buf, size, ret_size);
        }
        ALG_ID_RSA | ALG_ID_RSA_SIGN => {
            if wcscmp(prop, (BCRYPT_SIGNATURE_LENGTH).as_ptr()) != 0 {
                return STATUS_NOT_SUPPORTED;
            }
            return get_dword_property(
                buf,
                size,
                ret_size,
                (*key).__bindgen_anon_1.a.bitlen / 8,
            );
        }
        _ => {
            FIXME!("unsupported algorithm %u\n", (*key).alg_id);
            return STATUS_NOT_IMPLEMENTED;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn BCryptGetProperty(
    handle: BCRYPT_HANDLE,
    prop: *const WCHAR,
    buffer: *mut UCHAR,
    count: ULONG,
    res: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let object: *const object = get_object(handle, 0);

    WINE_TRACE!("%p, %s, %p, %lu, %p, %#lx\n", handle, wine_dbgstr_w(prop), buffer, count, res, flags);

    if object.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if prop.is_null() || res.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    match (*object).magic {
        MAGIC_ALG => {
            let alg: *const algorithm = object as *const algorithm;
            return get_alg_property(alg, prop, buffer, count, res);
        }
        MAGIC_KEY => {
            let key: *const key = object as *const key;
            return get_key_property(key, prop, buffer, count, res);
        }
        MAGIC_HASH => {
            let hash: *const hash = object as *const hash;
            return get_hash_property(hash, prop, buffer, count, res);
        }
        _ => {
            WINE_WARN!("unknown magic %#lx\n", (*object).magic);
            return STATUS_INVALID_HANDLE;
        }
    }
}

unsafe extern "C" fn prepare_hash(hash: *mut hash) {
    if (*hash).flags & HASH_FLAG_HMAC as ULONG != 0 {
        SymCryptHmacExpandKey(
            (*hash).desc as PCSYMCRYPT_HASH,
            &raw mut (*hash).hmac,
            (*hash).secret as PCBYTE,
            (*hash).secret_len as SIZE_T,
        );
        SymCryptHmacInit(
            &raw mut (*hash).hmac_state,
            &raw mut (*hash).hmac as PCSYMCRYPT_HMAC_EXPANDED_KEY,
        );
    } else {
        SymCryptHashInit(
            (*hash).desc as PCSYMCRYPT_HASH,
            &raw mut (*hash).state as PVOID,
        );
    }
}

unsafe extern "C" fn get_hash_from_alg(alg_id: alg_id) -> *const SYMCRYPT_HASH {
    match alg_id as u32 {
        ALG_ID_MD2 => return SymCryptMd2Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_MD4 => return SymCryptMd4Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_MD5 => return SymCryptMd5Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_SHA1 => return SymCryptSha1Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_SHA256 => return SymCryptSha256Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_SHA384 => return SymCryptSha384Algorithm as *const SYMCRYPT_HASH,
        ALG_ID_SHA512 => return SymCryptSha512Algorithm as *const SYMCRYPT_HASH,
        _ => {
            WINE_FIXME!("unhandled algorithm %u\n", alg_id as u32);
            return core::ptr::null::<SYMCRYPT_HASH>();
        }
    }
}

unsafe extern "C" fn create_hash(alg: *const algorithm, secret: *mut UCHAR, secret_len: ULONG, flags: ULONG, ret_hash: *mut *mut hash) -> NTSTATUS {
    let mut hash: *mut hash;
    let desc: *const SYMCRYPT_HASH = get_hash_from_alg((*alg).id);

    if !secret.is_null() && !((*alg).flags & BCRYPT_ALG_HANDLE_HMAC_FLAG != 0) {
        return STATUS_INVALID_PARAMETER;
    }

    if desc.is_null() {
        return STATUS_NOT_IMPLEMENTED;
    }
    hash = calloc(1, core::mem::size_of::<hash>()) as *mut hash;
    if hash.is_null() {
        return STATUS_NO_MEMORY;
    }
    (*hash).hdr.magic = MAGIC_HASH;
    (*hash).alg_id = (*alg).id;
    (*hash).len = builtin_algorithms[(*alg).id as usize].hash_length;
    (*hash).desc = desc;
    if (*alg).flags & BCRYPT_ALG_HANDLE_HMAC_FLAG != 0 {
        (*hash).flags = HASH_FLAG_HMAC;
    }
    if ((*alg).flags & BCRYPT_HASH_REUSABLE_FLAG != 0) || (flags & BCRYPT_HASH_REUSABLE_FLAG != 0) {
        (*hash).flags |= HASH_FLAG_REUSABLE;
    }

    if secret_len != 0 && {
        (*hash).secret = malloc(secret_len as usize) as *mut UCHAR;
        (*hash).secret.is_null()
    } {
        free(hash as *mut core::ffi::c_void);
        return STATUS_NO_MEMORY;
    }
    memcpy((*hash).secret as *mut core::ffi::c_void, secret as *const core::ffi::c_void, secret_len as usize);
    (*hash).secret_len = secret_len;

    prepare_hash(hash);
    *ret_hash = hash;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptCreateHash(
    handle: BCRYPT_ALG_HANDLE,
    ret_handle: *mut BCRYPT_HASH_HANDLE,
    object: *mut UCHAR,
    object_len: ULONG,
    secret: *mut UCHAR,
    secret_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *mut algorithm = get_alg_object(handle);
    let mut hash: *mut hash = core::ptr::null_mut();
    let mut status: NTSTATUS;

    if flags & !BCRYPT_HASH_REUSABLE_FLAG != 0 {
        return STATUS_NOT_IMPLEMENTED;
    }
    if !object.is_null() {
        FIXME!("ignoring object buffer\n");
    }

    if alg.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if ret_handle.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    status = create_hash(alg, secret, secret_len, flags, &raw mut hash);
    if status != 0 {
        return status;
    }
    *ret_handle = hash as BCRYPT_HASH_HANDLE;

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDuplicateHash(
    handle: BCRYPT_HASH_HANDLE,
    handle_copy: *mut BCRYPT_HASH_HANDLE,
    object: *mut UCHAR,
    object_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let hash_orig: *const hash = get_hash_object(handle);
    let mut hash_copy: *mut hash;

    if hash_orig.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if handle_copy.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if !object.is_null() {
        FIXME!("ignoring object buffer\n");
    }

    hash_copy = malloc(::core::mem::size_of::<hash>() as size_t) as *mut hash;
    if hash_copy.is_null() {
        return STATUS_NO_MEMORY;
    }

    memcpy(
        hash_copy as *mut ::core::ffi::c_void,
        hash_orig as *const ::core::ffi::c_void,
        ::core::mem::size_of::<hash>() as size_t,
    );
    if !(*hash_orig).secret.is_null() && {
        (*hash_copy).secret = malloc((*hash_orig).secret_len as size_t) as *mut UCHAR;
        (*hash_copy).secret.is_null()
    } {
        free(hash_copy as *mut ::core::ffi::c_void);
        return STATUS_NO_MEMORY;
    }
    memcpy(
        (*hash_copy).secret as *mut ::core::ffi::c_void,
        (*hash_orig).secret as *const ::core::ffi::c_void,
        (*hash_orig).secret_len as size_t,
    );

    if (*hash_orig).flags & HASH_FLAG_HMAC as ULONG != 0 {
        SymCryptHmacKeyCopy(&raw const (*hash_orig).hmac, &raw mut (*hash_copy).hmac);
        SymCryptHmacStateCopy(
            &raw const (*hash_orig).hmac_state,
            &raw const (*hash_orig).hmac,
            &raw mut (*hash_copy).hmac_state,
        );
    } else {
        SymCryptHashStateCopy(
            (*hash_orig).desc,
            (&raw const (*hash_orig).state).cast(),
            (&raw mut (*hash_copy).state).cast(),
        );
    }

    *handle_copy = hash_copy as BCRYPT_HASH_HANDLE;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn destroy_hash(hash: *mut hash) {
    if hash.is_null() {
        return;
    }
    free((*hash).secret as *mut core::ffi::c_void);
    destroy_object(core::ptr::addr_of_mut!((*hash).hdr));
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDestroyHash(handle: BCRYPT_HASH_HANDLE) -> NTSTATUS {
    let hash: *mut hash = get_hash_object(handle);

    if hash.is_null() || (*hash).hdr.magic != MAGIC_HASH {
        return STATUS_INVALID_PARAMETER;
    }

    destroy_hash(hash);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn hash_data(hash: *mut hash, input: *mut UCHAR, size: ULONG) {
    if (*hash).flags & HASH_FLAG_HMAC != 0 {
        SymCryptHmacAppend(&raw mut (*hash).hmac_state, input as PCBYTE, size as SIZE_T);
    } else {
        SymCryptHashAppend(
            (*hash).desc as PCSYMCRYPT_HASH,
            &raw mut (*hash).state as PVOID,
            input as PCBYTE,
            size as SIZE_T,
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn BCryptHashData(
    handle: BCRYPT_HASH_HANDLE,
    input: *mut UCHAR,
    size: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let hash: *mut hash = get_hash_object(handle);

    if hash.is_null() {
        return STATUS_INVALID_HANDLE;
    }

    hash_data(hash, input, size);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn finish_hash(hash: *mut hash, output: *mut UCHAR) {
    if (*hash).flags & HASH_FLAG_HMAC != 0 {
        SymCryptHmacResult(&raw mut (*hash).hmac_state, output as PBYTE);
    } else {
        SymCryptHashResult(
            (*hash).desc as PCSYMCRYPT_HASH,
            &raw mut (*hash).state as PVOID,
            output as PBYTE,
            (*hash).len as SIZE_T,
        );
    }

    if (*hash).flags & HASH_FLAG_REUSABLE != 0 {
        prepare_hash(hash);
    }
}
#[no_mangle]
pub unsafe extern "system" fn BCryptFinishHash(
    handle: BCRYPT_HASH_HANDLE,
    output: *mut UCHAR,
    size: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let hash: *mut hash = get_hash_object(handle);

    if hash.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if output.is_null() || size != (*hash).len {
        return STATUS_INVALID_PARAMETER;
    }

    finish_hash(hash, output);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn hash_single(
    alg: *const algorithm,
    secret: *mut UCHAR,
    secret_len: ULONG,
    input: *mut UCHAR,
    input_len: ULONG,
    output: *mut UCHAR,
) -> NTSTATUS {
    let mut hash: *mut hash = core::ptr::null_mut();
    let mut status: NTSTATUS;

    status = create_hash(alg, secret, secret_len, 0, &mut hash);
    if status != 0 {
        return status;
    }

    if (*hash).flags & HASH_FLAG_HMAC != 0 {
        SymCryptHmac(
            core::ptr::addr_of_mut!((*hash).hmac) as PCSYMCRYPT_HMAC_EXPANDED_KEY,
            input as PCBYTE,
            input_len as SIZE_T,
            output as PBYTE,
        );
    } else {
        SymCryptHash(
            (*hash).desc as PCSYMCRYPT_HASH,
            input as PCBYTE,
            input_len as SIZE_T,
            output as PBYTE,
            (*hash).len as SIZE_T,
        );
    }

    destroy_hash(hash);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptHash(
    handle: BCRYPT_ALG_HANDLE,
    secret: *mut UCHAR,
    secret_len: ULONG,
    input: *mut UCHAR,
    input_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
) -> NTSTATUS {
    let alg: *mut algorithm = get_alg_object(handle);

    if alg.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if output.is_null() || output_len != builtin_algorithms[(*alg).id as usize].hash_length {
        return STATUS_INVALID_PARAMETER;
    }

    return hash_single(alg, secret, secret_len, input, input_len, output);
}

unsafe extern "C" fn destroy_key(key: *mut key) {
    if key.is_null() {
        return;
    }
    if is_symmetric_key(key) != 0 {
        secure_zero(
            (*key).__bindgen_anon_1.s.secret as *mut ::core::ffi::c_void,
            (*key).__bindgen_anon_1.s.secret_len as SIZE_T,
        );
        free((*key).__bindgen_anon_1.s.secret as *mut ::core::ffi::c_void);
        secure_zero(
            &raw mut (*key).__bindgen_anon_1.s.vector as *mut UCHAR as *mut ::core::ffi::c_void,
            (*key).__bindgen_anon_1.s.block_size as SIZE_T,
        );
        DeleteCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    } else {
        match (*key).alg_id as ::core::ffi::c_uint {
            ALG_ID_RSA | ALG_ID_RSA_SIGN => {
                if !(*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle.is_null() {
                    SymCryptRsakeyFree((*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PSYMCRYPT_RSAKEY);
                }
            }
            ALG_ID_ECDH
            | ALG_ID_ECDH_P256
            | ALG_ID_ECDH_P384
            | ALG_ID_ECDH_P521
            | ALG_ID_ECDSA
            | ALG_ID_ECDSA_P256
            | ALG_ID_ECDSA_P384
            | ALG_ID_ECDSA_P521 => {
                if !(*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle.is_null() {
                    SymCryptEckeyFree((*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PSYMCRYPT_ECKEY);
                }
                if !(*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve.is_null() {
                    SymCryptEcurveFree((*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve as PSYMCRYPT_ECURVE);
                }
            }
            ALG_ID_DH | ALG_ID_DSA => {
                if !(*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle.is_null() {
                    SymCryptDlkeyFree((*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle as PSYMCRYPT_DLKEY);
                }
                if !(*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
                    SymCryptDlgroupFree((*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group as PSYMCRYPT_DLGROUP);
                }
            }
            _ => {
                WINE_FIXME!("algorithm %u not handled\n", (*key).alg_id as ::core::ffi::c_uint);
            }
        }
    }

    secure_zero(
        &raw mut (*key).hdr.magic as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ULONG>() as SIZE_T,
    );
    _aligned_free(key as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn alloc_aes_key(
    key: *mut key,
    mode: chain_mode,
    block_size: ULONG,
    secret: *const UCHAR,
    secret_len: ULONG,
) -> NTSTATUS {
    (*key).__bindgen_anon_1.s.mode = mode;
    (*key).__bindgen_anon_1.s.block_size = block_size;

    (*key).__bindgen_anon_1.s.secret = malloc(secret_len as usize) as *mut UCHAR;
    if (*key).__bindgen_anon_1.s.secret.is_null() {
        return STATUS_NO_MEMORY;
    }
    memcpy((*key).__bindgen_anon_1.s.secret as *mut core::ffi::c_void, secret as *const core::ffi::c_void, secret_len as usize);
    (*key).__bindgen_anon_1.s.secret_len = secret_len;

    InitializeCriticalSection(core::ptr::addr_of_mut!((*key).__bindgen_anon_1.s.cs));

    match mode {
        CHAIN_MODE_ECB | CHAIN_MODE_CBC | CHAIN_MODE_CFB => {
            if SymCryptAesExpandKey(core::ptr::addr_of_mut!((*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle), secret as PCBYTE, secret_len as SIZE_T) != 0 {
                return STATUS_INTERNAL_ERROR;
            }
        }
        CHAIN_MODE_GCM => {
            if SymCryptGcmExpandKey(
                core::ptr::addr_of_mut!((*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle),
                SymCryptAesBlockCipher,
                secret as PCBYTE,
                secret_len as SIZE_T,
            ) != 0
            {
                return STATUS_INTERNAL_ERROR;
            }
        }
        _ => {
            FIXME!("unhandled mode %u\n", mode as core::ffi::c_uint);
            return STATUS_NOT_SUPPORTED;
        }
    }

    STATUS_SUCCESS
}

unsafe extern "C" fn alloc_key(alg_id: alg_id, flags: ULONG, ret_key: *mut *mut key) -> NTSTATUS {
    let mut key: *mut key = core::ptr::null_mut::<key>();
    key = _aligned_malloc(
        core::mem::size_of::<key>(),
        // TYPE_ALIGNMENT(struct key): winnt.h's offsetof trick is the type's alignment.
        core::mem::align_of::<key>(),
    ) as *mut key;
    if key.is_null() {
        return STATUS_NO_MEMORY;
    }
    memset(
        key as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<key>(),
    );
    (*key).hdr.magic = MAGIC_KEY;
    (*key).alg_id = alg_id;
    (*key).flags = flags;
    *ret_key = key;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn validate_len_aes(
    key_lengths: *const BCRYPT_KEY_LENGTHS_STRUCT,
    secret_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut size: ULONG;

    size = (*key_lengths).dwMaxLength / 8;
    if secret_len > size {
        WARN!(
            "secret_len %lu exceeds key max length %lu, setting to maximum\n",
            secret_len,
            size
        );
        *ret_len = size;
        return STATUS_SUCCESS;
    } else if secret_len < {
        size = (*key_lengths).dwMinLength / 8;
        size
    } {
        WARN!(
            "secret_len %lu is less than minimum key length %lu\n",
            secret_len,
            size
        );
        return STATUS_INVALID_PARAMETER;
    } else if (*key_lengths).dwIncrement != 0
        && (secret_len * 8 - (*key_lengths).dwMinLength)
            % (*key_lengths).dwIncrement
            != 0
    {
        WARN!("secret_len %lu is not a valid key length\n", secret_len);
        return STATUS_INVALID_PARAMETER;
    }

    *ret_len = secret_len;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn generate_symmetric_key(
    alg: *const algorithm,
    secret: *const UCHAR,
    mut secret_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let mut key_lengths: BCRYPT_KEY_LENGTHS_STRUCT = BCRYPT_KEY_LENGTHS_STRUCT {
        dwMinLength: 0,
        dwMaxLength: 0,
        dwIncrement: 0,
    };
    let mut key: *mut key = core::ptr::null_mut();
    let mut status: NTSTATUS;
    let mut size: ULONG = 0;

    status = get_alg_property(
        alg,
        (BCRYPT_KEY_LENGTHS).as_ptr() as *const WCHAR,
        &raw mut key_lengths as *mut UCHAR,
        core::mem::size_of::<BCRYPT_KEY_LENGTHS_STRUCT>() as ULONG,
        &raw mut size,
    );
    if status != 0 {
        return status;
    }

    status = alloc_key((*alg).id, 0, &raw mut key);
    if status != 0 {
        return status;
    }

    match (*alg).id as u32 {
        ALG_ID_AES | ALG_ID_AES_GMAC => {
            status = validate_len_aes(&raw mut key_lengths, secret_len, &raw mut secret_len);
            if status != 0 || {
                status = alloc_aes_key(
                    key,
                    (*alg).chain_mode,
                    BLOCK_LENGTH_AES,
                    secret,
                    secret_len,
                );
                status != 0
            } {
                destroy_key(key);
                return status;
            }
        }
        ALG_ID_PBKDF2
        | ALG_ID_TLS1_1_KDF
        | ALG_ID_TLS1_2_KDF
        | ALG_ID_HKDF => {
            if secret_len > key_lengths.dwMaxLength / 8
                || secret_len < key_lengths.dwMinLength / 8
            {
                destroy_key(key);
                return STATUS_INVALID_PARAMETER;
            }
            (*key).__bindgen_anon_1.s.secret = malloc(secret_len as size_t) as *mut UCHAR;
            if (*key).__bindgen_anon_1.s.secret.is_null() {
                destroy_key(key);
                return STATUS_NO_MEMORY;
            }
            memcpy(
                (*key).__bindgen_anon_1.s.secret as *mut core::ffi::c_void,
                secret as *const core::ffi::c_void,
                secret_len as size_t,
            );
            (*key).__bindgen_anon_1.s.secret_len = secret_len;
            (*key).__bindgen_anon_1.s.block_size = (*key).__bindgen_anon_1.s.secret_len;
        }
        _ => {
            FIXME!("unhandled algorithm %u\n", (*alg).id);
            destroy_key(key);
            return STATUS_NOT_SUPPORTED;
        }
    }

    *ret_key = key;
    status
}

#[no_mangle]
pub unsafe extern "system" fn BCryptGenerateSymmetricKey(
    handle: BCRYPT_ALG_HANDLE,
    ret_handle: *mut BCRYPT_KEY_HANDLE,
    object: *mut UCHAR,
    object_len: ULONG,
    secret: *mut UCHAR,
    secret_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *const algorithm = get_alg_object(handle);
    let mut key: *mut key = core::ptr::null_mut::<key>();
    let mut status: NTSTATUS;

    if !object.is_null() {
        FIXME!("ignoring object buffer\n");
    }

    if alg.is_null() {
        return STATUS_INVALID_HANDLE;
    }

    status = generate_symmetric_key(alg, secret, secret_len, &mut key);
    if status != 0 {
        return status;
    }
    *ret_handle = key as BCRYPT_KEY_HANDLE;

    return STATUS_SUCCESS;
}

unsafe extern "C" fn decrypt_aes_ecb(
    key: *const key,
    input: *const UCHAR,
    input_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut offset: ULONG = input_len;
    let mut block_size: ULONG = (*key).__bindgen_anon_1.s.block_size;
    let mut buf: [UCHAR; (BLOCK_LENGTH_AES as _)] = [0; (BLOCK_LENGTH_AES as _)];
    let mut status: NTSTATUS = STATUS_SUCCESS;

    if input_len & (block_size.wrapping_sub(1)) != 0 {
        return STATUS_INVALID_BUFFER_SIZE;
    }
    if output.is_null() {
        return STATUS_SUCCESS;
    }

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        if output_len.wrapping_add(block_size) < *ret_len || input_len < block_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        offset = offset.wrapping_sub(block_size);
    } else if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }

    SymCryptEcbDecrypt(
        SymCryptAesBlockCipher,
        &raw const (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
        input as PCBYTE,
        output as PBYTE,
        offset as SIZE_T,
    );

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        SymCryptEcbDecrypt(
            SymCryptAesBlockCipher,
            &raw const (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
            input.offset(offset as isize),
            &raw mut buf as PBYTE,
            block_size as SIZE_T,
        );

        if (buf[block_size.wrapping_sub(1) as usize] as ULONG) <= block_size {
            *ret_len = (*ret_len).wrapping_sub(
                buf[block_size.wrapping_sub(1) as usize] as ULONG,
            );
            if output_len < *ret_len {
                status = STATUS_BUFFER_TOO_SMALL;
            } else {
                memcpy(
                    output.offset(offset as isize) as *mut ::core::ffi::c_void,
                    &raw mut buf as *mut UCHAR as *const ::core::ffi::c_void,
                    block_size.wrapping_sub(
                        buf[block_size.wrapping_sub(1) as usize] as ULONG,
                    ) as size_t,
                );
            }
        } else {
            status = STATUS_UNSUCCESSFUL;
        }
    }

    return status;
}

unsafe extern "C" fn decrypt_aes_gcm(
    mut key: *mut key,
    mut input: *const UCHAR,
    mut input_len: ULONG,
    mut info: *const BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    mut output: *mut UCHAR,
    mut output_len: ULONG,
    mut ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut error: SYMCRYPT_ERROR = SYMCRYPT_NO_ERROR;
    if info.is_null()
        || (*info).pbNonce.is_null()
        || (*info).pbTag.is_null()
        || (*info).cbTag < 12 as ULONG
        || (*info).cbTag > 16 as ULONG
    {
        return STATUS_INVALID_PARAMETER;
    }
    if (*info).dwFlags & BCRYPT_AUTH_MODE_CHAIN_CALLS_FLAG as ULONG != 0 {
        WINE_FIXME!("call chaining not implemented\n");
    }
    if output.is_null() {
        return STATUS_SUCCESS;
    }
    if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }
    EnterCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    SymCryptGcmInit(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle as PCSYMCRYPT_GCM_EXPANDED_KEY,
        (*info).pbNonce as PCBYTE,
        (*info).cbNonce as SIZE_T,
    );
    SymCryptGcmAuthPart(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        (*info).pbAuthData as PCBYTE,
        (*info).cbAuthData as SIZE_T,
    );
    SymCryptGcmDecryptPart(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        input as PCBYTE,
        output as PBYTE,
        input_len as SIZE_T,
    );
    error = SymCryptGcmDecryptFinal(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        (*info).pbTag as PCBYTE,
        (*info).cbTag as SIZE_T,
    );
    LeaveCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    if error as ::core::ffi::c_uint
        == SYMCRYPT_AUTHENTICATION_FAILURE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return STATUS_AUTH_TAG_MISMATCH;
    }
    if error as u64 != 0 {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn decrypt_aes_vector(
    key: *mut key,
    input: *const UCHAR,
    input_len: ULONG,
    iv: *mut UCHAR,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut buf: [UCHAR; (BLOCK_LENGTH_AES as _)] = [0; (BLOCK_LENGTH_AES as _)];
    let mut out: *mut UCHAR;
    let mut in_: *const UCHAR;
    let mut bytes_left: ULONG = input_len;
    let block_size: ULONG = (*key).__bindgen_anon_1.s.block_size;
    let mut status: NTSTATUS = STATUS_SUCCESS;

    if input_len & (block_size - 1) != 0 {
        return STATUS_INVALID_BUFFER_SIZE;
    }
    if output.is_null() {
        return STATUS_SUCCESS;
    }

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        if output_len + block_size < *ret_len || input_len < block_size {
            return STATUS_BUFFER_TOO_SMALL;
        }
        bytes_left -= block_size;
    } else if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }

    EnterCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);

    if !iv.is_null() {
        memcpy((*key).__bindgen_anon_1.s.vector.as_mut_ptr() as *mut c_void, iv as *const c_void, block_size as usize);
    }

    in_ = input;
    out = output;
    while bytes_left >= block_size {
        if (*key).__bindgen_anon_1.s.mode == CHAIN_MODE_CFB {
            SymCryptCfbDecrypt(
                SymCryptAesBlockCipher,
                1,
                (&raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle).cast_const().cast(),
                (*key).__bindgen_anon_1.s.vector.as_mut_ptr(),
                in_,
                out,
                (block_size) as SIZE_T,
            );
        } else {
            SymCryptCbcDecrypt(
                SymCryptAesBlockCipher,
                (&raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle).cast_const().cast(),
                (*key).__bindgen_anon_1.s.vector.as_mut_ptr(),
                in_,
                out,
                (block_size) as SIZE_T,
            );
        }

        bytes_left -= block_size;
        in_ = in_.add(block_size as usize);
        out = out.add(block_size as usize);
    }

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        if (*key).__bindgen_anon_1.s.mode == CHAIN_MODE_CFB {
            SymCryptCfbDecrypt(
                SymCryptAesBlockCipher,
                1,
                (&raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle).cast_const().cast(),
                (*key).__bindgen_anon_1.s.vector.as_mut_ptr(),
                in_,
                buf.as_mut_ptr(),
                (block_size) as SIZE_T,
            );
        } else {
            SymCryptCbcDecrypt(
                SymCryptAesBlockCipher,
                (&raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle).cast_const().cast(),
                (*key).__bindgen_anon_1.s.vector.as_mut_ptr(),
                in_,
                buf.as_mut_ptr(),
                (block_size) as SIZE_T,
            );
        }

        if buf[(block_size - 1) as usize] as ULONG <= block_size {
            *ret_len -= buf[(block_size - 1) as usize] as ULONG;
            if output_len < *ret_len {
                status = STATUS_BUFFER_TOO_SMALL;
            } else {
                memcpy(
                    out as *mut c_void,
                    buf.as_ptr() as *const c_void,
                    (block_size - buf[(block_size - 1) as usize] as ULONG) as usize,
                );
            }
        } else {
            status = STATUS_UNSUCCESSFUL; /* FIXME: invalid padding */
        }
    }

    if !iv.is_null() {
        memcpy(iv as *mut c_void, (*key).__bindgen_anon_1.s.vector.as_ptr() as *const c_void, block_size as usize);
    }

    LeaveCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    return status;
}

unsafe extern "C" fn decrypt_symmetric(
    key: *mut key,
    input: *const UCHAR,
    input_len: ULONG,
    info: *const BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    iv: *mut UCHAR,
    iv_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    *ret_len = input_len;

    if (*key).__bindgen_anon_1.s.mode == CHAIN_MODE_GCM && (flags & BCRYPT_BLOCK_PADDING) != 0 {
        return STATUS_INVALID_PARAMETER;
    }
    if (*key).__bindgen_anon_1.s.mode == CHAIN_MODE_ECB && !iv.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    match (*key).alg_id {
        ALG_ID_AES | ALG_ID_AES_GMAC => match (*key).__bindgen_anon_1.s.mode {
            CHAIN_MODE_ECB => {
                return decrypt_aes_ecb(key, input, input_len, output, output_len, ret_len, flags);
            }
            CHAIN_MODE_GCM => {
                return decrypt_aes_gcm(key, input, input_len, info, output, output_len, ret_len);
            }
            _ => {
                if !iv.is_null() && iv_len != (*key).__bindgen_anon_1.s.block_size {
                    return STATUS_INVALID_PARAMETER;
                }
                return decrypt_aes_vector(key, input, input_len, iv, output, output_len, ret_len, flags);
            }
        },
        _ => {
            FIXME!("unhandled algorithm %u\n", (*key).alg_id);
        }
    }

    STATUS_NOT_SUPPORTED
}

unsafe extern "C" fn get_hash_from_str(str: *const WCHAR) -> *const SYMCRYPT_HASH {
    if str.is_null() {
        return core::ptr::null();
    }
    if wcscmp(str, (BCRYPT_MD5_ALGORITHM).as_ptr()) == 0 {
        return SymCryptMd5Algorithm;
    }
    if wcscmp(str, (BCRYPT_SHA1_ALGORITHM).as_ptr()) == 0 {
        return SymCryptSha1Algorithm;
    }
    if wcscmp(str, (BCRYPT_SHA256_ALGORITHM).as_ptr()) == 0 {
        return SymCryptSha256Algorithm;
    }
    if wcscmp(str, (BCRYPT_SHA384_ALGORITHM).as_ptr()) == 0 {
        return SymCryptSha384Algorithm;
    }
    if wcscmp(str, (BCRYPT_SHA512_ALGORITHM).as_ptr()) == 0 {
        return SymCryptSha512Algorithm;
    }
    core::ptr::null()
}

unsafe extern "C" fn decrypt_rsa(
    key: *const key,
    input: *const UCHAR,
    input_len: ULONG,
    padding: *const core::ffi::c_void,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut size: SIZE_T = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) as SIZE_T;

    if flags == 0 || flags == BCRYPT_PAD_NONE as ULONG {
        if (input_len as SIZE_T) % size != 0 {
            return STATUS_INVALID_PARAMETER;
        }

        *ret_len = size as ULONG;
        if (output_len as SIZE_T) < size {
            if !output.is_null() {
                return STATUS_BUFFER_TOO_SMALL;
            }
            return STATUS_SUCCESS;
        }
        if SymCryptRsaRawDecrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            input as PCBYTE,
            input_len as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            0,
            output as PBYTE,
            output_len as SIZE_T,
        ) as u64 != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
    } else if flags == BCRYPT_PAD_PKCS1 as ULONG {
        if SymCryptRsaPkcs1Decrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            input as PCBYTE,
            input_len as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            0,
            output as PBYTE,
            output_len as SIZE_T,
            &raw mut size,
        ) as u64 != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else if flags == BCRYPT_PAD_OAEP as ULONG {
        let pad: *const BCRYPT_OAEP_PADDING_INFO = padding as *const BCRYPT_OAEP_PADDING_INFO;
        let mut hash_desc: *const SYMCRYPT_HASH = core::ptr::null::<SYMCRYPT_HASH>();

        if pad.is_null() {
            return STATUS_INVALID_PARAMETER;
        }
        hash_desc = get_hash_from_str((*pad).pszAlgId as *const WCHAR);

        if SymCryptRsaOaepDecrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            input as PCBYTE,
            input_len as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            hash_desc as PCSYMCRYPT_HASH,
            (*pad).pbLabel as PCBYTE,
            (*pad).cbLabel as SIZE_T,
            0,
            output as PBYTE,
            output_len as SIZE_T,
            &raw mut size,
        ) as u64 != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else {
        return STATUS_NOT_SUPPORTED;
    }

    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDecrypt(
    handle: BCRYPT_KEY_HANDLE,
    input: *mut UCHAR,
    input_len: ULONG,
    padding: *mut core::ffi::c_void,
    iv: *mut UCHAR,
    iv_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key: *mut key = get_key_object(handle);
    let mut status: NTSTATUS;

    if key.is_null() {
        return STATUS_INVALID_HANDLE;
    }

    if is_symmetric_key(key) != 0 {
        if flags & !(BCRYPT_BLOCK_PADDING as ULONG) != 0 {
            return STATUS_NOT_IMPLEMENTED;
        }

        status = decrypt_symmetric(
            key, input, input_len, (padding).cast_const().cast(), iv, iv_len, output, output_len, ret_len, flags,
        );
    } else {
        if (*key).alg_id as core::ffi::c_uint != ALG_ID_RSA as core::ffi::c_uint {
            return STATUS_NOT_SUPPORTED;
        }
        if (*key).flags & (KEY_FLAG_FINALIZED as ULONG) == 0 {
            return STATUS_INVALID_HANDLE;
        }

        status = decrypt_rsa(
            key, input, input_len, padding, output, output_len, ret_len, flags,
        );
    }
    return status;
}

unsafe extern "C" fn unwrap_aes(
    secret: *const UCHAR,
    secret_len: ULONG,
    cipher: *const UCHAR,
    cipher_len: ULONG,
    plain: *mut UCHAR,
) -> NTSTATUS {
    let mut a: [UCHAR; 8] = [0; 8];
    let mut r: *mut UCHAR = core::ptr::null_mut();
    let mut b: [UCHAR; 16] = [0; 16];
    let mut len: ULONG = 16;
    let mut t: ULONG = 0;
    let mut i: ULONG = 0;
    let mut n: ULONG = cipher_len / 8;
    let mut status: NTSTATUS;
    let mut j: i32;
    let mut key: *mut key = core::mem::zeroed();

    memcpy(
        a.as_mut_ptr() as *mut core::ffi::c_void,
        cipher as *const core::ffi::c_void,
        8,
    );
    r = plain;
    memcpy(
        r as *mut core::ffi::c_void,
        cipher.add(8) as *const core::ffi::c_void,
        (8 * n) as _,
    );

    status = alloc_key(ALG_ID_AES, 0, &mut key);
    if status != 0 {
        return status;
    }
    status = alloc_aes_key(
        key,
        CHAIN_MODE_ECB,
        BLOCK_LENGTH_AES,
        secret,
        secret_len,
    );
    if status != 0 {
        destroy_key(key);
        return status;
    }

    j = 5;
    while j >= 0 {
        r = plain.add(((n - 1) * 8) as usize);
        i = n;
        while i >= 1 {
            memcpy(
                b.as_mut_ptr() as *mut core::ffi::c_void,
                a.as_ptr() as *const core::ffi::c_void,
                8,
            );
            t = n * (j as ULONG) + i;
            b[7] ^= t as UCHAR;
            b[6] ^= (t >> 8) as UCHAR;
            b[5] ^= (t >> 16) as UCHAR;
            b[4] ^= (t >> 24) as UCHAR;

            memcpy(
                b.as_mut_ptr().add(8) as *mut core::ffi::c_void,
                r as *const core::ffi::c_void,
                8,
            );
            decrypt_aes_ecb(
                key,
                b.as_mut_ptr(),
                16,
                b.as_mut_ptr(),
                16,
                &mut len,
                0,
            );
            memcpy(
                a.as_mut_ptr() as *mut core::ffi::c_void,
                b.as_ptr() as *const core::ffi::c_void,
                8,
            );
            memcpy(
                r as *mut core::ffi::c_void,
                b.as_ptr().add(8) as *const core::ffi::c_void,
                8,
            );
            r = r.sub(8);
            i -= 1;
        }
        j -= 1;
    }

    destroy_key(key);

    i = 0;
    while i < 8 {
        if a[i as usize] != 0xa6 {
            return STATUS_UNSUCCESSFUL;
        }
        i += 1;
    }
    STATUS_SUCCESS
}

unsafe extern "C" fn import_key(
    alg: *const algorithm,
    decrypt_key: *const key,
    type_: *const WCHAR,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let mut len: ULONG;
    let mut status: NTSTATUS;

    if !decrypt_key.is_null() && wcscmp(type_ as *const wchar_t, (BCRYPT_AES_WRAP_KEY_BLOB).as_ptr() as *const wchar_t) != 0 {
        return STATUS_NOT_IMPLEMENTED;
    }

    if wcscmp(type_ as *const wchar_t, (BCRYPT_KEY_DATA_BLOB).as_ptr() as *const wchar_t) == 0 {
        let header: *mut BCRYPT_KEY_DATA_BLOB_HEADER = input as *mut BCRYPT_KEY_DATA_BLOB_HEADER;

        if input_len < core::mem::size_of::<BCRYPT_KEY_DATA_BLOB_HEADER>() as ULONG {
            return STATUS_BUFFER_TOO_SMALL;
        }
        if (*header).dwMagic != BCRYPT_KEY_DATA_BLOB_MAGIC {
            return STATUS_INVALID_PARAMETER;
        }
        if (*header).dwVersion != BCRYPT_KEY_DATA_BLOB_VERSION1 {
            return STATUS_INVALID_PARAMETER;
        }
        len = (*header).cbKeyData;
        if len + core::mem::size_of::<BCRYPT_KEY_DATA_BLOB_HEADER>() as ULONG > input_len {
            return STATUS_INVALID_PARAMETER;
        }

        return generate_symmetric_key(
            alg,
            header.offset(1 as isize) as *mut UCHAR,
            len,
            ret_key,
        );
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_OPAQUE_KEY_BLOB).as_ptr() as *const wchar_t) == 0 {
        if input_len < core::mem::size_of::<ULONG>() as ULONG {
            return STATUS_BUFFER_TOO_SMALL;
        }
        len = *(input as *const ULONG);
        if len + core::mem::size_of::<ULONG>() as ULONG > input_len {
            return STATUS_INVALID_PARAMETER;
        }

        return generate_symmetric_key(alg, input.add(core::mem::size_of::<ULONG>()), len, ret_key);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_AES_WRAP_KEY_BLOB).as_ptr() as *const wchar_t) == 0 {
        let mut output: [UCHAR; 32] = [0; 32];

        if decrypt_key.is_null() || input_len < 8 {
            return STATUS_INVALID_PARAMETER;
        }

        len = input_len - 8;
        if len < BLOCK_LENGTH_AES
            || len as usize > output.len()
            || len & (BLOCK_LENGTH_AES - 1) != 0
        {
            return STATUS_INVALID_PARAMETER;
        }

        status = unwrap_aes(
            (*decrypt_key).__bindgen_anon_1.s.secret,
            (*decrypt_key).__bindgen_anon_1.s.secret_len,
            input,
            len,
            output.as_mut_ptr(),
        );
        if status != 0 {
            return status;
        }

        return generate_symmetric_key(alg, output.as_mut_ptr(), len, ret_key);
    }

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptImportKey(
    handle: BCRYPT_ALG_HANDLE,
    decrypt_key_handle: BCRYPT_KEY_HANDLE,
    type_: *const WCHAR,
    ret_handle: *mut BCRYPT_KEY_HANDLE,
    object: *mut UCHAR,
    object_len: ULONG,
    input: *mut UCHAR,
    input_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *const algorithm = get_alg_object(handle);
    let mut key: *mut key = core::ptr::null_mut::<key>();
    let mut decrypt_key: *const key = core::ptr::null::<key>();
    let mut status: NTSTATUS = 0;

    if alg.is_null() || is_symmetric_alg(alg) == 0 {
        return STATUS_INVALID_HANDLE;
    }
    if ret_handle.is_null() || type_.is_null() || input.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if !decrypt_key_handle.is_null() && {
        decrypt_key = get_key_object(decrypt_key_handle);
        decrypt_key.is_null()
    } {
        return STATUS_INVALID_HANDLE;
    }

    status = import_key(alg, decrypt_key, type_, input, input_len, &raw mut key);
    if status != 0 {
        return status;
    }
    *ret_handle = key as BCRYPT_KEY_HANDLE;

    return STATUS_SUCCESS;
}
unsafe extern "C" fn encrypt_aes_ecb(
    key: *const key,
    input: *const UCHAR,
    input_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut bytes_left: ULONG;
    let mut offset: ULONG;
    let block_size: ULONG = (*key).__bindgen_anon_1.s.block_size;
    let mut buf: [UCHAR; (BLOCK_LENGTH_AES as _)] = [0; (BLOCK_LENGTH_AES as _)];

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        *ret_len = (input_len + block_size) & !(block_size - 1);
    } else if input_len & (block_size - 1) != 0 {
        return STATUS_INVALID_BUFFER_SIZE;
    }

    if output.is_null() {
        return STATUS_SUCCESS;
    }
    if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }

    bytes_left = input_len % block_size;
    offset = input_len - bytes_left;

    SymCryptEcbEncrypt(
        SymCryptAesBlockCipher,
        &raw const (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
        input as PCBYTE,
        output as PBYTE,
        offset as SIZE_T,
    );

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        memcpy(
            &raw mut buf as *mut UCHAR as *mut ::core::ffi::c_void,
            input.offset(offset as isize) as *const ::core::ffi::c_void,
            bytes_left as size_t,
        );
        memset(
            (&raw mut buf as *mut UCHAR).offset(bytes_left as isize) as *mut ::core::ffi::c_void,
            (block_size - bytes_left) as ::core::ffi::c_int,
            (block_size - bytes_left) as size_t,
        );

        SymCryptEcbEncrypt(
            SymCryptAesBlockCipher,
            &raw const (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
            &raw mut buf as *mut UCHAR as PCBYTE,
            output.offset(offset as isize),
            block_size as SIZE_T,
        );
    }

    STATUS_SUCCESS
}

unsafe extern "C" fn encrypt_aes_gcm(
    key: *mut key,
    input: *const UCHAR,
    input_len: ULONG,
    info: *const BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    if info.is_null()
        || (*info).pbNonce.is_null()
        || (*info).pbTag.is_null()
        || (*info).cbTag < 12
        || (*info).cbTag > 16
    {
        return STATUS_INVALID_PARAMETER;
    }
    if (*info).dwFlags & BCRYPT_AUTH_MODE_CHAIN_CALLS_FLAG != 0 {
        FIXME!("call chaining not implemented\n");
    }

    if !input.is_null() && input_len == 0 {
        return STATUS_SUCCESS;
    }
    if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }

    EnterCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);

    SymCryptGcmInit(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle as PCSYMCRYPT_GCM_EXPANDED_KEY,
        (*info).pbNonce as PCBYTE,
        (*info).cbNonce as SIZE_T,
    );
    SymCryptGcmAuthPart(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        (*info).pbAuthData as PCBYTE,
        (*info).cbAuthData as SIZE_T,
    );
    SymCryptGcmEncryptPart(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        input as PCBYTE,
        output as PBYTE,
        input_len as SIZE_T,
    );
    SymCryptGcmEncryptFinal(
        &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
        (*info).pbTag as PBYTE,
        (*info).cbTag as SIZE_T,
    );

    LeaveCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn encrypt_aes_vector(
    key: *mut key,
    input: *const UCHAR,
    input_len: ULONG,
    iv: *mut UCHAR,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut bytes_left: ULONG = input_len;
    let mut block_size: ULONG = (*key).__bindgen_anon_1.s.block_size;
    let mut buf: [UCHAR; (BLOCK_LENGTH_AES as _)] = [0; (BLOCK_LENGTH_AES as _)];
    let mut out: *mut UCHAR = core::ptr::null_mut::<UCHAR>();
    let mut in_0: *const UCHAR = core::ptr::null::<UCHAR>();

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        *ret_len = input_len.wrapping_add(block_size) & !block_size.wrapping_sub(1);
    } else if input_len & block_size.wrapping_sub(1) != 0 {
        return STATUS_INVALID_BUFFER_SIZE;
    }

    if output.is_null() {
        return STATUS_SUCCESS;
    }
    if output_len < *ret_len {
        return STATUS_BUFFER_TOO_SMALL;
    }

    EnterCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);

    if !iv.is_null() {
        memcpy(
            &raw mut (*key).__bindgen_anon_1.s.vector as *mut UCHAR as *mut ::core::ffi::c_void,
            iv as *const ::core::ffi::c_void,
            block_size as size_t,
        );
    }

    in_0 = input;
    out = output;
    while bytes_left >= block_size {
        if (*key).__bindgen_anon_1.s.mode as ::core::ffi::c_uint
            == CHAIN_MODE_CFB as ::core::ffi::c_uint
        {
            SymCryptCfbEncrypt(
                SymCryptAesBlockCipher,
                1 as SIZE_T,
                &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
                &raw mut (*key).__bindgen_anon_1.s.vector as PBYTE,
                in_0 as PCBYTE,
                out as PBYTE,
                block_size as SIZE_T,
            );
        } else {
            SymCryptCbcEncrypt(
                SymCryptAesBlockCipher,
                &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
                &raw mut (*key).__bindgen_anon_1.s.vector as PBYTE,
                in_0 as PCBYTE,
                out as PBYTE,
                block_size as SIZE_T,
            );
        }
        bytes_left = bytes_left.wrapping_sub(block_size);
        in_0 = in_0.offset(block_size as isize);
        out = out.offset(block_size as isize);
    }

    if flags & BCRYPT_BLOCK_PADDING != 0 {
        memcpy(
            &raw mut buf as *mut UCHAR as *mut ::core::ffi::c_void,
            in_0 as *const ::core::ffi::c_void,
            bytes_left as size_t,
        );
        memset(
            (&raw mut buf as *mut UCHAR).offset(bytes_left as isize) as *mut ::core::ffi::c_void,
            block_size.wrapping_sub(bytes_left) as ::core::ffi::c_int,
            block_size.wrapping_sub(bytes_left) as size_t,
        );

        if (*key).__bindgen_anon_1.s.mode as ::core::ffi::c_uint
            == CHAIN_MODE_CFB as ::core::ffi::c_uint
        {
            SymCryptCfbEncrypt(
                SymCryptAesBlockCipher,
                1 as SIZE_T,
                &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
                &raw mut (*key).__bindgen_anon_1.s.vector as PBYTE,
                &raw mut buf as *mut UCHAR as PCBYTE,
                out as PBYTE,
                block_size as SIZE_T,
            );
        } else {
            SymCryptCbcEncrypt(
                SymCryptAesBlockCipher,
                &raw mut (*key).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle as PCVOID,
                &raw mut (*key).__bindgen_anon_1.s.vector as PBYTE,
                &raw mut buf as *mut UCHAR as PCBYTE,
                out as PBYTE,
                block_size as SIZE_T,
            );
        }
    }

    if !iv.is_null() {
        memcpy(
            iv as *mut ::core::ffi::c_void,
            &raw mut (*key).__bindgen_anon_1.s.vector as *mut UCHAR as *const ::core::ffi::c_void,
            block_size as size_t,
        );
    }

    LeaveCriticalSection(&raw mut (*key).__bindgen_anon_1.s.cs);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn encrypt_symmetric(
    key: *mut key,
    input: *const UCHAR,
    input_len: ULONG,
    info: *const BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    iv: *mut UCHAR,
    iv_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    *ret_len = input_len;

    if (*key).__bindgen_anon_1.s.mode as ::core::ffi::c_uint == CHAIN_MODE_ECB as ::core::ffi::c_uint && !iv.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if (*key).__bindgen_anon_1.s.mode as ::core::ffi::c_uint == CHAIN_MODE_GCM as ::core::ffi::c_uint && flags & BCRYPT_BLOCK_PADDING as ULONG != 0 {
        return STATUS_INVALID_PARAMETER;
    }

    match (*key).alg_id as ::core::ffi::c_uint {
        ALG_ID_AES | ALG_ID_AES_GMAC => match (*key).__bindgen_anon_1.s.mode as ::core::ffi::c_uint {
            CHAIN_MODE_ECB => {
                return encrypt_aes_ecb(key, input, input_len, output, output_len, ret_len, flags);
            }
            CHAIN_MODE_GCM => {
                return encrypt_aes_gcm(key, input, input_len, info, output, output_len, ret_len);
            }
            _ => {
                if !iv.is_null() && iv_len != (*key).__bindgen_anon_1.s.block_size {
                    return STATUS_INVALID_PARAMETER;
                }
                return encrypt_aes_vector(key, input, input_len, iv, output, output_len, ret_len, flags);
            }
        },
        _ => {
            ERR!("unhandled algorithm %u\n", (*key).alg_id as ::core::ffi::c_uint);
        }
    }

    STATUS_NOT_SUPPORTED
}

unsafe extern "C" fn encrypt_rsa(
    key: *const key,
    input: *const UCHAR,
    input_len: ULONG,
    padding: *const core::ffi::c_void,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut size: SIZE_T = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) as SIZE_T;

    *ret_len = size as ULONG;
    if (output_len as SIZE_T) < size {
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    if flags == 0 || flags == BCRYPT_PAD_NONE as ULONG {
        if (input_len as SIZE_T).wrapping_rem(size) != 0 {
            return STATUS_INVALID_PARAMETER;
        }

        if SymCryptRsaRawEncrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            input,
            (input_len) as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            0,
            output,
            (output_len) as SIZE_T,
        ) != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
    } else if flags == BCRYPT_PAD_PKCS1 as ULONG {
        if SymCryptRsaPkcs1Encrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            input,
            (input_len) as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            0,
            output,
            (output_len) as SIZE_T,
            &mut size,
        ) != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else if flags == BCRYPT_PAD_OAEP as ULONG {
        let pad: *const BCRYPT_OAEP_PADDING_INFO = padding as *const BCRYPT_OAEP_PADDING_INFO;
        let mut hash_desc: *const SYMCRYPT_HASH = SymCryptSha1Algorithm as *const SYMCRYPT_HASH;
        let mut label: *const BYTE = core::ptr::null::<BYTE>();
        let mut label_len: SIZE_T = 0 as SIZE_T;

        if !pad.is_null() {
            hash_desc = get_hash_from_str((*pad).pszAlgId as *const WCHAR);
            label = (*pad).pbLabel as *const BYTE;
            label_len = (*pad).cbLabel as SIZE_T;
        }
        if SymCryptRsaOaepEncrypt(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            input,
            (input_len) as SIZE_T,
            hash_desc,
            label,
            label_len,
            0,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            output,
            (output_len) as SIZE_T,
            &mut size,
        ) != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else {
        return STATUS_NOT_SUPPORTED;
    }

    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptEncrypt(
    handle: BCRYPT_KEY_HANDLE,
    input: *mut UCHAR,
    input_len: ULONG,
    padding: *mut core::ffi::c_void,
    iv: *mut UCHAR,
    iv_len: ULONG,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key: *mut key = get_key_object(handle);
    let mut status: NTSTATUS;

    if key.is_null() {
        return STATUS_INVALID_HANDLE;
    }

    if is_symmetric_key(key) != 0 {
        if flags & !BCRYPT_BLOCK_PADDING != 0 {
            return STATUS_NOT_IMPLEMENTED;
        }

        status = encrypt_symmetric(
            key, input, input_len, (padding).cast_const().cast(), iv, iv_len, output, output_len, ret_len, flags,
        );
    } else {
        if (*key).alg_id as core::ffi::c_uint != ALG_ID_RSA as core::ffi::c_uint {
            return STATUS_NOT_SUPPORTED;
        }
        if (*key).flags & KEY_FLAG_FINALIZED as ULONG == 0 {
            return STATUS_INVALID_HANDLE;
        }

        status = encrypt_rsa(
            key, input, input_len, padding, output, output_len, ret_len, flags,
        );
    }
    return status;
}

unsafe extern "C" fn wrap_aes(
    secret: *const UCHAR,
    secret_len: ULONG,
    plain: *const UCHAR,
    plain_len: ULONG,
    cipher: *mut UCHAR,
) -> NTSTATUS {
    let mut a: *mut UCHAR;
    let mut r: *mut UCHAR;
    let mut b: [UCHAR; 16] = [0; 16];
    let mut len: ULONG = 16;
    let mut t: ULONG;
    let mut i: ULONG;
    let mut j: ULONG;
    let n: ULONG = plain_len / 8;
    let mut status: NTSTATUS;
    let mut key: *mut key = core::ptr::null_mut();

    a = cipher;
    r = cipher.add(8);

    memset(a as *mut core::ffi::c_void, 0xa6, 8);
    memcpy(r as *mut core::ffi::c_void, plain as *const core::ffi::c_void, (8 * n) as usize);

    status = alloc_key(ALG_ID_AES, 0, &raw mut key);
    if status != 0 {
        return status;
    }
    status = alloc_aes_key(key, CHAIN_MODE_ECB, BLOCK_LENGTH_AES, secret, secret_len);
    if status != 0 {
        destroy_key(key);
        return status;
    }

    j = 0;
    while j <= 5 {
        r = cipher.add(8);
        i = 1;
        while i <= n {
            memcpy(&raw mut b as *mut UCHAR as *mut core::ffi::c_void, a as *const core::ffi::c_void, 8);
            memcpy((&raw mut b as *mut UCHAR).add(8) as *mut core::ffi::c_void, r as *const core::ffi::c_void, 8);
            encrypt_aes_ecb(key, &raw mut b as *mut UCHAR, 16, &raw mut b as *mut UCHAR, 16, &raw mut len, 0);
            memcpy(a as *mut core::ffi::c_void, &raw mut b as *const UCHAR as *const core::ffi::c_void, 8);
            t = n * j + i;
            *a.add(7) ^= t as UCHAR;
            *a.add(6) ^= (t >> 8) as UCHAR;
            *a.add(5) ^= (t >> 16) as UCHAR;
            *a.add(4) ^= (t >> 24) as UCHAR;
            memcpy(r as *mut core::ffi::c_void, (&raw mut b as *mut UCHAR).add(8) as *const core::ffi::c_void, 8);
            r = r.add(8);
            i += 1;
        }
        j += 1;
    }

    destroy_key(key);
    STATUS_SUCCESS
}

unsafe extern "C" fn export_symmetric_key(
    key: *const key,
    encrypt_key: *const key,
    type_: *const WCHAR,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut status: NTSTATUS;

    if !encrypt_key.is_null() && wcscmp(type_, (BCRYPT_AES_WRAP_KEY_BLOB).as_ptr()) != 0
    {
        return STATUS_NOT_IMPLEMENTED;
    }

    if wcscmp(type_, (BCRYPT_KEY_DATA_BLOB).as_ptr()) == 0
    {
        let header = output as *mut BCRYPT_KEY_DATA_BLOB_HEADER;
        let size: ULONG = (core::mem::size_of::<BCRYPT_KEY_DATA_BLOB_HEADER>() as ULONG)
            .wrapping_add((*key).__bindgen_anon_1.s.secret_len);

        *ret_len = size;
        if !output.is_null()
        {
            if output_len < size
            {
                return STATUS_BUFFER_TOO_SMALL;
            }
            (*header).dwMagic = BCRYPT_KEY_DATA_BLOB_MAGIC;
            (*header).dwVersion = BCRYPT_KEY_DATA_BLOB_VERSION1;
            (*header).cbKeyData = (*key).__bindgen_anon_1.s.secret_len;
            memcpy(
                header.add(1) as *mut core::ffi::c_void,
                (*key).__bindgen_anon_1.s.secret as *const core::ffi::c_void,
                (*key).__bindgen_anon_1.s.secret_len as usize,
            );
        }
        return STATUS_SUCCESS;
    }
    else if wcscmp(type_, (BCRYPT_OPAQUE_KEY_BLOB).as_ptr()) == 0
    {
        let size: ULONG = (core::mem::size_of::<ULONG>() as ULONG).wrapping_add((*key).__bindgen_anon_1.s.secret_len);

        *ret_len = size;
        if !output.is_null()
        {
            if output_len < size
            {
                return STATUS_BUFFER_TOO_SMALL;
            }
            *(output as *mut ULONG) = (*key).__bindgen_anon_1.s.secret_len;
            memcpy(
                output.add(core::mem::size_of::<ULONG>()) as *mut core::ffi::c_void,
                (*key).__bindgen_anon_1.s.secret as *const core::ffi::c_void,
                (*key).__bindgen_anon_1.s.secret_len as usize,
            );
        }
        return STATUS_SUCCESS;
    }
    else if wcscmp(type_, (BCRYPT_AES_WRAP_KEY_BLOB).as_ptr()) == 0
    {
        let size: ULONG = (*key).__bindgen_anon_1.s.secret_len.wrapping_add(8);

        if encrypt_key.is_null()
        {
            return STATUS_INVALID_PARAMETER;
        }

        *ret_len = size;
        if !output.is_null()
        {
            if output_len < size
            {
                return STATUS_BUFFER_TOO_SMALL;
            }
            status = wrap_aes(
                (*encrypt_key).__bindgen_anon_1.s.secret,
                (*encrypt_key).__bindgen_anon_1.s.secret_len,
                (*key).__bindgen_anon_1.s.secret,
                (*key).__bindgen_anon_1.s.secret_len,
                output,
            );
            if status != 0
            {
                return status;
            }
        }
        return STATUS_SUCCESS;
    }

    return STATUS_NOT_IMPLEMENTED;
}

unsafe extern "C" fn export_rsa_key(
    key: *const key,
    output: *mut UCHAR,
    output_len: ULONG,
    flags: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let blob: *mut BCRYPT_RSAKEY_BLOB = output as *mut BCRYPT_RSAKEY_BLOB;
    let mut mod_0: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut primes: [*mut BYTE; 2] = [core::ptr::null_mut::<BYTE>(); 2];
    let mut exponents: [*mut BYTE; 2] = [core::ptr::null_mut::<BYTE>(); 2];
    let mut coefficient: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut private_exp: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut ptr: *mut BYTE = blob.offset(1) as *mut BYTE;
    let mut pubexp: UINT64 = 0;
    let mut mod_size: SIZE_T = 0;
    let mut pubexp_size: SIZE_T = core::mem::size_of::<UINT64>() as SIZE_T;
    let mut primes_sizes: [SIZE_T; 2] = [0 as SIZE_T; 2];
    let mut size: ULONG = 0;
    let mut magic: ULONG = 0;
    let mut num_primes: ULONG = 0;

    pubexp_size = SymCryptRsakeySizeofPublicExponent(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
        0,
    ) as SIZE_T;
    mod_size = SymCryptRsakeySizeofModulus((*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY) as SIZE_T;

    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        if (*key).flags & KEY_FLAG_PRIVATE == 0 {
            return STATUS_INVALID_PARAMETER;
        }
        primes_sizes[0] = SymCryptRsakeySizeofPrime(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            0,
        ) as SIZE_T;
        primes_sizes[1] = SymCryptRsakeySizeofPrime(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            1,
        ) as SIZE_T;
        num_primes = 2;
    } else {
        primes_sizes[1] = 0;
        primes_sizes[0] = primes_sizes[1];
    }

    size = (core::mem::size_of::<BCRYPT_RSAKEY_BLOB>() as usize)
        .wrapping_add(pubexp_size as usize)
        .wrapping_add(mod_size as usize)
        .wrapping_add(primes_sizes[0] as usize)
        .wrapping_add(primes_sizes[1] as usize) as ULONG;
    if flags & KEY_EXPORT_FLAG_RSA_FULL != 0 {
        size = (size as SIZE_T).wrapping_add(
            primes_sizes[0]
                .wrapping_mul(2)
                .wrapping_add(primes_sizes[1])
                .wrapping_add(mod_size),
        ) as ULONG;
    }
    if output_len < size || output.is_null() {
        *ret_len = size;
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    if flags & KEY_EXPORT_FLAG_RSA_FULL != 0 {
        magic = BCRYPT_RSAFULLPRIVATE_MAGIC as ULONG;
    } else if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        magic = BCRYPT_RSAPRIVATE_MAGIC as ULONG;
    } else {
        magic = BCRYPT_RSAPUBLIC_MAGIC as ULONG;
    }

    (*blob).Magic = magic;
    (*blob).BitLength = (*key).__bindgen_anon_1.a.bitlen;
    (*blob).cbPublicExp = pubexp_size as ULONG;
    (*blob).cbModulus = mod_size as ULONG;
    (*blob).cbPrime1 = primes_sizes[0] as ULONG;
    (*blob).cbPrime2 = primes_sizes[1] as ULONG;

    mod_0 = ptr.offset(pubexp_size as isize);
    primes[0] = mod_0.offset(mod_size as isize);
    primes[1] = mod_0
        .offset(mod_size as isize)
        .offset(primes_sizes[0] as isize);

    if SymCryptRsakeyGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
        mod_0 as PBYTE,
        mod_size,
        &raw mut pubexp,
        1,
        &raw mut primes as *mut PBYTE,
        &raw mut primes_sizes as *mut SIZE_T,
        num_primes as UINT32,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
    ) as u64 != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    memcpy(
        ptr as *mut core::ffi::c_void,
        &raw mut pubexp as *const core::ffi::c_void,
        pubexp_size as size_t,
    );

    if flags & KEY_EXPORT_FLAG_RSA_FULL != 0 {
        exponents[0] = primes[1]
            .offset(primes_sizes[1] as isize);
        exponents[1] = exponents[0]
            .offset(primes_sizes[0] as isize);
        coefficient = exponents[1]
            .offset(primes_sizes[1] as isize);
        private_exp = coefficient.offset(primes_sizes[0] as isize);

        if SymCryptRsakeyGetCrtValue(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle as PCSYMCRYPT_RSAKEY,
            &raw mut exponents as *mut PBYTE,
            &raw mut primes_sizes as *mut SIZE_T,
            2,
            coefficient as PBYTE,
            primes_sizes[0],
            private_exp as PBYTE,
            mod_size,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            0,
        ) as u64 != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
    }

    *ret_len = size;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_ecc_magic(alg: alg_id, private: BOOL) -> DWORD {
    match alg as ::core::ffi::c_uint {
        ALG_ID_ECDH => {
            return if private != 0 { BCRYPT_ECDH_PRIVATE_GENERIC_MAGIC } else { BCRYPT_ECDH_PUBLIC_GENERIC_MAGIC } as DWORD;
        }
        ALG_ID_ECDH_P256 => {
            return if private != 0 { BCRYPT_ECDH_PRIVATE_P256_MAGIC } else { BCRYPT_ECDH_PUBLIC_P256_MAGIC } as DWORD;
        }
        ALG_ID_ECDH_P384 => {
            return if private != 0 { BCRYPT_ECDH_PRIVATE_P384_MAGIC } else { BCRYPT_ECDH_PUBLIC_P384_MAGIC } as DWORD;
        }
        ALG_ID_ECDH_P521 => {
            return if private != 0 { BCRYPT_ECDH_PRIVATE_P521_MAGIC } else { BCRYPT_ECDH_PUBLIC_P521_MAGIC } as DWORD;
        }
        ALG_ID_ECDSA => {
            return if private != 0 { BCRYPT_ECDSA_PRIVATE_GENERIC_MAGIC } else { BCRYPT_ECDSA_PUBLIC_GENERIC_MAGIC } as DWORD;
        }
        ALG_ID_ECDSA_P256 => {
            return if private != 0 { BCRYPT_ECDSA_PRIVATE_P256_MAGIC } else { BCRYPT_ECDSA_PUBLIC_P256_MAGIC } as DWORD;
        }
        ALG_ID_ECDSA_P384 => {
            return if private != 0 { BCRYPT_ECDSA_PRIVATE_P384_MAGIC } else { BCRYPT_ECDSA_PUBLIC_P384_MAGIC } as DWORD;
        }
        ALG_ID_ECDSA_P521 => {
            return if private != 0 { BCRYPT_ECDSA_PRIVATE_P521_MAGIC } else { BCRYPT_ECDSA_PUBLIC_P521_MAGIC } as DWORD;
        }
        _ => {
            WINE_FIXME!("unhandled algorithm %u\n", alg as ::core::ffi::c_uint);
            return 0;
        }
    }
}

unsafe extern "C" fn export_ecc_key(
    key: *const key,
    output: *mut UCHAR,
    output_len: ULONG,
    flags: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let blob: *mut BCRYPT_ECCKEY_BLOB = output as *mut BCRYPT_ECCKEY_BLOB;
    let mut pub_size: UINT32 = SymCryptEckeySizeofPublicKey(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PCSYMCRYPT_ECKEY,
        SYMCRYPT_ECPOINT_FORMAT_XY,
    );
    let mut priv_size: UINT32 = 0;
    let pub_ptr: *mut UCHAR = blob.offset(1 as isize) as *mut UCHAR;
    let mut priv_ptr: *mut UCHAR = core::ptr::null_mut();
    let mut size: ULONG;
    let key_size: ULONG = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen);

    size = (core::mem::size_of::<BCRYPT_ECCKEY_BLOB>() as ULONG)
        .wrapping_add(key_size.wrapping_mul(2));
    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        if (*key).flags & KEY_FLAG_PRIVATE == 0 {
            return STATUS_INVALID_PARAMETER;
        }
        priv_size = SymCryptEckeySizeofPrivateKey((*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PCSYMCRYPT_ECKEY);
        priv_ptr = pub_ptr.offset(key_size.wrapping_mul(2) as isize);
        size = size.wrapping_add(key_size);
    }
    if output_len < size || output.is_null() {
        *ret_len = size;
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    (*blob).dwMagic = get_ecc_magic(
        (*key).alg_id,
        (flags & KEY_EXPORT_FLAG_PRIVATE) as BOOL,
    ) as ULONG;
    (*blob).cbKey = key_size;

    if SymCryptEckeyGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PCSYMCRYPT_ECKEY,
        priv_ptr as PBYTE,
        priv_size as SIZE_T,
        pub_ptr as PBYTE,
        pub_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        SYMCRYPT_ECPOINT_FORMAT_XY,
        0,
    ) as u64 != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    *ret_len = size;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn export_dsa_key(
    key: *const key,
    output: *mut UCHAR,
    output_len: ULONG,
    flags: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let blob: *mut BCRYPT_DSA_KEY_BLOB = output as *mut BCRYPT_DSA_KEY_BLOB;
    let key_size: UINT32 = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) as UINT32;
    let mut priv_size: UINT32 = 0;
    let mut prime: *mut UCHAR = core::ptr::null_mut();
    let mut generator: *mut UCHAR;
    let mut pub_0: *mut UCHAR;
    let mut priv_0: *mut UCHAR = core::ptr::null_mut();
    let mut size: ULONG;

    size = (core::mem::size_of::<BCRYPT_DSA_KEY_BLOB>() as usize)
        .wrapping_add(key_size.wrapping_mul(3) as usize) as ULONG;
    if flags & KEY_EXPORT_FLAG_PRIVATE as ULONG != 0 {
        if (*key).flags & KEY_FLAG_PRIVATE as ULONG == 0 {
            return STATUS_INVALID_PARAMETER;
        }
        priv_size = 20;
        size = size.wrapping_add(priv_size as ULONG);
    }
    if output_len < size || output.is_null() {
        *ret_len = size;
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    (*blob).dwMagic = (if flags & KEY_EXPORT_FLAG_PRIVATE as ULONG != 0 {
        BCRYPT_DSA_PRIVATE_MAGIC
    } else {
        BCRYPT_DSA_PUBLIC_MAGIC
    }) as ULONG;
    (*blob).cbKey = key_size as ULONG;

    prime = blob.offset(1 as isize) as *mut UCHAR;
    generator = prime.offset(key_size as isize);

    if SymCryptDlgroupGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group as PCSYMCRYPT_DLGROUP,
        prime as PBYTE,
        key_size as SIZE_T,
        &raw mut (*blob).q as PBYTE,
        core::mem::size_of::<[UCHAR; 20]>() as SIZE_T,
        generator as PBYTE,
        key_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null_mut::<PCSYMCRYPT_HASH>(),
        &raw mut (*blob).Seed as PBYTE,
        core::mem::size_of::<[UCHAR; 20]>() as SIZE_T,
        &raw mut (*blob).Count as *mut UCHAR as PUINT32,
    ) as u64
        != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    pub_0 = generator.offset(key_size as isize);
    if flags & KEY_EXPORT_FLAG_PRIVATE as ULONG != 0 {
        priv_0 = pub_0.offset(key_size as isize);
    }

    if SymCryptDlkeyGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle as PCSYMCRYPT_DLKEY,
        priv_0 as PBYTE,
        priv_size as SIZE_T,
        pub_0 as PBYTE,
        key_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
    ) as u64
        != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    *ret_len = size;
    STATUS_SUCCESS
}

unsafe extern "C" fn export_legacy_dsa_key(key: *const key, output: *mut UCHAR, output_len: ULONG, flags: ULONG, ret_len: *mut ULONG) -> NTSTATUS {
    let hdr: *mut BLOBHEADER = output as *mut BLOBHEADER;
    let dsskey: *mut DSSPUBKEY = hdr.offset(1 as isize) as *mut DSSPUBKEY;
    let mut key_size: UINT32 = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) as UINT32;
    let mut pub_size: UINT32 = 0;
    let mut priv_size: UINT32 = 0;
    let mut prime_p: *mut UCHAR = core::ptr::null_mut();
    let mut prime_q: *mut UCHAR = core::ptr::null_mut();
    let mut generator: *mut UCHAR = core::ptr::null_mut();
    let mut pub_0: *mut UCHAR = core::ptr::null_mut();
    let mut priv_0: *mut UCHAR = core::ptr::null_mut();
    let mut seed: *mut UCHAR = core::ptr::null_mut();
    let mut count: *mut UCHAR = core::ptr::null_mut();
    let mut size: ULONG;

    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 && (*key).flags & KEY_FLAG_PRIVATE == 0 {
        return STATUS_INVALID_PARAMETER;
    }

    size = (core::mem::size_of::<BLOBHEADER>() as usize)
        .wrapping_add(core::mem::size_of::<DSSPUBKEY>() as usize)
        .wrapping_add((key_size as usize).wrapping_mul(2 as usize))
        .wrapping_add(20 as usize)
        .wrapping_add(20 as usize)
        .wrapping_add(20 as usize)
        .wrapping_add(4 as usize) as ULONG;
    if output_len < size || output.is_null() {
        *ret_len = size;
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    (*hdr).bType = (if flags & KEY_EXPORT_FLAG_PRIVATE != 0 { PRIVATEKEYBLOB } else { PUBLICKEYBLOB }) as BYTE;
    (*hdr).bVersion = 2 as BYTE;
    (*hdr).reserved = 0 as WORD;
    (*hdr).aiKeyAlg = CALG_DSS_SIGN as ALG_ID;

    (*dsskey).magic = (if flags & KEY_EXPORT_FLAG_PRIVATE != 0 { MAGIC_DSS2 } else { MAGIC_DSS1 }) as DWORD;
    (*dsskey).bitlen = (*key).__bindgen_anon_1.a.bitlen as DWORD;

    prime_p = dsskey.offset(1 as isize) as *mut UCHAR;
    prime_q = prime_p.offset(key_size as isize);
    generator = prime_q.offset(20 as isize);
    seed = generator.offset(key_size as isize).offset(20 as isize);
    count = seed.offset(20 as isize);

    if SymCryptDlgroupGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
        prime_p as PBYTE,
        key_size as SIZE_T,
        prime_q as PBYTE,
        20 as SIZE_T,
        generator as PBYTE,
        key_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        core::ptr::null_mut(),
        seed as PBYTE,
        20 as SIZE_T,
        count as *mut UINT32,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        priv_0 = generator.offset(key_size as isize);
        priv_size = 20;
    } else {
        pub_0 = generator.offset(key_size as isize);
        pub_size = 20;
    }

    if SymCryptDlkeyGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
        priv_0 as PBYTE,
        priv_size as SIZE_T,
        pub_0 as PBYTE,
        pub_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        0,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    *ret_len = size;
    return STATUS_SUCCESS;
}
unsafe extern "C" fn export_dh_key(
    key: *const key,
    output: *mut UCHAR,
    output_len: ULONG,
    flags: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let blob: *mut BCRYPT_DH_KEY_BLOB = output as *mut BCRYPT_DH_KEY_BLOB;
    let mut modulus: *mut UCHAR = core::ptr::null_mut();
    let mut generator: *mut UCHAR;
    let mut pub_: *mut UCHAR;
    let mut priv_: *mut UCHAR = core::ptr::null_mut();
    let mut size: ULONG;
    let mut priv_size: ULONG = 0;
    let key_size: ULONG = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen);

    size = (core::mem::size_of::<BCRYPT_DH_KEY_BLOB>() as ULONG)
        .wrapping_add(key_size.wrapping_mul(3));
    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        if (*key).flags & KEY_FLAG_PRIVATE == 0 {
            return STATUS_INVALID_PARAMETER;
        }
        priv_size = key_size;
        size = size.wrapping_add(key_size);
    }
    if output_len < size || output.is_null() {
        *ret_len = size;
        if !output.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }

    (*blob).dwMagic = if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        BCRYPT_DH_PRIVATE_MAGIC
    } else {
        BCRYPT_DH_PUBLIC_MAGIC
    };
    (*blob).cbKey = key_size;

    modulus = blob.add(1) as *mut UCHAR;
    generator = modulus.add(key_size as usize);

    if SymCryptDlgroupGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
        modulus,
        (key_size) as SIZE_T,
        core::ptr::null_mut(),
        0,
        generator,
        (key_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    pub_ = generator.add(key_size as usize);
    if flags & KEY_EXPORT_FLAG_PRIVATE != 0 {
        priv_ = pub_.add(key_size as usize);
    }

    if SymCryptDlkeyGetValue(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
        priv_,
        (priv_size) as SIZE_T,
        pub_,
        (key_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    *ret_len = size;
    STATUS_SUCCESS
}

unsafe extern "C" fn export_asymmetric_key(key: *const key, type_: *const WCHAR, output: *mut UCHAR, output_len: ULONG, ret_len: *mut ULONG) -> NTSTATUS {
    if (*key).flags & KEY_FLAG_FINALIZED == 0 {
        return STATUS_INVALID_HANDLE;
    }

    if wcscmp(type_ as *const wchar_t, (BCRYPT_ECCPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_ecc_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_ECCPUBLIC_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_ecc_key(key, output, output_len, 0, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DSA_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_dsa_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DSA_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_dsa_key(key, output, output_len, 0, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DH_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_dh_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DH_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_dh_key(key, output, output_len, 0, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_RSAPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_rsa_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_RSAFULLPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_rsa_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE | KEY_EXPORT_FLAG_RSA_FULL, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_RSAPUBLIC_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_rsa_key(key, output, output_len, 0, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (LEGACY_DSA_V2_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_legacy_dsa_key(key, output, output_len, KEY_EXPORT_FLAG_PRIVATE, ret_len);
    } else if wcscmp(type_ as *const wchar_t, (LEGACY_DSA_V2_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0 {
        return export_legacy_dsa_key(key, output, output_len, 0, ret_len);
    }

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptExportKey(export_key_handle: BCRYPT_KEY_HANDLE, encrypt_key_handle: BCRYPT_KEY_HANDLE, type_: *const WCHAR, output: *mut UCHAR, output_len: ULONG, size: *mut ULONG, flags: ULONG) -> NTSTATUS {
    let mut key: *const key = get_key_object(export_key_handle);
    let mut encrypt_key: *const key = core::ptr::null::<key>();

    if key.is_null() { return STATUS_INVALID_HANDLE; }
    if type_.is_null() || size.is_null() { return STATUS_INVALID_PARAMETER; }
    if !encrypt_key_handle.is_null() && {
        encrypt_key = get_key_object(encrypt_key_handle);
        encrypt_key.is_null()
    } {
        return STATUS_INVALID_HANDLE;
    }

    if is_symmetric_key(key) != 0 {
        return export_symmetric_key(key, encrypt_key, type_, output, output_len, size);
    }
    return export_asymmetric_key(key, type_, output, output_len, size);
}

unsafe extern "C" fn alloc_rsa_key(key: *mut key, bitlen: ULONG) -> NTSTATUS {
    let mut params: SYMCRYPT_RSA_PARAMS = core::mem::zeroed();

    params.version = 1;
    params.nBitsOfModulus = bitlen;
    params.nPrimes = if (*key).flags & KEY_FLAG_PRIVATE != 0 { 2 } else { 0 };
    params.nPubExp = 1;
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle = SymCryptRsakeyAllocate(&mut params, 0) as *mut SYMCRYPT_RSAKEY;
    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle.is_null() {
        return STATUS_NO_MEMORY;
    }

    (*key).__bindgen_anon_1.a.bitlen = bitlen;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn import_rsa_key(
    alg: alg_id,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let blob: *const BCRYPT_RSAKEY_BLOB = input as *const BCRYPT_RSAKEY_BLOB;
    let mut mod_0: *const UCHAR = core::ptr::null::<UCHAR>();
    let mut primes: [*const UCHAR; 2] = [core::ptr::null::<UCHAR>(); 2];
    // C: `(const UCHAR *)(blob + 1)` -- step past the whole BCRYPT_RSAKEY_BLOB, THEN cast.
    let exp: *const UCHAR = blob.add(1) as *const UCHAR;
    let mut primes_sizes: [SIZE_T; 2] = [0; 2];
    let mut exp64: UINT64 = 0;
    let mut key_flags: ULONG = 0;
    let mut set_flags: ULONG = SYMCRYPT_FLAG_KEY_NO_FIPS;
    let mut size: ULONG;
    let mut i: ULONG;
    let mut num_primes: ULONG = 0;
    let mut status: NTSTATUS;
    let mut key: *mut key = core::ptr::null_mut();

    if (input_len as usize) < core::mem::size_of::<BCRYPT_RSAKEY_BLOB>() {
        return STATUS_INVALID_PARAMETER;
    }

    if alg as core::ffi::c_uint != ALG_ID_RSA as core::ffi::c_uint
        && alg as core::ffi::c_uint != ALG_ID_RSA_SIGN as core::ffi::c_uint
    {
        return STATUS_NOT_SUPPORTED;
    }
    if (*blob).Magic == BCRYPT_RSAPRIVATE_MAGIC || (*blob).Magic == BCRYPT_RSAFULLPRIVATE_MAGIC {
        key_flags = KEY_FLAG_PRIVATE;
    } else if (*blob).Magic != BCRYPT_RSAPUBLIC_MAGIC {
        return STATUS_NOT_SUPPORTED;
    }

    if (*blob).cbPublicExp as usize > core::mem::size_of::<UINT64>() {
        return NTE_BAD_DATA;
    }
    i = 0;
    while i < (*blob).cbPublicExp {
        exp64 = exp64.wrapping_add(
            ((*exp.add(i as usize) as core::ffi::c_int)
                << (((*blob).cbPublicExp.wrapping_sub(i).wrapping_sub(1))
                    .wrapping_mul(8))) as UINT64,
        );
        i = i.wrapping_add(1);
    }
    if exp64 == 1 {
        return STATUS_INVALID_PARAMETER;
    }

    size = (core::mem::size_of::<BCRYPT_RSAKEY_BLOB>())
        .wrapping_add((*blob).cbPublicExp as usize)
        .wrapping_add((*blob).cbModulus as usize) as ULONG;
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        size = size.wrapping_add((*blob).cbPrime1.wrapping_add((*blob).cbPrime2));
    }
    if (*blob).Magic == BCRYPT_RSAFULLPRIVATE_MAGIC {
        size = size.wrapping_add(
            (*blob)
                .cbPrime1
                .wrapping_mul(2)
                .wrapping_add((*blob).cbPrime2)
                .wrapping_add((*blob).cbModulus),
        );
    }
    if size != input_len {
        return NTE_BAD_DATA;
    }

    status = alloc_key(alg, key_flags, &raw mut key);
    if status != 0 || {
        status = alloc_rsa_key(key, (*blob).cbModulus.wrapping_mul(8));
        status != 0
    } {
        destroy_key(key);
        return status;
    }

    if alg as core::ffi::c_uint == ALG_ID_RSA as core::ffi::c_uint {
        set_flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT | SYMCRYPT_FLAG_RSAKEY_SIGN;
    } else if alg as core::ffi::c_uint == ALG_ID_RSA_SIGN as core::ffi::c_uint {
        set_flags |= SYMCRYPT_FLAG_RSAKEY_SIGN;
    }

    mod_0 = exp.add((*blob).cbPublicExp as usize);

    if key_flags & KEY_FLAG_PRIVATE != 0 {
        num_primes = 2;

        primes[0] = mod_0.add((*blob).cbModulus as usize);
        primes[1] = primes[0].add((*blob).cbPrime1 as usize);

        primes_sizes[0] = (*blob).cbPrime1 as SIZE_T;
        primes_sizes[1] = (*blob).cbPrime2 as SIZE_T;
    }

    if SymCryptRsakeySetValue(
        mod_0,
        (*blob).cbModulus as SIZE_T,
        &raw mut exp64,
        1,
        &raw mut primes as *mut PCBYTE,
        &raw mut primes_sizes as *mut SIZE_T,
        num_primes,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        set_flags,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    *ret_key = key;
    STATUS_SUCCESS
}

unsafe extern "C" fn import_legacy_rsa_key(
    alg: alg_id,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let hdr: *const BLOBHEADER = input as *const BLOBHEADER;
    let rsakey: *const RSAPUBKEY = hdr.offset(1 as isize) as *const RSAPUBKEY;
    let mut mod_: *const UCHAR = core::ptr::null();
    let mut primes: [*const UCHAR; 2] = [core::ptr::null(); 2];
    let mut primes_sizes: [SIZE_T; 2] = [0; 2];
    let mut exp64: UINT64 = 0;
    let mut key_size: ULONG = 0;
    let mut key_flags: ULONG = 0;
    let mut set_flags: ULONG = SYMCRYPT_FLAG_KEY_NO_FIPS;
    let mut size: ULONG = 0;
    let mut num_primes: ULONG = 0;
    let mut status: NTSTATUS;
    let mut key: *mut key = core::ptr::null_mut();

    if alg != ALG_ID_RSA && alg != ALG_ID_RSA_SIGN {
        return STATUS_NOT_SUPPORTED;
    }
    if (input_len as usize) < core::mem::size_of::<BLOBHEADER>() {
        return STATUS_INVALID_PARAMETER;
    }

    if (*hdr).bType == (PRIVATEKEYBLOB as u8) {
        key_flags |= KEY_FLAG_PRIVATE;
    } else if (*hdr).bType != (PUBLICKEYBLOB as u8) {
        return STATUS_NOT_SUPPORTED;
    }
    if (*hdr).bVersion != 2
        || ((*hdr).aiKeyAlg != CALG_RSA_KEYX && (*hdr).aiKeyAlg != CALG_RSA_SIGN)
    {
        return STATUS_NOT_SUPPORTED;
    }

    size = (core::mem::size_of::<BLOBHEADER>() + core::mem::size_of::<RSAPUBKEY>()) as ULONG;
    if input_len < size || (*rsakey).bitlen & 0xf != 0 {
        return STATUS_INVALID_PARAMETER;
    }

    key_size = len_from_bitlen((*rsakey).bitlen);
    size += key_size;
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        size += key_size; /* prime1 + prime2 */
    }
    if input_len < size || (*rsakey).pubexp == 1 {
        return STATUS_INVALID_PARAMETER;
    }

    status = alloc_key(alg, key_flags, &mut key);
    if status != 0 || { status = alloc_rsa_key(key, (*rsakey).bitlen); status != 0 } {
        destroy_key(key);
        return status;
    }

    if alg == ALG_ID_RSA {
        set_flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT | SYMCRYPT_FLAG_RSAKEY_SIGN;
    } else if alg == ALG_ID_RSA_SIGN {
        set_flags |= SYMCRYPT_FLAG_RSAKEY_SIGN;
    }

    exp64 = (*rsakey).pubexp as UINT64;
    mod_ = rsakey.offset(1 as isize) as *const UCHAR;
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        num_primes = 2;

        primes[0] = mod_.offset(key_size as isize);
        primes[1] = primes[0].offset((key_size / 2) as isize);

        primes_sizes[0] = (key_size / 2) as SIZE_T;
        primes_sizes[1] = (key_size / 2) as SIZE_T;
    }

    if SymCryptRsakeySetValue(
        mod_,
        (key_size) as SIZE_T,
        &mut exp64,
        1,
        primes.as_mut_ptr(),
        primes_sizes.as_mut_ptr(),
        num_primes,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        set_flags,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    *ret_key = key;
    STATUS_SUCCESS
}

unsafe extern "C" fn get_ecc_blob_curve(
    alg: alg_id,
    blob: *const BCRYPT_ECCKEY_BLOB,
    size: *mut ULONG,
    flags: *mut ULONG,
) -> ecc_curve_id {
    let mut curve_id: ecc_curve_id = 0;

    *flags = 0;
    *size = (*blob).cbKey;

    match alg {
        ALG_ID_ECDH => {
            if (*blob).dwMagic == BCRYPT_ECDH_PRIVATE_GENERIC_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDH_PUBLIC_GENERIC_MAGIC {
                return ECC_CURVE_NONE;
            }
        }

        ALG_ID_ECDH_P256 => {
            if (*blob).dwMagic == BCRYPT_ECDH_PRIVATE_P256_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDH_PUBLIC_P256_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P256R1;
            *size = 32;
        }

        ALG_ID_ECDH_P384 => {
            if (*blob).dwMagic == BCRYPT_ECDH_PRIVATE_P384_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDH_PUBLIC_P384_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P384R1;
            *size = 48;
        }

        ALG_ID_ECDH_P521 => {
            if (*blob).dwMagic == BCRYPT_ECDH_PRIVATE_P521_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDH_PUBLIC_P521_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P521R1;
            *size = 66;
        }

        ALG_ID_ECDSA => {
            if (*blob).dwMagic == BCRYPT_ECDSA_PRIVATE_GENERIC_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDSA_PUBLIC_GENERIC_MAGIC {
                return ECC_CURVE_NONE;
            }
        }

        ALG_ID_ECDSA_P256 => {
            if (*blob).dwMagic == BCRYPT_ECDSA_PRIVATE_P256_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDSA_PUBLIC_P256_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P256R1;
            *size = 32;
        }

        ALG_ID_ECDSA_P384 => {
            if (*blob).dwMagic == BCRYPT_ECDSA_PRIVATE_P384_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDSA_PUBLIC_P384_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P384R1;
            *size = 48;
        }

        ALG_ID_ECDSA_P521 => {
            if (*blob).dwMagic == BCRYPT_ECDSA_PRIVATE_P521_MAGIC {
                *flags = KEY_FLAG_PRIVATE;
            } else if (*blob).dwMagic != BCRYPT_ECDSA_PUBLIC_P521_MAGIC {
                return ECC_CURVE_INVALID;
            }
            curve_id = ECC_CURVE_P521R1;
            *size = 66;
        }

        _ => {
            ERR!("unhandled algorithm %u\n", alg);
            return ECC_CURVE_INVALID;
        }
    }
    return curve_id;
}

unsafe extern "C" fn get_ecc_import_flags(alg: alg_id) -> UINT32 {
    let mut flags: UINT32 = SYMCRYPT_FLAG_KEY_NO_FIPS | SYMCRYPT_FLAG_KEY_MINIMAL_VALIDATION;

    match alg {
        ALG_ID_ECDH
        | ALG_ID_ECDH_P256
        | ALG_ID_ECDH_P384
        | ALG_ID_ECDH_P521 => {
            flags |= SYMCRYPT_FLAG_ECKEY_ECDH;
        }

        ALG_ID_ECDSA
        | ALG_ID_ECDSA_P256
        | ALG_ID_ECDSA_P384
        | ALG_ID_ECDSA_P521 => {
            flags |= SYMCRYPT_FLAG_ECKEY_ECDSA;
        }

        _ => {
            FIXME!("unhandled algorithm %u\n", alg as UINT32);
        }
    }
    return flags;
}

unsafe extern "C" fn alloc_ecc_curve(curve_id: ecc_curve_id) -> *mut SYMCRYPT_ECURVE {
    let params: *const SYMCRYPT_ECURVE_PARAMS;

    match curve_id as i32 {
        ECC_CURVE_25519 => {
            params = SymCryptEcurveParamsCurve25519 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        ECC_CURVE_BRAINPOOLP256R1 => {
            params = SymCryptEcurveParamsBrainpoolP256r1 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        ECC_CURVE_BRAINPOOLP384R1 => {
            params = SymCryptEcurveParamsBrainpoolP384r1 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        ECC_CURVE_P256R1 => {
            params = SymCryptEcurveParamsNistP256 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        ECC_CURVE_P384R1 => {
            params = SymCryptEcurveParamsNistP384 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        ECC_CURVE_P521R1 => {
            params = SymCryptEcurveParamsNistP521 as *const SYMCRYPT_ECURVE_PARAMS;
        }
        _ => {
            FIXME!("unhandled curve %u\n", curve_id as u32);
            return core::ptr::null_mut();
        }
    }
    return SymCryptEcurveAllocate(params as PCSYMCRYPT_ECURVE_PARAMS, 0)
        as *mut SYMCRYPT_ECURVE;
}

unsafe extern "C" fn curve_strength(curve_id: ecc_curve_id) -> ULONG {
    match curve_id {
        ECC_CURVE_25519 => { return 253; }
        ECC_CURVE_BRAINPOOLP256R1 | ECC_CURVE_P256R1 => { return 256; }
        ECC_CURVE_BRAINPOOLP384R1 | ECC_CURVE_P384R1 => { return 384; }
        ECC_CURVE_P521R1 => { return 521; }
        _ => {
            FIXME!("unsupported curve %u\n", curve_id as ::core::ffi::c_int);
            return 0;
        }
    }
}

unsafe extern "C" fn alloc_ecc_key(key: *mut key, curve_id: ecc_curve_id) -> NTSTATUS {
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve = alloc_ecc_curve(curve_id);
    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve.is_null() {
        return STATUS_NO_MEMORY;
    }
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle = SymCryptEckeyAllocate((*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve as PCSYMCRYPT_ECURVE) as *mut SYMCRYPT_ECKEY;
    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle.is_null() {
        return STATUS_NO_MEMORY;
    }
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id = curve_id;
    (*key).__bindgen_anon_1.a.bitlen = curve_strength(curve_id);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn import_ecc_key(alg: alg_id, curve: ecc_curve_id, input: *const UCHAR, input_len: ULONG, ret_key: *mut *mut key) -> NTSTATUS {
    let blob: *const BCRYPT_ECCKEY_BLOB = input as *const BCRYPT_ECCKEY_BLOB;
    let mut pub_size: UINT32 = 0;
    let mut priv_size: UINT32 = 0;
    let set_flags: UINT32 = get_ecc_import_flags(alg);
    let mut size: ULONG = 0;
    let mut key_size: ULONG = 0;
    let mut key_flags: ULONG = 0;
    let pub_: *const UCHAR = blob.offset(1 as isize) as *const UCHAR;
    let mut priv_: *const UCHAR = core::ptr::null();
    let mut blob_curve: ecc_curve_id;
    let mut status: NTSTATUS;
    let mut key: *mut key = core::ptr::null_mut();

    if (input_len as usize) < core::mem::size_of::<BCRYPT_ECCKEY_BLOB>() {
        return STATUS_INVALID_PARAMETER;
    }
    blob_curve = get_ecc_blob_curve(alg, blob, &mut key_size, &mut key_flags);
    if blob_curve as u64 == 0 {
        blob_curve = curve;
    }
    if blob_curve as ::core::ffi::c_int == ECC_CURVE_INVALID as ::core::ffi::c_int {
        return STATUS_INVALID_PARAMETER;
    }

    size = (core::mem::size_of::<BCRYPT_ECCKEY_BLOB>() as usize)
        .wrapping_add((*blob).cbKey.wrapping_mul(2 as ULONG) as usize) as ULONG;
    if key_flags & KEY_FLAG_PRIVATE as ULONG != 0 {
        priv_ = pub_.offset((*blob).cbKey.wrapping_mul(2 as ULONG) as isize);
        size = size.wrapping_add((*blob).cbKey);
    }
    if (*blob).cbKey != key_size || input_len != size {
        return STATUS_INVALID_PARAMETER;
    }

    status = alloc_key(alg, key_flags, &mut key);
    if status != 0 || {
        status = alloc_ecc_key(key, curve);
        status != 0
    } {
        destroy_key(key);
        return status;
    }

    pub_size = SymCryptEckeySizeofPublicKey(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PCSYMCRYPT_ECKEY,
        SYMCRYPT_ECPOINT_FORMAT_XY,
    );
    if key_flags & KEY_FLAG_PRIVATE as ULONG != 0 {
        priv_size = SymCryptEckeySizeofPrivateKey(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PCSYMCRYPT_ECKEY,
        );
    }

    if SymCryptEckeySetValue(
        priv_ as PCBYTE,
        priv_size as SIZE_T,
        pub_ as PCBYTE,
        pub_size as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        SYMCRYPT_ECPOINT_FORMAT_XY,
        set_flags,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle as PSYMCRYPT_ECKEY,
    ) as u64 != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    *ret_key = key;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn alloc_dsa_key(key: *mut key, bitlen: ULONG) -> NTSTATUS {
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group = SymCryptDlgroupAllocate(bitlen as UINT32, 0) as *mut SYMCRYPT_DLGROUP;
    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
        return STATUS_NO_MEMORY;
    }
    (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle = SymCryptDlkeyAllocate((*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group as PCSYMCRYPT_DLGROUP) as *mut SYMCRYPT_DLKEY;
    if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle.is_null() {
        return STATUS_NO_MEMORY;
    }
    (*key).__bindgen_anon_1.a.bitlen = bitlen;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn import_dsa_key(
    alg: alg_id,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let blob: *const BCRYPT_DSA_KEY_BLOB = input as *const BCRYPT_DSA_KEY_BLOB;
    let mut size: ULONG;
    let mut count: ULONG;
    let mut priv_size: ULONG = 0;
    let mut key_flags: ULONG = 0;
    let mut set_flags: ULONG = SYMCRYPT_FLAG_KEY_NO_FIPS | SYMCRYPT_FLAG_DLKEY_DSA;
    let mut prime: *const UCHAR;
    let mut generator: *const UCHAR;
    let mut pub_: *const UCHAR;
    let mut priv_: *const UCHAR = core::ptr::null();
    let mut key: *mut key = core::ptr::null_mut();
    let mut status: NTSTATUS;

    if (input_len as usize) < core::mem::size_of::<BCRYPT_DSA_KEY_BLOB>() {
        return STATUS_INVALID_PARAMETER;
    }

    if alg != ALG_ID_DSA {
        return STATUS_NOT_SUPPORTED;
    }
    if (*blob).dwMagic == BCRYPT_DSA_PRIVATE_MAGIC {
        key_flags = KEY_FLAG_PRIVATE;
    } else if (*blob).dwMagic != BCRYPT_DSA_PUBLIC_MAGIC {
        return STATUS_NOT_SUPPORTED;
    }

    size = (core::mem::size_of::<BCRYPT_DSA_KEY_BLOB>())
        .wrapping_add((*blob).cbKey.wrapping_mul(3) as usize) as ULONG;
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        size = size.wrapping_add(20);
    }
    if input_len != size {
        return STATUS_INVALID_PARAMETER;
    }

    status = alloc_key(alg, key_flags, &raw mut key);
    if status != 0 || {
        status = alloc_dsa_key(key, (*blob).cbKey.wrapping_mul(8));
        status != 0
    } {
        destroy_key(key);
        return status;
    }

    prime = blob.offset(1 as isize) as *const UCHAR;
    generator = prime.offset((*blob).cbKey as isize);
    count = *(&raw const (*blob).Count as *const UCHAR as *mut UINT32) as ULONG;

    if SymCryptDlgroupSetValue(
        prime as PCBYTE,
        (*blob).cbKey as SIZE_T,
        &raw const (*blob).q as PCBYTE,
        core::mem::size_of::<[UCHAR; 20]>() as SIZE_T,
        generator as PCBYTE,
        (*blob).cbKey as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null::<SYMCRYPT_HASH>(),
        &raw const (*blob).Seed as PCBYTE,
        core::mem::size_of::<[UCHAR; 20]>() as SIZE_T,
        count as UINT32,
        SYMCRYPT_DLGROUP_FIPS_NONE,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group as PSYMCRYPT_DLGROUP,
    ) as u64
        != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    pub_ = generator.offset((*blob).cbKey as isize);
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        priv_ = pub_.offset((*blob).cbKey as isize);
        priv_size = 20;
    }

    if alg == ALG_ID_DH {
        set_flags |= SYMCRYPT_FLAG_DLKEY_DH;
    } else if alg == ALG_ID_DSA {
        set_flags |= SYMCRYPT_FLAG_DLKEY_DSA;
    }

    if SymCryptDlkeySetValue(
        priv_ as PCBYTE,
        priv_size as SIZE_T,
        pub_ as PCBYTE,
        (*blob).cbKey as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        set_flags as UINT32,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle as PSYMCRYPT_DLKEY,
    ) as u64
        != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    memcpy(
        &raw mut (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.seed as *mut UCHAR as *mut core::ffi::c_void,
        &raw const (*blob).Seed as *const UCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[UCHAR; 20]>() as usize,
    );
    memcpy(
        &raw mut (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.count as *mut core::ffi::c_void,
        &raw const (*blob).Count as *const UCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[UCHAR; 4]>() as usize,
    );

    *ret_key = key;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn import_legacy_dsa_key(
    alg: alg_id,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let hdr: *const BLOBHEADER = input as *const BLOBHEADER;
    let dsskey: *const DSSPUBKEY = hdr.offset(1 as isize) as *const DSSPUBKEY;
    let mut priv_size: UINT32 = 0;
    let mut pub_size: UINT32 = 0;
    let set_flags: UINT32 = SYMCRYPT_FLAG_KEY_NO_FIPS | SYMCRYPT_FLAG_DLKEY_DSA;
    let mut prime_p: *const UCHAR;
    let mut prime_q: *const UCHAR;
    let mut generator: *const UCHAR;
    let mut pub_: *const UCHAR = core::ptr::null();
    let mut priv_: *const UCHAR = core::ptr::null();
    let mut seed: *const UCHAR;
    let mut count: *const UCHAR;
    let mut size: ULONG;
    let mut key_size: ULONG;
    let mut key_flags: ULONG = 0;
    let mut key: *mut key = core::ptr::null_mut();
    let mut status: NTSTATUS;

    if alg != ALG_ID_DSA {
        return STATUS_NOT_SUPPORTED;
    }
    if (input_len as usize) < core::mem::size_of::<BLOBHEADER>() {
        return STATUS_INVALID_PARAMETER;
    }

    if (*hdr).bType as i32 == (PRIVATEKEYBLOB as i32) {
        key_flags |= KEY_FLAG_PRIVATE;
    } else if (*hdr).bType as i32 != (PUBLICKEYBLOB as i32) {
        return STATUS_NOT_SUPPORTED;
    }
    if (*hdr).bVersion as i32 != 2 || (*hdr).aiKeyAlg != CALG_DSS_SIGN {
        return STATUS_NOT_SUPPORTED;
    }

    size = (core::mem::size_of::<BLOBHEADER>() + core::mem::size_of::<DSSPUBKEY>()) as ULONG;
    if input_len < size || (*dsskey).bitlen & 0xf != 0 {
        return STATUS_INVALID_PARAMETER;
    }

    key_size = len_from_bitlen((*dsskey).bitlen);
    size += key_size * 2
        + 20 /* q */
        + 20 /* x or y */
        + 20 /* seed */
        + 4 /* count */;
    if input_len != size {
        return STATUS_INVALID_PARAMETER;
    }

    status = alloc_key(alg, key_flags, &mut key);
    if status != 0 || {
        status = alloc_dsa_key(key, (*dsskey).bitlen);
        status != 0
    } {
        destroy_key(key);
        return status;
    }

    prime_p = (dsskey.offset(1 as isize)) as *const UCHAR;
    prime_q = prime_p.offset(key_size as isize);
    generator = prime_q.offset(20 as isize);
    seed = generator.offset(key_size as isize).offset(20 as isize);
    count = seed.offset(20 as isize);

    if SymCryptDlgroupSetValue(
        prime_p,
        (key_size) as SIZE_T,
        prime_q,
        20,
        generator,
        (key_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        core::ptr::null(),
        seed,
        20,
        *(count as *const UINT32),
        SYMCRYPT_DLGROUP_FIPS_NONE,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    if key_flags & KEY_FLAG_PRIVATE != 0 {
        priv_ = generator.offset(key_size as isize);
        priv_size = 20;
    } else {
        pub_ = generator.offset(key_size as isize);
        pub_size = 20;
    }

    if SymCryptDlkeySetValue(
        priv_,
        (priv_size) as SIZE_T,
        pub_,
        (pub_size) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        set_flags,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    memcpy(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.seed.as_mut_ptr() as *mut core::ffi::c_void,
        seed as *const core::ffi::c_void,
        20,
    );

    *ret_key = key;
    return STATUS_SUCCESS;
}
unsafe extern "C" fn import_dh_key(
    alg: alg_id,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let blob: *const BCRYPT_DH_KEY_BLOB = input as *const BCRYPT_DH_KEY_BLOB;
    let mut size: ULONG;
    let mut priv_size: ULONG = 0;
    let mut key_flags: ULONG = 0;
    let set_flags: ULONG = SYMCRYPT_FLAG_KEY_NO_FIPS | SYMCRYPT_FLAG_DLKEY_DH;
    let mut modulus: *const UCHAR;
    let mut generator: *const UCHAR;
    let mut pubk: *const UCHAR;
    let mut priv_: *const UCHAR = core::ptr::null();
    let mut key: *mut key = core::ptr::null_mut();
    let mut status: NTSTATUS;

    if (input_len as usize) < core::mem::size_of::<BCRYPT_DH_KEY_BLOB>() {
        return STATUS_INVALID_PARAMETER;
    }

    if alg != ALG_ID_DH {
        return STATUS_NOT_SUPPORTED;
    }
    if (*blob).dwMagic == BCRYPT_DH_PRIVATE_MAGIC {
        key_flags = KEY_FLAG_PRIVATE;
    } else if (*blob).dwMagic != BCRYPT_DH_PUBLIC_MAGIC {
        return STATUS_NOT_SUPPORTED;
    }

    size = (core::mem::size_of::<BCRYPT_DH_KEY_BLOB>() as ULONG)
        .wrapping_add((*blob).cbKey.wrapping_mul(3));
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        size = size.wrapping_add((*blob).cbKey);
    }
    if input_len != size {
        return STATUS_INVALID_PARAMETER;
    }

    status = alloc_key(alg, key_flags, &mut key);
    if status == 0 {
        status = alloc_dsa_key(key, (*blob).cbKey.wrapping_mul(8));
    }
    if status != 0 {
        destroy_key(key);
        return status;
    }

    modulus = (blob.add(1)) as *const UCHAR;
    generator = modulus.add((*blob).cbKey as usize);

    if SymCryptDlgroupSetValue(
        modulus,
        ((*blob).cbKey) as SIZE_T,
        core::ptr::null(),
        0,
        generator,
        ((*blob).cbKey) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        core::ptr::null(),
        core::ptr::null(),
        0,
        0,
        SYMCRYPT_DLGROUP_FIPS_NONE,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    pubk = generator.add((*blob).cbKey as usize);
    if key_flags & KEY_FLAG_PRIVATE != 0 {
        priv_ = pubk.add((*blob).cbKey as usize);
        priv_size = (*blob).cbKey;
    }

    if SymCryptDlkeySetValue(
        priv_,
        (priv_size) as SIZE_T,
        pubk,
        ((*blob).cbKey) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        set_flags,
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
    ) != 0
    {
        destroy_key(key);
        return STATUS_INTERNAL_ERROR;
    }

    *ret_key = key;
    STATUS_SUCCESS
}

unsafe extern "C" fn import_key_pair(
    alg: *const algorithm,
    type_: *const WCHAR,
    input: *const UCHAR,
    input_len: ULONG,
    ret_key: *mut *mut key,
) -> NTSTATUS {
    let mut key: *mut key = core::ptr::null_mut::<key>();
    let mut status: NTSTATUS;
    if wcscmp(type_ as *const wchar_t, (BCRYPT_ECCPUBLIC_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (BCRYPT_ECCPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
    {
        status = import_ecc_key((*alg).id, (*alg).curve_id, input, input_len, &raw mut key);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_RSAPUBLIC_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (BCRYPT_RSAPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (BCRYPT_RSAFULLPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
    {
        status = import_rsa_key((*alg).id, input, input_len, &raw mut key);
    } else if wcscmp(type_ as *const wchar_t, (LEGACY_RSAPRIVATE_BLOB).as_ptr() as *const wchar_t) == 0 {
        status = import_legacy_rsa_key((*alg).id, input, input_len, &raw mut key);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DSA_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (BCRYPT_DSA_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
    {
        status = import_dsa_key((*alg).id, input, input_len, &raw mut key);
    } else if wcscmp(type_ as *const wchar_t, (BCRYPT_DH_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (BCRYPT_DH_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
    {
        status = import_dh_key((*alg).id, input, input_len, &raw mut key);
    } else if wcscmp(type_ as *const wchar_t, (LEGACY_DSA_V2_PRIVATE_BLOB).as_ptr() as *const wchar_t) == 0
        || wcscmp(type_ as *const wchar_t, (LEGACY_DSA_V2_PUBLIC_BLOB).as_ptr() as *const wchar_t) == 0
    {
        status = import_legacy_dsa_key((*alg).id, input, input_len, &raw mut key);
    } else {
        FIXME!("unsupported blob type %s\n", debugstr_w(type_));
        return STATUS_NOT_SUPPORTED;
    }

    if status == 0 {
        (*key).flags |= KEY_FLAG_FINALIZED;
        *ret_key = key;
    }
    return status;
}

unsafe extern "C" fn resolve_blob_type(type_: *const WCHAR, input: *const UCHAR, input_len: ULONG) -> *const WCHAR {
    let blob: *const BCRYPT_KEY_BLOB = input as *const BCRYPT_KEY_BLOB;

    if type_.is_null() {
        return core::ptr::null();
    }
    if wcscmp(type_ as *const wchar_t, (BCRYPT_PUBLIC_KEY_BLOB).as_ptr() as *const wchar_t) != 0 {
        return type_;
    }
    if (input_len as usize) < core::mem::size_of::<BCRYPT_KEY_BLOB>() {
        return core::ptr::null();
    }

    match (*blob).Magic {
        BCRYPT_ECDH_PUBLIC_P256_MAGIC | BCRYPT_ECDH_PUBLIC_P384_MAGIC | BCRYPT_ECDH_PUBLIC_P521_MAGIC | BCRYPT_ECDSA_PUBLIC_P256_MAGIC | BCRYPT_ECDSA_PUBLIC_P384_MAGIC | BCRYPT_ECDSA_PUBLIC_P521_MAGIC => {
            return (BCRYPT_ECCPUBLIC_BLOB).as_ptr();
        }
        BCRYPT_RSAPUBLIC_MAGIC => {
            return (BCRYPT_RSAPUBLIC_BLOB).as_ptr();
        }
        BCRYPT_DSA_PUBLIC_MAGIC => {
            return (BCRYPT_DSA_PUBLIC_BLOB).as_ptr();
        }
        _ => {
            FIXME!("unsupported key magic %#lx\n", (*blob).Magic);
            return core::ptr::null();
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn BCryptImportKeyPair(
    handle: BCRYPT_ALG_HANDLE,
    decrypt_key_handle: BCRYPT_KEY_HANDLE,
    type_: *const WCHAR,
    ret_handle: *mut BCRYPT_KEY_HANDLE,
    input: *mut UCHAR,
    input_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *const algorithm = get_alg_object(handle);
    let mut type_: *const WCHAR = type_;
    let mut key: *mut key = core::ptr::null_mut::<key>();
    let mut status: NTSTATUS;

    if alg.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if ret_handle.is_null() || input.is_null() || {
        type_ = resolve_blob_type(type_, input, input_len);
        type_.is_null()
    } {
        return STATUS_INVALID_PARAMETER;
    }
    if !decrypt_key_handle.is_null() {
        return STATUS_NOT_IMPLEMENTED;
    }

    status = import_key_pair(alg, type_, input, input_len, &mut key);
    if status != 0 {
        return status;
    }
    *ret_handle = key as BCRYPT_KEY_HANDLE;

    return STATUS_SUCCESS;
}

unsafe extern "C" fn curve_size(mut curve_id: ecc_curve_id) -> ULONG {
    match curve_id as ::core::ffi::c_int {
        ECC_CURVE_25519 => return 255,
        ECC_CURVE_BRAINPOOLP256R1 | ECC_CURVE_P256R1 => return 256,
        ECC_CURVE_BRAINPOOLP384R1 | ECC_CURVE_P384R1 => return 384,
        ECC_CURVE_P521R1 => return 521,
        _ => {
            WINE_FIXME!("unsupported curve %u\n", curve_id as ::core::ffi::c_int);
            return 0;
        }
    }
}

unsafe extern "C" fn generate_key_pair(alg: *const algorithm, bitlen: ULONG, flags: ULONG, ret_key: *mut *mut key) -> NTSTATUS {
    let mut status: NTSTATUS;
    let mut key: *mut key = core::ptr::null_mut::<key>();

    status = alloc_key((*alg).id, KEY_FLAG_PRIVATE, &raw mut key);
    if status != 0 {
        return status;
    }

    'sw: {
        match (*alg).id {
            ALG_ID_DH => {
                if bitlen < 512 {
                    destroy_key(key);
                    return STATUS_INVALID_PARAMETER;
                }
                (*key).__bindgen_anon_1.a.bitlen = bitlen;
                break 'sw;
            }
            ALG_ID_DSA | ALG_ID_RSA | ALG_ID_RSA_SIGN => {
                (*key).__bindgen_anon_1.a.bitlen = bitlen;
                break 'sw;
            }
            ALG_ID_ECDH
            | ALG_ID_ECDH_P256
            | ALG_ID_ECDH_P384
            | ALG_ID_ECDH_P521
            | ALG_ID_ECDSA
            | ALG_ID_ECDSA_P256
            | ALG_ID_ECDSA_P384
            | ALG_ID_ECDSA_P521 => {
                if bitlen != 0 && bitlen != curve_size((*alg).curve_id) {
                    destroy_key(key);
                    return STATUS_INVALID_PARAMETER;
                }
                (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id = (*alg).curve_id;
                (*key).__bindgen_anon_1.a.bitlen = curve_strength((*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id);
                break 'sw;
            }
            _ => {
                FIXME!("unhandled algorithm %u\n", (*alg).id);
                destroy_key(key);
                return STATUS_NOT_SUPPORTED;
            }
        }
    }

    *ret_key = key;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptGenerateKeyPair(
    handle: BCRYPT_ALG_HANDLE,
    ret_handle: *mut BCRYPT_KEY_HANDLE,
    bitlen: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *const algorithm = get_alg_object(handle);
    let mut key: *mut key = core::ptr::null_mut::<key>();
    let mut status: NTSTATUS = 0;

    if alg.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if ret_handle.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    status = generate_key_pair(alg, bitlen, flags, &raw mut key);
    if status != 0 {
        return status;
    }

    *ret_handle = key as BCRYPT_KEY_HANDLE;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn finalize_key_pair(key: *mut key) -> NTSTATUS {
    let mut flags: UINT32 = SYMCRYPT_FLAG_KEY_NO_FIPS;
    let mut status: NTSTATUS;

    match (*key).alg_id {
        ALG_ID_RSA | ALG_ID_RSA_SIGN => {
            let mut exp: UINT64 = 65537;

            if (*key).alg_id == ALG_ID_RSA {
                flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT | SYMCRYPT_FLAG_RSAKEY_SIGN;
            } else {
                flags |= SYMCRYPT_FLAG_RSAKEY_SIGN;
            }

            status = alloc_rsa_key(key, (*key).__bindgen_anon_1.a.bitlen);
            if status != 0 {
                return status;
            }
            if SymCryptRsakeyGenerate((*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle, &mut exp, 1, flags) != 0 {
                return STATUS_INTERNAL_ERROR;
            }
        }
        ALG_ID_ECDH
        | ALG_ID_ECDH_P256
        | ALG_ID_ECDH_P384
        | ALG_ID_ECDH_P521 => {
            if (*key).alg_id == ALG_ID_ECDH && (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id == 0 {
                return STATUS_INVALID_PARAMETER;
            }
            flags |= SYMCRYPT_FLAG_ECKEY_ECDH;
            status = alloc_ecc_key(key, (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id);
            if status != 0 {
                return status;
            }
            if SymCryptEckeySetRandom(flags, (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle) != 0 {
                return STATUS_INTERNAL_ERROR;
            }
        }
        ALG_ID_ECDSA
        | ALG_ID_ECDSA_P256
        | ALG_ID_ECDSA_P384
        | ALG_ID_ECDSA_P521 => {
            if (*key).alg_id == ALG_ID_ECDSA && (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id == 0 {
                return STATUS_INVALID_PARAMETER;
            }
            flags |= SYMCRYPT_FLAG_ECKEY_ECDSA;
            status = alloc_ecc_key(key, (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.curve_id);
            if status != 0 {
                return status;
            }
            if SymCryptEckeySetRandom(flags, (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle) != 0 {
                return STATUS_INTERNAL_ERROR;
            }
        }
        ALG_ID_DH | ALG_ID_DSA => {
            if (*key).alg_id == ALG_ID_DSA {
                flags |= SYMCRYPT_FLAG_DLKEY_DSA;
            } else {
                flags |= SYMCRYPT_FLAG_DLKEY_DH;
            }

            if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
                (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group = SymCryptDlgroupAllocate((*key).__bindgen_anon_1.a.bitlen, 0);
                if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group.is_null() {
                    return STATUS_NO_MEMORY;
                }
                if SymCryptDlgroupGenerate(core::ptr::null_mut(), SYMCRYPT_DLGROUP_FIPS_186_2, (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group) != 0 {
                    return STATUS_INTERNAL_ERROR;
                }
            }
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle = SymCryptDlkeyAllocate((*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.group);
            if (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle.is_null() {
                return STATUS_NO_MEMORY;
            }
            if SymCryptDlkeyGenerate(flags, (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle) != 0 {
                return STATUS_INTERNAL_ERROR;
            }
        }
        _ => {
            FIXME!("unhandled algorithm %u\n", (*key).alg_id);
            return STATUS_NOT_SUPPORTED;
        }
    }

    (*key).flags |= KEY_FLAG_FINALIZED;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptFinalizeKeyPair(handle: BCRYPT_KEY_HANDLE, flags: ULONG) -> NTSTATUS {
    let key: *mut key = get_key_object(handle);

    if key.is_null() || (*key).flags & KEY_FLAG_FINALIZED != 0 {
        return STATUS_INVALID_HANDLE;
    }

    return finalize_key_pair(key);
}

unsafe extern "C" fn duplicate_key(mut src: *const key, mut ret_key: *mut *mut key) -> NTSTATUS {
    let mut dst: *mut key = ::core::ptr::null_mut::<key>();
    let mut status: NTSTATUS = 0;
    match (*src).alg_id as ::core::ffi::c_uint {
        ALG_ID_AES | ALG_ID_AES_GMAC => {
            status = alloc_key((*src).alg_id, (*src).flags, &raw mut dst);
            if status != 0 {
                return status;
            }
            status = alloc_aes_key(
                dst,
                (*src).__bindgen_anon_1.s.mode,
                (*src).__bindgen_anon_1.s.block_size,
                (*src).__bindgen_anon_1.s.secret,
                (*src).__bindgen_anon_1.s.secret_len,
            );
            if status != 0 {
                destroy_key(dst);
                return status;
            }
            if (*src).__bindgen_anon_1.s.mode as ::core::ffi::c_uint
                == CHAIN_MODE_GCM as ::core::ffi::c_uint
            {
                SymCryptGcmKeyCopy(
                    &raw const (*src).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle,
                    &raw mut (*dst).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle,
                );
                SymCryptGcmStateCopy(
                    &raw const (*src).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
                    &raw const (*src).__bindgen_anon_1.s.__bindgen_anon_1.gcm.handle,
                    &raw mut (*dst).__bindgen_anon_1.s.__bindgen_anon_1.gcm.state,
                );
            } else {
                SymCryptAesKeyCopy(
                    &raw const (*src).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle,
                    &raw mut (*dst).__bindgen_anon_1.s.__bindgen_anon_1.aes.handle,
                );
            }
        }
        ALG_ID_PBKDF2 | ALG_ID_TLS1_1_KDF | ALG_ID_TLS1_2_KDF => {
            status = alloc_key((*src).alg_id, (*src).flags, &raw mut dst);
            if status != 0 {
                return status;
            }
            (*dst).__bindgen_anon_1.s.mode = (*src).__bindgen_anon_1.s.mode;
            (*dst).__bindgen_anon_1.s.block_size = (*src).__bindgen_anon_1.s.block_size;
            if (*src).__bindgen_anon_1.s.secret_len != 0 && {
                (*dst).__bindgen_anon_1.s.secret =
                    malloc((*src).__bindgen_anon_1.s.secret_len as size_t) as *mut UCHAR;
                (*dst).__bindgen_anon_1.s.secret.is_null()
            } {
                destroy_key(dst);
                return STATUS_NO_MEMORY;
            }
            memcpy(
                (*dst).__bindgen_anon_1.s.secret as *mut ::core::ffi::c_void,
                (*src).__bindgen_anon_1.s.secret as *const ::core::ffi::c_void,
                (*src).__bindgen_anon_1.s.secret_len as size_t,
            );
            (*dst).__bindgen_anon_1.s.secret_len = (*src).__bindgen_anon_1.s.secret_len;
            InitializeCriticalSection(&raw mut (*dst).__bindgen_anon_1.s.cs);
        }
        _ => {
            WINE_FIXME!("algorithm %u not supported\n", (*src).alg_id as ::core::ffi::c_uint);
            return STATUS_NOT_SUPPORTED;
        }
    }
    *ret_key = dst;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDuplicateKey(
    handle: BCRYPT_KEY_HANDLE,
    handle_copy: *mut BCRYPT_KEY_HANDLE,
    object: *mut UCHAR,
    object_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key_orig: *const key = get_key_object(handle);
    let mut key_copy: *mut key = core::ptr::null_mut();
    let mut status: NTSTATUS;

    if !object.is_null() {
        FIXME!("ignoring object buffer\n");
    }

    if key_orig.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if handle_copy.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    status = duplicate_key(key_orig, &raw mut key_copy);
    if status != 0 {
        return status;
    }
    *handle_copy = key_copy as BCRYPT_KEY_HANDLE;

    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_hash_oid(
    str: *const WCHAR,
    oid: *mut *const SYMCRYPT_OID,
    oid_count: *mut UINT32,
) -> NTSTATUS {
    if str.is_null() {
        *oid = core::ptr::null();
        *oid_count = 0;
        return STATUS_SUCCESS;
    }
    if ((wcscmp(str, (BCRYPT_MD5_ALGORITHM).as_ptr())) == 0) {
        *oid = core::ptr::addr_of!(SymCryptMd5OidList) as *const SYMCRYPT_OID;
        *oid_count = ARRAY_SIZE!(SymCryptMd5OidList);
        return STATUS_SUCCESS;
    }
    if ((wcscmp(str, (BCRYPT_SHA1_ALGORITHM).as_ptr())) == 0) {
        *oid = core::ptr::addr_of!(SymCryptSha1OidList) as *const SYMCRYPT_OID;
        *oid_count = ARRAY_SIZE!(SymCryptSha1OidList);
        return STATUS_SUCCESS;
    }
    if ((wcscmp(str, (BCRYPT_SHA256_ALGORITHM).as_ptr())) == 0) {
        *oid = core::ptr::addr_of!(SymCryptSha256OidList) as *const SYMCRYPT_OID;
        *oid_count = ARRAY_SIZE!(SymCryptSha256OidList);
        return STATUS_SUCCESS;
    }
    if ((wcscmp(str, (BCRYPT_SHA384_ALGORITHM).as_ptr())) == 0) {
        *oid = core::ptr::addr_of!(SymCryptSha384OidList) as *const SYMCRYPT_OID;
        *oid_count = ARRAY_SIZE!(SymCryptSha384OidList);
        return STATUS_SUCCESS;
    }
    if ((wcscmp(str, (BCRYPT_SHA512_ALGORITHM).as_ptr())) == 0) {
        *oid = core::ptr::addr_of!(SymCryptSha512OidList) as *const SYMCRYPT_OID;
        *oid_count = ARRAY_SIZE!(SymCryptSha512OidList);
        return STATUS_SUCCESS;
    }

    return STATUS_NOT_SUPPORTED;
}

unsafe extern "C" fn sign_hash_rsa(
    key: *const key,
    padding: *const core::ffi::c_void,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *mut UCHAR,
    signature_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let required_len: ULONG = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen);
    let mut status: NTSTATUS;

    if padding.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if signature_len < required_len {
        *ret_len = required_len;
        if !signature.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }
    if (*key).flags & KEY_FLAG_PRIVATE == 0 {
        return STATUS_INVALID_PARAMETER;
    }

    if flags == BCRYPT_PAD_PKCS1 {
        let pad = padding as *const BCRYPT_PKCS1_PADDING_INFO;
        let mut hash_oid_count: UINT32 = 0;
        let mut flags: UINT32 = 0;
        let mut hash_oid: *const SYMCRYPT_OID = core::ptr::null();
        let mut size: SIZE_T = 0;

        status = get_hash_oid(
            (*pad).pszAlgId,
            &mut hash_oid,
            &mut hash_oid_count,
        );
        if status != 0 {
            return status;
        }
        if hash_oid.is_null() {
            flags = SYMCRYPT_FLAG_RSA_PKCS1_NO_ASN1;
        }

        if SymCryptRsaPkcs1Sign(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            hash,
            (hash_len) as SIZE_T,
            hash_oid,
            (hash_oid_count) as SIZE_T,
            flags,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            signature,
            (required_len) as SIZE_T,
            &mut size,
        ) != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else if flags == BCRYPT_PAD_PSS {
        let pad = padding as *const BCRYPT_PSS_PADDING_INFO;
        let hash_desc: *const SYMCRYPT_HASH = get_hash_from_str((*pad).pszAlgId);
        let mut size: SIZE_T = 0;

        if SymCryptRsaPssSign(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            hash,
            (hash_len) as SIZE_T,
            hash_desc,
            ((*pad).cbSalt) as SIZE_T,
            0,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            signature,
            (required_len) as SIZE_T,
            &mut size,
        ) != 0
        {
            return STATUS_INTERNAL_ERROR;
        }
        *ret_len = size as ULONG;
    } else {
        if !padding.is_null() {
            return STATUS_INVALID_PARAMETER;
        }
        return STATUS_NOT_SUPPORTED;
    }

    STATUS_SUCCESS
}

unsafe extern "C" fn sign_hash_ecc(
    key: *const key,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *mut UCHAR,
    signature_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let required_len: ULONG = len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) * 2;

    if signature_len < required_len {
        *ret_len = required_len;
        if !signature.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }
    if (*key).flags & KEY_FLAG_PRIVATE == 0 {
        return STATUS_INVALID_PARAMETER;
    }

    if SymCryptEcDsaSign(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle,
        hash,
        (hash_len) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
        signature,
        (required_len) as SIZE_T,
    ) as u64 != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    *ret_len = required_len;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn sign_hash_dsa(
    key: *const key,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *mut UCHAR,
    signature_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let required_len: ULONG = hash_len * 2;

    if signature_len < required_len {
        *ret_len = required_len;
        if !signature.is_null() {
            return STATUS_BUFFER_TOO_SMALL;
        }
        return STATUS_SUCCESS;
    }
    if !((*key).flags & KEY_FLAG_PRIVATE != 0) {
        return STATUS_INVALID_PARAMETER;
    }

    if SymCryptDsaSign(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
        hash,
        (hash_len) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
        signature,
        (required_len) as SIZE_T,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    *ret_len = required_len;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptSignHash(
    handle: BCRYPT_KEY_HANDLE,
    padding: *mut core::ffi::c_void,
    hash: *mut UCHAR,
    hash_len: ULONG,
    signature: *mut UCHAR,
    signature_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key: *const key = get_key_object(handle);

    if key.is_null() {
        return STATUS_INVALID_HANDLE;
    }

    match (*key).alg_id as u32 {
        ALG_ID_RSA | ALG_ID_RSA_SIGN => {
            return sign_hash_rsa(key, padding, hash, hash_len, signature, signature_len, ret_len, flags);
        }
        ALG_ID_ECDSA | ALG_ID_ECDSA_P256 | ALG_ID_ECDSA_P384 | ALG_ID_ECDSA_P521 => {
            if !padding.is_null() {
                return STATUS_INVALID_PARAMETER;
            }
            return sign_hash_ecc(key, hash, hash_len, signature, signature_len, ret_len);
        }
        ALG_ID_DSA => {
            return sign_hash_dsa(key, hash, hash_len, signature, signature_len, ret_len);
        }
        _ => {
            FIXME!("unhandled algorithm %u\n", (*key).alg_id);
        }
    }

    return STATUS_NOT_SUPPORTED;
}

unsafe extern "C" fn verify_signature_rsa(
    key: *const key,
    padding: *const core::ffi::c_void,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *const UCHAR,
    signature_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut status: NTSTATUS;
    let mut error: SYMCRYPT_ERROR;

    if padding.is_null() || signature_len != len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) {
        return STATUS_INVALID_PARAMETER;
    }

    if flags == BCRYPT_PAD_PKCS1 {
        let pad: *const BCRYPT_PKCS1_PADDING_INFO = padding as *const BCRYPT_PKCS1_PADDING_INFO;
        let mut flags: UINT32 = 0;
        let mut hash_oid_count: UINT32 = core::mem::zeroed();
        let mut hash_oid: *const SYMCRYPT_OID = core::mem::zeroed();

        if pad.is_null() {
            return STATUS_INVALID_PARAMETER;
        }
        status = get_hash_oid(
            (*pad).pszAlgId,
            &raw mut hash_oid,
            &raw mut hash_oid_count,
        );
        if status != 0 {
            return status;
        }
        if hash_oid.is_null() {
            flags = SYMCRYPT_FLAG_RSA_PKCS1_OPTIONAL_HASH_OID;
        }

        error = SymCryptRsaPkcs1Verify(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            hash,
            (hash_len) as SIZE_T,
            signature,
            (signature_len) as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            hash_oid,
            (hash_oid_count) as SIZE_T,
            flags,
        );
    } else if flags == BCRYPT_PAD_PSS {
        let pad: *const BCRYPT_PSS_PADDING_INFO = padding as *const BCRYPT_PSS_PADDING_INFO;
        let hash_desc: *const SYMCRYPT_HASH = get_hash_from_str((*pad).pszAlgId);

        error = SymCryptRsaPssVerify(
            (*key).__bindgen_anon_1.a.__bindgen_anon_1.rsa.handle,
            hash,
            (hash_len) as SIZE_T,
            signature,
            (signature_len) as SIZE_T,
            SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            hash_desc,
            ((*pad).cbSalt) as SIZE_T,
            0,
        );
    } else {
        if !padding.is_null() {
            return STATUS_INVALID_PARAMETER;
        }
        return STATUS_NOT_SUPPORTED;
    }

    if error == SYMCRYPT_SIGNATURE_VERIFICATION_FAILURE {
        return STATUS_INVALID_SIGNATURE;
    }
    if error != 0 {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn verify_signature_ecc(
    key: *const key,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *const UCHAR,
    signature_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut error: SYMCRYPT_ERROR = SYMCRYPT_NO_ERROR;

    if signature_len != len_from_bitlen((*key).__bindgen_anon_1.a.bitlen) * 2 {
        return STATUS_INVALID_PARAMETER;
    }

    error = SymCryptEcDsaVerify(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle,
        hash,
        (hash_len) as SIZE_T,
        signature,
        (signature_len) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
    );

    if error == SYMCRYPT_SIGNATURE_VERIFICATION_FAILURE {
        return STATUS_INVALID_SIGNATURE;
    }
    if error != 0 {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn verify_signature_dsa(
    key: *const key,
    hash: *const UCHAR,
    hash_len: ULONG,
    signature: *const UCHAR,
    signature_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let mut error: SYMCRYPT_ERROR;

    if signature_len != hash_len * 2 {
        return STATUS_INVALID_PARAMETER;
    }

    error = SymCryptDsaVerify(
        (*key).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
        hash,
        (hash_len) as SIZE_T,
        signature,
        (signature_len) as SIZE_T,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        0,
    );

    if error == SYMCRYPT_SIGNATURE_VERIFICATION_FAILURE {
        return STATUS_INVALID_SIGNATURE;
    }
    if error != 0 {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptVerifySignature(
    handle: BCRYPT_KEY_HANDLE,
    padding: *mut core::ffi::c_void,
    hash: *mut UCHAR,
    hash_len: ULONG,
    signature: *mut UCHAR,
    signature_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key: *const key = get_key_object(handle);

    if key.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if hash.is_null() || hash_len == 0 || signature.is_null() || signature_len == 0 {
        return STATUS_INVALID_PARAMETER;
    }

    match (*key).alg_id as core::ffi::c_uint {
        ALG_ID_RSA | ALG_ID_RSA_SIGN => {
            return verify_signature_rsa(key, padding, hash, hash_len, signature, signature_len, flags);
        }
        ALG_ID_ECDSA | ALG_ID_ECDSA_P256 | ALG_ID_ECDSA_P384 | ALG_ID_ECDSA_P521 => {
            return verify_signature_ecc(key, hash, hash_len, signature, signature_len, flags);
        }
        ALG_ID_DSA => {
            return verify_signature_dsa(key, hash, hash_len, signature, signature_len, flags);
        }
        _ => {
            FIXME!("unhandled algorithm %u\n", (*key).alg_id);
        }
    }

    return STATUS_NOT_SUPPORTED;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDestroyKey(handle: BCRYPT_KEY_HANDLE) -> NTSTATUS {
    let key: *mut key = get_key_object(handle);

    if key.is_null() || (*key).hdr.magic != MAGIC_KEY {
        return STATUS_INVALID_HANDLE;
    }

    destroy_key(key);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDeriveKeyCapi(
    handle: BCRYPT_HASH_HANDLE,
    halg: BCRYPT_ALG_HANDLE,
    key: *mut UCHAR,
    keylen: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let hash: *mut hash = get_hash_object(handle);
    let mut buf: [UCHAR; (MAX_HASH_OUTPUT_BYTES * 2) as _] = [0; (MAX_HASH_OUTPUT_BYTES * 2) as _];

    WINE_TRACE!("%p, %p, %p, %lu, %#lx\n", handle, halg, key, keylen, flags);
    if hash.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if key.is_null() || keylen == 0 || keylen > (*hash).len.wrapping_mul(2) {
        return STATUS_INVALID_PARAMETER;
    }
    if !halg.is_null() {
        WINE_FIXME!("algorithm handle not supported\n");
        return STATUS_NOT_IMPLEMENTED;
    }

    finish_hash(hash, &raw mut buf as *mut UCHAR);

    if (*hash).len < keylen {
        let mut pad1: [UCHAR; (HMAC_PAD_LEN as _)] = [0; (HMAC_PAD_LEN as _)];
        let mut pad2: [UCHAR; (HMAC_PAD_LEN as _)] = [0; (HMAC_PAD_LEN as _)];
        let mut i: ULONG = 0;
        i = 0;
        while (i as usize) < ::core::mem::size_of::<[UCHAR; (HMAC_PAD_LEN as _)]>() as usize {
            pad1[i as usize] = (0x36 as ::core::ffi::c_int
                ^ (if i < (*hash).len {
                    buf[i as usize] as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as UCHAR;
            pad2[i as usize] = (0x5c as ::core::ffi::c_int
                ^ (if i < (*hash).len {
                    buf[i as usize] as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as UCHAR;
            i = i.wrapping_add(1);
        }
        prepare_hash(hash);
        hash_data(hash, &raw mut pad1 as *mut UCHAR, ::core::mem::size_of::<[UCHAR; (HMAC_PAD_LEN as _)]>() as ULONG);
        finish_hash(hash, &raw mut buf as *mut UCHAR);

        prepare_hash(hash);
        hash_data(hash, &raw mut pad2 as *mut UCHAR, ::core::mem::size_of::<[UCHAR; (HMAC_PAD_LEN as _)]>() as ULONG);
        finish_hash(hash, (&raw mut buf as *mut UCHAR).offset((*hash).len as isize));
    }

    memcpy(key as *mut ::core::ffi::c_void, &raw mut buf as *mut UCHAR as *const ::core::ffi::c_void, keylen as size_t);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn destroy_secret(secret: *mut secret) {
    if secret.is_null() {
        return;
    }
    secure_zero(
        (*secret).derived_key as *mut ::core::ffi::c_void,
        (*secret).derived_key_len as SIZE_T,
    );
    free((*secret).derived_key as *mut ::core::ffi::c_void);
    destroy_object(core::ptr::addr_of_mut!((*secret).hdr));
}

#[no_mangle]
pub unsafe extern "system" fn BCryptSecretAgreement(privkey_handle: BCRYPT_KEY_HANDLE, pubkey_handle: BCRYPT_KEY_HANDLE, ret_handle: *mut BCRYPT_SECRET_HANDLE, flags: ULONG) -> NTSTATUS {
    let privkey: *const key = get_key_object(privkey_handle);
    let pubkey: *const key = get_key_object(pubkey_handle);
    let mut secret: *mut secret;

    if privkey.is_null() || pubkey.is_null() || (*privkey).alg_id != (*pubkey).alg_id || !((*privkey).flags & KEY_FLAG_PRIVATE != 0) {
        return STATUS_INVALID_HANDLE;
    }
    if ret_handle.is_null() { return STATUS_INVALID_PARAMETER; }

    secret = calloc(1, ::core::mem::size_of::<secret>() as size_t) as *mut secret;
    if secret.is_null() { return STATUS_NO_MEMORY; }
    (*secret).hdr.magic = MAGIC_SECRET;
    (*secret).derived_key_len = len_from_bitlen((*privkey).__bindgen_anon_1.a.bitlen);
    (*secret).derived_key = malloc((*secret).derived_key_len as size_t) as *mut UCHAR;
    if (*secret).derived_key.is_null() {
        free((secret).cast());
        return STATUS_NO_MEMORY;
    }

    match (*privkey).alg_id {
        ALG_ID_DH => {
            if SymCryptDhSecretAgreement((*privkey).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle, (*pubkey).__bindgen_anon_1.a.__bindgen_anon_1.dsa.handle,
                                      SYMCRYPT_NUMBER_FORMAT_MSB_FIRST, 0, (*secret).derived_key,
                                      ((*secret).derived_key_len) as SIZE_T) != 0
            {
                destroy_secret(secret);
                return STATUS_INTERNAL_ERROR;
            }
        }
        ALG_ID_ECDH | ALG_ID_ECDH_P256 | ALG_ID_ECDH_P384 | ALG_ID_ECDH_P521 => {
            if SymCryptEcDhSecretAgreement((*privkey).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle, (*pubkey).__bindgen_anon_1.a.__bindgen_anon_1.ecc.handle,
                                      SYMCRYPT_NUMBER_FORMAT_MSB_FIRST, 0, (*secret).derived_key,
                                      ((*secret).derived_key_len) as SIZE_T) != 0
            {
                destroy_secret(secret);
                return STATUS_INTERNAL_ERROR;
            }
        }
        _ => {
            FIXME!("algorithm %u not supported\n", (*privkey).alg_id);
            destroy_secret(secret);
            return STATUS_NOT_SUPPORTED;
        }
    }

    *ret_handle = (secret).cast();
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDestroySecret(handle: BCRYPT_SECRET_HANDLE) -> NTSTATUS {
    let secret: *mut secret = get_secret_object(handle);

    if secret.is_null() || (*secret).hdr.magic != MAGIC_SECRET {
        return STATUS_INVALID_HANDLE;
    }

    destroy_secret(secret);
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_mac_from_alg(alg: alg_id) -> *const SYMCRYPT_MAC {
    match alg as ::core::ffi::c_uint {
        ALG_ID_SHA1 => return SymCryptHmacSha1Algorithm as *const SYMCRYPT_MAC,
        ALG_ID_SHA256 => return SymCryptHmacSha256Algorithm as *const SYMCRYPT_MAC,
        ALG_ID_SHA384 => return SymCryptHmacSha384Algorithm as *const SYMCRYPT_MAC,
        ALG_ID_SHA512 => return SymCryptHmacSha512Algorithm as *const SYMCRYPT_MAC,
        _ => {
            WINE_FIXME!("hash algorithm %u not supported\n", alg as ::core::ffi::c_uint);
            return ::core::ptr::null::<SYMCRYPT_MAC>();
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDeriveKeyPBKDF2(
    handle: BCRYPT_ALG_HANDLE,
    pwd: *mut UCHAR,
    pwd_len: ULONG,
    salt: *mut UCHAR,
    salt_len: ULONG,
    iterations: ULONGLONG,
    key: *mut UCHAR,
    key_len: ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let alg: *const algorithm = get_alg_object(handle);
    let mut mac: *const SYMCRYPT_MAC;

    WINE_TRACE!("%p, %p, %lu, %p, %lu, %s, %p, %lu, %#lx\n", handle, pwd, pwd_len, salt, salt_len, get_mac_from_alg((iterations) as alg_id), key, key_len, flags);
    if alg.is_null() || (*alg).flags & BCRYPT_ALG_HANDLE_HMAC_FLAG as ULONG == 0 {
        return STATUS_INVALID_HANDLE;
    }
    if iterations == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    mac = get_mac_from_alg((*alg).id);
    if mac.is_null() {
        return STATUS_NOT_SUPPORTED;
    }
    if SymCryptPbkdf2(
        mac as PCSYMCRYPT_MAC,
        pwd as PCBYTE,
        pwd_len as SIZE_T,
        salt as PCBYTE,
        salt_len as SIZE_T,
        iterations as UINT64,
        key as PBYTE,
        key_len as SIZE_T,
    ) as u64
        != 0
    {
        return STATUS_INTERNAL_ERROR;
    }
    return STATUS_SUCCESS;
}

unsafe extern "C" fn get_hash_from_desc(desc: *const BCryptBufferDesc) -> *const algorithm {
    let mut alg: *const algorithm = get_alg_object(BCRYPT_SHA1_ALG_HANDLE);
    let mut i: ULONG;

    if desc.is_null() {
        return alg;
    }
    i = 0;
    while i < (*desc).cBuffers {
        if (*(*desc).pBuffers.offset(i as isize)).BufferType == KDF_HASH_ALGORITHM {
            let str_: *const WCHAR = (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const WCHAR;

            if wcscmp(str_, (BCRYPT_SHA1_ALGORITHM).as_ptr()) == 0 {
                alg = get_alg_object(BCRYPT_SHA1_ALG_HANDLE);
            } else if wcscmp(str_, (BCRYPT_SHA256_ALGORITHM).as_ptr()) == 0 {
                alg = get_alg_object(BCRYPT_SHA256_ALG_HANDLE);
            } else if wcscmp(str_, (BCRYPT_SHA384_ALGORITHM).as_ptr()) == 0 {
                alg = get_alg_object(BCRYPT_SHA384_ALG_HANDLE);
            } else if wcscmp(str_, (BCRYPT_SHA512_ALGORITHM).as_ptr()) == 0 {
                alg = get_alg_object(BCRYPT_SHA512_ALG_HANDLE);
            } else {
                FIXME!("hash %s not suported\n", debugstr_w(str_));
                return core::ptr::null();
            }
        } else if (*(*desc).pBuffers.offset(i as isize)).BufferType == KDF_SECRET_PREPEND {
            i = i.wrapping_add(1);
            continue;
        } else {
            FIXME!("buffer type %lu not supported\n", (*(*desc).pBuffers.offset(i as isize)).BufferType);
        }
        i = i.wrapping_add(1);
    }
    alg
}

unsafe extern "C" fn derive_key_hash(
    secret: *const secret,
    desc: *const BCryptBufferDesc,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut derived_key_len: ULONG = (*secret).derived_key_len;
    let mut secret_len: ULONG = 0;
    let mut i: ULONG;
    let mut buffer_count: ULONG = if !desc.is_null() { (*desc).cBuffers } else { 0 };
    let mut derived_key: *mut UCHAR = (*secret).derived_key;
    let mut alg: *const algorithm;
    let mut len: ULONG;
    let mut hash: [UCHAR; (MAX_HASH_OUTPUT_BYTES as _)] = [0; (MAX_HASH_OUTPUT_BYTES as _)];
    let mut status: NTSTATUS;

    alg = get_hash_from_desc(desc);
    if alg.is_null() {
        return STATUS_NOT_SUPPORTED;
    }
    len = builtin_algorithms[(*alg).id as usize].hash_length;

    if output.is_null() {
        *ret_len = len;
        return STATUS_SUCCESS;
    }

    i = 0;
    while i < buffer_count {
        if (*(*desc).pBuffers.offset(i as isize)).BufferType == KDF_SECRET_PREPEND {
            secret_len = secret_len.wrapping_add((*(*desc).pBuffers.offset(i as isize)).cbBuffer);
        }
        i = i.wrapping_add(1);
    }

    if secret_len != 0 {
        derived_key = malloc((secret_len.wrapping_add(derived_key_len)) as size_t) as *mut UCHAR;
        if derived_key.is_null() {
            return STATUS_NO_MEMORY;
        }

        derived_key_len = 0;
        i = 0;
        while i < buffer_count {
            if (*(*desc).pBuffers.offset(i as isize)).BufferType != KDF_SECRET_PREPEND {
                i = i.wrapping_add(1);
                continue;
            }
            memcpy(
                derived_key.offset(derived_key_len as isize) as *mut core::ffi::c_void,
                (*(*desc).pBuffers.offset(i as isize)).pvBuffer,
                (*(*desc).pBuffers.offset(i as isize)).cbBuffer as size_t,
            );
            derived_key_len = derived_key_len.wrapping_add((*(*desc).pBuffers.offset(i as isize)).cbBuffer);
            i = i.wrapping_add(1);
        }

        memcpy(
            derived_key.offset(derived_key_len as isize) as *mut core::ffi::c_void,
            (*secret).derived_key as *const core::ffi::c_void,
            (*secret).derived_key_len as size_t,
        );
        derived_key_len = derived_key_len.wrapping_add((*secret).derived_key_len);
    }

    status = hash_single(
        alg,
        core::ptr::null_mut(),
        0,
        derived_key,
        derived_key_len,
        hash.as_mut_ptr(),
    );
    if derived_key != (*secret).derived_key {
        free(derived_key as *mut core::ffi::c_void);
    }
    if status != 0 {
        return status;
    }

    len = min!(len, output_len);
    memcpy(output as *mut core::ffi::c_void, hash.as_ptr() as *const core::ffi::c_void, len as size_t);

    *ret_len = len;
    return STATUS_SUCCESS;
}

unsafe extern "C" fn derive_key_raw(
    secret: *const secret,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut i: ULONG;
    let mut len: ULONG = (*secret).derived_key_len;

    if output.is_null() {
        *ret_len = len;
        return STATUS_SUCCESS;
    }

    len = min!(len, output_len);
    i = 0;
    while i < len {
        *output.offset(i as isize) = *(*secret).derived_key.offset((len - i - 1) as isize);
        i += 1;
    }

    *ret_len = len;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn BCryptDeriveKey(
    handle: BCRYPT_SECRET_HANDLE,
    kdf: *const WCHAR,
    desc: *mut BCryptBufferDesc,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let secret: *const secret = get_secret_object(handle);

    if flags != 0 {
        FIXME!("ignoring flags %#lx\n", flags);
    }

    if secret.is_null() {
        return STATUS_INVALID_HANDLE;
    }
    if kdf.is_null() || ret_len.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    if wcscmp(kdf as *const u16, (BCRYPT_KDF_HASH).as_ptr() as *const u16) == 0 {
        return derive_key_hash(secret, desc, output, output_len, ret_len);
    }
    if wcscmp(kdf as *const u16, (BCRYPT_KDF_RAW_SECRET).as_ptr() as *const u16) == 0 {
        return derive_key_raw(secret, output, output_len, ret_len);
    }

    return STATUS_NOT_SUPPORTED;
}

unsafe extern "C" fn key_derivation_pbkdf2(
    key: *const key,
    desc: *mut BCryptBufferDesc,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut mac: *const SYMCRYPT_MAC = core::ptr::null();
    let mut iterations: UINT64 = 10000;
    let mut salt_len: ULONG = 0;
    let mut i: ULONG;
    let mut salt: *const UCHAR = core::ptr::null();

    if !desc.is_null() {
        i = 0;
        while i < (*desc).cBuffers {
            match (*(*desc).pBuffers.offset(i as isize)).BufferType {
                KDF_HASH_ALGORITHM => {
                    mac = get_hmac_from_hash(
                        (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const WCHAR,
                    );
                }
                KDF_SALT => {
                    salt = (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const UCHAR;
                    salt_len = (*(*desc).pBuffers.offset(i as isize)).cbBuffer;
                }
                KDF_ITERATION_COUNT => {
                    if (*(*desc).pBuffers.offset(i as isize)).cbBuffer as usize
                        != core::mem::size_of::<UINT64>()
                    {
                        return STATUS_INVALID_PARAMETER;
                    }
                    iterations = *((*(*desc).pBuffers.offset(i as isize)).pvBuffer as *mut UINT64);
                }
                _ => {
                    WARN!(
                        "unexpected buffer type %lu\n",
                        (*(*desc).pBuffers.offset(i as isize)).BufferType
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if mac.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    if SymCryptPbkdf2(
        mac,
        (*key).__bindgen_anon_1.s.secret,
        ((*key).__bindgen_anon_1.s.secret_len) as SIZE_T,
        salt,
        (salt_len) as SIZE_T,
        iterations,
        output,
        (output_len) as SIZE_T,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    *ret_len = output_len;
    STATUS_SUCCESS
}

unsafe extern "C" fn key_derivation_tls_prf(key: *const key, desc: *mut BCryptBufferDesc, output: *mut UCHAR, output_len: ULONG, ret_len: *mut ULONG, tls1_2: BOOL) -> NTSTATUS {
    let mut mac: *const SYMCRYPT_MAC = core::ptr::null();
    let mut label_len: ULONG = 0;
    let mut seed_len: ULONG = 0;
    let mut i: ULONG;
    let mut label: *const UCHAR = core::ptr::null();
    let mut seed: *const UCHAR = core::ptr::null();
    let mut error: SYMCRYPT_ERROR;

    if !desc.is_null() {
        i = 0;
        while i < (*desc).cBuffers {
            match (*(*desc).pBuffers.offset(i as isize)).BufferType {
                KDF_TLS_PRF_LABEL => {
                    label = (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const UCHAR;
                    label_len = (*(*desc).pBuffers.offset(i as isize)).cbBuffer;
                }
                KDF_TLS_PRF_SEED => {
                    seed = (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const UCHAR;
                    seed_len = (*(*desc).pBuffers.offset(i as isize)).cbBuffer;
                }
                KDF_HASH_ALGORITHM => {
                    mac = get_hmac_from_hash((*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const WCHAR);
                }
                _ => {
                    WARN!("unexpected buffer type %lu\n", (*(*desc).pBuffers.offset(i as isize)).BufferType);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if seed.is_null() || (tls1_2 != 0 && mac.is_null()) {
        return STATUS_INVALID_PARAMETER;
    }

    if tls1_2 != 0 {
        error = SymCryptTlsPrf1_2(mac, (*key).__bindgen_anon_1.s.secret, ((*key).__bindgen_anon_1.s.secret_len) as SIZE_T, label, (label_len) as SIZE_T, seed, (seed_len) as SIZE_T, output, (output_len) as SIZE_T);
    } else {
        error = SymCryptTlsPrf1_1((*key).__bindgen_anon_1.s.secret, ((*key).__bindgen_anon_1.s.secret_len) as SIZE_T, label, (label_len) as SIZE_T, seed, (seed_len) as SIZE_T, output, (output_len) as SIZE_T);
    }
    if error != 0 {
        return STATUS_INTERNAL_ERROR;
    }

    *ret_len = output_len;
    STATUS_SUCCESS
}

unsafe extern "C" fn key_derivation_hkdf(
    key: *const key,
    desc: *mut BCryptBufferDesc,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
) -> NTSTATUS {
    let mut info: *const UCHAR = core::ptr::null();
    let mut i: ULONG;
    let mut info_len: ULONG = 0;

    if !desc.is_null() {
        i = 0;
        while i < (*desc).cBuffers {
            match (*(*desc).pBuffers.offset(i as isize)).BufferType {
                KDF_HKDF_INFO => {
                    info = (*(*desc).pBuffers.offset(i as isize)).pvBuffer as *const UCHAR;
                    info_len = (*(*desc).pBuffers.offset(i as isize)).cbBuffer;
                }
                _ => {
                    WARN!(
                        "unexpected buffer type %lu\n",
                        (*(*desc).pBuffers.offset(i as isize)).BufferType
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }

    if SymCryptHkdfDerive(
        &raw const (*key).__bindgen_anon_1.s.__bindgen_anon_1.hkdf.handle,
        info,
        (info_len) as SIZE_T,
        output,
        (output_len) as SIZE_T,
    ) != 0
    {
        return STATUS_INTERNAL_ERROR;
    }

    *ret_len = output_len;
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn BCryptKeyDerivation(
    handle: BCRYPT_KEY_HANDLE,
    desc: *mut BCryptBufferDesc,
    output: *mut UCHAR,
    output_len: ULONG,
    ret_len: *mut ULONG,
    flags: ULONG,
) -> NTSTATUS {
    let key: *const key = get_key_object(handle);
    let mut status: NTSTATUS;

    if key.is_null() || output.is_null() || ret_len.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    match (*key).alg_id {
        ALG_ID_PBKDF2 => {
            status = key_derivation_pbkdf2(key, desc, output, output_len, ret_len);
        }
        ALG_ID_TLS1_1_KDF => {
            status = key_derivation_tls_prf(key, desc, output, output_len, ret_len, (FALSE) as BOOL);
        }
        ALG_ID_TLS1_2_KDF => {
            status = key_derivation_tls_prf(key, desc, output, output_len, ret_len, (TRUE) as BOOL);
        }
        ALG_ID_HKDF => {
            status = key_derivation_hkdf(key, desc, output, output_len, ret_len);
        }
        _ => {
            FIXME!("unsupported algorithm %u\n", (*key).alg_id);
            return STATUS_NOT_IMPLEMENTED;
        }
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinst as HMODULE);
            SymCryptInit();
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
            }
        }
        _ => {}
    }
    (TRUE as i32)
}
