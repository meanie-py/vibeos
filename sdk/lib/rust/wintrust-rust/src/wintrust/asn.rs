use crate::prelude::*;
use core::ffi::c_void;

/// The `__EXCEPT_PAGE_FAULT` arm every `__TRY` in asn.c shares. C then returns `ret` as the
/// body last left it; this returns FALSE. A body faulting after setting `ret = TRUE` would
/// report success on output it never finished writing, and the handler's own
/// SetLastError says the call failed.
fn asn_page_fault(r: Option<BOOL>) -> BOOL {
    r.unwrap_or_else(|| {
        unsafe { SetLastError(STATUS_ACCESS_VIOLATION as DWORD) };
        FALSE as BOOL
    })
}

// ---- file-scope preamble (translated) ----
pub type BYTE = u8;
pub type DWORD = u32;
pub type BOOL = i32;
pub type DWORD_PTR = usize;

// ASN_UNIVERSAL | ASN_PRIMITIVE == 0x00 (wincrypt/asn.h), so the expressions reduce to these values.
pub const ASN_BOOL: u32 = 0x01;
pub const ASN_BITSTRING: u32 = 0x03;
pub const ASN_BMPSTRING: u32 = 0x1e;

pub type CryptEncodeObjectFunc = Option<
    unsafe extern "system" fn(
        DWORD,
        LPCSTR,
        *const core::ffi::c_void,
        *mut BYTE,
        *mut DWORD,
    ) -> BOOL,
>;

#[repr(C)]
pub struct AsnEncodeSequenceItem {
    pub pvStructInfo: *const core::ffi::c_void,
    pub encodeFunc: CryptEncodeObjectFunc,
    pub size: DWORD, // used during encoding, not for your use
}

#[repr(C)]
pub struct AsnConstructedItem {
    pub tag: BYTE,
    pub pvStructInfo: *const core::ffi::c_void,
    pub encodeFunc: CryptEncodeObjectFunc,
}

#[repr(C)]
pub struct SPCDigest {
    pub DigestAlgorithm: CRYPT_ALGORITHM_IDENTIFIER,
    pub Digest: CRYPT_HASH_BLOB,
}

#[repr(C)]
pub struct AsnEncodeTagSwappedItem {
    pub tag: BYTE,
    pub pvStructInfo: *const core::ffi::c_void,
    pub encodeFunc: CryptEncodeObjectFunc,
}

pub type CryptDecodeObjectFunc = Option<
    unsafe extern "system" fn(
        DWORD,
        LPCSTR,
        *const BYTE,
        DWORD,
        DWORD,
        *mut core::ffi::c_void,
        *mut DWORD,
    ) -> BOOL,
>;

#[repr(C)]
pub struct AsnDecodeSequenceItem {
    pub tag: BYTE,
    pub offset: DWORD,
    pub decodeFunc: CryptDecodeObjectFunc,
    pub minSize: DWORD,
    pub optional: BOOL,
    pub hasPointer: BOOL,
    pub pointerOffset: DWORD,
    pub size: DWORD,
}
unsafe extern "C" fn CRYPT_EncodeLen(mut len: DWORD, mut pbEncoded: *mut BYTE, mut pcbEncoded: *mut DWORD) -> BOOL {
    let mut bytesNeeded: DWORD;
    let mut significantBytes: DWORD = 0;

    if len <= 0x7f {
        bytesNeeded = 1;
    } else {
        let mut temp: DWORD;

        temp = len;
        significantBytes = ::core::mem::size_of::<DWORD>() as DWORD;
        while !(temp & 0xff000000 != 0) {
            temp <<= 8;
            significantBytes = significantBytes.wrapping_sub(1);
        }
        bytesNeeded = significantBytes.wrapping_add(1);
    }
    if pbEncoded.is_null() {
        *pcbEncoded = bytesNeeded;
        return (TRUE) as BOOL;
    }
    if *pcbEncoded < bytesNeeded {
        SetLastError(ERROR_MORE_DATA);
        return (FALSE) as BOOL;
    }
    if len <= 0x7f {
        *pbEncoded = len as BYTE;
    } else {
        let mut i: DWORD;

        let fresh = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh = (significantBytes | 0x80) as BYTE;
        i = 0;
        while i < significantBytes {
            *pbEncoded
                .offset((significantBytes - i - 1) as isize) = (len & 0xff) as BYTE;
            len >>= 8;
            i = i.wrapping_add(1);
        }
    }
    *pcbEncoded = bytesNeeded;
    return (TRUE) as BOOL;
}
unsafe extern "system" fn CRYPT_AsnEncodeOctets(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = TRUE as BOOL;
    let blob: *const CRYPT_DATA_BLOB = pvStructInfo as *const CRYPT_DATA_BLOB;
    let mut bytesNeeded: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    WINE_TRACE!("(%ld, %p), %p, %ld\n", (*blob).cbData, (*blob).pbData, pbEncoded, *pcbEncoded);
    CRYPT_EncodeLen(
        (*blob).cbData,
        core::ptr::null_mut::<BYTE>(),
        &raw mut lenBytes,
    );
    bytesNeeded = (1 as DWORD)
        .wrapping_add(lenBytes)
        .wrapping_add((*blob).cbData);
    if pbEncoded.is_null() {
        *pcbEncoded = bytesNeeded;
    } else if *pcbEncoded < bytesNeeded {
        *pcbEncoded = bytesNeeded;
        SetLastError(ERROR_MORE_DATA as DWORD);
        ret = FALSE as BOOL;
    } else {
        let fresh16 = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh16 = ASN_OCTETSTRING as BYTE;
        CRYPT_EncodeLen((*blob).cbData, pbEncoded, &raw mut lenBytes);
        pbEncoded = pbEncoded.offset(lenBytes as isize);
        if (*blob).cbData != 0 {
            memcpy(
                pbEncoded as *mut core::ffi::c_void,
                (*blob).pbData as *const core::ffi::c_void,
                (*blob).cbData as usize,
            );
        }
    }
    WINE_TRACE!("returning %d\n", ret);
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcLinkEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcLinkEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcLinkEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1SpcLinkEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("(0x%08lx, %s, %p, %p, %p)\n", dwCertEncodingType, debugstr_a(lpszStructType as *const ::core::ffi::c_char), pvStructInfo, pbEncoded, pcbEncoded);
    let mut pbEncoded = pbEncoded;
    let link: *const SPC_LINK = pvStructInfo as *const SPC_LINK;
    let mut bytesNeeded: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    match (*link).dwLinkChoice {
        SPC_FILE_LINK_CHOICE => {
            let mut fileNameLen: DWORD = 0;
            let mut fileNameLenBytes: DWORD = 0;
            let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            fileNameLen = (if !(*link).__bindgen_anon_1.pwszFile.is_null() {
                (lstrlenW((*link).__bindgen_anon_1.pwszFile as LPCWSTR) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
            } else {
                0 as usize
            }) as DWORD;
            CRYPT_EncodeLen(
                fileNameLen,
                ::core::ptr::null_mut::<BYTE>(),
                &raw mut fileNameLenBytes,
            );
            CRYPT_EncodeLen(
                (1 as DWORD)
                    .wrapping_add(fileNameLenBytes)
                    .wrapping_add(fileNameLen),
                ::core::ptr::null_mut::<BYTE>(),
                &raw mut lenBytes,
            );
            bytesNeeded = (2 as DWORD)
                .wrapping_add(lenBytes)
                .wrapping_add(fileNameLenBytes)
                .wrapping_add(fileNameLen);
            if pbEncoded.is_null() {
                *pcbEncoded = bytesNeeded;
                ret = TRUE as BOOL;
            } else if *pcbEncoded < bytesNeeded {
                SetLastError(ERROR_MORE_DATA as DWORD);
                *pcbEncoded = bytesNeeded;
            } else {
                *pcbEncoded = bytesNeeded;
                let fresh17 = pbEncoded;
                pbEncoded = pbEncoded.offset(1);
                *fresh17 = (ASN_CONSTRUCTOR | ASN_CONTEXT | 2) as BYTE;
                CRYPT_EncodeLen(
                    (1 as DWORD)
                        .wrapping_add(fileNameLenBytes)
                        .wrapping_add(fileNameLen),
                    pbEncoded,
                    &raw mut lenBytes,
                );
                pbEncoded = pbEncoded.offset(lenBytes as isize);
                let fresh18 = pbEncoded;
                pbEncoded = pbEncoded.offset(1);
                *fresh18 = ASN_CONTEXT as BYTE;
                CRYPT_EncodeLen(fileNameLen, pbEncoded, &raw mut fileNameLenBytes);
                pbEncoded = pbEncoded.offset(fileNameLenBytes as isize);
                ptr = (*link).__bindgen_anon_1.pwszFile;
                while !ptr.is_null() && *ptr as ::core::ffi::c_int != 0 {
                    *(pbEncoded as *mut WCHAR) = hton16!(*ptr) as WCHAR;
                    pbEncoded = pbEncoded.offset(::core::mem::size_of::<WCHAR>() as usize as isize);
                    ptr = ptr.offset(1);
                }
                ret = TRUE as BOOL;
            }
        }
        SPC_MONIKER_LINK_CHOICE => {
            let mut classIdLenBytes: DWORD = 0;
            let mut dataLenBytes: DWORD = 0;
            let mut dataLen: DWORD = 0;
            let mut classId: CRYPT_DATA_BLOB = _CRYPTOAPI_BLOB {
                cbData: ::core::mem::size_of::<SPC_UUID>() as DWORD,
                pbData: &raw const (*link).__bindgen_anon_1.Moniker.ClassId as *const BYTE
                    as *mut BYTE,
            };
            CRYPT_EncodeLen(
                classId.cbData,
                ::core::ptr::null_mut::<BYTE>(),
                &raw mut classIdLenBytes,
            );
            CRYPT_EncodeLen(
                (*link).__bindgen_anon_1.Moniker.SerializedData.cbData,
                ::core::ptr::null_mut::<BYTE>(),
                &raw mut dataLenBytes,
            );
            dataLen = (2 as DWORD)
                .wrapping_add(classIdLenBytes)
                .wrapping_add(classId.cbData)
                .wrapping_add(dataLenBytes)
                .wrapping_add((*link).__bindgen_anon_1.Moniker.SerializedData.cbData);
            CRYPT_EncodeLen(dataLen, ::core::ptr::null_mut::<BYTE>(), &raw mut lenBytes);
            bytesNeeded = (1 as DWORD)
                .wrapping_add(dataLen)
                .wrapping_add(lenBytes);
            if pbEncoded.is_null() {
                *pcbEncoded = bytesNeeded;
                ret = TRUE as BOOL;
            } else if *pcbEncoded < bytesNeeded {
                SetLastError(ERROR_MORE_DATA as DWORD);
                *pcbEncoded = bytesNeeded;
            } else {
                let mut size: DWORD = 0;
                *pcbEncoded = bytesNeeded;
                let fresh19 = pbEncoded;
                pbEncoded = pbEncoded.offset(1);
                *fresh19 = (ASN_CONSTRUCTOR | ASN_CONTEXT | 1) as BYTE;
                CRYPT_EncodeLen(dataLen, pbEncoded, &raw mut lenBytes);
                pbEncoded = pbEncoded.offset(lenBytes as isize);
                size = (1 as DWORD)
                    .wrapping_add(classIdLenBytes)
                    .wrapping_add(classId.cbData);
                CRYPT_AsnEncodeOctets(
                    X509_ASN_ENCODING as DWORD,
                    ::core::ptr::null::<CHAR>(),
                    &raw mut classId as *const ::core::ffi::c_void,
                    pbEncoded,
                    &raw mut size,
                );
                pbEncoded = pbEncoded.offset(size as isize);
                size = (1 as DWORD)
                    .wrapping_add(dataLenBytes)
                    .wrapping_add((*link).__bindgen_anon_1.Moniker.SerializedData.cbData);
                CRYPT_AsnEncodeOctets(
                    X509_ASN_ENCODING as DWORD,
                    ::core::ptr::null::<CHAR>(),
                    &raw const (*link).__bindgen_anon_1.Moniker.SerializedData
                        as *const ::core::ffi::c_void,
                    pbEncoded,
                    &raw mut size,
                );
                pbEncoded = pbEncoded.offset(size as isize);
                ret = TRUE as BOOL;
            }
        }
        SPC_URL_LINK_CHOICE => {
            let mut ptr_0: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            let mut urlLen: DWORD = 0;
            ret = TRUE as BOOL;
            urlLen = 0 as DWORD;
            ptr_0 = (*link).__bindgen_anon_1.pwszUrl;
            while !ptr_0.is_null() && *ptr_0 as ::core::ffi::c_int != 0 && ret != 0 {
                if *ptr_0 as ::core::ffi::c_int > 0x7f as ::core::ffi::c_int {
                    *pcbEncoded = 0 as DWORD;
                    SetLastError(CRYPT_E_INVALID_IA5_STRING as DWORD);
                    ret = FALSE as BOOL;
                } else {
                    urlLen = urlLen.wrapping_add(1);
                }
                ptr_0 = ptr_0.offset(1);
            }
            if ret != 0 {
                CRYPT_EncodeLen(urlLen, ::core::ptr::null_mut::<BYTE>(), &raw mut lenBytes);
                bytesNeeded = (1 as DWORD)
                    .wrapping_add(lenBytes)
                    .wrapping_add(urlLen);
                if pbEncoded.is_null() {
                    *pcbEncoded = bytesNeeded;
                } else if *pcbEncoded < bytesNeeded {
                    SetLastError(ERROR_MORE_DATA as DWORD);
                    *pcbEncoded = bytesNeeded;
                    ret = FALSE as BOOL;
                } else {
                    *pcbEncoded = bytesNeeded;
                    let fresh20 = pbEncoded;
                    pbEncoded = pbEncoded.offset(1);
                    *fresh20 = ASN_CONTEXT as BYTE;
                    CRYPT_EncodeLen(urlLen, pbEncoded, &raw mut lenBytes);
                    pbEncoded = pbEncoded.offset(lenBytes as isize);
                    ptr_0 = (*link).__bindgen_anon_1.pwszUrl;
                    while !ptr_0.is_null() && *ptr_0 as ::core::ffi::c_int != 0 {
                        let fresh21 = pbEncoded;
                        pbEncoded = pbEncoded.offset(1);
                        *fresh21 = *ptr_0 as BYTE;
                        ptr_0 = ptr_0.offset(1);
                    }
                }
            }
        }
        _ => {
            SetLastError(E_INVALIDARG as DWORD);
        }
    }
    if _SEH2_Volatile0 != 0
        || 0 as ::core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as ::core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    WINE_TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "C" fn CRYPT_AsnEncodeSequence(
    mut dwCertEncodingType: DWORD,
    mut items: *mut AsnEncodeSequenceItem,
    mut cItem: DWORD,
    mut pbEncoded: *mut BYTE,
    mut pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut i: DWORD = 0;
    let mut dataLen: DWORD = 0;

    i = 0;
    ret = (TRUE) as BOOL;
    while ret != 0 && i < cItem {
        ret = (*items.offset(i as isize))
            .encodeFunc
            .unwrap_unchecked()(
            dwCertEncodingType,
            ::core::ptr::null::<CHAR>(),
            (*items.offset(i as isize)).pvStructInfo,
            ::core::ptr::null_mut::<BYTE>(),
            core::ptr::addr_of_mut!((*items.offset(i as isize)).size),
        );
        /* Some functions propagate their errors through the size */
        if ret == 0 {
            *pcbEncoded = (*items.offset(i as isize)).size;
        }
        dataLen = dataLen.wrapping_add((*items.offset(i as isize)).size);
        i = i.wrapping_add(1);
    }
    if ret != 0 {
        let mut lenBytes: DWORD = 0;
        let mut bytesNeeded: DWORD = 0;

        CRYPT_EncodeLen(dataLen, ::core::ptr::null_mut::<BYTE>(), core::ptr::addr_of_mut!(lenBytes));
        bytesNeeded = (1 as DWORD)
            .wrapping_add(lenBytes)
            .wrapping_add(dataLen);
        if pbEncoded.is_null() {
            *pcbEncoded = bytesNeeded;
        } else if *pcbEncoded < bytesNeeded {
            *pcbEncoded = bytesNeeded;
            SetLastError(ERROR_MORE_DATA);
            ret = (FALSE) as BOOL;
        } else {
            *pcbEncoded = bytesNeeded;
            *pbEncoded = (ASN_SEQUENCE as u8);
            pbEncoded = pbEncoded.offset(1);
            CRYPT_EncodeLen(dataLen, pbEncoded, core::ptr::addr_of_mut!(lenBytes));
            pbEncoded = pbEncoded.offset(lenBytes as isize);
            i = 0;
            while ret != 0 && i < cItem {
                ret = (*items.offset(i as isize))
                    .encodeFunc
                    .unwrap_unchecked()(
                    dwCertEncodingType,
                    ::core::ptr::null::<CHAR>(),
                    (*items.offset(i as isize)).pvStructInfo,
                    pbEncoded,
                    core::ptr::addr_of_mut!((*items.offset(i as isize)).size),
                );
                /* Some functions propagate their errors through the size */
                if ret == 0 {
                    *pcbEncoded = (*items.offset(i as isize)).size;
                }
                pbEncoded = pbEncoded.offset((*items.offset(i as isize)).size as isize);
                i = i.wrapping_add(1);
            }
        }
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `CRYPT_AsnEncodeBits_body`, caught here (see `asn_page_fault`).
unsafe extern "system" fn CRYPT_AsnEncodeBits(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| CRYPT_AsnEncodeBits_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn CRYPT_AsnEncodeBits_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut _SEH2_Volatile0_local: ::core::ffi::c_int = 0;
    let mut _SEH2_VolatileExceptionCode_local: ::core::ffi::c_int = 0;
    {
        let blob: *const CRYPT_BIT_BLOB = pvStructInfo as *const CRYPT_BIT_BLOB;
        let mut bytesNeeded: DWORD = 0;
        let mut lenBytes: DWORD = 0;
        let mut dataBytes: DWORD = 0;
        let mut unusedBits: BYTE = 0;
        /* yep, MS allows cUnusedBits to be >= 8 */
        if (*blob).cUnusedBits == 0 {
            dataBytes = (*blob).cbData;
            unusedBits = 0 as BYTE;
        } else if (*blob).cbData.wrapping_mul(8 as DWORD)
            > (*blob).cUnusedBits
        {
            dataBytes = (*blob)
                .cbData
                .wrapping_mul(8 as DWORD)
                .wrapping_sub((*blob).cUnusedBits)
                .wrapping_div(8 as DWORD)
                .wrapping_add(1 as DWORD);
            unusedBits = (if (*blob).cUnusedBits >= 8 as DWORD {
                (*blob).cUnusedBits.wrapping_div(8 as DWORD)
            } else {
                (*blob).cUnusedBits
            }) as BYTE;
        } else {
            dataBytes = 0 as DWORD;
            unusedBits = 0 as BYTE;
        }
        CRYPT_EncodeLen(
            dataBytes.wrapping_add(1 as DWORD),
            ::core::ptr::null_mut::<BYTE>(),
            &raw mut lenBytes,
        );
        bytesNeeded = (1 as DWORD)
            .wrapping_add(lenBytes)
            .wrapping_add(dataBytes)
            .wrapping_add(1 as DWORD);
        if pbEncoded.is_null() {
            *pcbEncoded = bytesNeeded;
            ret = TRUE as BOOL;
        } else if *pcbEncoded < bytesNeeded {
            *pcbEncoded = bytesNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
        } else {
            ret = TRUE as BOOL;
            *pcbEncoded = bytesNeeded;
            let fresh23 = pbEncoded;
            pbEncoded = pbEncoded.offset(1);
            *fresh23 = ASN_BITSTRING as BYTE;
            CRYPT_EncodeLen(
                dataBytes.wrapping_add(1 as DWORD),
                pbEncoded,
                &raw mut lenBytes,
            );
            pbEncoded = pbEncoded.offset(lenBytes as isize);
            let fresh24 = pbEncoded;
            pbEncoded = pbEncoded.offset(1);
            *fresh24 = unusedBits;
            if dataBytes != 0 {
                let mask: BYTE = ((0xff as ::core::ffi::c_int)
                    << unusedBits as ::core::ffi::c_int) as BYTE;
                if dataBytes > 1 as DWORD {
                    memcpy(
                        pbEncoded as *mut ::core::ffi::c_void,
                        (*blob).pbData as *const ::core::ffi::c_void,
                        dataBytes.wrapping_sub(1 as DWORD) as usize,
                    );
                    pbEncoded = pbEncoded
                        .offset(dataBytes.wrapping_sub(1 as DWORD) as isize);
                }
                *pbEncoded = (*(*blob)
                    .pbData
                    .offset(dataBytes as isize)
                    .offset(-(1 as isize))
                    as ::core::ffi::c_int
                    & mask as ::core::ffi::c_int) as BYTE;
            }
        }
    }
    if _SEH2_Volatile0_local != 0
        || 0 as ::core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode_local as DWORD == 0xc0000005 as ::core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeConstructed(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    mut pbEncoded: LPBYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let item: *const AsnConstructedItem = pvStructInfo as *const AsnConstructedItem;
    let mut len: DWORD = 0;

    ret = (*item).encodeFunc.unwrap_unchecked()(
        dwCertEncodingType,
        lpszStructType,
        (*item).pvStructInfo,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(len),
    );
    if ret != 0 {
        let mut dataLen: DWORD = 0;
        let bytesNeeded: DWORD;

        CRYPT_EncodeLen(len, core::ptr::null_mut(), core::ptr::addr_of_mut!(dataLen));
        bytesNeeded = 1 + dataLen + len;
        if pbEncoded.is_null() {
            *pcbEncoded = bytesNeeded;
        } else if *pcbEncoded < bytesNeeded {
            *pcbEncoded = bytesNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = (FALSE) as BOOL;
        } else {
            *pcbEncoded = bytesNeeded;
            let fresh = pbEncoded;
            pbEncoded = pbEncoded.add(1);
            *fresh = (ASN_CONTEXT | ASN_CONSTRUCTOR | ((*item).tag as core::ffi::c_int) as u32) as BYTE;
            CRYPT_EncodeLen(len, pbEncoded, core::ptr::addr_of_mut!(dataLen));
            pbEncoded = pbEncoded.add(dataLen as usize);
            ret = (*item).encodeFunc.unwrap_unchecked()(
                dwCertEncodingType,
                lpszStructType,
                (*item).pvStructInfo,
                pbEncoded,
                core::ptr::addr_of_mut!(len),
            );
            if ret == 0 {
                /* Some functions propagate their errors through the size */
                *pcbEncoded = len;
            }
        }
    } else {
        /* Some functions propagate their errors through the size */
        *pcbEncoded = len;
    }
    ret
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcPeImageDataEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcPeImageDataEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcPeImageDataEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1SpcPeImageDataEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let imageData: *const SPC_PE_IMAGE_DATA = pvStructInfo as *const SPC_PE_IMAGE_DATA;
    let mut ret: BOOL = (FALSE) as BOOL;

    WINE_TRACE!("(0x%08lx, %s, %p, %p, %p)\n", dwCertEncodingType, debugstr_a(lpszStructType as *const core::ffi::c_char), pvStructInfo, pbEncoded, pcbEncoded);

    let mut items: [AsnEncodeSequenceItem; 2] = core::mem::zeroed();
    items[0].pvStructInfo = 0 as *const core::ffi::c_void;

    let mut constructed: AsnConstructedItem = AsnConstructedItem {
        tag: 0 as BYTE,
        pvStructInfo: (*imageData).pFile as *const core::ffi::c_void,
        encodeFunc: Some(
            WVTAsn1SpcLinkEncode,
        ),
    };
    let mut cItem: DWORD = 0;

    if (*imageData).Flags.cbData != 0 {
        items[cItem as usize].pvStructInfo =
            &raw const (*imageData).Flags as *const core::ffi::c_void;
        items[cItem as usize].encodeFunc = Some(CRYPT_AsnEncodeBits);
        cItem = cItem.wrapping_add(1);
    }
    if !(*imageData).pFile.is_null() {
        items[cItem as usize].pvStructInfo = &raw mut constructed as *const core::ffi::c_void;
        items[cItem as usize].encodeFunc = Some(CRYPT_AsnEncodeConstructed);
        cItem = cItem.wrapping_add(1);
    }

    ret = CRYPT_AsnEncodeSequence(
        dwCertEncodingType,
        &raw mut items as *mut AsnEncodeSequenceItem,
        cItem,
        pbEncoded,
        pcbEncoded,
    );

    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    WINE_TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeOid(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let pszObjId: LPCSTR = pvStructInfo as LPCSTR;
    let mut bytesNeeded: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut firstPos: core::ffi::c_int = 0;
    let mut firstByte: BYTE = 0;

    if !pszObjId.is_null() {
        let mut ptr: *const core::ffi::c_char = core::ptr::null();
        let mut val1: core::ffi::c_int = 0;
        let mut val2: core::ffi::c_int = 0;

        if sscanf(
            pszObjId as *const core::ffi::c_char,
            b"%d.%d%n\0" as *const u8 as *const core::ffi::c_char,
            core::ptr::addr_of_mut!(val1),
            core::ptr::addr_of_mut!(val2),
            core::ptr::addr_of_mut!(firstPos),
        ) != 2
        {
            SetLastError((CRYPT_E_ASN1_ERROR) as DWORD);
            return (FALSE) as BOOL;
        }
        bytesNeeded = bytesNeeded.wrapping_add(1);
        firstByte = (val1 * 40 + val2) as BYTE;
        ptr = pszObjId.offset(firstPos as isize) as *const core::ffi::c_char;
        if *ptr as core::ffi::c_int == '.' as core::ffi::c_int {
            ptr = ptr.offset(1);
            firstPos += 1;
        }
        while ret != 0 && *ptr as core::ffi::c_int != 0 {
            let mut pos: core::ffi::c_int = 0;

            /* note I assume each component is at most 32-bits long in base 2 */
            if sscanf(
                ptr,
                b"%d%n\0" as *const u8 as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(val1),
                core::ptr::addr_of_mut!(pos),
            ) == 1
            {
                if val1 >= 0x10000000 {
                    bytesNeeded = bytesNeeded.wrapping_add(5);
                } else if val1 >= 0x200000 {
                    bytesNeeded = bytesNeeded.wrapping_add(4);
                } else if val1 >= 0x4000 {
                    bytesNeeded = bytesNeeded.wrapping_add(3);
                } else if val1 >= 0x80 {
                    bytesNeeded = bytesNeeded.wrapping_add(2);
                } else {
                    bytesNeeded = bytesNeeded.wrapping_add(1);
                }
                ptr = ptr.offset(pos as isize);
                if *ptr as core::ffi::c_int == '.' as core::ffi::c_int {
                    ptr = ptr.offset(1);
                }
            } else {
                SetLastError((CRYPT_E_ASN1_ERROR) as DWORD);
                return (FALSE) as BOOL;
            }
        }
        CRYPT_EncodeLen(
            bytesNeeded,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(lenBytes),
        );
    } else {
        lenBytes = 1;
    }
    bytesNeeded = bytesNeeded
        .wrapping_add(1)
        .wrapping_add(lenBytes);
    if !pbEncoded.is_null() {
        if *pcbEncoded < bytesNeeded {
            SetLastError(ERROR_MORE_DATA);
            ret = (FALSE) as BOOL;
        } else {
            *pbEncoded = (ASN_OBJECTIDENTIFIER as u8);
            pbEncoded = pbEncoded.offset(1);
            CRYPT_EncodeLen(
                bytesNeeded
                    .wrapping_sub(1)
                    .wrapping_sub(lenBytes),
                pbEncoded,
                core::ptr::addr_of_mut!(lenBytes),
            );
            pbEncoded = pbEncoded.offset(lenBytes as isize);
            if !pszObjId.is_null() {
                let mut ptr: *const core::ffi::c_char = core::ptr::null();
                let mut val: core::ffi::c_int = 0;
                let mut pos: core::ffi::c_int = 0;

                *pbEncoded = firstByte;
                pbEncoded = pbEncoded.offset(1);
                ptr = pszObjId.offset(firstPos as isize) as *const core::ffi::c_char;
                while ret != 0 && *ptr as core::ffi::c_int != 0 {
                    sscanf(
                        ptr,
                        b"%d%n\0" as *const u8 as *const core::ffi::c_char,
                        core::ptr::addr_of_mut!(val),
                        core::ptr::addr_of_mut!(pos),
                    );
                    {
                        let mut outBytes: [core::ffi::c_uchar; 5] =
                            [0; 5];
                        let mut numBytes: core::ffi::c_int = 0;
                        let mut i: core::ffi::c_int = 0;

                        if val >= 0x10000000 {
                            numBytes = 5;
                        } else if val >= 0x200000 {
                            numBytes = 4;
                        } else if val >= 0x4000 {
                            numBytes = 3;
                        } else if val >= 0x80 {
                            numBytes = 2;
                        } else {
                            numBytes = 1;
                        }
                        i = numBytes;
                        while i > 0 {
                            outBytes[(i - 1) as usize] =
                                (val & 0x7f) as core::ffi::c_uchar;
                            val >>= 7;
                            i -= 1;
                        }
                        i = 0;
                        while i < numBytes - 1 {
                            *pbEncoded = (outBytes[i as usize] as core::ffi::c_int
                                | 0x80)
                                as BYTE;
                            pbEncoded = pbEncoded.offset(1);
                            i += 1;
                        }
                        *pbEncoded = outBytes[i as usize] as BYTE;
                        pbEncoded = pbEncoded.offset(1);
                        ptr = ptr.offset(pos as isize);
                        if *ptr as core::ffi::c_int == '.' as core::ffi::c_int {
                            ptr = ptr.offset(1);
                        }
                    }
                }
            }
        }
    }
    *pcbEncoded = bytesNeeded;
    return ret;
}

unsafe extern "system" fn CRYPT_CopyEncodedBlob(
    mut dwCertEncodingType: DWORD,
    mut lpszStructType: LPCSTR,
    mut pvStructInfo: *const ::core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    mut pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut blob: *const CRYPT_DER_BLOB = pvStructInfo as *const CRYPT_DER_BLOB;
    let mut ret: BOOL = (TRUE) as BOOL;
    if pbEncoded.is_null() {
        *pcbEncoded = (*blob).cbData;
    } else if *pcbEncoded < (*blob).cbData {
        *pcbEncoded = (*blob).cbData;
        SetLastError(ERROR_MORE_DATA as DWORD);
        ret = FALSE as BOOL;
    } else {
        if (*blob).cbData != 0 {
            memcpy(
                pbEncoded as *mut ::core::ffi::c_void,
                (*blob).pbData as *const ::core::ffi::c_void,
                (*blob).cbData as usize,
            );
        }
        *pcbEncoded = (*blob).cbData;
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeAlgorithmIdWithNullParams(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let algo: *const CRYPT_ALGORITHM_IDENTIFIER = pvStructInfo as *const CRYPT_ALGORITHM_IDENTIFIER;
    static mut asn1Null: [BYTE; 2] = [ASN_NULL as BYTE, 0 as BYTE];
    static mut nullBlob: CRYPT_DATA_BLOB = unsafe {
        CRYPT_DATA_BLOB {
            cbData: core::mem::size_of::<[BYTE; 2]>() as DWORD,
            pbData: &raw const asn1Null as *const BYTE as *mut BYTE,
        }
    };
    let mut ret: BOOL;
    let mut items: [AsnEncodeSequenceItem; 2 as usize] = [
        AsnEncodeSequenceItem {
            pvStructInfo: (*algo).pszObjId as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeOid),
            size: 0 as DWORD,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
            encodeFunc: Some(CRYPT_CopyEncodedBlob),
            size: 0 as DWORD,
        },
    ];
    let mut cItem: DWORD = 2 as DWORD;

    if (*algo).Parameters.cbData != 0 {
        items[1 as usize].pvStructInfo =
            &raw const (*algo).Parameters as *const core::ffi::c_void;
    } else if !(*algo).pszObjId.is_null() {
        items[1 as usize].pvStructInfo =
            &raw const nullBlob as *const core::ffi::c_void;
    } else {
        cItem = cItem.wrapping_sub(1 as DWORD);
    }
    ret = CRYPT_AsnEncodeSequence(
        dwCertEncodingType,
        &raw mut items as *mut AsnEncodeSequenceItem,
        cItem,
        pbEncoded,
        pcbEncoded,
    );
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeAttributeTypeValue(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let typeValue: *const CRYPT_ATTRIBUTE_TYPE_VALUE = pvStructInfo as *const CRYPT_ATTRIBUTE_TYPE_VALUE;
    let mut items: [AsnEncodeSequenceItem; 2] = [
        AsnEncodeSequenceItem {
            pvStructInfo: (*typeValue).pszObjId as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeOid),
            size: 0,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: core::ptr::addr_of!((*typeValue).Value) as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_CopyEncodedBlob),
            size: 0,
        },
    ];

    return CRYPT_AsnEncodeSequence(
        X509_ASN_ENCODING,
        core::ptr::addr_of_mut!(items) as *mut AsnEncodeSequenceItem,
        ARRAY_SIZE!(items),
        pbEncoded,
        pcbEncoded,
    );
}
unsafe extern "system" fn CRYPT_AsnEncodeSPCDigest(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let digest: *const SPCDigest = pvStructInfo as *const SPCDigest;
    let mut items: [AsnEncodeSequenceItem; 2] = [
        AsnEncodeSequenceItem {
            pvStructInfo: core::ptr::addr_of!((*digest).DigestAlgorithm) as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeAlgorithmIdWithNullParams),
            size: 0 as DWORD,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: core::ptr::addr_of!((*digest).Digest) as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeOctets),
            size: 0 as DWORD,
        },
    ];

    return CRYPT_AsnEncodeSequence(
        X509_ASN_ENCODING as DWORD,
        core::ptr::addr_of_mut!(items) as *mut AsnEncodeSequenceItem,
        ARRAY_SIZE!(items),
        pbEncoded,
        pcbEncoded,
    );
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcIndirectDataContentEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcIndirectDataContentEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcIndirectDataContentEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1SpcIndirectDataContentEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    TRACE!(
        "(0x%08lx, %s, %p, %p, %p)\n",
        dwCertEncodingType,
        debugstr_a(lpszStructType as *const i8),
        pvStructInfo,
        pbEncoded,
        pcbEncoded
    );

    // __TRY
    {
        let data: *const SPC_INDIRECT_DATA_CONTENT = pvStructInfo as *const SPC_INDIRECT_DATA_CONTENT;
        let mut items: [AsnEncodeSequenceItem; 2] = [
            AsnEncodeSequenceItem {
                pvStructInfo: core::ptr::addr_of!((*data).Data) as *const core::ffi::c_void,
                encodeFunc: Some(
                    CRYPT_AsnEncodeAttributeTypeValue,
                ),
                size: 0,
            },
            AsnEncodeSequenceItem {
                pvStructInfo: core::ptr::addr_of!((*data).DigestAlgorithm) as *const core::ffi::c_void,
                encodeFunc: Some(
                    CRYPT_AsnEncodeSPCDigest,
                ),
                size: 0,
            },
        ];

        ret = CRYPT_AsnEncodeSequence(
            X509_ASN_ENCODING,
            core::ptr::addr_of_mut!(items) as *mut AsnEncodeSequenceItem,
            ARRAY_SIZE!(items),
            pbEncoded,
            pcbEncoded,
        );
    }
    // _SEH2_Volatile0
    if _SEH2_Volatile0 != 0
        || (0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD)
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    // __ENDTRY
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeBMPString(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = TRUE as BOOL;
    let str: LPCWSTR = pvStructInfo as LPCWSTR;
    let mut bytesNeeded: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    let mut strLen: DWORD = 0;

    if !str.is_null() {
        strLen = lstrlenW(str) as DWORD;
    } else {
        strLen = 0 as DWORD;
    }
    CRYPT_EncodeLen(
        strLen.wrapping_mul(2 as DWORD),
        core::ptr::null_mut::<BYTE>(),
        &raw mut lenBytes,
    );
    bytesNeeded = (1 as DWORD)
        .wrapping_add(lenBytes)
        .wrapping_add(strLen.wrapping_mul(2 as DWORD));

    if pbEncoded.is_null() {
        *pcbEncoded = bytesNeeded;
    } else if *pcbEncoded < bytesNeeded {
        *pcbEncoded = bytesNeeded;
        SetLastError(ERROR_MORE_DATA as DWORD);
        ret = FALSE as BOOL;
    } else {
        let mut i: DWORD = 0;

        *pcbEncoded = bytesNeeded;
        let fresh30 = pbEncoded;
        pbEncoded = pbEncoded.add(1);
        *fresh30 = ASN_BMPSTRING as BYTE;
        CRYPT_EncodeLen(
            strLen.wrapping_mul(2 as DWORD),
            pbEncoded,
            &raw mut lenBytes,
        );
        pbEncoded = pbEncoded.add(lenBytes as usize);
        i = 0 as DWORD;
        while i < strLen {
            let fresh31 = pbEncoded;
            pbEncoded = pbEncoded.add(1);
            *fresh31 = ((*str.add(i as usize) as core::ffi::c_int
                & 0xff00 as core::ffi::c_int)
                >> 8 as core::ffi::c_int) as BYTE;
            let fresh32 = pbEncoded;
            pbEncoded = pbEncoded.add(1);
            *fresh32 = (*str.add(i as usize) as core::ffi::c_int
                & 0x00ff as core::ffi::c_int) as BYTE;
            i = i.wrapping_add(1);
        }
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnEncodeSwapTag(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let item: *const AsnEncodeTagSwappedItem = pvStructInfo as *const AsnEncodeTagSwappedItem;

    ret = ((*item).encodeFunc.unwrap_unchecked())(
        dwCertEncodingType,
        lpszStructType,
        (*item).pvStructInfo,
        pbEncoded,
        pcbEncoded,
    );
    if ret != 0 && !pbEncoded.is_null() {
        *pbEncoded = (*item).tag;
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcSpOpusInfoEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcSpOpusInfoEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcSpOpusInfoEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1SpcSpOpusInfoEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut info: *const SPC_SP_OPUS_INFO = pvStructInfo as *const SPC_SP_OPUS_INFO;
    if !(*info).pMoreInfo.is_null()
        && (*(*info).pMoreInfo).dwLinkChoice != SPC_URL_LINK_CHOICE as DWORD
        && (*(*info).pMoreInfo).dwLinkChoice != SPC_MONIKER_LINK_CHOICE as DWORD
        && (*(*info).pMoreInfo).dwLinkChoice != SPC_FILE_LINK_CHOICE as DWORD
    {
        SetLastError(E_INVALIDARG as DWORD);
    } else if !(*info).pPublisherInfo.is_null()
        && (*(*info).pPublisherInfo).dwLinkChoice != SPC_URL_LINK_CHOICE as DWORD
        && (*(*info).pPublisherInfo).dwLinkChoice != SPC_MONIKER_LINK_CHOICE as DWORD
        && (*(*info).pPublisherInfo).dwLinkChoice != SPC_FILE_LINK_CHOICE as DWORD
    {
        SetLastError(E_INVALIDARG as DWORD);
    } else {
        let mut items: [AsnEncodeSequenceItem; 3] = [
            AsnEncodeSequenceItem {
                pvStructInfo: 0 as *const core::ffi::c_void,
                encodeFunc: None,
                size: 0,
            },
            AsnEncodeSequenceItem {
                pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
                encodeFunc: None,
                size: 0,
            },
            AsnEncodeSequenceItem {
                pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
                encodeFunc: None,
                size: 0,
            },
        ];
        let mut constructed: [AsnConstructedItem; 3] = [
            AsnConstructedItem {
                tag: 0 as BYTE,
                pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
                encodeFunc: None,
            },
            AsnConstructedItem {
                tag: 0,
                pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
                encodeFunc: None,
            },
            AsnConstructedItem {
                tag: 0,
                pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
                encodeFunc: None,
            },
        ];
        let mut swapped: AsnEncodeTagSwappedItem = AsnEncodeTagSwappedItem {
            tag: 0,
            pvStructInfo: core::ptr::null::<core::ffi::c_void>(),
            encodeFunc: None,
        };
        let mut cItem: DWORD = 0 as DWORD;
        let mut cConstructed: DWORD = 0 as DWORD;

        if !(*info).pwszProgramName.is_null() {
            swapped.tag = ASN_CONTEXT as BYTE;
            swapped.pvStructInfo = (*info).pwszProgramName as *const core::ffi::c_void;
            swapped.encodeFunc = Some(CRYPT_AsnEncodeBMPString);
            constructed[cConstructed as usize].tag = 0 as BYTE;
            constructed[cConstructed as usize].pvStructInfo =
                core::ptr::addr_of_mut!(swapped) as *const core::ffi::c_void;
            constructed[cConstructed as usize].encodeFunc = Some(CRYPT_AsnEncodeSwapTag);
            items[cItem as usize].pvStructInfo =
                (core::ptr::addr_of_mut!(constructed) as *mut AsnConstructedItem)
                    .offset(cConstructed as isize) as *const core::ffi::c_void;
            items[cItem as usize].encodeFunc = Some(CRYPT_AsnEncodeConstructed);
            cConstructed = cConstructed.wrapping_add(1);
            cItem = cItem.wrapping_add(1);
        }
        if !(*info).pMoreInfo.is_null() {
            constructed[cConstructed as usize].tag = 1 as BYTE;
            constructed[cConstructed as usize].pvStructInfo =
                (*info).pMoreInfo as *const core::ffi::c_void;
            constructed[cConstructed as usize].encodeFunc = Some(WVTAsn1SpcLinkEncode);
            items[cItem as usize].pvStructInfo =
                (core::ptr::addr_of_mut!(constructed) as *mut AsnConstructedItem)
                    .offset(cConstructed as isize) as *const core::ffi::c_void;
            items[cItem as usize].encodeFunc = Some(CRYPT_AsnEncodeConstructed);
            cConstructed = cConstructed.wrapping_add(1);
            cItem = cItem.wrapping_add(1);
        }
        if !(*info).pPublisherInfo.is_null() {
            constructed[cConstructed as usize].tag = 2 as BYTE;
            constructed[cConstructed as usize].pvStructInfo =
                (*info).pPublisherInfo as *const core::ffi::c_void;
            constructed[cConstructed as usize].encodeFunc = Some(WVTAsn1SpcLinkEncode);
            items[cItem as usize].pvStructInfo =
                (core::ptr::addr_of_mut!(constructed) as *mut AsnConstructedItem)
                    .offset(cConstructed as isize) as *const core::ffi::c_void;
            items[cItem as usize].encodeFunc = Some(CRYPT_AsnEncodeConstructed);
            cConstructed = cConstructed.wrapping_add(1);
            cItem = cItem.wrapping_add(1);
        }
        ret = CRYPT_AsnEncodeSequence(
            X509_ASN_ENCODING as DWORD,
            core::ptr::addr_of_mut!(items) as *mut AsnEncodeSequenceItem,
            cItem,
            pbEncoded,
            pcbEncoded,
        );
    }
    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `CRYPT_AsnEncodeInteger_body`, caught here (see `asn_page_fault`).
unsafe extern "C" fn CRYPT_AsnEncodeInteger(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| CRYPT_AsnEncodeInteger_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn CRYPT_AsnEncodeInteger_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut significantBytes: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    let mut bytesNeeded: DWORD = 0;
    let mut padByte: BYTE = 0 as BYTE;
    let mut pad: BOOL = FALSE as BOOL;
    let mut pbEncoded: *mut BYTE = pbEncoded;
    let blob: *const CRYPT_INTEGER_BLOB = pvStructInfo as *const CRYPT_INTEGER_BLOB;

    significantBytes = (*blob).cbData;
    if significantBytes != 0 {
        if (*(*blob)
            .pbData
            .offset(significantBytes.wrapping_sub(1 as DWORD) as isize)
            as core::ffi::c_int)
            & (0x80 as core::ffi::c_int)
            != 0
        {
            while significantBytes > (0 as DWORD)
                && (*(*blob)
                    .pbData
                    .offset(significantBytes.wrapping_sub(1 as DWORD) as isize)
                    as core::ffi::c_int)
                    == (0xff as core::ffi::c_int)
            {
                significantBytes = significantBytes.wrapping_sub(1);
            }
            if (*(*blob)
                .pbData
                .offset(significantBytes.wrapping_sub(1 as DWORD) as isize)
                as core::ffi::c_int)
                < (0x80 as core::ffi::c_int)
            {
                padByte = 0xff as BYTE;
                pad = TRUE as BOOL;
            }
        } else {
            while significantBytes > (0 as DWORD)
                && *(*blob)
                    .pbData
                    .offset(significantBytes.wrapping_sub(1 as DWORD) as isize)
                    == 0
            {
                significantBytes = significantBytes.wrapping_sub(1);
            }
            if significantBytes == (0 as DWORD) {
                significantBytes = 1 as DWORD;
            }
            if (*(*blob)
                .pbData
                .offset(significantBytes.wrapping_sub(1 as DWORD) as isize)
                as core::ffi::c_int)
                > (0x7f as core::ffi::c_int)
            {
                padByte = 0 as BYTE;
                pad = TRUE as BOOL;
            }
        }
    }
    if pad != 0 {
        CRYPT_EncodeLen(
            significantBytes.wrapping_add(1 as DWORD),
            core::ptr::null_mut::<BYTE>(),
            core::ptr::addr_of_mut!(lenBytes),
        );
    } else {
        CRYPT_EncodeLen(
            significantBytes,
            core::ptr::null_mut::<BYTE>(),
            core::ptr::addr_of_mut!(lenBytes),
        );
    }
    bytesNeeded = (1 as DWORD)
        .wrapping_add(lenBytes)
        .wrapping_add(significantBytes);
    if pad != 0 {
        bytesNeeded = bytesNeeded.wrapping_add(1);
    }
    if pbEncoded.is_null() {
        *pcbEncoded = bytesNeeded;
        ret = TRUE as BOOL;
    } else if *pcbEncoded < bytesNeeded {
        *pcbEncoded = bytesNeeded;
        SetLastError(ERROR_MORE_DATA as DWORD);
        ret = FALSE as BOOL;
    } else {
        *pcbEncoded = bytesNeeded;
        let fresh33 = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh33 = ASN_INTEGER as BYTE;
        if pad != 0 {
            CRYPT_EncodeLen(
                significantBytes.wrapping_add(1 as DWORD),
                pbEncoded,
                core::ptr::addr_of_mut!(lenBytes),
            );
            pbEncoded = pbEncoded.offset(lenBytes as isize);
            let fresh34 = pbEncoded;
            pbEncoded = pbEncoded.offset(1);
            *fresh34 = padByte;
        } else {
            CRYPT_EncodeLen(
                significantBytes,
                pbEncoded,
                core::ptr::addr_of_mut!(lenBytes),
            );
            pbEncoded = pbEncoded.offset(lenBytes as isize);
        }
        while significantBytes > (0 as DWORD) {
            let fresh35 = pbEncoded;
            pbEncoded = pbEncoded.offset(1);
            *fresh35 = *(*blob)
                .pbData
                .offset(significantBytes.wrapping_sub(1 as DWORD) as isize);
            significantBytes = significantBytes.wrapping_sub(1);
        }
        ret = TRUE as BOOL;
    }
    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError(STATUS_ACCESS_VIOLATION as DWORD);
        ret = FALSE as BOOL;
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeInt(dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pvStructInfo: *const core::ffi::c_void, pbEncoded: *mut BYTE, pcbEncoded: *mut DWORD) -> BOOL {
    let mut blob: CRYPT_INTEGER_BLOB = CRYPT_INTEGER_BLOB {
        cbData: core::mem::size_of::<INT>() as DWORD,
        pbData: pvStructInfo as *mut BYTE,
    };
    return CRYPT_AsnEncodeInteger(dwCertEncodingType, X509_MULTI_BYTE_INTEGER, core::ptr::addr_of_mut!(blob) as *const core::ffi::c_void, pbEncoded, pcbEncoded);
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1CatMemberInfoEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1CatMemberInfoEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1CatMemberInfoEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1CatMemberInfoEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    TRACE!(
        "(0x%08lx, %s, %p, %p, %p)\n",
        dwCertEncodingType,
        debugstr_a(lpszStructType as *const ::core::ffi::c_char),
        pvStructInfo,
        pbEncoded,
        pcbEncoded
    );
    let info: *const CAT_MEMBERINFO = pvStructInfo as *const CAT_MEMBERINFO;
    let mut items: [AsnEncodeSequenceItem; 2] = [
        AsnEncodeSequenceItem {
            pvStructInfo: (*info).pwszSubjGuid as *const ::core::ffi::c_void,
            encodeFunc: Some(
                CRYPT_AsnEncodeBMPString,
            ),
            size: 0,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: &raw const (*info).dwCertVersion as *const ::core::ffi::c_void,
            encodeFunc: Some(
                CRYPT_AsnEncodeInt,
            ),
            size: 0,
        },
    ];
    ret = CRYPT_AsnEncodeSequence(
        X509_ASN_ENCODING,
        &raw mut items as *mut AsnEncodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        pcbEncoded,
    );
    if _SEH2_Volatile0 != 0
        || 0 as ::core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as ::core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1CatNameValueEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1CatNameValueEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1CatNameValueEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1CatNameValueEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const ::core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("(0x%08lx, %s, %p, %p, %p)\n", dwCertEncodingType, debugstr_a(lpszStructType as *const ::core::ffi::c_char), pvStructInfo, pbEncoded, pcbEncoded);
    let value: *const CAT_NAMEVALUE = pvStructInfo as *const CAT_NAMEVALUE;
    let mut items: [AsnEncodeSequenceItem; 3] = [
        AsnEncodeSequenceItem {
            pvStructInfo: (*value).pwszTag as *const ::core::ffi::c_void,
            encodeFunc: Some(
                CRYPT_AsnEncodeBMPString,
            ),
            size: 0 as DWORD,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: &raw const (*value).fdwFlags as *const ::core::ffi::c_void,
            encodeFunc: Some(
                CRYPT_AsnEncodeInt,
            ),
            size: 0 as DWORD,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: &raw const (*value).Value as *const ::core::ffi::c_void,
            encodeFunc: Some(
                CRYPT_AsnEncodeOctets,
            ),
            size: 0 as DWORD,
        },
    ];
    ret = CRYPT_AsnEncodeSequence(
        X509_ASN_ENCODING as DWORD,
        &raw mut items as *mut AsnEncodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        pcbEncoded,
    );
    if _SEH2_Volatile0 != 0
        || 0 as ::core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as ::core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnEncodeBool(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    mut pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let val: BOOL = *(pvStructInfo as *const BOOL);
    let mut ret: BOOL;

    if pbEncoded.is_null() {
        *pcbEncoded = 3;
        ret = (TRUE) as BOOL;
    } else if *pcbEncoded < 3 {
        *pcbEncoded = 3;
        SetLastError(ERROR_MORE_DATA);
        ret = (FALSE) as BOOL;
    } else {
        *pcbEncoded = 3;
        let fresh0 = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh0 = (ASN_BOOL as u8);
        let fresh1 = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh1 = 1;
        let fresh2 = pbEncoded;
        pbEncoded = pbEncoded.offset(1);
        *fresh2 = (if val != 0 {
            0xff
        } else {
            0
        }) as BYTE;
        ret = (TRUE) as BOOL;
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcFinancialCriteriaInfoEncode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcFinancialCriteriaInfoEncode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcFinancialCriteriaInfoEncode_body(dwCertEncodingType, lpszStructType, pvStructInfo, pbEncoded, pcbEncoded)))
}

unsafe fn WVTAsn1SpcFinancialCriteriaInfoEncode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pvStructInfo: *const core::ffi::c_void,
    pbEncoded: *mut BYTE,
    pcbEncoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    TRACE!(
        "(0x%08lx, %s, %p, %p, %p)\n",
        dwCertEncodingType,
        debugstr_a(lpszStructType as *const core::ffi::c_char),
        pvStructInfo,
        pbEncoded,
        pcbEncoded
    );

    let criteria: *const SPC_FINANCIAL_CRITERIA = pvStructInfo as *const SPC_FINANCIAL_CRITERIA;
    let mut items: [AsnEncodeSequenceItem; 2] = [
        AsnEncodeSequenceItem {
            pvStructInfo: &raw const (*criteria).fFinancialInfoAvailable
                as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeBool),
            size: 0 as DWORD,
        },
        AsnEncodeSequenceItem {
            pvStructInfo: &raw const (*criteria).fMeetsCriteria as *const core::ffi::c_void,
            encodeFunc: Some(CRYPT_AsnEncodeBool),
            size: 0 as DWORD,
        },
    ];

    ret = CRYPT_AsnEncodeSequence(
        X509_ASN_ENCODING as DWORD,
        &raw mut items as *mut AsnEncodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        pcbEncoded,
    );

    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    return ret;
}

unsafe extern "C" fn CRYPT_GetLen(mut pbEncoded: *const BYTE, cbEncoded: DWORD, len: *mut DWORD) -> BOOL {
    let mut ret: BOOL = 0;

    if cbEncoded <= 1 as DWORD {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        ret = FALSE as BOOL;
    } else if *pbEncoded.add(1 as usize) as DWORD <= 0x7f as DWORD {
        if (*pbEncoded.add(1 as usize) as DWORD + 1 as DWORD) > cbEncoded {
            SetLastError(CRYPT_E_ASN1_EOD as DWORD);
            ret = FALSE as BOOL;
        } else {
            *len = *pbEncoded.add(1 as usize) as DWORD;
            ret = TRUE as BOOL;
        }
    } else if *pbEncoded.add(1 as usize) as DWORD == 0x80 as DWORD {

        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        ret = FALSE as BOOL;
    } else {
        let mut lenLen: BYTE = (GET_LEN_BYTES!(*pbEncoded.add(1 as usize))) as u8;

        if (lenLen as usize) > (core::mem::size_of::<DWORD>() + 1 as usize) {
            SetLastError(CRYPT_E_ASN1_LARGE as DWORD);
            ret = FALSE as BOOL;
        } else if (lenLen as DWORD + 2 as DWORD) > cbEncoded {
            SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
            ret = FALSE as BOOL;
        } else {
            let mut out: DWORD = 0 as DWORD;

            pbEncoded = pbEncoded.add(2 as usize);
            loop {
                lenLen = lenLen.wrapping_sub(1);
                if !(lenLen != 0) {
                    break;
                }
                out <<= 8;
                let fresh39 = pbEncoded;
                pbEncoded = pbEncoded.add(1);
                out |= *fresh39 as DWORD;
            }
            if out.wrapping_add(lenLen as DWORD).wrapping_add(1 as DWORD) > cbEncoded {
                SetLastError(CRYPT_E_ASN1_EOD as DWORD);
                ret = FALSE as BOOL;
            } else {
                *len = out;
                ret = TRUE as BOOL;
            }
        }
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeOctets(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut bytesNeeded: DWORD;
    let mut dataLen: DWORD = 0;

    if cbEncoded == 0 {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        ret = FALSE as BOOL;
    } else if *pbEncoded.offset(0 as isize) != ASN_OCTETSTRING as BYTE {
        SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
        ret = FALSE as BOOL;
    } else {
        ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
        if ret != 0 {
            if (dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD)) != 0 {
                bytesNeeded = core::mem::size_of::<CRYPT_DATA_BLOB>() as DWORD;
            } else {
                bytesNeeded = dataLen.wrapping_add(core::mem::size_of::<CRYPT_DATA_BLOB>() as DWORD);
            }
            if pvStructInfo.is_null() {
                *pcbStructInfo = bytesNeeded;
            } else if *pcbStructInfo < bytesNeeded {
                SetLastError(ERROR_MORE_DATA as DWORD);
                *pcbStructInfo = bytesNeeded;
                ret = FALSE as BOOL;
            } else {
                let mut blob: *mut CRYPT_DATA_BLOB = core::ptr::null_mut::<CRYPT_DATA_BLOB>();
                let mut lenBytes: BYTE =
                    (GET_LEN_BYTES!(*pbEncoded.offset(1 as isize))) as u8;

                blob = pvStructInfo as *mut CRYPT_DATA_BLOB;
                (*blob).cbData = dataLen;
                if (dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD)) != 0 {
                    (*blob).pbData =
                        pbEncoded.offset(1 + lenBytes as isize) as *mut BYTE;
                } else {
                    assert!(!(*blob).pbData.is_null());
                    if (*blob).cbData != 0 {
                        memcpy(
                            (*blob).pbData as *mut core::ffi::c_void,
                            pbEncoded
                                .offset(1 as isize)
                                .offset(lenBytes as isize)
                                as *const core::ffi::c_void,
                            (*blob).cbData as usize,
                        );
                    }
                }
            }
        }
    }
    return ret;
}

unsafe extern "C" fn CRYPT_AsnDecodeSPCLinkInternal(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut bytesNeeded: DWORD = core::mem::size_of::<SPC_LINK>() as DWORD;
    let mut dataLen: DWORD = 0;

    TRACE!(
        "%p, %ld, %08lx, %p, %ld\n",
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        *pcbStructInfo
    );

    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let mut lenBytes: BYTE = GET_LEN_BYTES!(
            *pbEncoded.offset(1 as isize) as c_int
        ) as BYTE;
        let mut realDataLen: DWORD = 0;

        // C: `case ASN_CONSTRUCTOR | ASN_CONTEXT | 1:` is ONE value (0xa1). Written in a Rust
        // pattern position it is three ALTERNATIVES (0x20, 0x80, 1), so the real moniker (0xa1)
        // and file (0xa2) tags matched neither arm and every such SPC_LINK fell to the default
        // arm, while a stray 0x20 or 1 byte was decoded as one.
        const SPC_LINK_MONIKER_TAG: u32 = ASN_CONSTRUCTOR | ASN_CONTEXT | 1;
        const SPC_LINK_FILE_TAG: u32 = ASN_CONSTRUCTOR | ASN_CONTEXT | 2;
        match (*pbEncoded.offset(0 as isize) as core::ffi::c_int) as u32 {
            ASN_CONTEXT => {
                bytesNeeded = bytesNeeded.wrapping_add(
                    dataLen
                        .wrapping_add(1 as DWORD)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
                );
                if pvStructInfo.is_null() {
                    *pcbStructInfo = bytesNeeded;
                } else if *pcbStructInfo < bytesNeeded {
                    *pcbStructInfo = bytesNeeded;
                    SetLastError(ERROR_MORE_DATA as DWORD);
                    ret = (FALSE) as BOOL;
                } else {
                    let link: PSPC_LINK = pvStructInfo as PSPC_LINK;
                    let mut i: DWORD = 0;

                    (*link).dwLinkChoice = SPC_URL_LINK_CHOICE as DWORD;
                    i = 0 as DWORD;
                    while i < dataLen {
                        *(*link).__bindgen_anon_1.pwszUrl.offset(i as isize) = *pbEncoded
                            .offset(1 as isize)
                            .offset(lenBytes as isize)
                            .offset(i as isize)
                            as WCHAR;
                        i = i.wrapping_add(1);
                    }
                    *(*link).__bindgen_anon_1.pwszUrl.offset(i as isize) = '\0' as WCHAR;
                    TRACE!(
                        "returning url %s\n",
                        debugstr_w((*link).__bindgen_anon_1.pwszUrl as *const WCHAR)
                    );
                }
            }
            SPC_LINK_MONIKER_TAG => {
                let mut classId: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
                    cbData: 0,
                    pbData: core::ptr::null_mut(),
                };
                let mut size: DWORD = core::mem::size_of::<CRYPT_DATA_BLOB>() as DWORD;

                ret = CRYPT_AsnDecodeOctets(
                    dwCertEncodingType,
                    core::ptr::null(),
                    pbEncoded
                        .offset(1 as isize)
                        .offset(lenBytes as isize),
                    cbEncoded
                        .wrapping_sub(1 as DWORD)
                        .wrapping_sub(lenBytes as DWORD),
                    CRYPT_DECODE_NOCOPY_FLAG as DWORD,
                    core::ptr::addr_of_mut!(classId) as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!(size),
                );
                if ret != 0 {
                    if classId.cbData as usize
                        != core::mem::size_of::<SPC_UUID>()
                    {
                        SetLastError(CRYPT_E_BAD_ENCODE as DWORD);
                        ret = (FALSE) as BOOL;
                    } else {
                        let mut data: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
                            cbData: 0,
                            pbData: core::ptr::null_mut(),
                        };

                        size = core::mem::size_of::<CRYPT_DATA_BLOB>() as DWORD;
                        ret = CRYPT_AsnDecodeOctets(
                            dwCertEncodingType,
                            core::ptr::null(),
                            pbEncoded
                                .offset(3 as isize)
                                .offset(lenBytes as isize)
                                .offset(classId.cbData as isize),
                            cbEncoded
                                .wrapping_sub(3 as DWORD)
                                .wrapping_sub(lenBytes as DWORD)
                                .wrapping_sub(classId.cbData),
                            CRYPT_DECODE_NOCOPY_FLAG as DWORD,
                            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(size),
                        );
                        if ret != 0 {
                            bytesNeeded = bytesNeeded.wrapping_add(data.cbData);
                            if pvStructInfo.is_null() {
                                *pcbStructInfo = bytesNeeded;
                            } else if *pcbStructInfo < bytesNeeded {
                                *pcbStructInfo = bytesNeeded;
                                SetLastError(ERROR_MORE_DATA as DWORD);
                                ret = (FALSE) as BOOL;
                            } else {
                                let link: PSPC_LINK = pvStructInfo as PSPC_LINK;

                                (*link).dwLinkChoice = SPC_MONIKER_LINK_CHOICE as DWORD;
                                (*link).__bindgen_anon_1.Moniker.SerializedData.pbData =
                                    (*link).__bindgen_anon_1.pwszFile as *mut BYTE;
                                memcpy(
                                    core::ptr::addr_of_mut!((*link).__bindgen_anon_1.Moniker.ClassId)
                                        as *mut BYTE as *mut core::ffi::c_void,
                                    classId.pbData as *const core::ffi::c_void,
                                    classId.cbData as usize,
                                );
                                memcpy(
                                    (*link).__bindgen_anon_1.Moniker.SerializedData.pbData
                                        as *mut core::ffi::c_void,
                                    data.pbData as *const core::ffi::c_void,
                                    data.cbData as usize,
                                );
                                (*link).__bindgen_anon_1.Moniker.SerializedData.cbData =
                                    data.cbData;
                            }
                        }
                    }
                }
            }
            SPC_LINK_FILE_TAG => {
                if dataLen != 0
                    && *pbEncoded.offset(
                        (1 + lenBytes as core::ffi::c_int) as isize,
                    ) as core::ffi::c_int
                        != (ASN_CONTEXT as i32)
                {
                    SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
                } else {
                    ret = CRYPT_GetLen(
                        pbEncoded
                            .offset(1 as isize)
                            .offset(lenBytes as isize),
                        dataLen,
                        core::ptr::addr_of_mut!(realDataLen),
                    );
                    if ret != 0 {
                        let realLenBytes: BYTE = GET_LEN_BYTES!(
                            *pbEncoded.offset(
                                (2 + lenBytes as core::ffi::c_int) as isize,
                            ) as core::ffi::c_int,
                        ) as BYTE;

                        bytesNeeded = bytesNeeded.wrapping_add(
                            realDataLen.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD),
                        );
                        if pvStructInfo.is_null() {
                            *pcbStructInfo = bytesNeeded;
                        } else if *pcbStructInfo < bytesNeeded {
                            *pcbStructInfo = bytesNeeded;
                            SetLastError(ERROR_MORE_DATA as DWORD);
                            ret = (FALSE) as BOOL;
                        } else {
                            let link: PSPC_LINK = pvStructInfo as PSPC_LINK;
                            let mut i: DWORD = 0;
                            let ptr: *const BYTE = pbEncoded
                                .offset(2 as isize)
                                .offset(lenBytes as isize)
                                .offset(realLenBytes as isize);

                            (*link).dwLinkChoice = SPC_FILE_LINK_CHOICE as DWORD;
                            i = 0 as DWORD;
                            while (i as usize)
                                < (dataLen as usize) / core::mem::size_of::<WCHAR>()
                            {
                                *(*link).__bindgen_anon_1.pwszFile.offset(i as isize) = hton16!(
                                    *(ptr.offset(
                                        (i as usize * core::mem::size_of::<WCHAR>()) as isize,
                                    ) as *const WORD),
                                ) as WCHAR;
                                i = i.wrapping_add(1);
                            }
                            *(*link).__bindgen_anon_1.pwszFile.offset(
                                (realDataLen as usize / core::mem::size_of::<WCHAR>()) as isize,
                            ) = '\0' as WCHAR;
                            TRACE!(
                                "returning file %s\n",
                                debugstr_w((*link).__bindgen_anon_1.pwszFile as *const WCHAR)
                            );
                        }
                    } else {
                        bytesNeeded =
                            bytesNeeded.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
                        if pvStructInfo.is_null() {
                            *pcbStructInfo = bytesNeeded;
                        } else if *pcbStructInfo < bytesNeeded {
                            *pcbStructInfo = bytesNeeded;
                            SetLastError(ERROR_MORE_DATA as DWORD);
                            ret = (FALSE) as BOOL;
                        } else {
                            let link: PSPC_LINK = pvStructInfo as PSPC_LINK;

                            (*link).dwLinkChoice = SPC_FILE_LINK_CHOICE as DWORD;
                            *(*link).__bindgen_anon_1.pwszFile.offset(
                                0 as isize,
                            ) = '\0' as WCHAR;
                            ret = (TRUE) as BOOL;
                        }
                    }
                }
            }
            _ => {
                SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
            }
        }
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcLinkDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcLinkDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcLinkDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1SpcLinkDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    // Set when the guarded body below takes a page fault (_SEH2_Volatile0).
    let mut __seh_page_fault: bool = false;

    TRACE!("%p, %ld, %08lx, %p, %ld\n", pbEncoded, cbEncoded, dwFlags, pvStructInfo, *pcbStructInfo);

    let mut bytesNeeded: DWORD = 0;
    ret = CRYPT_AsnDecodeSPCLinkInternal(
        dwCertEncodingType,
        lpszStructType,
        pbEncoded,
        cbEncoded,
        dwFlags,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bytesNeeded),
    );
    if ret != 0 {
        if pvStructInfo.is_null() {
            *pcbStructInfo = bytesNeeded;
        } else if *pcbStructInfo < bytesNeeded {
            *pcbStructInfo = bytesNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE as BOOL;
        } else {
            let link: *mut SPC_LINK = pvStructInfo as *mut SPC_LINK;
            (*link).__bindgen_anon_1.pwszFile = (pvStructInfo as *mut BYTE)
                .add(core::mem::size_of::<SPC_LINK>()) as LPWSTR;
            ret = CRYPT_AsnDecodeSPCLinkInternal(
                dwCertEncodingType,
                lpszStructType,
                pbEncoded,
                cbEncoded,
                dwFlags,
                pvStructInfo,
                pcbStructInfo,
            );
        }
    }

    if __seh_page_fault {
        SetLastError(STATUS_ACCESS_VIOLATION as DWORD);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "C" fn CRYPT_AsnDecodeSequenceItems(
    dwCertEncodingType: DWORD,
    items: *mut AsnDecodeSequenceItem,
    cItem: DWORD,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    mut nextData: *mut BYTE,
    cbDecoded: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut i: DWORD;
    let mut decoded: DWORD = 0 as DWORD;
    let mut ptr: *const BYTE = pbEncoded;

    i = 0 as DWORD;
    ret = TRUE as BOOL;
    while ret != 0 && i < cItem {
        if (cbEncoded as i64 - ptr.offset_from(pbEncoded) as i64) != 0 as i64 {
            let mut nextItemLen: DWORD = 0;

            ret = CRYPT_GetLen(
                ptr,
                (cbEncoded as i64 - ptr.offset_from(pbEncoded) as i64) as DWORD,
                core::ptr::addr_of_mut!(nextItemLen),
            );
            if ret != 0 {
                let nextItemLenBytes: BYTE =
                    (GET_LEN_BYTES!(*ptr.offset(1 as isize))) as u8;

                if *ptr.offset(0 as isize) == (*items.offset(i as isize)).tag
                    || (*items.offset(i as isize)).tag == 0
                {
                    if !nextData.is_null()
                        && !pvStructInfo.is_null()
                        && (*items.offset(i as isize)).hasPointer != 0
                    {
                        TRACE!("Setting next pointer to %p\n", nextData);
                        let fresh: *mut *mut BYTE = (pvStructInfo as *mut BYTE)
                            .offset((*items.offset(i as isize)).pointerOffset as isize)
                            as *mut *mut BYTE;
                        *fresh = nextData;
                    }
                    if (*items.offset(i as isize)).decodeFunc.is_some() {
                        if !pvStructInfo.is_null() {
                            TRACE!("decoding item %ld\n", i);
                        } else {
                            TRACE!("sizing item %ld\n", i);
                        }
                        ret = (*items.offset(i as isize))
                            .decodeFunc
                            .unwrap_unchecked()(
                            dwCertEncodingType,
                            core::ptr::null(),
                            ptr,
                            (1 as DWORD)
                                .wrapping_add(nextItemLenBytes as DWORD)
                                .wrapping_add(nextItemLen),
                            dwFlags & !(CRYPT_DECODE_ALLOC_FLAG as DWORD),
                            if !pvStructInfo.is_null() {
                                (pvStructInfo as *mut BYTE)
                                    .offset((*items.offset(i as isize)).offset as isize)
                                    as *mut core::ffi::c_void
                            } else {
                                core::ptr::null_mut()
                            },
                            core::ptr::addr_of_mut!((*items.offset(i as isize)).size),
                        );
                        if ret != 0 {
                            if (*items.offset(i as isize)).size < (*items.offset(i as isize)).minSize {
                                (*items.offset(i as isize)).size =
                                    (*items.offset(i as isize)).minSize;
                            } else if (*items.offset(i as isize)).size
                                > (*items.offset(i as isize)).minSize
                            {
                                /* Account for alignment padding */
                                (*items.offset(i as isize)).size =
                                    ALIGN_DWORD_PTR!((*items.offset(i as isize)).size) as DWORD;
                            }
                            if !nextData.is_null()
                                && (*items.offset(i as isize)).hasPointer != 0
                                && (*items.offset(i as isize)).size
                                    > (*items.offset(i as isize)).minSize
                            {
                                nextData = nextData.offset(
                                    (*items.offset(i as isize))
                                        .size
                                        .wrapping_sub((*items.offset(i as isize)).minSize)
                                        as isize,
                                );
                            }
                            ptr = ptr.offset(
                                (1 as DWORD)
                                    .wrapping_add(nextItemLenBytes as DWORD)
                                    .wrapping_add(nextItemLen) as isize,
                            );
                            decoded = decoded.wrapping_add(
                                (1 as DWORD)
                                    .wrapping_add(nextItemLenBytes as DWORD)
                                    .wrapping_add(nextItemLen),
                            );
                            TRACE!(
                                "item %ld: decoded %ld bytes\n",
                                i,
                                (1 as DWORD)
                                    .wrapping_add(nextItemLenBytes as DWORD)
                                    .wrapping_add(nextItemLen)
                            );
                        } else if (*items.offset(i as isize)).optional != 0
                            && GetLastError() == CRYPT_E_ASN1_BADTAG as DWORD
                        {
                            TRACE!("skipping optional item %ld\n", i);
                            (*items.offset(i as isize)).size = (*items.offset(i as isize)).minSize;
                            SetLastError(NOERROR as DWORD);
                            ret = TRUE as BOOL;
                        } else {
                            TRACE!("item %ld failed: %08lx\n", i, GetLastError());
                        }
                    } else {
                        TRACE!(
                            "item %ld: decoded %ld bytes\n",
                            i,
                            (1 as DWORD)
                                .wrapping_add(nextItemLenBytes as DWORD)
                                .wrapping_add(nextItemLen)
                        );
                        ptr = ptr.offset(
                            (1 as DWORD)
                                .wrapping_add(nextItemLenBytes as DWORD)
                                .wrapping_add(nextItemLen) as isize,
                        );
                        decoded = decoded.wrapping_add(
                            (1 as DWORD)
                                .wrapping_add(nextItemLenBytes as DWORD)
                                .wrapping_add(nextItemLen),
                        );
                        (*items.offset(i as isize)).size = (*items.offset(i as isize)).minSize;
                    }
                } else if (*items.offset(i as isize)).optional != 0 {
                    (*items.offset(i as isize)).size = (*items.offset(i as isize)).minSize;
                } else {
                    TRACE!(
                        "item %ld: tag %02x doesn't match expected %02x\n",
                        i,
                        *ptr.offset(0) as i32,
                        (*items.offset(i as isize)).tag as i32
                    );
                    SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
                    ret = FALSE as BOOL;
                }
            }
        } else if (*items.offset(i as isize)).optional != 0 {
            TRACE!("missing optional item %ld, skipping\n", i);
            (*items.offset(i as isize)).size = (*items.offset(i as isize)).minSize;
        } else {
            TRACE!("not enough bytes for item %ld, failing\n", i);
            SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
            ret = FALSE as BOOL;
        }
        i = i.wrapping_add(1);
    }
    if ret != 0 {
        *cbDecoded = decoded;
    }
    TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "C" fn CRYPT_AsnDecodeSequence(
    dwCertEncodingType: DWORD,
    items: *mut AsnDecodeSequenceItem,
    cItem: DWORD,
    pbEncoded: *const BYTE,
    mut cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut ::core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
    startingPointer: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut ret: BOOL = 0;

    WINE_TRACE!("%p, %ld, %p, %ld, %08lx, %p, %ld, %p\n", items, cItem, pbEncoded, cbEncoded, dwFlags, pvStructInfo, *pcbStructInfo, startingPointer);

    if *pbEncoded.add(0 as usize) == (ASN_SEQUENCE as u8) {
        let mut dataLen: DWORD = 0;

        ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
        if ret != 0 {
            let mut lenBytes: DWORD =
                GET_LEN_BYTES!(*pbEncoded.add(1 as usize)) as DWORD;
            let mut cbDecoded: DWORD = 0;
            let ptr: *const BYTE = pbEncoded
                .add(1 as usize)
                .add(lenBytes as usize);

            cbEncoded = cbEncoded.wrapping_sub((1 as DWORD).wrapping_add(lenBytes));
            if cbEncoded < dataLen {
                WINE_TRACE!("dataLen %ld exceeds cbEncoded %ld, failing\n", dataLen, cbEncoded);
                SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
                ret = (FALSE) as BOOL;
            } else {
                ret = CRYPT_AsnDecodeSequenceItems(
                    dwFlags,
                    items,
                    cItem,
                    ptr,
                    cbEncoded,
                    dwFlags,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(cbDecoded),
                );
            }
            if ret != 0 && cbDecoded != dataLen {
                WINE_TRACE!("expected %ld decoded, got %ld, failing\n", dataLen, cbDecoded);
                SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
                ret = (FALSE) as BOOL;
            }
            if ret != 0 {
                let mut i: DWORD;
                let mut bytesNeeded: DWORD = 0 as DWORD;
                let mut structSize: DWORD = 0 as DWORD;

                i = 0 as DWORD;
                while i < cItem {
                    bytesNeeded = bytesNeeded.wrapping_add((*items.add(i as usize)).size);
                    structSize = structSize.wrapping_add((*items.add(i as usize)).minSize);
                    i = i.wrapping_add(1);
                }

                if pvStructInfo.is_null() {
                    *pcbStructInfo = bytesNeeded;
                } else if *pcbStructInfo < bytesNeeded {
                    SetLastError(ERROR_MORE_DATA as DWORD);
                    *pcbStructInfo = bytesNeeded;
                    ret = (FALSE) as BOOL;
                } else {
                    let mut nextData: *mut BYTE;

                    *pcbStructInfo = bytesNeeded;
                    if !startingPointer.is_null() {
                        nextData = startingPointer as *mut BYTE;
                    } else {
                        nextData = (pvStructInfo as *mut BYTE).add(structSize as usize);
                    }
                    memset(
                        pvStructInfo,
                        0 as ::core::ffi::c_int,
                        structSize as usize,
                    );
                    ret = CRYPT_AsnDecodeSequenceItems(
                        dwFlags,
                        items,
                        cItem,
                        ptr,
                        cbEncoded,
                        dwFlags,
                        pvStructInfo,
                        nextData,
                        core::ptr::addr_of_mut!(cbDecoded),
                    );
                }
            }
        }
    } else {
        SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
        ret = (FALSE) as BOOL;
    }

    WINE_TRACE!("returning %d (%08lx)\n", ret, GetLastError());
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeBitsInternal(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = 0;
    if *pbEncoded.offset(0 as isize) == (ASN_BITSTRING as BYTE) {
        let mut bytesNeeded: DWORD = 0;
        let mut dataLen: DWORD = 0;
        ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
        if ret != 0 {
            if (dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD)) != 0 {
                bytesNeeded = core::mem::size_of::<CRYPT_BIT_BLOB>() as DWORD;
            } else {
                bytesNeeded = dataLen
                    .wrapping_sub(1 as DWORD)
                    .wrapping_add(core::mem::size_of::<CRYPT_BIT_BLOB>() as DWORD);
            }
            if pvStructInfo.is_null() {
                *pcbStructInfo = bytesNeeded;
            } else if *pcbStructInfo < bytesNeeded {
                *pcbStructInfo = bytesNeeded;
                SetLastError(ERROR_MORE_DATA as DWORD);
                ret = FALSE as BOOL;
            } else {
                let mut blob: *mut CRYPT_BIT_BLOB = core::ptr::null_mut::<CRYPT_BIT_BLOB>();
                blob = pvStructInfo as *mut CRYPT_BIT_BLOB;
                (*blob).cbData = dataLen.wrapping_sub(1 as DWORD);
                (*blob).cUnusedBits = *pbEncoded.offset(
                    (1
                        + (if (((*pbEncoded.offset(1 as isize)) as DWORD) <= 0x7f) {
                            1
                        } else {
                            1 + (((*pbEncoded.offset(1 as isize)) as DWORD) & 0x7f)
                        })) as isize,
                ) as DWORD;
                if (dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD)) != 0 {
                    (*blob).pbData = (pbEncoded as *mut BYTE).offset(
                        (2
                            + (if (((*pbEncoded.offset(1 as isize)) as DWORD) <= 0x7f) {
                                1
                            } else {
                                1 + (((*pbEncoded.offset(1 as isize)) as DWORD) & 0x7f)
                            })) as isize,
                    );
                } else {
                    assert!(!(*blob).pbData.is_null());
                    if (*blob).cbData != 0 {
                        let mut mask: BYTE =
                            (((0xff as c_int) << (*blob).cUnusedBits) as c_int) as BYTE;

                        memcpy(
                            (*blob).pbData as *mut core::ffi::c_void,
                            pbEncoded.offset(
                                (2
                                    + (if (((*pbEncoded.offset(1 as isize)) as DWORD) <= 0x7f) {
                                        1
                                    } else {
                                        1 + (((*pbEncoded.offset(1 as isize)) as DWORD) & 0x7f)
                                    })) as isize,
                            ) as *const core::ffi::c_void,
                            (*blob).cbData as usize,
                        );
                        let fresh: *mut BYTE = (*blob)
                            .pbData
                            .offset((*blob).cbData.wrapping_sub(1 as DWORD) as isize);
                        *fresh &= mask;
                    }
                }
            }
        }
    } else {
        SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
        ret = FALSE as BOOL;
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeSPCLinkPointer(
    mut dwCertEncodingType: DWORD,
    mut lpszStructType: LPCSTR,
    mut pbEncoded: *const BYTE,
    mut cbEncoded: DWORD,
    mut dwFlags: DWORD,
    mut pvStructInfo: *mut ::core::ffi::c_void,
    mut pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut dataLen: DWORD = 0;
    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let mut lenBytes: BYTE = GET_LEN_BYTES!(*pbEncoded.offset(1 as isize)) as BYTE;
        let mut size: DWORD = 0;
        let mut pLink: *mut *mut SPC_LINK = pvStructInfo as *mut *mut SPC_LINK;

        ret = CRYPT_AsnDecodeSPCLinkInternal(
            dwCertEncodingType,
            lpszStructType,
            pbEncoded
                .offset(1 as isize)
                .offset(lenBytes as isize),
            dataLen,
            dwFlags,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
        if ret != 0 {
            if pvStructInfo.is_null() {
                *pcbStructInfo = (size as usize)
                    .wrapping_add(::core::mem::size_of::<PSPC_LINK>() as usize)
                    as DWORD;
            } else if (*pcbStructInfo as usize)
                < (size as usize)
                    .wrapping_add(::core::mem::size_of::<PSPC_LINK>() as usize)
            {
                *pcbStructInfo = (size as usize)
                    .wrapping_add(::core::mem::size_of::<PSPC_LINK>() as usize)
                    as DWORD;
                SetLastError(ERROR_MORE_DATA as DWORD);
                ret = (FALSE) as BOOL;
            } else {
                *pcbStructInfo = (size as usize)
                    .wrapping_add(::core::mem::size_of::<PSPC_LINK>() as usize)
                    as DWORD;
                /* Set imageData's pointer if necessary */
                if (size as usize) > ::core::mem::size_of::<SPC_LINK>() as usize {
                    (**pLink).__bindgen_anon_1.pwszUrl = (*pLink as *mut BYTE)
                        .offset(::core::mem::size_of::<SPC_LINK>() as usize as isize)
                        as LPWSTR;
                }
                ret = CRYPT_AsnDecodeSPCLinkInternal(
                    dwCertEncodingType,
                    lpszStructType,
                    pbEncoded
                        .offset(1 as isize)
                        .offset(lenBytes as isize),
                    dataLen,
                    dwFlags,
                    *pLink as *mut ::core::ffi::c_void,
                    pcbStructInfo,
                );
            }
        }
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcPeImageDataDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcPeImageDataDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcPeImageDataDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1SpcPeImageDataDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = ((FALSE)) as BOOL;

    TRACE!("entering WVTAsn1SpcPeImageDataDecode\n");

    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: (ASN_BITSTRING) as BYTE,
            offset: core::mem::offset_of!(SPC_PE_IMAGE_DATA, Flags) as DWORD,
            decodeFunc: Some(
                CRYPT_AsnDecodeBitsInternal,
            ),
            minSize: core::mem::size_of::<CRYPT_BIT_BLOB>() as DWORD,
            optional: (TRUE) as BOOL,
            hasPointer: (TRUE) as BOOL,
            pointerOffset: core::mem::offset_of!(SPC_PE_IMAGE_DATA, Flags.pbData) as DWORD,
            size: (0) as DWORD,
        },
        AsnDecodeSequenceItem {
            tag: ((ASN_CONSTRUCTOR | ASN_CONTEXT)) as BYTE,
            offset: core::mem::offset_of!(SPC_PE_IMAGE_DATA, pFile) as DWORD,
            decodeFunc: Some(
                CRYPT_AsnDecodeSPCLinkPointer,
            ),
            minSize: core::mem::size_of::<PSPC_LINK>() as DWORD,
            optional: (TRUE) as BOOL,
            hasPointer: (TRUE) as BOOL,
            pointerOffset: core::mem::offset_of!(SPC_PE_IMAGE_DATA, pFile) as DWORD,
            size: (0) as DWORD,
        },
    ];

    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        core::ptr::null_mut(),
    );
    if _SEH2_Volatile0 != 0
        || (0 != 0 && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005)
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "system" fn CRYPT_AsnDecodeOidIgnoreTag(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = TRUE as BOOL;
    let mut dataLen: DWORD = 0;

    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let mut lenBytes: BYTE = (if *pbEncoded.offset(1 as isize) as ::core::ffi::c_int
            <= 0x7f as ::core::ffi::c_int
        {
            1 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
                + (*pbEncoded.offset(1 as isize) as ::core::ffi::c_int
                    & 0x7f as ::core::ffi::c_int)
        }) as BYTE;
        let mut bytesNeeded: DWORD = core::mem::size_of::<LPSTR>() as DWORD;

        if dataLen != 0 {
            let mut firstTwo: [::core::ffi::c_char; 8] = [0; 8];
            let mut ptr: *const BYTE = core::ptr::null();
            sprintf(
                core::ptr::addr_of_mut!(firstTwo) as *mut ::core::ffi::c_char,
                b"%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int)
                    / 40,
                (*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int)
                    - ((*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int)
                        / 40)
                        * 40,
            );
            bytesNeeded = bytesNeeded.wrapping_add(
                (strlen(core::ptr::addr_of_mut!(firstTwo) as *mut ::core::ffi::c_char)
                    as DWORD)
                    .wrapping_add(1 as DWORD),
            );
            ptr = pbEncoded.offset((2 + lenBytes as ::core::ffi::c_int) as isize);
            while ret != 0
                && (ptr.offset_from(pbEncoded) as ::core::ffi::c_longlong
                    - 1 as ::core::ffi::c_longlong
                    - lenBytes as ::core::ffi::c_longlong)
                    < dataLen as ::core::ffi::c_longlong
            {
                let mut str: [::core::ffi::c_char; 9] = [0; 9];
                let mut val: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while (ptr.offset_from(pbEncoded) as ::core::ffi::c_longlong
                    - 1 as ::core::ffi::c_longlong
                    - lenBytes as ::core::ffi::c_longlong)
                    < dataLen as ::core::ffi::c_longlong
                    && ((*ptr as ::core::ffi::c_int) & 0x80 as ::core::ffi::c_int) != 0
                {
                    val <<= 7;
                    val |= (*ptr as ::core::ffi::c_int) & 0x7f as ::core::ffi::c_int;
                    ptr = ptr.offset(1);
                }
                if ptr.offset_from(pbEncoded) as ::core::ffi::c_longlong
                    - 1 as ::core::ffi::c_longlong
                    - lenBytes as ::core::ffi::c_longlong
                    >= dataLen as ::core::ffi::c_longlong
                    || ((*ptr as ::core::ffi::c_int) & 0x80 as ::core::ffi::c_int) != 0
                {
                    SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
                    ret = FALSE as BOOL;
                } else {
                    val <<= 7;
                    let fresh42 = ptr;
                    ptr = ptr.offset(1);
                    val |= *fresh42 as ::core::ffi::c_int;
                    snprintf(
                        core::ptr::addr_of_mut!(str) as *mut ::core::ffi::c_char,
                        core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize,
                        b".%d\0" as *const u8 as *const ::core::ffi::c_char,
                        val,
                    );
                    bytesNeeded = bytesNeeded.wrapping_add(
                        strlen(core::ptr::addr_of_mut!(str) as *mut ::core::ffi::c_char)
                            as DWORD,
                    );
                }
            }
        } else {
            bytesNeeded = bytesNeeded.wrapping_add(1 as DWORD);
        }

        if pvStructInfo.is_null() {
            *pcbStructInfo = bytesNeeded;
        } else if *pcbStructInfo < bytesNeeded {
            *pcbStructInfo = bytesNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE as BOOL;
        } else {
            let mut pszObjId: LPSTR = *(pvStructInfo as *mut LPSTR);

            *pszObjId = 0 as CHAR;
            if dataLen != 0 {
                let mut ptr: *const BYTE = core::ptr::null();
                pszObjId = pszObjId.offset(sprintf(
                    pszObjId as *mut ::core::ffi::c_char,
                    b"%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                    (*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int)
                        / 40,
                    (*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int)
                        - ((*pbEncoded.offset((1 + lenBytes as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int)
                            / 40)
                            * 40,
                ) as isize);
                ptr = pbEncoded.offset((2 + lenBytes as ::core::ffi::c_int) as isize);
                while ret != 0
                    && (ptr.offset_from(pbEncoded) as ::core::ffi::c_longlong
                        - 1 as ::core::ffi::c_longlong
                        - lenBytes as ::core::ffi::c_longlong)
                        < dataLen as ::core::ffi::c_longlong
                {
                    let mut val: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    while (ptr.offset_from(pbEncoded) as ::core::ffi::c_longlong
                        - 1 as ::core::ffi::c_longlong
                        - lenBytes as ::core::ffi::c_longlong)
                        < dataLen as ::core::ffi::c_longlong
                        && ((*ptr as ::core::ffi::c_int) & 0x80 as ::core::ffi::c_int) != 0
                    {
                        val <<= 7;
                        val |= (*ptr as ::core::ffi::c_int) & 0x7f as ::core::ffi::c_int;
                        ptr = ptr.offset(1);
                    }
                    val <<= 7;
                    let fresh43 = ptr;
                    ptr = ptr.offset(1);
                    val |= *fresh43 as ::core::ffi::c_int;
                    pszObjId = pszObjId.offset(sprintf(
                        pszObjId as *mut ::core::ffi::c_char,
                        b".%d\0" as *const u8 as *const ::core::ffi::c_char,
                        val,
                    ) as isize);
                }
            }
            *pcbStructInfo = bytesNeeded;
        }
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeOid(
    mut dwCertEncodingType: DWORD,
    mut lpszStructType: LPCSTR,
    mut pbEncoded: *const BYTE,
    mut cbEncoded: DWORD,
    mut dwFlags: DWORD,
    mut pvStructInfo: *mut ::core::ffi::c_void,
    mut pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("%p, %ld, %08lx, %p, %ld\n", pbEncoded, cbEncoded, dwFlags, pvStructInfo, *pcbStructInfo);
    if cbEncoded == 0 {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
    } else if *pbEncoded.offset(0 as isize) as ::core::ffi::c_int
        == ASN_OBJECTIDENTIFIER as ::core::ffi::c_int
    {
        ret = CRYPT_AsnDecodeOidIgnoreTag(
            dwCertEncodingType,
            lpszStructType,
            pbEncoded,
            cbEncoded,
            dwFlags,
            pvStructInfo,
            pcbStructInfo,
        );
    } else {
        SetLastError(CRYPT_E_ASN1_BADTAG as DWORD);
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnDecodeCopyBytes(dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, dwFlags: DWORD, pvStructInfo: *mut core::ffi::c_void, pcbStructInfo: *mut DWORD) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut bytesNeeded: DWORD = core::mem::size_of::<CRYPT_OBJID_BLOB>() as DWORD;

    if !(dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD) != 0) {
        bytesNeeded = bytesNeeded.wrapping_add(cbEncoded);
    }
    if pvStructInfo.is_null() {
        *pcbStructInfo = bytesNeeded;
    } else if *pcbStructInfo < bytesNeeded {
        SetLastError(ERROR_MORE_DATA as DWORD);
        *pcbStructInfo = bytesNeeded;
        ret = (FALSE) as BOOL;
    } else {
        let mut blob: PCRYPT_OBJID_BLOB = pvStructInfo as PCRYPT_OBJID_BLOB;

        *pcbStructInfo = bytesNeeded;
        (*blob).cbData = cbEncoded;
        if dwFlags & (CRYPT_DECODE_NOCOPY_FLAG as DWORD) != 0 {
            (*blob).pbData = pbEncoded as LPBYTE;
        } else {
            assert!(((!(*blob).pbData.is_null() as core::ffi::c_int) != 0));
            memcpy(
                (*blob).pbData as *mut core::ffi::c_void,
                pbEncoded as *const core::ffi::c_void,
                (*blob).cbData as usize,
            );
        }
    }
    return ret;
}

unsafe extern "system" fn CRYPT_AsnDecodeAttributeTypeValue(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let typeValue: *mut CRYPT_ATTRIBUTE_TYPE_VALUE = pvStructInfo as *mut CRYPT_ATTRIBUTE_TYPE_VALUE;
    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: ASN_OBJECTIDENTIFIER as BYTE,
            offset: core::mem::offset_of!(CRYPT_ATTRIBUTE_TYPE_VALUE, pszObjId) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeOid),
            minSize: core::mem::size_of::<LPSTR>() as DWORD,
            optional: FALSE as BOOL,
            hasPointer: TRUE as BOOL,
            pointerOffset: core::mem::offset_of!(CRYPT_ATTRIBUTE_TYPE_VALUE, pszObjId) as DWORD,
            size: 0 as DWORD,
        },
        AsnDecodeSequenceItem {
            tag: 0 as BYTE,
            offset: core::mem::offset_of!(CRYPT_ATTRIBUTE_TYPE_VALUE, Value) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeCopyBytes),
            minSize: core::mem::size_of::<CRYPT_DATA_BLOB>() as DWORD,
            optional: TRUE as BOOL,
            hasPointer: TRUE as BOOL,
            pointerOffset: core::mem::offset_of!(CRYPT_ATTRIBUTE_TYPE_VALUE, Value.pbData) as DWORD,
            size: 0 as DWORD,
        },
    ];

    return CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        items.as_mut_ptr(),
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        (if !typeValue.is_null() {
            (*typeValue).pszObjId
        } else {
            core::ptr::null_mut()
        }) as *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn CRYPT_AsnDecodeAlgorithmId(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let algo: *mut CRYPT_ALGORITHM_IDENTIFIER = pvStructInfo as *mut CRYPT_ALGORITHM_IDENTIFIER;
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: ASN_OBJECTIDENTIFIER as BYTE,
            offset: core::mem::offset_of!(CRYPT_ALGORITHM_IDENTIFIER, pszObjId) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeOidIgnoreTag),
            minSize: core::mem::size_of::<LPSTR>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(CRYPT_ALGORITHM_IDENTIFIER, pszObjId) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: 0 as BYTE,
            offset: core::mem::offset_of!(CRYPT_ALGORITHM_IDENTIFIER, Parameters) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeCopyBytes),
            minSize: core::mem::size_of::<CRYPT_OBJID_BLOB>() as DWORD,
            optional: (TRUE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(CRYPT_ALGORITHM_IDENTIFIER, Parameters.pbData) as DWORD,
            size: 0,
        },
    ];

    TRACE!(
        "%p, %ld, %08lx, %p, %ld\n",
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        *pcbStructInfo
    );

    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        items.as_mut_ptr(),
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        (if !algo.is_null() {
            (*algo).pszObjId as *mut core::ffi::c_void
        } else {
            core::ptr::null_mut()
        }),
    );
    if ret != 0 && !pvStructInfo.is_null() {
        TRACE!(
            "pszObjId is %p (%s)\n",
            (*algo).pszObjId,
            debugstr_a((*algo).pszObjId as *const core::ffi::c_char)
        );
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeSPCDigest(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let digest: *mut SPCDigest = pvStructInfo as *mut SPCDigest;
    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: ASN_SEQUENCEOF as BYTE,
            offset: core::mem::offset_of!(SPCDigest, DigestAlgorithm) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeAlgorithmId),
            minSize: core::mem::size_of::<CRYPT_ALGORITHM_IDENTIFIER>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPCDigest, DigestAlgorithm.pszObjId) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: ASN_OCTETSTRING as BYTE,
            offset: core::mem::offset_of!(SPCDigest, Digest) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeOctets),
            minSize: core::mem::size_of::<CRYPT_DER_BLOB>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPCDigest, Digest.pbData) as DWORD,
            size: 0,
        },
    ];

    return CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        if !digest.is_null() {
            (*digest).DigestAlgorithm.pszObjId as *mut core::ffi::c_void
        } else {
            core::ptr::null_mut()
        },
    );
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcIndirectDataContentDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcIndirectDataContentDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut ::core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcIndirectDataContentDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1SpcIndirectDataContentDecode_body(
    mut dwCertEncodingType: DWORD,
    mut lpszStructType: LPCSTR,
    mut pbEncoded: *const BYTE,
    mut cbEncoded: DWORD,
    mut dwFlags: DWORD,
    mut pvStructInfo: *mut ::core::ffi::c_void,
    mut pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("%p, %ld, %08lx, %p, %ld\n", pbEncoded, cbEncoded, dwFlags, pvStructInfo, *pcbStructInfo);
    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: ASN_SEQUENCEOF as BYTE,
            offset: core::mem::offset_of!(SPC_INDIRECT_DATA_CONTENT, Data) as DWORD,
            decodeFunc: Some(
                CRYPT_AsnDecodeAttributeTypeValue,
            ),
            minSize: core::mem::size_of::<CRYPT_ATTRIBUTE_TYPE_VALUE>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPC_INDIRECT_DATA_CONTENT, Data.pszObjId) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: ASN_SEQUENCEOF as BYTE,
            offset: core::mem::offset_of!(SPC_INDIRECT_DATA_CONTENT, DigestAlgorithm) as DWORD,
            decodeFunc: Some(
                CRYPT_AsnDecodeSPCDigest,
            ),
            minSize: core::mem::size_of::<SPCDigest>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPC_INDIRECT_DATA_CONTENT, DigestAlgorithm.pszObjId) as DWORD,
            size: 0,
        },
    ];
    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        &raw mut items as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        core::ptr::null_mut(),
    );
    if _SEH2_Volatile0 != 0
        || 0 as ::core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as ::core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    WINE_TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "system" fn CRYPT_AsnDecodeBMPString(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut bytesNeeded: DWORD;
    let mut dataLen: DWORD = core::mem::zeroed();

    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let mut lenBytes: BYTE = (GET_LEN_BYTES!(*pbEncoded.add(1 as usize))) as u8;

        bytesNeeded = dataLen
            .wrapping_add(2 as DWORD)
            .wrapping_add(core::mem::size_of::<LPWSTR>() as DWORD);
        if pvStructInfo.is_null() {
            *pcbStructInfo = bytesNeeded;
        } else if *pcbStructInfo < bytesNeeded {
            *pcbStructInfo = bytesNeeded;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE as BOOL;
        } else {
            let mut str: LPWSTR = core::ptr::null_mut();
            let mut i: DWORD;

            *pcbStructInfo = bytesNeeded;
            assert!(!pvStructInfo.is_null());
            str = *(pvStructInfo as *mut LPWSTR);
            i = 0 as DWORD;
            while i < dataLen / 2 {
                *str.add(i as usize) = (((*pbEncoded.add(
                    (1 as DWORD)
                        .wrapping_add(lenBytes as DWORD)
                        .wrapping_add((2 as DWORD).wrapping_mul(i))
                        as usize,
                ) as u32)
                    << 8)
                    | (*pbEncoded.add(
                        (1 as DWORD)
                            .wrapping_add(lenBytes as DWORD)
                            .wrapping_add((2 as DWORD).wrapping_mul(i))
                            .wrapping_add(1 as DWORD)
                            as usize,
                    ) as u32)) as WCHAR;
                i = i.wrapping_add(1);
            }
            /* Decoded string is always NULL-terminated */
            *str.add(i as usize) = 0 as WCHAR;
        }
    }
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeProgramName(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut dataLen: DWORD = 0;

    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let mut lenBytes: BYTE = GET_LEN_BYTES!(*pbEncoded.add(1) as u32) as BYTE;

        ret = CRYPT_AsnDecodeBMPString(
            dwCertEncodingType,
            lpszStructType,
            pbEncoded.add(1).add(lenBytes as usize),
            dataLen,
            dwFlags,
            pvStructInfo,
            pcbStructInfo,
        );
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcSpOpusInfoDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcSpOpusInfoDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcSpOpusInfoDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1SpcSpOpusInfoDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    let mut items: [AsnDecodeSequenceItem; 3] = [
        AsnDecodeSequenceItem {
            tag: (ASN_CONSTRUCTOR | ASN_CONTEXT) as BYTE,
            offset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pwszProgramName) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeProgramName),
            minSize: core::mem::size_of::<LPCWSTR>() as DWORD,
            optional: (TRUE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pwszProgramName) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: (ASN_CONSTRUCTOR | ASN_CONTEXT | 1) as BYTE,
            offset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pMoreInfo) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeSPCLinkPointer),
            minSize: core::mem::size_of::<PSPC_LINK>() as DWORD,
            optional: (TRUE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pMoreInfo) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: (ASN_CONSTRUCTOR | ASN_CONTEXT | 2) as BYTE,
            offset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pPublisherInfo) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeSPCLinkPointer),
            minSize: core::mem::size_of::<PSPC_LINK>() as DWORD,
            optional: (TRUE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(SPC_SP_OPUS_INFO, pPublisherInfo) as DWORD,
            size: 0,
        },
    ];

    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        core::ptr::null_mut(),
    );

    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

unsafe extern "system" fn CRYPT_AsnDecodeInt(dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, dwFlags: DWORD, pvStructInfo: *mut core::ffi::c_void, pcbStructInfo: *mut DWORD) -> BOOL {
    let mut ret: BOOL;
    let mut dataLen: DWORD = 0;
    ret = CRYPT_GetLen(pbEncoded, cbEncoded, core::ptr::addr_of_mut!(dataLen));
    if ret != 0 {
        let lenBytes: BYTE = GET_LEN_BYTES!(*pbEncoded.offset(1 as isize)) as BYTE;
        if dataLen as usize > core::mem::size_of::<core::ffi::c_int>() {
            SetLastError(CRYPT_E_ASN1_LARGE as DWORD);
            ret = FALSE as BOOL;
        } else if pvStructInfo.is_null() {
            *pcbStructInfo = core::mem::size_of::<core::ffi::c_int>() as DWORD;
        } else if (*pcbStructInfo as usize) < core::mem::size_of::<core::ffi::c_int>() {
            *pcbStructInfo = core::mem::size_of::<core::ffi::c_int>() as DWORD;
            SetLastError(ERROR_MORE_DATA as DWORD);
            ret = FALSE as BOOL;
        } else {
            let mut val: core::ffi::c_int;
            let mut i: DWORD;
            *pcbStructInfo = core::mem::size_of::<core::ffi::c_int>() as DWORD;
            if dataLen != 0
                && (*pbEncoded.offset((1 as isize) + lenBytes as isize) as core::ffi::c_int
                    & 0x80 as core::ffi::c_int) != 0
            {
                /* initialize to a negative value to sign-extend */
                val = -(1 as core::ffi::c_int);
            } else {
                val = 0 as core::ffi::c_int;
            }
            i = 0 as DWORD;
            while i < dataLen {
                val <<= 8 as core::ffi::c_int;
                val |= *pbEncoded.offset(((1 as DWORD) + lenBytes as DWORD + i) as isize) as core::ffi::c_int;
                i = i.wrapping_add(1);
            }
            memcpy(pvStructInfo, core::ptr::addr_of_mut!(val) as *const core::ffi::c_void, core::mem::size_of::<core::ffi::c_int>());
        }
    }
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1CatMemberInfoDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1CatMemberInfoDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1CatMemberInfoDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1CatMemberInfoDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    {
        let mut items: [AsnDecodeSequenceItem; 2] = [
            AsnDecodeSequenceItem {
                tag: ASN_BMPSTRING as BYTE,
                offset: core::mem::offset_of!(CAT_MEMBERINFO, pwszSubjGuid) as DWORD,
                decodeFunc: Some(CRYPT_AsnDecodeBMPString),
                minSize: core::mem::size_of::<LPWSTR>() as DWORD,
                optional: (FALSE as i32),
                hasPointer: (TRUE as i32),
                pointerOffset: core::mem::offset_of!(CAT_MEMBERINFO, pwszSubjGuid) as DWORD,
                size: 0,
            },
            AsnDecodeSequenceItem {
                tag: ASN_INTEGER as BYTE,
                offset: core::mem::offset_of!(CAT_MEMBERINFO, dwCertVersion) as DWORD,
                decodeFunc: Some(CRYPT_AsnDecodeInt),
                minSize: FINALMEMBERSIZE!(CAT_MEMBERINFO, dwCertVersion) as DWORD,
                optional: (FALSE as i32),
                hasPointer: (FALSE as i32),
                pointerOffset: 0,
                size: 0,
            },
        ];

        ret = CRYPT_AsnDecodeSequence(
            dwCertEncodingType,
            core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
            ARRAY_SIZE!(items) as DWORD,
            pbEncoded,
            cbEncoded,
            dwFlags,
            pvStructInfo,
            pcbStructInfo,
            core::ptr::null_mut(),
        );
    }

    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1CatNameValueDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1CatNameValueDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1CatNameValueDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1CatNameValueDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("%p, %ld, %08lx, %p, %ld\n", pbEncoded, cbEncoded, dwFlags, pvStructInfo, *pcbStructInfo);
    let mut items: [AsnDecodeSequenceItem; 3] = [
        AsnDecodeSequenceItem {
            tag: ASN_BMPSTRING as BYTE,
            offset: core::mem::offset_of!(CAT_NAMEVALUE, pwszTag) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeBMPString),
            minSize: core::mem::size_of::<LPWSTR>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(CAT_NAMEVALUE, pwszTag) as DWORD,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: ASN_INTEGER as BYTE,
            offset: core::mem::offset_of!(CAT_NAMEVALUE, fdwFlags) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeInt),
            minSize: MEMBERSIZE!(CAT_NAMEVALUE, fdwFlags, Value) as DWORD,
            optional: (FALSE as i32),
            hasPointer: (FALSE as i32),
            pointerOffset: 0,
            size: 0,
        },
        AsnDecodeSequenceItem {
            tag: ASN_OCTETSTRING as BYTE,
            offset: core::mem::offset_of!(CAT_NAMEVALUE, Value) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeOctets),
            minSize: core::mem::size_of::<CRYPT_DER_BLOB>() as DWORD,
            optional: (FALSE as i32),
            hasPointer: (TRUE as i32),
            pointerOffset: core::mem::offset_of!(CAT_NAMEVALUE, Value.pbData) as DWORD,
            size: 0,
        },
    ];
    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        core::ptr::null_mut(),
    );
    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }
    WINE_TRACE!("returning %d\n", ret);
    return ret;
}
unsafe extern "system" fn CRYPT_AsnDecodeBool(
    mut dwCertEncodingType: DWORD,
    mut lpszStructType: LPCSTR,
    mut pbEncoded: *const BYTE,
    mut cbEncoded: DWORD,
    mut dwFlags: DWORD,
    mut pvStructInfo: *mut core::ffi::c_void,
    mut pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL;

    if cbEncoded < 3 as DWORD {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        return FALSE as BOOL;
    }
    if GET_LEN_BYTES!(*pbEncoded.add(1 as usize)) as i32 > 1 as i32 {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        return FALSE as BOOL;
    }
    if *pbEncoded.add(1 as usize) as i32 > 1 as i32 {
        SetLastError(CRYPT_E_ASN1_CORRUPT as DWORD);
        return FALSE as BOOL;
    }
    if pvStructInfo.is_null() {
        *pcbStructInfo = core::mem::size_of::<BOOL>() as DWORD;
        ret = TRUE as BOOL;
    } else if (*pcbStructInfo as usize) < core::mem::size_of::<BOOL>() {
        *pcbStructInfo = core::mem::size_of::<BOOL>() as DWORD;
        SetLastError(ERROR_MORE_DATA as DWORD);
        ret = FALSE as BOOL;
    } else {
        *pcbStructInfo = core::mem::size_of::<BOOL>() as DWORD;
        *(pvStructInfo as *mut BOOL) =
            (*pbEncoded.add(2 as usize) as i32
                != 0 as i32) as i32 as BOOL;
        ret = TRUE as BOOL;
    }
    TRACE!("returning %d (%08lx)\n", ret, GetLastError());
    return ret;
}

/// C's body sits in `__TRY { .. } __EXCEPT_PAGE_FAULT { SetLastError(STATUS_ACCESS_VIOLATION); }`,
/// so a bad caller pointer fails the call instead of killing the process: the body is
/// `WVTAsn1SpcFinancialCriteriaInfoDecode_body`, caught here (see `asn_page_fault`).
#[no_mangle]
pub unsafe extern "system" fn WVTAsn1SpcFinancialCriteriaInfoDecode(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcFinancialCriteriaInfoDecode_body(dwCertEncodingType, lpszStructType, pbEncoded, cbEncoded, dwFlags, pvStructInfo, pcbStructInfo)))
}

unsafe fn WVTAsn1SpcFinancialCriteriaInfoDecode_body(
    dwCertEncodingType: DWORD,
    lpszStructType: LPCSTR,
    pbEncoded: *const BYTE,
    cbEncoded: DWORD,
    dwFlags: DWORD,
    pvStructInfo: *mut core::ffi::c_void,
    pcbStructInfo: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    let mut items: [AsnDecodeSequenceItem; 2] = [
        AsnDecodeSequenceItem {
            tag: ASN_BOOL as BYTE,
            offset: core::mem::offset_of!(SPC_FINANCIAL_CRITERIA, fFinancialInfoAvailable) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeBool),
            minSize: MEMBERSIZE!(
                SPC_FINANCIAL_CRITERIA,
                fFinancialInfoAvailable,
                fMeetsCriteria
            ) as DWORD,
            optional: (FALSE as i32),
            hasPointer: (FALSE as i32),
            pointerOffset: 0 as DWORD,
            size: 0 as DWORD,
        },
        AsnDecodeSequenceItem {
            tag: ASN_BOOL as BYTE,
            offset: core::mem::offset_of!(SPC_FINANCIAL_CRITERIA, fMeetsCriteria) as DWORD,
            decodeFunc: Some(CRYPT_AsnDecodeBool),
            minSize: FINALMEMBERSIZE!(SPC_FINANCIAL_CRITERIA, fMeetsCriteria) as DWORD,
            optional: (FALSE as i32),
            hasPointer: (FALSE as i32),
            pointerOffset: 0 as DWORD,
            size: 0 as DWORD,
        },
    ];

    ret = CRYPT_AsnDecodeSequence(
        dwCertEncodingType,
        core::ptr::addr_of_mut!(items) as *mut AsnDecodeSequenceItem,
        ARRAY_SIZE!(items) as DWORD,
        pbEncoded,
        cbEncoded,
        dwFlags,
        pvStructInfo,
        pcbStructInfo,
        core::ptr::null_mut(),
    );
    if _SEH2_Volatile0 != 0
        || 0 as core::ffi::c_int != 0
            && _SEH2_VolatileExceptionCode as DWORD == 0xc0000005 as core::ffi::c_uint as DWORD
    {
        SetLastError((STATUS_ACCESS_VIOLATION) as DWORD);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}
