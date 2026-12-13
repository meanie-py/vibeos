use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut g_SymCryptFipsSelftestsPerformed: UINT32 = 0;

// SYMCRYPT_ENVIRONMENT_DEFS( WindowsUsermodeWin8_1nLater ), hand-ported from its `clang -E`
// expansion (identical on i386/amd64/arm64). The translator saw only a macro invocation and
// left a comment, but libsymcrypt.a IMPORTS SymCryptFatal, SymCryptCpuFeaturesNeverPresent
// and SymCryptInjectError, so dropping it would have been an undefined-symbol link.
//
// SYMCRYPT_CALL is EMPTY here on every arch, i386 included: without __WINE_PE_BUILD,
// symcrypt_internal.h defines SYMCRYPT_IGNORE_PLATFORM and takes the generic branch. The
// library's i386 imports are `_SymCryptCallbackAlloc` (cdecl), not `@..@4` (fastcall).
// Under IGNORE_PLATFORM the CPUIDEX / SAVEXMM / SAVEYMM forwarders expand to nothing.
pub type SYMCRYPT_CPU_FEATURES = UINT32;

extern "C" {
    fn SymCryptInitEnvWindowsUsermodeWin8_1nLater(version: UINT32);
    fn SymCryptFatalEnvWindowsUsermodeWin8_1nLater(fatalCode: UINT32);
    fn SymCryptCpuFeaturesNeverPresentEnvWindowsUsermodeWin8_1nLater() -> SYMCRYPT_CPU_FEATURES;
    fn SymCryptTestInjectErrorEnvWindowsUsermodeWin8_1nLater(pbBuf: PBYTE, cbBuf: SIZE_T);
}

/// SYMCRYPT_API_VERSION: `(SYMCRYPT_CODE_VERSION_API << 16) | SYMCRYPT_CODE_VERSION_MINOR`,
/// `((103 << 16) | 11)` in the expansion.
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

/// SYMCRYPT_ASSERT(x): `{ if( !(x) ){ SymCryptFatal( 'asrt' ); } }` in this build. 'asrt' is
/// a multi-character constant, ('a'<<24)|('s'<<16)|('r'<<8)|'t'.
macro_rules! SYMCRYPT_ASSERT {
    ($e:expr) => {
        if !($e) {
            SymCryptFatal(0x6173_7274);
        }
    };
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptCallbackAlloc(size: SIZE_T) -> PVOID {
    return _aligned_malloc(size as size_t, SYMCRYPT_ASYM_ALIGN_VALUE as size_t) as PVOID;
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptCallbackFree(ptr: *mut core::ffi::c_void) {
    _aligned_free(ptr);
}

#[no_mangle]
pub unsafe extern "C" fn SymCryptRsaSelftest() {}

#[no_mangle]
pub unsafe extern "C" fn SymCryptRsaSignVerifyPct(
    key: *const SYMCRYPT_RSAKEY,
) -> SYMCRYPT_ERROR {
    SYMCRYPT_NO_ERROR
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
pub unsafe extern "C" fn init_hash_impl(algid: ALG_ID, hash: *mut hash) -> BOOL {
    let mut algorithms: [*const SYMCRYPT_HASH; 15] = [core::ptr::null(); 15];
    algorithms[(ALG_SID_MD2) as usize] = SymCryptMd2Algorithm;
    algorithms[(ALG_SID_MD4) as usize] = SymCryptMd4Algorithm;
    algorithms[(ALG_SID_MD5) as usize] = SymCryptMd5Algorithm;
    algorithms[(ALG_SID_SHA) as usize] = SymCryptSha1Algorithm;
    algorithms[(ALG_SID_SHA_256) as usize] = SymCryptSha256Algorithm;
    algorithms[(ALG_SID_SHA_384) as usize] = SymCryptSha384Algorithm;
    algorithms[(ALG_SID_SHA_512) as usize] = SymCryptSha512Algorithm;

    memset(
        hash as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<hash>() as size_t,
    );
    if GET_ALG_CLASS!(algid) != ALG_CLASS_HASH {
        return (TRUE) as BOOL;
    }
    if GET_ALG_SID!(algid) >= ARRAY_SIZE!(algorithms) {
        return (TRUE) as BOOL;
    }
    (*hash).desc = algorithms[GET_ALG_SID!(algid) as usize];
    if (*hash).desc.is_null() {
        return (TRUE) as BOOL;
    }
    SymCryptHashInit(
        (*hash).desc as PCSYMCRYPT_HASH,
        ::core::ptr::addr_of_mut!((*hash).state) as PVOID,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn alloc_rsa_key(bitlen: DWORD, private: BOOL) -> *mut SYMCRYPT_RSAKEY {
    let mut params: SYMCRYPT_RSA_PARAMS = core::mem::zeroed();

    params.version = 1;
    params.nBitsOfModulus = bitlen;
    params.nPrimes = if private != 0 { 2 } else { 0 };
    params.nPubExp = 1;
    return SymCryptRsakeyAllocate(&mut params as *mut SYMCRYPT_RSA_PARAMS as PCSYMCRYPT_RSA_PARAMS, 0) as *mut SYMCRYPT_RSAKEY;
}
#[no_mangle]
pub unsafe extern "C" fn new_key_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT, keylen: DWORD) -> BOOL {
    match algid {
        CALG_RSA_KEYX | CALG_RSA_SIGN => {
            let mut pubexp: UINT64 = 65537;

            (*ctx).rsa.flags = SYMCRYPT_FLAG_KEY_NO_FIPS;
            if algid == CALG_RSA_KEYX {
                (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT;
            } else {
                (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_SIGN;
            }

            (*ctx).rsa.key = alloc_rsa_key(keylen * 8, (TRUE) as BOOL);
            if (*ctx).rsa.key.is_null() {
                SetLastError((NTE_FAIL) as DWORD);
                return (FALSE) as BOOL;
            }
            if SymCryptRsakeyGenerate((*ctx).rsa.key, &mut pubexp, 1, (*ctx).rsa.flags) != 0 {
                SymCryptRsakeyFree((*ctx).rsa.key);
                (*ctx).rsa.key = core::ptr::null_mut();
                SetLastError((NTE_FAIL) as DWORD);
                return (FALSE) as BOOL;
            }
        }
        _ => {
            SetLastError((NTE_BAD_ALGID) as DWORD);
            return (FALSE) as BOOL;
        }
    }
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn free_key_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT) -> BOOL {
    match algid {
        CALG_RSA_KEYX | CALG_RSA_SIGN => {
            if !(*ctx).rsa.key.is_null() {
                SymCryptRsakeyFree((*ctx).rsa.key);
                (*ctx).rsa.key = core::ptr::null_mut();
            }
        }
        _ => {}
    }
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn setup_key_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT, keylen: DWORD, effective_keylen: DWORD, saltlen: DWORD, secret: *const BYTE) -> BOOL {
    match algid {
        CALG_RC4 => {
            SymCryptRc4Init(
                core::ptr::addr_of_mut!((*ctx).rc4),
                secret,
                keylen.wrapping_add(saltlen) as SIZE_T,
            );
        }
        CALG_RC2 => {
            SymCryptRc2ExpandKeyEx(
                core::ptr::addr_of_mut!((*ctx).rc2),
                secret,
                keylen.wrapping_add(saltlen) as SIZE_T,
                if effective_keylen != 0 {
                    effective_keylen
                } else {
                    keylen << 3
                },
            );
        }
        CALG_3DES => {
            SymCrypt3DesExpandKey(
                core::ptr::addr_of_mut!((*ctx).des3),
                secret,
                24 as SIZE_T,
            );
        }
        CALG_3DES_112 => {
            SymCrypt3DesExpandKey(
                core::ptr::addr_of_mut!((*ctx).des3),
                secret,
                16 as SIZE_T,
            );
        }
        CALG_DES => {
            SymCryptDesExpandKey(
                core::ptr::addr_of_mut!((*ctx).des),
                secret,
                8 as SIZE_T,
            );
        }
        CALG_AES | CALG_AES_128 => {
            SymCryptAesExpandKey(
                core::ptr::addr_of_mut!((*ctx).aes),
                secret,
                16 as SIZE_T,
            );
        }
        CALG_AES_192 => {
            SymCryptAesExpandKey(
                core::ptr::addr_of_mut!((*ctx).aes),
                secret,
                24 as SIZE_T,
            );
        }
        CALG_AES_256 => {
            SymCryptAesExpandKey(
                core::ptr::addr_of_mut!((*ctx).aes),
                secret,
                32 as SIZE_T,
            );
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn duplicate_key_impl(algid: ALG_ID, src: *const KEY_CONTEXT, dst: *mut KEY_CONTEXT) -> BOOL {
    match algid {
        CALG_RC4 | CALG_RC2 | CALG_3DES | CALG_3DES_112 | CALG_DES => {
            *dst = *src;
        }
        CALG_AES | CALG_AES_128 | CALG_AES_192 | CALG_AES_256 => {
            // SYMCRYPT_AES_EXPANDED_KEY contains pointers into its own RoundKey
            // array, so it cannot be copied by assignment.
            SymCryptAesKeyCopy(&raw const (*src).aes, &raw mut (*dst).aes);
        }
        CALG_RSA_KEYX | CALG_RSA_SIGN => {
            let mut blob: *mut BYTE = core::ptr::null_mut::<BYTE>();
            let mut pubexp: DWORD = 0;
            let keylen: DWORD = SymCryptRsakeySizeofModulus((*src).rsa.key) as DWORD;
            let private: BOOLEAN = SymCryptRsakeyHasPrivateKey((*src).rsa.key);

            (*dst).rsa.key = alloc_rsa_key(keylen.wrapping_mul(8), private as BOOL);
            if (*dst).rsa.key.is_null() || {
                blob = malloc(keylen.wrapping_mul(2) as size_t) as *mut BYTE;
                blob.is_null()
            } {
                SetLastError(NTE_FAIL as DWORD);
                return (FALSE) as BOOL;
            }
            if private != 0 {
                if export_private_key_impl(src, blob, &raw mut pubexp) == 0
                    || import_private_key_impl(algid, blob, keylen, pubexp, dst) == 0
                {
                    free(blob as *mut core::ffi::c_void);
                    return (FALSE) as BOOL;
                }
            } else if export_public_key_impl(src, blob, &raw mut pubexp) == 0
                || import_public_key_impl(algid, blob, keylen, pubexp, dst) == 0
            {
                free(blob as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }
            (*dst).rsa.flags = (*src).rsa.flags;
            free(blob as *mut core::ffi::c_void);
        }
        _ => {
            SetLastError(NTE_BAD_ALGID as DWORD);
            return (FALSE) as BOOL;
        }
    }
    (TRUE as i32)
}

unsafe extern "C" fn verify_input(
    key: *const SYMCRYPT_RSAKEY,
    src: *const BYTE,
    src_size: SIZE_T,
    format: SYMCRYPT_NUMBER_FORMAT,
    scratch: *mut BYTE,
    scratch_size: SIZE_T,
) -> BOOL {
    let mut tmp: *mut SYMCRYPT_INT = core::ptr::null_mut();
    let mut tmp_size: UINT32;
    if src_size > SymCryptRsakeySizeofModulus(key as PCSYMCRYPT_RSAKEY) as SIZE_T {
        return (FALSE) as BOOL;
    }
    if src_size == SymCryptRsakeySizeofModulus(key as PCSYMCRYPT_RSAKEY) as SIZE_T {
        tmp_size = SymCryptSizeofIntFromDigits((*key).nDigitsOfModulus);
        SYMCRYPT_ASSERT!(scratch_size >= tmp_size as SIZE_T);
        tmp = SymCryptIntCreate(scratch as PBYTE, tmp_size as SIZE_T, (*key).nDigitsOfModulus)
            as *mut SYMCRYPT_INT;

        if SymCryptIntSetValue(src as PCBYTE, src_size, format, tmp as PSYMCRYPT_INT) as u64 != 0 {
            return (FALSE) as BOOL;
        }
        if SymCryptIntIsLessThan(
            tmp as PCSYMCRYPT_INT,
            SymCryptIntFromModulus((*key).pmModulus) as PCSYMCRYPT_INT,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn rsa_encrypt(
    key: *const SYMCRYPT_RSAKEY,
    in_: *const BYTE,
    in_format: SYMCRYPT_NUMBER_FORMAT,
    out: *mut BYTE,
    out_format: SYMCRYPT_NUMBER_FORMAT,
) -> BOOL {
    // C: `BYTE buf[SYMCRYPT_SIZEOF_INT_FROM_BITS(64) + SYMCRYPT_ASYM_ALIGN_VALUE]`. That macro is
    // a BYTE size -- DIGITS_FROM_BITS(64) = 1 digit of 16 bytes, plus sizeof(SYMCRYPT_INT) --
    // not 64 (the translation's guess, which made the buffer too small for SymCryptIntCreate).
    const BUF_LEN: usize =
        1 * 16 + core::mem::size_of::<SYMCRYPT_INT>() + SYMCRYPT_ASYM_ALIGN_VALUE as usize;
    let mut buf: [BYTE; BUF_LEN] = [0; BUF_LEN];
    let mut result: *mut SYMCRYPT_MODELEMENT;
    let mut scratch_size: SIZE_T;
    let mod_size: SIZE_T = SymCryptSizeofModElementFromModulus((*key).pmModulus) as SIZE_T;
    let key_size: SIZE_T = SymCryptRsakeySizeofModulus(key) as SIZE_T;
    let mut exp: *mut SYMCRYPT_INT;
    let mut scratch: *mut BYTE;

    scratch_size = (SymCryptSizeofModElementFromModulus((*key).pmModulus) as SIZE_T).wrapping_add(
        SYMCRYPT_MAX!(
            SYMCRYPT_SCRATCH_BYTES_FOR_COMMON_MOD_OPERATIONS!((*key).nDigitsOfModulus),
            SYMCRYPT_SCRATCH_BYTES_FOR_MODEXP!((*key).nDigitsOfModulus),
        ) as SIZE_T,
    );

    scratch = malloc((scratch_size) as _) as *mut BYTE;
    if scratch.is_null() {
        return (FALSE) as BOOL;
    }
    if verify_input(key, in_, key_size, in_format, scratch, scratch_size) == 0 {
        free(scratch as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    result = SymCryptModElementCreate(scratch as PBYTE, mod_size, (*key).pmModulus) as *mut SYMCRYPT_MODELEMENT;

    SymCryptModElementSetValue(
        in_,
        key_size,
        in_format,
        (*key).pmModulus,
        result,
        scratch.add(mod_size as usize),
        scratch_size.wrapping_sub(mod_size),
    );

    exp = SymCryptIntCreate(
        SYMCRYPT_ASYM_ALIGN_UP!(buf.as_mut_ptr()) as PBYTE,
        (core::mem::size_of_val(&buf) as SIZE_T).wrapping_sub(SYMCRYPT_ASYM_ALIGN_VALUE as SIZE_T),
        1,
    ) as *mut SYMCRYPT_INT;
    SymCryptIntSetValueUint64((*(*key).au64PubExp.as_ptr().add(0 as usize)), exp as PSYMCRYPT_INT);

    SymCryptModExp(
        (*key).pmModulus,
        result,
        exp,
        SymCryptIntBitsizeOfValue(exp as PCSYMCRYPT_INT),
        SYMCRYPT_FLAG_DATA_PUBLIC,
        result,
        scratch.add(mod_size as usize),
        scratch_size.wrapping_sub(mod_size),
    );

    SymCryptModElementGetValue(
        (*key).pmModulus,
        result,
        out,
        key_size,
        out_format,
        scratch.add(mod_size as usize),
        scratch_size.wrapping_sub(mod_size),
    );
    free(scratch as *mut core::ffi::c_void);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn encrypt_block_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT, in_: *const BYTE, out: *mut BYTE) -> BOOL {
    match algid {
        CALG_RC2 => {
            SymCryptRc2Encrypt(
                &raw mut (*ctx).rc2 as PCSYMCRYPT_RC2_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_3DES | CALG_3DES_112 => {
            SymCrypt3DesEncrypt(
                &raw mut (*ctx).des3 as PCSYMCRYPT_3DES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_DES => {
            SymCryptDesEncrypt(
                &raw mut (*ctx).des as PCSYMCRYPT_DES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_AES | CALG_AES_128 | CALG_AES_192 | CALG_AES_256 => {
            SymCryptAesEncrypt(
                &raw mut (*ctx).aes as PCSYMCRYPT_AES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_RSA_KEYX | CALG_RSA_SIGN | CALG_SSL3_SHAMD5 => {
            return rsa_encrypt(
                (*ctx).rsa.key,
                in_,
                SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
                out,
                SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
            );
        }
        _ => {
            SetLastError(NTE_BAD_ALGID as DWORD);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn rsa_decrypt(
    key: *const SYMCRYPT_RSAKEY,
    in_: *const BYTE,
    in_format: SYMCRYPT_NUMBER_FORMAT,
    out: *mut BYTE,
    out_format: SYMCRYPT_NUMBER_FORMAT,
) -> BOOL {
    let mut scratch_size: SIZE_T = 0;
    let mut offset: SIZE_T = 0;
    let mut int_size: SIZE_T = 0;
    let mut tmp_size: SIZE_T = 0;
    let mut key_size: SIZE_T = (SymCryptRsakeySizeofModulus(key)) as SIZE_T;
    let mut ciphertext: *mut SYMCRYPT_INT = core::ptr::null_mut();
    let mut plaintext: *mut SYMCRYPT_INT = core::ptr::null_mut();
    let mut tmp: *mut SYMCRYPT_INT = core::ptr::null_mut();
    let mut crt_elements: [*mut SYMCRYPT_MODELEMENT; (SYMCRYPT_RSAKEY_MAX_NUMOF_PRIMES as _)] =
        [core::ptr::null_mut(); (SYMCRYPT_RSAKEY_MAX_NUMOF_PRIMES as _)];
    let mut scratch: *mut BYTE = core::ptr::null_mut();
    let mut i: UINT32 = 0;
    let mut crt_element_total: UINT32 = 0;
    let mut crt_elements_size: [UINT32; (SYMCRYPT_RSAKEY_MAX_NUMOF_PRIMES as _)] = [0; (SYMCRYPT_RSAKEY_MAX_NUMOF_PRIMES as _)];

    int_size = (SymCryptSizeofIntFromDigits((*key).nDigitsOfModulus)) as SIZE_T;
    tmp_size = (SymCryptSizeofIntFromDigits((*key).nMaxDigitsOfPrimes)) as SIZE_T;

    i = 0;
    while i < (*key).nPrimes {
        crt_elements_size[i as usize] =
            SYMCRYPT_SIZEOF_MODELEMENT_FROM_BITS!((*key).nBitsOfPrimes[i as usize]);
        crt_element_total += crt_elements_size[i as usize];
        i += 1;
    }

    scratch_size = 3 * int_size
        + tmp_size
        + crt_element_total as SIZE_T
        + SYMCRYPT_MAX!(
            SYMCRYPT_SCRATCH_BYTES_FOR_COMMON_MOD_OPERATIONS!((*key).nDigitsOfModulus) as SIZE_T,
            SYMCRYPT_MAX!(
                SYMCRYPT_SCRATCH_BYTES_FOR_MODEXP!((*key).nDigitsOfModulus) as SIZE_T,
                SYMCRYPT_MAX!(
                    SYMCRYPT_SCRATCH_BYTES_FOR_INT_DIVMOD!(
                        (*key).nDigitsOfModulus,
                        (*key).nMaxDigitsOfPrimes,
                    ) as SIZE_T,
                    (SYMCRYPT_SCRATCH_BYTES_FOR_CRT_SOLUTION!((*key).nMaxDigitsOfPrimes)) as SIZE_T,
                ),
            ),
        );

    scratch = malloc((scratch_size) as _) as *mut BYTE;
    if scratch.is_null() {
        return (FALSE) as BOOL;
    }

    ciphertext = SymCryptIntCreate(scratch, int_size, (*key).nDigitsOfModulus);
    offset += int_size;

    plaintext = SymCryptIntCreate(scratch.add(offset as usize), int_size, (*key).nDigitsOfModulus);
    offset += int_size;

    tmp = SymCryptIntCreate(scratch.add(offset as usize), tmp_size, (*key).nMaxDigitsOfPrimes);
    offset += tmp_size;

    i = 0;
    while i < (*key).nPrimes {
        crt_elements[i as usize] = SymCryptModElementCreate(
            scratch.add(offset as usize),
            crt_elements_size[i as usize] as SIZE_T,
            (*key).pmPrimes[i as usize],
        );
        offset += crt_elements_size[i as usize] as SIZE_T;
        i += 1;
    }

    SymCryptIntSetValue(in_, key_size, in_format, ciphertext);

    i = 0;
    while i < (*key).nPrimes {
        SymCryptIntDivMod(
            ciphertext,
            SymCryptDivisorFromModulus((*key).pmPrimes[i as usize]),
            core::ptr::null_mut(),
            tmp,
            scratch.add(offset as usize),
            scratch_size - offset,
        );

        SymCryptIntToModElement(
            tmp,
            (*key).pmPrimes[i as usize],
            crt_elements[i as usize],
            scratch.add(offset as usize),
            scratch_size - offset,
        );

        SymCryptModExp(
            (*key).pmPrimes[i as usize],
            crt_elements[i as usize],
            (*key).piCrtPrivExps[i as usize],
            (*key).nBitsOfPrimes[i as usize],
            0,
            crt_elements[i as usize],
            scratch.add(offset as usize),
            scratch_size - offset,
        );
        i += 1;
    }

    SymCryptCrtSolve(
        (*key).nPrimes,
        (*key).pmPrimes.as_ptr() as *mut *const SYMCRYPT_MODULUS,
        (*key).peCrtInverses.as_ptr() as *mut *const SYMCRYPT_MODELEMENT,
        crt_elements.as_mut_ptr() as *mut *const SYMCRYPT_MODELEMENT,
        0,
        plaintext,
        scratch.add(offset as usize),
        scratch_size - offset,
    );

    SymCryptIntGetValue(plaintext, out, key_size, out_format);
    free((scratch).cast());
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn decrypt_block_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT, in_: *const BYTE, out: *mut BYTE) -> BOOL {
    match algid {
        CALG_RC2 => {
            SymCryptRc2Decrypt(
                &raw mut (*ctx).rc2 as PCSYMCRYPT_RC2_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_3DES | CALG_3DES_112 => {
            SymCrypt3DesDecrypt(
                &raw mut (*ctx).des3 as PCSYMCRYPT_3DES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_DES => {
            SymCryptDesDecrypt(
                &raw mut (*ctx).des as PCSYMCRYPT_DES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_AES | CALG_AES_128 | CALG_AES_192 | CALG_AES_256 => {
            SymCryptAesDecrypt(
                &raw mut (*ctx).aes as PCSYMCRYPT_AES_EXPANDED_KEY,
                in_ as PCBYTE,
                out as PBYTE,
            );
        }
        CALG_RSA_KEYX | CALG_RSA_SIGN | CALG_SSL3_SHAMD5 => {
            return rsa_decrypt(
                (*ctx).rsa.key,
                in_,
                SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
                out,
                SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
            );
        }
        _ => {
            SetLastError(NTE_BAD_ALGID as DWORD);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn sign_hash_impl(ctx: *mut KEY_CONTEXT, in_: *const BYTE, out: *mut BYTE) -> BOOL {
    return rsa_decrypt(
        (*ctx).rsa.key,
        in_,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
        out,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
    );
}
#[no_mangle]
pub unsafe extern "C" fn verify_signature_impl(ctx: *mut KEY_CONTEXT, in_: *const BYTE, out: *mut BYTE) -> BOOL {
    return rsa_encrypt(
        (*ctx).rsa.key,
        in_,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        out,
        SYMCRYPT_NUMBER_FORMAT_MSB_FIRST,
    );
}
#[no_mangle]
pub unsafe extern "C" fn encrypt_stream_impl(algid: ALG_ID, ctx: *mut KEY_CONTEXT, stream: *mut BYTE, len: DWORD) -> BOOL {
    match algid {
        CALG_RC4 => {
            SymCryptRc4Crypt(
                &raw mut (*ctx).rc4,
                stream as PCBYTE,
                stream as PBYTE,
                len as SIZE_T,
            );
        }
        _ => {
            SetLastError(NTE_BAD_ALGID as DWORD);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn export_public_key_impl(ctx: *const KEY_CONTEXT, dst: *mut BYTE, pubexp: *mut DWORD) -> BOOL {
    let modulus: *mut BYTE = dst;
    let mut modulus_size: SIZE_T = 0;
    let mut pubexp64: UINT64 = 0;

    if (*ctx).rsa.key.is_null() {
        return (FALSE) as BOOL;
    }

    modulus_size = SymCryptRsakeySizeofModulus((*ctx).rsa.key) as SIZE_T;

    if SymCryptRsakeyGetValue(
        (*ctx).rsa.key,
        modulus,
        modulus_size,
        &raw mut pubexp64,
        1,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        0,
    ) as u64
        != 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }
    *pubexp = pubexp64 as DWORD;
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn import_public_key_impl(algid: ALG_ID, src: *const BYTE, keylen: DWORD, pubexp: DWORD, ctx: *mut KEY_CONTEXT) -> BOOL {
    let modulus: *const BYTE = src;
    let mut exp64: UINT64 = pubexp as UINT64;

    (*ctx).rsa.flags = SYMCRYPT_FLAG_KEY_NO_FIPS;
    if algid == CALG_RSA_KEYX {
        (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT;
    } else {
        (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_SIGN | SYMCRYPT_FLAG_RSAKEY_ENCRYPT;
    }

    (*ctx).rsa.key = alloc_rsa_key(keylen * 8, (FALSE) as BOOL);
    if (*ctx).rsa.key.is_null() {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }
    if SymCryptRsakeySetValue(
        modulus,
        (keylen) as SIZE_T,
        &mut exp64 as *mut UINT64,
        1,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        (*ctx).rsa.flags,
        (*ctx).rsa.key,
    ) != 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn export_private_key_impl(ctx: *const KEY_CONTEXT, dst: *mut BYTE, pubexp: *mut DWORD) -> BOOL {
    let mut modulus: *mut BYTE;
    let mut primes: [*mut BYTE; 2] = [core::ptr::null_mut::<BYTE>(); 2];
    let mut exponents: [*mut BYTE; 2] = [core::ptr::null_mut::<BYTE>(); 2];
    let mut coefficient: *mut BYTE;
    let mut private_exp: *mut BYTE;
    let mut modulus_size: SIZE_T;
    let mut primes_sizes: [SIZE_T; 2] = [0; 2];
    let mut pubexp64: UINT64 = 0;

    if (*ctx).rsa.key.is_null() {
        return (FALSE) as BOOL;
    }

    modulus_size = (SymCryptRsakeySizeofModulus((*ctx).rsa.key)) as SIZE_T;

    primes_sizes[0] = (SymCryptRsakeySizeofPrime((*ctx).rsa.key, 0)) as _;
    primes_sizes[1] = (SymCryptRsakeySizeofPrime((*ctx).rsa.key, 1)) as _;

    modulus = dst;
    primes[0] = modulus.add((modulus_size) as _);
    primes[1] = modulus.add((modulus_size + primes_sizes[0]) as _);

    if SymCryptRsakeyGetValue(
        (*ctx).rsa.key,
        modulus,
        modulus_size,
        &raw mut pubexp64,
        1,
        primes.as_mut_ptr(),
        primes_sizes.as_mut_ptr(),
        2,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        0,
    ) != 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }

    exponents[0] = primes[1].add((primes_sizes[1]) as _);
    exponents[1] = exponents[0].add((primes_sizes[0]) as _);
    coefficient = exponents[1].add((primes_sizes[1]) as _);
    private_exp = coefficient.add((primes_sizes[0]) as _);

    if SymCryptRsakeyGetCrtValue(
        (*ctx).rsa.key,
        exponents.as_mut_ptr(),
        primes_sizes.as_mut_ptr(),
        2,
        coefficient,
        primes_sizes[0],
        private_exp,
        modulus_size,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        0,
    ) != 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }

    *pubexp = pubexp64 as DWORD;
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "C" fn import_private_key_impl(algid: ALG_ID, src: *const BYTE, keylen: DWORD, pubexp: DWORD, ctx: *mut KEY_CONTEXT) -> BOOL {
    let modulus: *const BYTE = src;
    let mut primes: [*const BYTE; 2] = [core::ptr::null(); 2];
    let mut primes_sizes: [SIZE_T; 2] = [0; 2];
    let mut exp64: UINT64 = pubexp as UINT64;

    (*ctx).rsa.flags = SYMCRYPT_FLAG_KEY_NO_FIPS;
    if algid == CALG_RSA_KEYX {
        (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_ENCRYPT;
    } else {
        (*ctx).rsa.flags |= SYMCRYPT_FLAG_RSAKEY_SIGN | SYMCRYPT_FLAG_RSAKEY_ENCRYPT;
    }

    (*ctx).rsa.key = alloc_rsa_key(keylen.wrapping_mul(8), (TRUE) as BOOL);
    if (*ctx).rsa.key.is_null() {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }

    primes[0] = modulus.offset(keylen as isize);
    primes[1] = primes[0].offset((keylen / 2) as isize);

    primes_sizes[0] = (keylen / 2) as SIZE_T;
    primes_sizes[1] = (keylen / 2) as SIZE_T;

    if SymCryptRsakeySetValue(
        modulus,
        keylen as SIZE_T,
        &mut exp64 as *mut UINT64 as PCUINT64,
        1,
        primes.as_mut_ptr(),
        primes_sizes.as_mut_ptr(),
        2,
        SYMCRYPT_NUMBER_FORMAT_LSB_FIRST,
        (*ctx).rsa.flags,
        (*ctx).rsa.key,
    ) != 0
    {
        SetLastError((NTE_FAIL) as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
