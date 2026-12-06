use crate::wintrust::asn::BOOL;
use crate::wintrust::asn::BYTE;
use crate::wintrust::asn::DWORD;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const MS_ENH_RSA_AES_PROV_W: [::core::ffi::c_ushort; 54] = unsafe {
    ::core::mem::transmute::<
        [u8; 108],
        [::core::ffi::c_ushort; 54],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0E\0n\0h\0a\0n\0c\0e\0d\0 \0R\0S\0A\0 \0a\0n\0d\0 \0A\0E\0S\0 \0C\0r\0y\0p\0t\0o\0g\0r\0a\0p\0h\0i\0c\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

pub const szOID_RSA_signingTime: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"1.2.840.113549.1.9.5\0")
};

pub static szOID_RSA_counterSign: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"1.2.840.113549.1.9.6\0")
};

pub const szOID_NESTED_SIGNATURE: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"1.3.6.1.4.1.311.2.4.1\0")
};

pub const SPC_PE_IMAGE_DATA_OBJID: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.2.1.15\0")
};

#[no_mangle]
pub unsafe extern "system" fn SoftpubDefCertInit(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: HRESULT = S_FALSE;

    if !(*data).padwTrustStepErrors.is_null()
        && *(*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_WVTINIT as isize) == 0
    {
        ret = S_OK;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubInitialize(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: HRESULT = S_FALSE;

    if !(*data).padwTrustStepErrors.is_null()
        && *(*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_WVTINIT as isize) == 0
    {
        ret = S_OK;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DriverInitializePolicy(
    data: *mut CRYPT_PROVIDER_DATA,
) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DriverCleanupPolicy(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DriverFinalPolicy(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

unsafe extern "C" fn SOFTPUB_OpenFile(mut data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    if (*(*(*data).pWintrustData).__bindgen_anon_1.pFile)
        .hFile
        .is_null()
        || (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile == INVALID_HANDLE_VALUE
    {
        (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile = CreateFileW(
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).pcwszFilePath,
            GENERIC_READ,
            FILE_SHARE_READ as DWORD,
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            OPEN_EXISTING as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            NULL,
        );
        if (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile != INVALID_HANDLE_VALUE {
            (*data).fOpenedFile = TRUE as BOOL;
        } else {
            err = GetLastError();
        }
    }
    if err == 0 {
        GetFileTime(
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile,
            &raw mut (*data).sftSystemTime,
            ::core::ptr::null_mut::<_FILETIME>(),
            ::core::ptr::null_mut::<_FILETIME>(),
        );
    }
    WINE_TRACE!("returning %ld\n", err);
    return err;
}

unsafe extern "C" fn SOFTPUB_GetFileSubject(mut data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS;

    if WVT_ISINSTRUCT!(
        WINTRUST_FILE_INFO,
        (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).cbStruct,
        pgKnownSubject,
    ) == 0
        || (*(*(*data).pWintrustData).__bindgen_anon_1.pFile)
            .pgKnownSubject
            .is_null()
    {
        if CryptSIPRetrieveSubjectGuid(
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).pcwszFilePath,
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile,
            &raw mut (*(*data).__bindgen_anon_1.pPDSip).gSubject,
        ) == 0
        {
            let mut fileSize: LARGE_INTEGER = _LARGE_INTEGER {
                __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                    HighPart: 0,
                },
            };
            let mut sipError: DWORD = GetLastError();
            if GetFileSizeEx(
                (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile,
                &raw mut fileSize,
            ) != 0
                && fileSize.QuadPart == 0
            {
                err = (TRUST_E_SUBJECT_FORM_UNKNOWN) as DWORD;
            } else {
                err = sipError;
            }
        }
    } else {
        (*(*data).__bindgen_anon_1.pPDSip).gSubject =
            *(*(*(*data).pWintrustData).__bindgen_anon_1.pFile).pgKnownSubject;
    }
    WINE_TRACE!("returning %ld\n", err);
    return err;
}

unsafe extern "C" fn SOFTPUB_GetSIP(data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    (*(*data).__bindgen_anon_1.pPDSip).pSip = ((*(*data).psPfns)
        .pfnAlloc
        .unwrap_unchecked())(
        core::mem::size_of::<SIP_DISPATCH_INFO>() as DWORD
    ) as *mut SIP_DISPATCH_INFO_;
    if !(*(*data).__bindgen_anon_1.pPDSip).pSip.is_null() {
        if CryptSIPLoad(
            core::ptr::addr_of_mut!((*(*data).__bindgen_anon_1.pPDSip).gSubject),
            0 as DWORD,
            (*(*data).__bindgen_anon_1.pPDSip).pSip as *mut SIP_DISPATCH_INFO,
        ) == 0
        {
            err = GetLastError();
        }
    } else {
        err = ERROR_OUTOFMEMORY as DWORD;
    }
    return err;
}

unsafe extern "C" fn SOFTPUB_GetMessageFromFile(
    mut data: *mut CRYPT_PROVIDER_DATA,
    mut file: HANDLE,
    mut filePath: LPCWSTR,
) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS;
    let mut ret: BOOL = 0;
    let mut buf: LPBYTE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    (*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo = (*(*data).psPfns)
        .pfnAlloc
        .unwrap_unchecked()(
        core::mem::size_of::<SIP_SUBJECTINFO>() as DWORD
    ) as *mut SIP_SUBJECTINFO_;
    if (*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    (*(*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo).cbSize =
        core::mem::size_of::<SIP_SUBJECTINFO>() as DWORD;
    (*(*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo).pgSubjectType =
        core::ptr::addr_of_mut!((*(*data).__bindgen_anon_1.pPDSip).gSubject);
    (*(*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo).hFile = file;
    (*(*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo).pwsFileName = filePath;
    (*(*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo).hProv = (*data).hProv;
    ret = (*(*(*data).__bindgen_anon_1.pPDSip).pSip)
        .pfGet
        .unwrap_unchecked()(
        (*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo as *mut SIP_SUBJECTINFO,
        core::ptr::addr_of_mut!((*data).dwEncoding),
        0,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut(),
    );
    if ret == 0 {
        return (TRUST_E_NOSIGNATURE) as DWORD;
    }
    buf = (*(*data).psPfns)
        .pfnAlloc
        .unwrap_unchecked()(size) as LPBYTE;
    if buf.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    ret = (*(*(*data).__bindgen_anon_1.pPDSip).pSip)
        .pfGet
        .unwrap_unchecked()(
        (*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo as *mut SIP_SUBJECTINFO,
        core::ptr::addr_of_mut!((*data).dwEncoding),
        0,
        core::ptr::addr_of_mut!(size),
        buf as *mut BYTE,
    );
    if ret != 0 {
        (*data).hMsg = CryptMsgOpenToDecode(
            (*data).dwEncoding,
            0,
            0,
            (*data).hProv as HCRYPTPROV_LEGACY,
            core::ptr::null_mut::<_CERT_INFO>(),
            core::ptr::null_mut::<_CMSG_STREAM_INFO>(),
        );
        if !(*data).hMsg.is_null() {
            ret = CryptMsgUpdate(
                (*data).hMsg,
                buf as *const BYTE,
                size,
                (TRUE) as BOOL,
            );
            if ret == 0 {
                err = GetLastError();
            }
        }
    } else {
        err = GetLastError();
    }
    (*(*data).psPfns)
        .pfnFree
        .unwrap_unchecked()(buf as *mut core::ffi::c_void);
    WINE_TRACE!("returning %ld\n", err);
    return err;
}

unsafe extern "C" fn hash_file_data(mut file: HANDLE, mut start: DWORD, mut end: DWORD, mut hash: HCRYPTHASH) -> BOOL {
    let mut bytes_read: DWORD = 0;
    let mut size: DWORD = end.wrapping_sub(start);
    let mut buffer_size: DWORD = min!(size, 1024 * 1024);
    let mut buffer: *mut BYTE = malloc(buffer_size as usize) as *mut BYTE;

    if buffer.is_null() {
        return (FALSE) as BOOL;
    }
    SetFilePointer(
        file,
        start as LONG,
        core::ptr::null_mut(),
        FILE_BEGIN as DWORD,
    );
    while size != 0 {
        if ReadFile(
            file,
            buffer as LPVOID,
            min!(buffer_size, size),
            core::ptr::addr_of_mut!(bytes_read),
            core::ptr::null_mut(),
        ) == 0
        {
            break;
        }
        if bytes_read == 0 {
            break;
        }
        if CryptHashData(hash, buffer, bytes_read, 0 as DWORD) == 0 {
            break;
        }
        size = size.wrapping_sub(bytes_read);
    }
    free(buffer as LPVOID);
    return (size == 0) as BOOL;
}

/// softpub.c SOFTPUB_HashPEFile's local `union { IMAGE_NT_HEADERS32 nt32; IMAGE_NT_HEADERS64
/// nt64; } nt_header;` (c2rust named it C2RustUnnamed_26 and emitted no definition).
#[repr(C)]
#[derive(Copy, Clone)]
union NtHeaders {
    nt32: IMAGE_NT_HEADERS32,
    nt64: IMAGE_NT_HEADERS64,
}

unsafe extern "C" fn SOFTPUB_HashPEFile(file: HANDLE, hash: HCRYPTHASH) -> BOOL {
    let mut checksum: DWORD = 0;
    let mut security_dir: DWORD = 0;
    let mut dos_header: IMAGE_DOS_HEADER = core::mem::zeroed();
    let mut nt_header: NtHeaders = core::mem::zeroed();
    let mut secdir: IMAGE_DATA_DIRECTORY = core::mem::zeroed();
    let mut file_size: LARGE_INTEGER = core::mem::zeroed();
    let mut bytes_read: DWORD = 0;
    let mut ret: BOOL = 0;

    if GetFileSizeEx(file, core::ptr::addr_of_mut!(file_size)) == 0 {
        return (FALSE) as BOOL;
    }

    SetFilePointer(file, 0, core::ptr::null_mut::<LONG>(), FILE_BEGIN);
    ret = ReadFile(
        file,
        core::ptr::addr_of_mut!(dos_header) as PVOID,
        core::mem::size_of::<IMAGE_DOS_HEADER>() as DWORD,
        core::ptr::addr_of_mut!(bytes_read),
        core::ptr::null_mut::<_OVERLAPPED>(),
    );
    if ret == 0 || bytes_read as usize != core::mem::size_of::<IMAGE_DOS_HEADER>() {
        return (FALSE) as BOOL;
    }

    if dos_header.e_magic as i32 != (IMAGE_DOS_SIGNATURE as i32) {
        return (FALSE) as BOOL;
    }
    if dos_header.e_lfanew >= (256 * 1024 * 1024) as LONG {
        return (FALSE) as BOOL;
    }
    if (dos_header.e_lfanew as LONGLONG
        + core::mem::offset_of!(IMAGE_NT_HEADERS, OptionalHeader.MajorLinkerVersion) as LONGLONG)
        > file_size.QuadPart
    {
        return (FALSE) as BOOL;
    }

    SetFilePointer(file, dos_header.e_lfanew, core::ptr::null_mut::<LONG>(), FILE_BEGIN);
    ret = ReadFile(
        file,
        core::ptr::addr_of_mut!(nt_header) as PVOID,
        core::mem::size_of::<NtHeaders>() as DWORD,
        core::ptr::addr_of_mut!(bytes_read),
        core::ptr::null_mut::<_OVERLAPPED>(),
    );
    if ret == 0
        || (bytes_read as usize)
            < (core::mem::offset_of!(IMAGE_NT_HEADERS32, OptionalHeader.Magic)
                + core::mem::size_of::<WORD>())
    {
        return (FALSE) as BOOL;
    }

    if nt_header.nt32.Signature != IMAGE_NT_SIGNATURE as DWORD {
        return FALSE as BOOL;
    }

    if nt_header.nt32.OptionalHeader.Magic as u32 == IMAGE_NT_OPTIONAL_HDR32_MAGIC {
        if (bytes_read as usize) < core::mem::size_of::<IMAGE_NT_HEADERS32>() {
            return FALSE as BOOL;
        }

        checksum = (dos_header.e_lfanew
            + core::mem::offset_of!(IMAGE_NT_HEADERS32, OptionalHeader.CheckSum) as LONG) as DWORD;
        security_dir = (dos_header.e_lfanew
            + (core::mem::offset_of!(IMAGE_NT_HEADERS32, OptionalHeader.DataDirectory)
                + (IMAGE_DIRECTORY_ENTRY_SECURITY as usize) * core::mem::size_of::<IMAGE_DATA_DIRECTORY>()) as LONG)
            as DWORD;
        secdir = nt_header.nt32.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_SECURITY as usize];
    } else if nt_header.nt32.OptionalHeader.Magic as u32 == IMAGE_NT_OPTIONAL_HDR64_MAGIC {
        if (bytes_read as usize) < core::mem::size_of::<IMAGE_NT_HEADERS64>() {
            return FALSE as BOOL;
        }

        checksum = (dos_header.e_lfanew
            + core::mem::offset_of!(IMAGE_NT_HEADERS64, OptionalHeader.CheckSum) as LONG) as DWORD;
        security_dir = (dos_header.e_lfanew
            + (core::mem::offset_of!(IMAGE_NT_HEADERS64, OptionalHeader.DataDirectory)
                + (IMAGE_DIRECTORY_ENTRY_SECURITY as usize) * core::mem::size_of::<IMAGE_DATA_DIRECTORY>()) as LONG)
            as DWORD;
        secdir = nt_header.nt64.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_SECURITY as usize];
    } else {
        return FALSE as BOOL;
    }

    if (secdir.VirtualAddress as usize)
        < (security_dir as usize) + core::mem::size_of::<IMAGE_DATA_DIRECTORY>()
    {
        return FALSE as BOOL;
    }
    if secdir.VirtualAddress as LONGLONG > file_size.QuadPart {
        return FALSE as BOOL;
    }
    if (secdir.VirtualAddress.wrapping_add(secdir.Size) as LONGLONG) != file_size.QuadPart {
        return FALSE as BOOL;
    }

    if hash_file_data(file, 0, checksum, hash) == 0 {
        return FALSE as BOOL;
    }
    if hash_file_data(
        file,
        checksum + core::mem::size_of::<DWORD>() as DWORD,
        security_dir,
        hash,
    ) == 0
    {
        return FALSE as BOOL;
    }
    if hash_file_data(
        file,
        security_dir + core::mem::size_of::<IMAGE_DATA_DIRECTORY>() as DWORD,
        secdir.VirtualAddress,
        hash,
    ) == 0
    {
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn SOFTPUB_VerifyImageHash(data: *mut CRYPT_PROVIDER_DATA, file: HANDLE) -> DWORD {
    let indirect: *mut SPC_INDIRECT_DATA_CONTENT =
        (*(*data).__bindgen_anon_1.pPDSip).psIndirectData as *mut SPC_INDIRECT_DATA_CONTENT;
    let mut err: DWORD = 0;
    let mut hash_size: DWORD = 0;
    let mut length: DWORD = 0;
    let mut hash_data: *mut BYTE = core::ptr::null_mut();
    let mut release_prov: BOOL = FALSE as BOOL;
    let mut prov: HCRYPTPROV = (*data).hProv;
    let mut hash: HCRYPTHASH = 0 as HCRYPTHASH;
    let mut algID: ALG_ID = 0;

    if (((*indirect).Data.pszObjId as ULONG_PTR) >> 16) == 0
        || strcmp((*indirect).Data.pszObjId as LPCSTR, (SPC_PE_IMAGE_DATA_OBJID).as_ptr()) != 0
    {
        FIXME!(
            b"Cannot verify hash for pszObjId=%s\n\0".as_ptr() as *const i8,
            debugstr_a((*indirect).Data.pszObjId as LPCSTR)
        );
        return ERROR_SUCCESS as DWORD;
    }

    algID = CertOIDToAlgId((*indirect).DigestAlgorithm.pszObjId as LPCSTR) as ALG_ID;
    if algID == 0 {
        return TRUST_E_SYSTEM_ERROR as DWORD;
    }

    if prov == 0 {
        if CryptAcquireContextW(
            core::ptr::addr_of_mut!(prov),
            core::ptr::null_mut(),
            (MS_ENH_RSA_AES_PROV_W).as_ptr(),
            PROV_RSA_AES as DWORD,
            CRYPT_VERIFYCONTEXT as DWORD,
        ) == 0
        {
            return GetLastError() as DWORD;
        }
        release_prov = TRUE as BOOL;
    }

    'done: {
        if CryptCreateHash(
            prov,
            algID,
            0 as HCRYPTKEY,
            0 as DWORD,
            core::ptr::addr_of_mut!(hash),
        ) == 0
        {
            err = GetLastError() as DWORD;
            break 'done;
        }

        if SOFTPUB_HashPEFile(file, hash) == 0 {
            err = TRUST_E_NOSIGNATURE as DWORD;
            break 'done;
        }

        length = core::mem::size_of::<DWORD>() as DWORD;
        if CryptGetHashParam(
            hash,
            HP_HASHSIZE as DWORD,
            core::ptr::addr_of_mut!(hash_size) as *mut BYTE,
            core::ptr::addr_of_mut!(length),
            0 as DWORD,
        ) == 0
        {
            err = GetLastError() as DWORD;
            break 'done;
        }

        hash_data = (*(*data).psPfns)
            .pfnAlloc
            .unwrap_unchecked()(hash_size) as *mut BYTE;
        if hash_data.is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }

        if CryptGetHashParam(
            hash,
            HP_HASHVAL as DWORD,
            hash_data,
            core::ptr::addr_of_mut!(hash_size),
            0 as DWORD,
        ) == 0
        {
            err = GetLastError() as DWORD;
            (*(*data).psPfns)
                .pfnFree
                .unwrap_unchecked()(hash_data as *mut ::core::ffi::c_void);
            break 'done;
        }

        err = (if hash_size == (*indirect).Digest.cbData
            && memcmp(
                hash_data as *const ::core::ffi::c_void,
                (*indirect).Digest.pbData as *const ::core::ffi::c_void,
                hash_size as usize,
            ) == 0
        {
            S_OK
        } else {
            TRUST_E_BAD_DIGEST
        }) as DWORD;
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(hash_data as *mut ::core::ffi::c_void);
    }

    if hash != 0 {
        CryptDestroyHash(hash);
    }
    if release_prov != 0 {
        CryptReleaseContext(prov, 0 as DWORD);
    }
    return err;
}

unsafe extern "C" fn SOFTPUB_CreateStoreFromMessage(mut data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut store: HCERTSTORE = core::ptr::null_mut::<core::ffi::c_void>();
    store = CertOpenStore(
        CERT_STORE_PROV_MSG,
        (*data).dwEncoding,
        (*data).hProv as HCRYPTPROV_LEGACY,
        CERT_STORE_NO_CRYPT_RELEASE_FLAG as DWORD,
        (*data).hMsg as *const core::ffi::c_void,
    );
    if !store.is_null() {
        if (*(*data).psPfns)
            .pfnAddStore2Chain
            .unwrap_unchecked()(data as *mut _CRYPT_PROVIDER_DATA, store)
            == 0
        {
            err = GetLastError();
        }
        CertCloseStore(store, 0 as DWORD);
    } else {
        err = GetLastError();
    }
    WINE_TRACE!("returning %ld\n", err);
    return err;
}

unsafe extern "C" fn SOFTPUB_DecodeInnerContent(data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut ret: BOOL;
    let mut size: DWORD = 0;
    let mut err: DWORD = ERROR_SUCCESS;
    let mut oid: LPSTR = core::ptr::null_mut();
    let mut buf: LPBYTE = core::ptr::null_mut();

    'error: {
        ret = CryptMsgGetParam(
            (*data).hMsg,
            CMSG_INNER_CONTENT_TYPE_PARAM,
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
            break 'error;
        }
        oid = (*(*data).psPfns).pfnAlloc.unwrap_unchecked()(size) as LPSTR;
        if oid.is_null() {
            err = ERROR_OUTOFMEMORY;
            break 'error;
        }
        ret = CryptMsgGetParam(
            (*data).hMsg,
            CMSG_INNER_CONTENT_TYPE_PARAM,
            0,
            oid as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
            break 'error;
        }
        ret = CryptMsgGetParam(
            (*data).hMsg,
            CMSG_CONTENT_PARAM,
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
            break 'error;
        }
        buf = (*(*data).psPfns).pfnAlloc.unwrap_unchecked()(size) as LPBYTE;
        if buf.is_null() {
            err = ERROR_OUTOFMEMORY;
            break 'error;
        }
        ret = CryptMsgGetParam(
            (*data).hMsg,
            CMSG_CONTENT_PARAM,
            0,
            buf as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
            break 'error;
        }
        ret = CryptDecodeObject(
            (*data).dwEncoding,
            oid as LPCSTR,
            buf as *const BYTE,
            size,
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
            break 'error;
        }
        (*(*data).__bindgen_anon_1.pPDSip).psIndirectData =
            (*(*data).psPfns).pfnAlloc.unwrap_unchecked()(size) as *mut SIP_INDIRECT_DATA_;
        if (*(*data).__bindgen_anon_1.pPDSip).psIndirectData.is_null() {
            err = ERROR_OUTOFMEMORY;
            break 'error;
        }
        ret = CryptDecodeObject(
            (*data).dwEncoding,
            oid as LPCSTR,
            buf as *const BYTE,
            size,
            0,
            (*(*data).__bindgen_anon_1.pPDSip).psIndirectData as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );
        if ret == 0 {
            err = GetLastError();
        }
    }

    TRACE!("returning %ld\n", err);
    (*(*data).psPfns).pfnFree.unwrap_unchecked()(oid as *mut core::ffi::c_void);
    (*(*data).psPfns).pfnFree.unwrap_unchecked()(buf as *mut core::ffi::c_void);
    return err;
}

unsafe extern "C" fn SOFTPUB_LoadCertMessage(data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    if !(*(*data).pWintrustData).__bindgen_anon_1.pCert.is_null()
        && WVT_IS_CBSTRUCT_GT_MEMBEROFFSET!(
            WINTRUST_CERT_INFO,
            (*(*(*data).pWintrustData).__bindgen_anon_1.pCert).cbStruct,
            psCertContext
        ) != 0
    {
        if !(*data).psPfns.is_null() {
            let mut signer: CRYPT_PROVIDER_SGNR = _CRYPT_PROVIDER_SGNR {
                cbStruct: ::core::mem::size_of::<CRYPT_PROVIDER_SGNR>() as DWORD,
                sftVerifyAsOf: _FILETIME {
                    dwLowDateTime: 0 as DWORD,
                    dwHighDateTime: 0,
                },
                csCertChain: 0,
                pasCertChain: ::core::ptr::null_mut::<CRYPT_PROVIDER_CERT>(),
                dwSignerType: 0,
                psSigner: ::core::ptr::null_mut::<CMSG_SIGNER_INFO>(),
                dwError: 0,
                csCounterSigners: 0,
                pasCounterSigners: ::core::ptr::null_mut::<_CRYPT_PROVIDER_SGNR>(),
                pChainContext: ::core::ptr::null::<CERT_CHAIN_CONTEXT>(),
            };
            let mut i: DWORD = 0;
            let mut ret: BOOL = 0;

            /* Add a signer with nothing but the time to verify, so we can
             * add a cert to it
             */
            if WVT_ISINSTRUCT!(
                WINTRUST_CERT_INFO,
                (*(*(*data).pWintrustData).__bindgen_anon_1.pCert).cbStruct,
                psftVerifyAsOf
            ) != 0
                && !(*(*(*data).pWintrustData).__bindgen_anon_1.pCert)
                    .psftVerifyAsOf
                    .is_null()
            {
                (*data).sftSystemTime = signer.sftVerifyAsOf;
            } else {
                let mut sysTime: SYSTEMTIME = core::mem::zeroed();

                GetSystemTime(core::ptr::addr_of_mut!(sysTime));
                SystemTimeToFileTime(
                    core::ptr::addr_of_mut!(sysTime),
                    core::ptr::addr_of_mut!(signer.sftVerifyAsOf)
                );
            }
            ret = (*(*data).psPfns)
                .pfnAddSgnr2Chain
                .unwrap_unchecked()(
                data,
                (FALSE as i32),
                0,
                core::ptr::addr_of_mut!(signer),
            );
            if ret != 0 {
                ret = (*(*data).psPfns)
                    .pfnAddCert2Chain
                    .unwrap_unchecked()(
                    data,
                    0,
                    (FALSE as i32),
                    0,
                    (*(*(*data).pWintrustData).__bindgen_anon_1.pCert).psCertContext
                        as PCCERT_CONTEXT,
                );
                if WVT_ISINSTRUCT!(
                    WINTRUST_CERT_INFO,
                    (*(*(*data).pWintrustData).__bindgen_anon_1.pCert).cbStruct,
                    pahStores
                ) != 0
                {
                    i = 0 as DWORD;
                    while ret != 0
                        && i < (*(*(*data).pWintrustData).__bindgen_anon_1.pCert).chStores
                    {
                        ret = (*(*data).psPfns)
                            .pfnAddStore2Chain
                            .unwrap_unchecked()(
                            data,
                            *(*(*(*data).pWintrustData).__bindgen_anon_1.pCert)
                                .pahStores
                                .offset(i as isize),
                        );
                        i = i.wrapping_add(1);
                    }
                }
            }
            if ret == 0 {
                err = GetLastError();
            }
        }
    } else {
        err = ERROR_INVALID_PARAMETER as DWORD;
    }
    return err;
}

unsafe extern "C" fn SOFTPUB_LoadFileMessage(data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS;
    'error: {
        if (*(*data).pWintrustData).__bindgen_anon_1.pFile.is_null() {
            err = ERROR_INVALID_PARAMETER;
            break 'error;
        }
        err = SOFTPUB_OpenFile(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_GetFileSubject(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_GetSIP(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_GetMessageFromFile(
            data,
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile,
            (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).pcwszFilePath,
        );
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_CreateStoreFromMessage(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_DecodeInnerContent(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_VerifyImageHash(data, (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile);
    }
    if err != 0 && (*data).fOpenedFile != 0 && !(*(*data).pWintrustData).__bindgen_anon_1.pFile.is_null() {
        /* The caller won't expect the file to be open on failure, so close it.
         */
        CloseHandle((*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile);
        (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile = INVALID_HANDLE_VALUE;
        (*data).fOpenedFile = (FALSE as i32);
    }
    return err;
}

unsafe extern "C" fn SOFTPUB_LoadCatalogMessage(data: *mut CRYPT_PROVIDER_DATA) -> DWORD {
    let mut err: DWORD = 0;
    let mut catalog: HANDLE = INVALID_HANDLE_VALUE;

    if (*(*data).pWintrustData).__bindgen_anon_1.pCatalog.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    catalog = CreateFileW(
        (*(*(*data).pWintrustData).__bindgen_anon_1.pCatalog).pcwszCatalogFilePath,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if catalog == INVALID_HANDLE_VALUE {
        return GetLastError();
    }
    if CryptSIPRetrieveSubjectGuid(
        (*(*(*data).pWintrustData).__bindgen_anon_1.pCatalog).pcwszCatalogFilePath,
        catalog,
        &raw mut (*(*data).__bindgen_anon_1.pPDSip).gSubject,
    ) == 0
    {
        err = GetLastError();
        // goto error;
        CloseHandle(catalog);
        return err;
    }
    'error: {
        err = SOFTPUB_GetSIP(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_GetMessageFromFile(
            data,
            catalog,
            (*(*(*data).pWintrustData).__bindgen_anon_1.pCatalog).pcwszCatalogFilePath,
        );
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_CreateStoreFromMessage(data);
        if err != 0 {
            break 'error;
        }
        err = SOFTPUB_DecodeInnerContent(data);
        /* FIXME: this loads the catalog file, but doesn't validate the member. */
    }
    CloseHandle(catalog);
    return err;
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubLoadMessage(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut err: DWORD = ERROR_SUCCESS;

    if (*data).padwTrustStepErrors.is_null() {
        return S_FALSE;
    }

    match (*(*data).pWintrustData).dwUnionChoice {
        WTD_CHOICE_CERT => {
            err = SOFTPUB_LoadCertMessage(data);
        }
        WTD_CHOICE_FILE => {
            err = SOFTPUB_LoadFileMessage(data);
        }
        WTD_CHOICE_CATALOG => {
            err = SOFTPUB_LoadCatalogMessage(data);
        }
        _ => {
            FIXME!("unimplemented for %ld\n", (*(*data).pWintrustData).dwUnionChoice);
            err = ERROR_INVALID_PARAMETER;
        }
    }

    if err != 0 {
        *(*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_OBJPROV as isize) = err;
    }

    return if err == 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn WINTRUST_GetSigner(
    data: *mut CRYPT_PROVIDER_DATA,
    signerIdx: DWORD,
) -> *mut CMSG_SIGNER_INFO {
    let mut ret: BOOL = 0;
    let mut signerInfo: *mut CMSG_SIGNER_INFO = core::ptr::null_mut();
    let mut size: DWORD = 0;
    ret = CryptMsgGetParam(
        (*data).hMsg,
        CMSG_SIGNER_INFO_PARAM as DWORD,
        signerIdx,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        signerInfo = (*(*data).psPfns)
            .pfnAlloc
            .unwrap_unchecked()(size)
            as *mut CMSG_SIGNER_INFO;
        if !signerInfo.is_null() {
            ret = CryptMsgGetParam(
                (*data).hMsg,
                CMSG_SIGNER_INFO_PARAM as DWORD,
                signerIdx,
                signerInfo as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            );
            if ret == 0 {
                (*(*data).psPfns)
                    .pfnFree
                    .unwrap_unchecked()(
                    signerInfo as *mut core::ffi::c_void
                );
                signerInfo = core::ptr::null_mut();
            }
        } else {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
        }
    }
    return signerInfo;
}

unsafe extern "C" fn WINTRUST_GetTimeFromCounterSigner(
    counterSignerInfo: *const CMSG_CMS_SIGNER_INFO,
    time: *mut FILETIME,
) -> BOOL {
    let mut i: DWORD = 0 as DWORD;
    let mut foundTimeStamp: BOOL = (FALSE) as BOOL;

    while !(foundTimeStamp != 0) && i < (*counterSignerInfo).AuthAttrs.cAttr {
        if strcmp(
            (*(*counterSignerInfo).AuthAttrs.rgAttr.add(i as usize)).pszObjId as *const i8,
            b"1.2.840.113549.1.9.5\0".as_ptr() as *const i8,
        ) == 0
        {
            let attr: *const CRYPT_ATTRIBUTE =
                (*counterSignerInfo).AuthAttrs.rgAttr.add(i as usize);
            let mut j: DWORD = 0;

            j = 0 as DWORD;
            while !(foundTimeStamp != 0) && j < (*attr).cValue {
                let encoding: DWORD = (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING) as DWORD;
                let mut size: DWORD = core::mem::size_of::<FILETIME>() as DWORD;

                foundTimeStamp = CryptDecodeObjectEx(
                    encoding,
                    X509_CHOICE_OF_TIME,
                    (*(*attr).rgValue.add(j as usize)).pbData,
                    (*(*attr).rgValue.add(j as usize)).cbData,
                    0 as DWORD,
                    core::ptr::null_mut(),
                    time as *mut core::ffi::c_void,
                    &raw mut size,
                );
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    return foundTimeStamp;
}

unsafe extern "C" fn filetime_to_str(time: *const FILETIME) -> LPCSTR {
    static mut date: [::core::ffi::c_char; 80] = [0; 80];
    let mut dateFmt: [::core::ffi::c_char; 80] = [0; 80];
    let mut sysTime: SYSTEMTIME = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };

    if time.is_null() {
        return core::ptr::null();
    }

    GetLocaleInfoA(
        LOCALE_SYSTEM_DEFAULT,
        LOCALE_SSHORTDATE,
        dateFmt.as_mut_ptr() as LPSTR,
        (ARRAY_SIZE!(dateFmt)) as i32,
    );
    FileTimeToSystemTime(time, core::ptr::addr_of_mut!(sysTime));
    GetDateFormatA(
        LOCALE_SYSTEM_DEFAULT,
        0,
        core::ptr::addr_of_mut!(sysTime),
        dateFmt.as_ptr() as LPCSTR,
        core::ptr::addr_of_mut!(date) as LPSTR,
        (ARRAY_SIZE!(date)) as i32,
    );
    return core::ptr::addr_of!(date) as LPCSTR;
}

unsafe extern "C" fn WINTRUST_GetTimeFromSigner(
    data: *const CRYPT_PROVIDER_DATA,
    signerInfo: *const CMSG_SIGNER_INFO,
) -> FILETIME {
    let mut i: DWORD;
    let mut time: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut foundTimeStamp: BOOL = (FALSE) as BOOL;

    i = 0;
    while foundTimeStamp == 0 && i < (*signerInfo).UnauthAttrs.cAttr {
        if strcmp(
            (*(*signerInfo).UnauthAttrs.rgAttr.offset(i as isize)).pszObjId
                as *const ::core::ffi::c_char,
            szOID_RSA_counterSign.as_ptr(),
        ) == 0
        {
            let attr: *const CRYPT_ATTRIBUTE =
                (*signerInfo).UnauthAttrs.rgAttr.offset(i as isize) as *mut _CRYPT_ATTRIBUTE;
            let mut j: DWORD;

            j = 0;
            while j < (*attr).cValue {
                let encoding: DWORD = X509_ASN_ENCODING | PKCS_7_ASN_ENCODING;
                let mut counterSignerInfo: *mut CMSG_CMS_SIGNER_INFO =
                    ::core::ptr::null_mut::<CMSG_CMS_SIGNER_INFO>();
                let mut size: DWORD = 0;
                let ret: BOOL = CryptDecodeObjectEx(
                    encoding,
                    CMS_SIGNER_INFO,
                    (*(*attr).rgValue.offset(j as isize)).pbData,
                    (*(*attr).rgValue.offset(j as isize)).cbData,
                    CRYPT_DECODE_ALLOC_FLAG,
                    ::core::ptr::null_mut::<_CRYPT_DECODE_PARA>(),
                    &raw mut counterSignerInfo as *mut ::core::ffi::c_void,
                    &raw mut size,
                );
                if ret != 0 {
                    foundTimeStamp =
                        WINTRUST_GetTimeFromCounterSigner(counterSignerInfo, &raw mut time);
                    LocalFree(counterSignerInfo as HLOCAL);
                }
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if foundTimeStamp == 0 {
        time = (*data).sftSystemTime;
    } else {
        TRACE!(
            "returning time from message %s\n",
            filetime_to_str(&raw mut time)
        );
    }
    return time;
}

unsafe extern "C" fn WINTRUST_SaveSigner(data: *mut CRYPT_PROVIDER_DATA, signerIdx: DWORD) -> DWORD {
    let mut err: DWORD = 0;
    let mut signerInfo: *mut CMSG_SIGNER_INFO = WINTRUST_GetSigner(data, signerIdx);
    if !signerInfo.is_null() {
        let mut sgnr: CRYPT_PROVIDER_SGNR = _CRYPT_PROVIDER_SGNR {
            cbStruct: core::mem::size_of::<CRYPT_PROVIDER_SGNR>() as DWORD,
            sftVerifyAsOf: _FILETIME {
                dwLowDateTime: 0 as DWORD,
                dwHighDateTime: 0,
            },
            csCertChain: 0,
            pasCertChain: core::ptr::null_mut::<CRYPT_PROVIDER_CERT>(),
            dwSignerType: 0,
            psSigner: core::ptr::null_mut::<CMSG_SIGNER_INFO>(),
            dwError: 0,
            csCounterSigners: 0,
            pasCounterSigners: core::ptr::null_mut::<_CRYPT_PROVIDER_SGNR>(),
            pChainContext: core::ptr::null::<CERT_CHAIN_CONTEXT>(),
        };
        sgnr.psSigner = signerInfo;
        sgnr.sftVerifyAsOf = WINTRUST_GetTimeFromSigner(data, signerInfo);
        if (*(*data).psPfns)
            .pfnAddSgnr2Chain
            .unwrap_unchecked()(
            data as *mut _CRYPT_PROVIDER_DATA,
            (FALSE as i32),
            signerIdx,
            core::ptr::addr_of_mut!(sgnr),
        ) == 0
        {
            err = GetLastError();
        } else {
            err = ERROR_SUCCESS as DWORD;
        }
    } else {
        err = GetLastError();
    }
    return err;
}

unsafe extern "C" fn WINTRUST_GetSignerCertInfo(
    data: *mut CRYPT_PROVIDER_DATA,
    signerIdx: DWORD,
) -> *mut CERT_INFO {
    let mut ret: BOOL = 0;
    let mut certInfo: *mut CERT_INFO = core::ptr::null_mut();
    let mut size: DWORD = 0;
    ret = CryptMsgGetParam(
        (*data).hMsg,
        CMSG_SIGNER_CERT_INFO_PARAM as DWORD,
        signerIdx,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
    );
    if ret != 0 {
        certInfo = (*(*data).psPfns)
            .pfnAlloc
            .unwrap_unchecked()(size) as *mut CERT_INFO;
        if !certInfo.is_null() {
            ret = CryptMsgGetParam(
                (*data).hMsg,
                CMSG_SIGNER_CERT_INFO_PARAM as DWORD,
                signerIdx,
                certInfo as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            );
            if ret == 0 {
                (*(*data).psPfns)
                    .pfnFree
                    .unwrap_unchecked()(
                    certInfo as *mut core::ffi::c_void
                );
                certInfo = core::ptr::null_mut();
            }
        } else {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
        }
    }
    return certInfo;
}

unsafe extern "C" fn WINTRUST_VerifySigner(mut data: *mut CRYPT_PROVIDER_DATA, mut signerIdx: DWORD) -> DWORD {
    let mut err: DWORD;
    let mut certInfo: *mut CERT_INFO = WINTRUST_GetSignerCertInfo(data, signerIdx);

    if !certInfo.is_null() {
        let mut subject: PCCERT_CONTEXT = CertGetSubjectCertificateFromStore(
            *(*data).pahStores.offset(0 as isize),
            (*data).dwEncoding,
            certInfo as PCERT_INFO,
        );

        if !subject.is_null() {
            let mut para: CMSG_CTRL_VERIFY_SIGNATURE_EX_PARA = CMSG_CTRL_VERIFY_SIGNATURE_EX_PARA {
                cbSize: ::core::mem::size_of::<CMSG_CTRL_VERIFY_SIGNATURE_EX_PARA>() as DWORD,
                hCryptProv: 0 as HCRYPTPROV,
                dwSignerIndex: signerIdx,
                dwSignerType: CMSG_VERIFY_SIGNER_CERT as DWORD,
                pvSigner: subject as LPVOID,
            };

            if CryptMsgControl(
                (*data).hMsg,
                0 as DWORD,
                CMSG_CTRL_VERIFY_SIGNATURE_EX as DWORD,
                core::ptr::addr_of_mut!(para) as *const ::core::ffi::c_void,
            ) == 0
            {
                err = TRUST_E_CERT_SIGNATURE as DWORD;
            } else {
                (*(*data).psPfns)
                    .pfnAddCert2Chain
                    .unwrap_unchecked()(
                    data,
                    signerIdx,
                    FALSE as _,
                    0 as DWORD,
                    subject,
                );
                err = ERROR_SUCCESS as DWORD;
            }
            CertFreeCertificateContext(subject);
        } else {
            err = TRUST_E_NO_SIGNER_CERT as DWORD;
        }
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(certInfo as *mut ::core::ffi::c_void);
    } else {
        err = GetLastError();
    }
    return err;
}

unsafe extern "C" fn load_secondary_signatures(data: *mut CRYPT_PROVIDER_DATA, mut msg: HCRYPTMSG) {
    let s: *mut CRYPT_PROVIDER_SIGSTATE = (*data).pSigState as *mut CRYPT_PROVIDER_SIGSTATE;
    let mut attrs: *mut CRYPT_ATTRIBUTES = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut size: DWORD = 0;

    if CryptMsgGetParam(
        msg,
        CMSG_SIGNER_UNAUTH_ATTR_PARAM,
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
    ) == 0
    {
        return;
    }

    attrs = ((*(*data).psPfns)
        .pfnAlloc
        .unwrap_unchecked())(size) as *mut CRYPT_ATTRIBUTES;
    if attrs.is_null() {
        ERR!("No memory.\n");
        return;
    }

    'done: {
        if CryptMsgGetParam(
            msg,
            CMSG_SIGNER_UNAUTH_ATTR_PARAM,
            0,
            attrs as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'done;
        }

        i = 0;
        's_58: while (i as DWORD) < (*attrs).cAttr {
            // szOID_NESTED_SIGNATURE = "1.3.6.1.4.1.311.2.4.1"
            if strcmp(
                (*(*attrs).rgAttr.offset(i as isize)).pszObjId as *const ::core::ffi::c_char,
                b"1.3.6.1.4.1.311.2.4.1\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0
            {
                i = i.wrapping_add(1);
                continue;
            }

            (*s).rhSecondarySigs = ((*(*data).psPfns)
                .pfnAlloc
                .unwrap_unchecked())(
                ((*(*attrs).rgAttr.offset(i as isize)).cValue as usize)
                    .wrapping_mul(::core::mem::size_of::<HCRYPTMSG>() as usize)
                    as DWORD,
            ) as *mut HCRYPTMSG;
            if (*s).rhSecondarySigs.is_null() {
                ERR!("No memory.\n");
                break 'done;
            }

            (*s).cSecondarySigs = 0;
            j = 0;
            loop {
                if !((j as DWORD) < (*(*attrs).rgAttr.offset(i as isize)).cValue) {
                    break 's_58;
                }

                msg = CryptMsgOpenToDecode(
                    X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
                    0,
                    0,
                    0,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
                if msg.is_null() {
                    ERR!("Could not create crypt message.\n");
                    break 'done;
                }

                if CryptMsgUpdate(
                    msg,
                    (*(*(*attrs).rgAttr.offset(i as isize)).rgValue.offset(j as isize)).pbData,
                    (*(*(*attrs).rgAttr.offset(i as isize)).rgValue.offset(j as isize)).cbData,
                    (TRUE) as BOOL,
                ) == 0
                {
                    ERR!(
                        "Could not update crypt message, err %lu.\n",
                        GetLastError()
                    );
                    CryptMsgClose(msg);
                    break 'done;
                }

                *(*s).rhSecondarySigs.offset(j as isize) = msg;
                (*s).cSecondarySigs = (*s).cSecondarySigs.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
    }

    (*(*data).psPfns)
        .pfnFree
        .unwrap_unchecked()(attrs as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubLoadSignature(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut err: DWORD = ERROR_SUCCESS as DWORD;

    if (*data).padwTrustStepErrors.is_null() {
        return S_FALSE;
    }

    if !(*data).pSigState.is_null() {
        /* We did not initialize this, probably an unsupported usage. */
    }
    (*data).pSigState = ((*(*data).psPfns).pfnAlloc.unwrap_unchecked())(
        ::core::mem::size_of::<_CRYPT_PROVIDER_SIGSTATE>() as DWORD,
    ) as *mut _CRYPT_PROVIDER_SIGSTATE;
    if (*data).pSigState.is_null() {
        err = ERROR_OUTOFMEMORY as DWORD;
    } else {
        (*(*data).pSigState).cbStruct = ::core::mem::size_of::<_CRYPT_PROVIDER_SIGSTATE>() as DWORD;
        (*(*data).pSigState).fSupportMultiSig = TRUE as BOOL;
        (*(*data).pSigState).dwCryptoPolicySupport =
            (WSS_SIGTRUST_SUPPORT | WSS_OBJTRUST_SUPPORT | WSS_CERTTRUST_SUPPORT) as DWORD;
        if !(*data).hMsg.is_null() {
            (*(*data).pSigState).hPrimarySig = CryptMsgDuplicate((*data).hMsg);
            load_secondary_signatures(data, (*(*data).pSigState).hPrimarySig);
        }
        if !(*data).pSigSettings.is_null() {
            if (*(*data).pSigSettings).dwFlags & WSS_GET_SECONDARY_SIG_COUNT as DWORD != 0 {
                (*(*data).pSigSettings).cSecondarySigs = (*(*data).pSigState).cSecondarySigs;
            }
        }
    }

    if err == 0 && !(*data).hMsg.is_null() {
        let mut signerCount: DWORD = 0;
        let mut size: DWORD = 0;

        size = ::core::mem::size_of::<DWORD>() as DWORD;
        if CryptMsgGetParam(
            (*data).hMsg,
            CMSG_SIGNER_COUNT_PARAM as DWORD,
            0 as DWORD,
            &raw mut signerCount as *mut ::core::ffi::c_void,
            &raw mut size,
        ) != 0
        {
            let mut i: DWORD = 0;

            err = ERROR_SUCCESS as DWORD;
            i = 0 as DWORD;
            while err == 0 && i < signerCount {
                err = WINTRUST_SaveSigner(data, i);
                if err == 0 {
                    err = WINTRUST_VerifySigner(data, i);
                }
                i = i.wrapping_add(1);
            }
        } else {
            err = TRUST_E_NOSIGNATURE as DWORD;
        }
    }

    if err != 0 {
        *(*data)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_SIGPROV as isize) = err;
    }
    return if err == 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn WINTRUST_TrustStatusToConfidence(mut errorStatus: DWORD) -> DWORD {
    let mut confidence: DWORD = 0 as DWORD;

    confidence = 0 as DWORD;
    if (errorStatus & CERT_TRUST_IS_NOT_SIGNATURE_VALID as DWORD) == 0 {
        confidence |= CERT_CONFIDENCE_SIG as DWORD;
    }
    if (errorStatus & CERT_TRUST_IS_NOT_TIME_VALID as DWORD) == 0 {
        confidence |= CERT_CONFIDENCE_TIME as DWORD;
    }
    if (errorStatus & CERT_TRUST_IS_NOT_TIME_NESTED as DWORD) == 0 {
        confidence |= CERT_CONFIDENCE_TIMENEST as DWORD;
    }
    return confidence;
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubCheckCert(
    data: *mut CRYPT_PROVIDER_DATA,
    idxSigner: DWORD,
    fCounterSignerChain: BOOL,
    idxCounterSigner: DWORD,
) -> BOOL {
    let ret: BOOL;

    TRACE!("(%p, %ld, %d, %ld)\n", data, idxSigner, fCounterSignerChain, idxCounterSigner);

    if fCounterSignerChain != 0 {
        FIXME!("unimplemented for counter signers\n");
        ret = (FALSE) as BOOL;
    } else {
        let mut simpleChain: PCERT_SIMPLE_CHAIN =
            *(*(*(*data).pasSigners.offset(idxSigner as isize)).pChainContext)
                .rgpChain
                .offset(0 as isize);
        let mut i: DWORD;

        ret = (TRUE) as BOOL;
        i = 0;
        while i < (*simpleChain).cElement {
            /* Set confidence */
            (*(*(*data).pasSigners.offset(idxSigner as isize))
                .pasCertChain
                .offset(i as isize))
            .dwConfidence = WINTRUST_TrustStatusToConfidence(
                (**(*simpleChain).rgpElement.offset(i as isize))
                    .TrustStatus
                    .dwErrorStatus,
            );

            /* Set additional flags */
            if ((**(*simpleChain).rgpElement.offset(i as isize))
                .TrustStatus
                .dwErrorStatus
                & CERT_TRUST_IS_UNTRUSTED_ROOT)
                == 0
            {
                (*(*(*data).pasSigners.offset(idxSigner as isize))
                    .pasCertChain
                    .offset(i as isize))
                .fTrustedRoot = (TRUE as i32);
            }
            if ((**(*simpleChain).rgpElement.offset(i as isize))
                .TrustStatus
                .dwInfoStatus
                & CERT_TRUST_IS_SELF_SIGNED)
                != 0
            {
                (*(*(*data).pasSigners.offset(idxSigner as isize))
                    .pasCertChain
                    .offset(i as isize))
                .fSelfSigned = (TRUE as i32);
            }
            if ((**(*simpleChain).rgpElement.offset(i as isize))
                .TrustStatus
                .dwErrorStatus
                & CERT_TRUST_IS_CYCLIC)
                != 0
            {
                (*(*(*data).pasSigners.offset(idxSigner as isize))
                    .pasCertChain
                    .offset(i as isize))
                .fIsCyclic = (TRUE as i32);
            }
            i = i.wrapping_add(1);
        }
    }
    return ret;
}

unsafe extern "C" fn WINTRUST_TrustStatusToError(mut errorStatus: DWORD) -> DWORD {
    let mut error: DWORD = 0;
    if errorStatus & CERT_TRUST_IS_NOT_SIGNATURE_VALID as DWORD != 0 {
        error = TRUST_E_CERT_SIGNATURE as DWORD;
    } else if errorStatus & CERT_TRUST_IS_UNTRUSTED_ROOT as DWORD != 0 {
        error = CERT_E_UNTRUSTEDROOT as DWORD;
    } else if errorStatus & CERT_TRUST_IS_NOT_TIME_VALID as DWORD != 0 {
        error = CERT_E_EXPIRED as DWORD;
    } else if errorStatus & CERT_TRUST_IS_NOT_TIME_NESTED as DWORD != 0 {
        error = CERT_E_VALIDITYPERIODNESTING as DWORD;
    } else if errorStatus & CERT_TRUST_IS_REVOKED as DWORD != 0 {
        error = CERT_E_REVOKED as DWORD;
    } else if errorStatus & CERT_TRUST_IS_OFFLINE_REVOCATION as DWORD != 0
        || errorStatus & CERT_TRUST_REVOCATION_STATUS_UNKNOWN as DWORD != 0
    {
        error = CERT_E_REVOCATION_FAILURE as DWORD;
    } else if errorStatus & CERT_TRUST_IS_NOT_VALID_FOR_USAGE as DWORD != 0 {
        error = CERT_E_WRONG_USAGE as DWORD;
    } else if errorStatus & CERT_TRUST_IS_CYCLIC as DWORD != 0 {
        error = CERT_E_CHAINING as DWORD;
    } else if errorStatus & CERT_TRUST_INVALID_EXTENSION as DWORD != 0 {
        error = CERT_E_CRITICAL as DWORD;
    } else if errorStatus & CERT_TRUST_INVALID_POLICY_CONSTRAINTS as DWORD != 0 {
        error = CERT_E_INVALID_POLICY as DWORD;
    } else if errorStatus & CERT_TRUST_INVALID_BASIC_CONSTRAINTS as DWORD != 0 {
        error = TRUST_E_BASIC_CONSTRAINTS as DWORD;
    } else if errorStatus & CERT_TRUST_INVALID_NAME_CONSTRAINTS as DWORD != 0
        || errorStatus & CERT_TRUST_HAS_NOT_SUPPORTED_NAME_CONSTRAINT as DWORD != 0
        || errorStatus & CERT_TRUST_HAS_NOT_DEFINED_NAME_CONSTRAINT as DWORD != 0
        || errorStatus & CERT_TRUST_HAS_NOT_PERMITTED_NAME_CONSTRAINT as DWORD != 0
        || errorStatus & CERT_TRUST_HAS_EXCLUDED_NAME_CONSTRAINT as DWORD != 0
    {
        error = CERT_E_INVALID_NAME as DWORD;
    } else if errorStatus & CERT_TRUST_NO_ISSUANCE_CHAIN_POLICY as DWORD != 0 {
        error = CERT_E_INVALID_POLICY as DWORD;
    } else if errorStatus != 0 {
        WINE_FIXME!("unknown error status %08lx\n", errorStatus);
        error = TRUST_E_SYSTEM_ERROR as DWORD;
    } else {
        error = S_OK as DWORD;
    }
    return error;
}

unsafe extern "C" fn WINTRUST_CopyChain(data: *mut CRYPT_PROVIDER_DATA, signerIdx: DWORD) -> DWORD {
    let mut err: DWORD = 0;
    let mut i: DWORD = 0;
    let mut simpleChain: PCERT_SIMPLE_CHAIN = *(*(*(*data).pasSigners.offset(signerIdx as isize))
        .pChainContext)
        .rgpChain
        .offset(0 as isize);
    (*(*(*data).pasSigners.offset(signerIdx as isize))
        .pasCertChain
        .offset(0 as isize))
    .dwConfidence = WINTRUST_TrustStatusToConfidence(
        (**(*simpleChain)
            .rgpElement
            .offset(0 as isize))
        .TrustStatus
        .dwErrorStatus,
    );
    let ref mut fresh16 = (*(*(*data).pasSigners.offset(signerIdx as isize))
        .pasCertChain
        .offset(0 as isize))
    .pChainElement;
    *fresh16 = *(*simpleChain)
        .rgpElement
        .offset(0 as isize);
    err = ERROR_SUCCESS as DWORD;
    i = 1 as DWORD;
    while err == 0 && i < (*simpleChain).cElement {
        if (*(*data).psPfns)
            .pfnAddCert2Chain
            .unwrap_unchecked()(
            data as *mut _CRYPT_PROVIDER_DATA,
            signerIdx,
            FALSE as _,
            0 as DWORD,
            (**(*simpleChain).rgpElement.offset(i as isize)).pCertContext,
        ) != 0
        {
            let ref mut fresh17 = (*(*(*data).pasSigners.offset(signerIdx as isize))
                .pasCertChain
                .offset(i as isize))
            .pChainElement;
            *fresh17 = *(*simpleChain).rgpElement.offset(i as isize);
            (*(*(*data).pasSigners.offset(signerIdx as isize))
                .pasCertChain
                .offset(i as isize))
            .dwConfidence = WINTRUST_TrustStatusToConfidence(
                (**(*simpleChain).rgpElement.offset(i as isize))
                    .TrustStatus
                    .dwErrorStatus,
            );
        } else {
            err = GetLastError();
        }
        i = i.wrapping_add(1);
    }
    (*(*(*data).pasSigners.offset(signerIdx as isize))
        .pasCertChain
        .offset((*simpleChain).cElement.wrapping_sub(1 as DWORD) as isize))
    .dwError = WINTRUST_TrustStatusToError(
        (**(*simpleChain)
            .rgpElement
            .offset((*simpleChain).cElement.wrapping_sub(1 as DWORD) as isize))
        .TrustStatus
        .dwErrorStatus,
    );
    return err;
}

unsafe extern "C" fn WINTRUST_CreateChainPolicyCreateInfo(
    data: *const CRYPT_PROVIDER_DATA,
    info: PWTD_GENERIC_CHAIN_POLICY_CREATE_INFO,
    chainPara: PCERT_CHAIN_PARA,
) {
    (*chainPara).cbSize = core::mem::size_of::<CERT_CHAIN_PARA>() as DWORD;
    if !(*data).pRequestUsage.is_null() {
        (*chainPara).RequestedUsage = *(*data).pRequestUsage;
    } else {
        (*chainPara).RequestedUsage.dwType = 0 as DWORD;
        (*chainPara).RequestedUsage.Usage.cUsageIdentifier = 0 as DWORD;
    }
    (*info).__bindgen_anon_1.cbSize = core::mem::size_of::<WTD_GENERIC_CHAIN_POLICY_CREATE_INFO>() as DWORD;
    (*info).hChainEngine = core::ptr::null_mut();
    (*info).pChainPara = chainPara;
    if ((*data).dwProvFlags & CPD_REVOCATION_CHECK_END_CERT as DWORD) != 0 {
        (*info).dwFlags = CERT_CHAIN_REVOCATION_CHECK_END_CERT as DWORD;
    } else if ((*data).dwProvFlags & CPD_REVOCATION_CHECK_CHAIN as DWORD) != 0 {
        (*info).dwFlags = CERT_CHAIN_REVOCATION_CHECK_CHAIN as DWORD;
    } else if ((*data).dwProvFlags & CPD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT as DWORD) != 0 {
        (*info).dwFlags = CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT as DWORD;
    } else {
        (*info).dwFlags = 0 as DWORD;
    }
    (*info).pvReserved = core::ptr::null_mut();
}

unsafe extern "C" fn WINTRUST_CreateChainForSigner(
    mut data: *mut CRYPT_PROVIDER_DATA,
    mut signer: DWORD,
    mut createInfo: PWTD_GENERIC_CHAIN_POLICY_CREATE_INFO,
    mut chainPara: PCERT_CHAIN_PARA,
) -> DWORD {
    let mut err: DWORD = ERROR_SUCCESS;
    let mut store: HCERTSTORE = core::ptr::null_mut();
    if (*data).chStores != 0 {
        store = CertOpenStore(
            CERT_STORE_PROV_COLLECTION,
            0,
            0,
            CERT_STORE_CREATE_NEW_FLAG,
            core::ptr::null_mut(),
        );
        if !store.is_null() {
            let mut i: DWORD = 0;
            i = 0;
            while i < (*data).chStores {
                CertAddStoreToCollection(
                    store,
                    *(*data).pahStores.offset(i as isize),
                    0,
                    0,
                );
                i = i.wrapping_add(1);
            }
        } else {
            err = GetLastError();
        }
    }
    if err == 0 {
        if (*(*data).pasSigners.offset(signer as isize)).csCertChain != 0 {
            let mut ret: BOOL = 0;
            ret = CertGetCertificateChain(
                (*createInfo).hChainEngine,
                (*(*(*data).pasSigners.offset(signer as isize))
                    .pasCertChain
                    .offset(0 as isize))
                .pCert,
                &raw mut (*(*data).pasSigners.offset(signer as isize)).sftVerifyAsOf,
                store,
                chainPara,
                (*createInfo).dwFlags,
                (*createInfo).pvReserved as LPVOID,
                &raw mut (*(*data).pasSigners.offset(signer as isize)).pChainContext,
            );
            if ret != 0 {
                if (*(*(*data).pasSigners.offset(signer as isize)).pChainContext).cChain
                    != 1
                {
                    err = (E_NOTIMPL) as DWORD;
                } else {
                    err = WINTRUST_CopyChain(data, signer);
                    if err == 0 {
                        if (*(*data).psPfns).pfnCertCheckPolicy.is_some() {
                            ret = (*(*data).psPfns)
                                .pfnCertCheckPolicy
                                .unwrap_unchecked()(
                                data as *mut _CRYPT_PROVIDER_DATA,
                                signer,
                                (FALSE as i32),
                                0,
                            );
                            if ret == 0 {
                                err = GetLastError();
                            }
                        } else {
                            TRACE!("no cert check policy, skipping policy check\n");
                        }
                    }
                }
            } else {
                err = GetLastError();
            }
        }
        CertCloseStore(store, 0);
    }
    return err;
}

#[no_mangle]
pub unsafe extern "system" fn WintrustCertificateTrust(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut err: DWORD = 0;

    if (*data).csSigners == 0 {
        err = TRUST_E_NOSIGNATURE as DWORD;
    } else {
        let mut i: DWORD = 0;
        let mut createInfo: WTD_GENERIC_CHAIN_POLICY_CREATE_INFO = core::mem::zeroed();
        let mut chainPara: CERT_CHAIN_PARA = core::mem::zeroed();

        WINTRUST_CreateChainPolicyCreateInfo(data, core::ptr::addr_of_mut!(createInfo), core::ptr::addr_of_mut!(chainPara));
        err = ERROR_SUCCESS as DWORD;
        i = 0 as DWORD;
        while err == 0 && i < (*data).csSigners {
            err = WINTRUST_CreateChainForSigner(
                data,
                i,
                core::ptr::addr_of_mut!(createInfo),
                core::ptr::addr_of_mut!(chainPara),
            );
            i = i.wrapping_add(1);
        }
    }
    if err != 0 {
        *(*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_CERTPROV as isize) = err;
    }
    return if err == 0 {
        S_OK as HRESULT
    } else {
        S_FALSE as HRESULT
    };
}

#[no_mangle]
pub unsafe extern "system" fn GenericChainCertificateTrust(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut err: DWORD = 0;
    let policyData: *mut WTD_GENERIC_CHAIN_POLICY_DATA =
        (*(*data).pWintrustData).pPolicyCallbackData as *mut WTD_GENERIC_CHAIN_POLICY_DATA;

    TRACE!("(%p)\n", data);

    'end: {
        if !policyData.is_null()
            && (*policyData).__bindgen_anon_1.cbSize as usize
                != core::mem::size_of::<WTD_GENERIC_CHAIN_POLICY_CREATE_INFO>()
        {
            err = ERROR_INVALID_PARAMETER;
            break 'end;
        }
        if (*data).csSigners == 0 {
            err = (TRUST_E_NOSIGNATURE) as DWORD;
        } else {
            let mut i: DWORD = 0;
            let mut createInfo: WTD_GENERIC_CHAIN_POLICY_CREATE_INFO = core::mem::zeroed();
            let mut pCreateInfo: *mut WTD_GENERIC_CHAIN_POLICY_CREATE_INFO =
                core::ptr::null_mut();
            let mut chainPara: CERT_CHAIN_PARA = core::mem::zeroed();
            let mut pChainPara: *mut CERT_CHAIN_PARA = core::ptr::null_mut();

            if !policyData.is_null() {
                pCreateInfo =
                    (*policyData).pSignerChainInfo as *mut WTD_GENERIC_CHAIN_POLICY_CREATE_INFO;
                pChainPara = (*pCreateInfo).pChainPara as *mut CERT_CHAIN_PARA;
            } else {
                WINTRUST_CreateChainPolicyCreateInfo(data, &raw mut createInfo, &raw mut chainPara);
                pChainPara = &raw mut chainPara;
                pCreateInfo = &raw mut createInfo;
            }
            err = ERROR_SUCCESS;
            i = 0;
            while err == 0 && i < (*data).csSigners {
                err = WINTRUST_CreateChainForSigner(data, i, pCreateInfo, pChainPara);
                i += 1;
            }
        }
    }

    if err != 0 {
        *(*data)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_CERTPROV as isize) = err;
    }

    let ret: HRESULT = if err == 0 {
        S_OK
    } else {
        S_FALSE
    };

    TRACE!(
        "returning %ld (%08lx)\n",
        ret,
        *(*data)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_CERTPROV as isize)
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubAuthenticode(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut ret: BOOL;
    let mut policyStatus: CERT_CHAIN_POLICY_STATUS = CERT_CHAIN_POLICY_STATUS {
        cbSize: ::core::mem::size_of::<CERT_CHAIN_POLICY_STATUS>() as DWORD,
        dwError: 0 as DWORD,
        lChainIndex: 0,
        lElementIndex: 0,
        pvExtraPolicyStatus: ::core::ptr::null_mut(),
    };

    TRACE!("(%p)\n", data);

    if (*(*data).pWintrustData).dwUIChoice != WTD_UI_NONE as DWORD {
        FIXME!(
            "unimplemented for UI choice %ld\n",
            (*(*data).pWintrustData).dwUIChoice
        );
    }
    if (*data).csSigners == 0 {
        ret = FALSE as BOOL;
        policyStatus.dwError = TRUST_E_NOSIGNATURE as DWORD;
    } else {
        let mut i: DWORD;

        ret = TRUE as BOOL;
        i = 0 as DWORD;
        while ret != 0 && i < (*data).csSigners {
            let mut hash: [BYTE; 20] = [0; 20];
            let mut size: DWORD = ::core::mem::size_of::<[BYTE; 20]>() as DWORD;

            /* First make sure cert isn't disallowed */
            ret = CertGetCertificateContextProperty(
                (*(*(*data).pasSigners.offset(i as isize))
                    .pasCertChain
                    .offset(0 as isize))
                .pCert,
                CERT_SIGNATURE_HASH_PROP_ID as DWORD,
                core::ptr::addr_of_mut!(hash) as *mut BYTE as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            );
            if ret != 0 {
                static disallowedW: [WCHAR; 11] = [
    0x0044u16, 0x0069, 0x0073, 0x0061, 0x006C, 0x006C, 0x006F, 0x0077, 0x0065, 0x0064,
    0x0000,
];
                let disallowed: HCERTSTORE = CertOpenStore(
                    CERT_STORE_PROV_SYSTEM_W,
                    X509_ASN_ENCODING as DWORD,
                    0 as HCRYPTPROV_LEGACY,
                    CERT_SYSTEM_STORE_CURRENT_USER as DWORD,
                    core::ptr::addr_of!(disallowedW) as *const WCHAR as *const ::core::ffi::c_void,
                );

                if !disallowed.is_null() {
                    let found: PCCERT_CONTEXT = CertFindCertificateInStore(
                        disallowed,
                        X509_ASN_ENCODING as DWORD,
                        0 as DWORD,
                        CERT_FIND_SIGNATURE_HASH as DWORD,
                        core::ptr::addr_of_mut!(hash) as *mut BYTE as *const ::core::ffi::c_void,
                        ::core::ptr::null(),
                    );

                    if !found.is_null() {
                        /* Disallowed!  Can't verify it. */
                        policyStatus.dwError = TRUST_E_SUBJECT_NOT_TRUSTED as DWORD;
                        ret = FALSE as BOOL;
                        CertFreeCertificateContext(found);
                    }
                    CertCloseStore(disallowed, 0 as DWORD);
                }
            }
            if ret != 0 {
                let mut policyPara: CERT_CHAIN_POLICY_PARA = CERT_CHAIN_POLICY_PARA {
                    cbSize: ::core::mem::size_of::<CERT_CHAIN_POLICY_PARA>() as DWORD,
                    dwFlags: 0 as DWORD,
                    pvExtraPolicyPara: ::core::ptr::null_mut(),
                };

                if ((*data).dwRegPolicySettings & (WTPF_TRUSTTEST as DWORD)) != 0 {
                    policyPara.dwFlags |= CERT_CHAIN_POLICY_TRUST_TESTROOT_FLAG as DWORD;
                }
                if ((*data).dwRegPolicySettings & (WTPF_TESTCANBEVALID as DWORD)) != 0 {
                    policyPara.dwFlags |= CERT_CHAIN_POLICY_ALLOW_TESTROOT_FLAG as DWORD;
                }
                if ((*data).dwRegPolicySettings & (WTPF_IGNOREEXPIRATION as DWORD)) != 0 {
                    policyPara.dwFlags |= (CERT_CHAIN_POLICY_IGNORE_NOT_TIME_VALID_FLAG
                        | CERT_CHAIN_POLICY_IGNORE_CTL_NOT_TIME_VALID_FLAG
                        | CERT_CHAIN_POLICY_IGNORE_NOT_TIME_NESTED_FLAG) as DWORD;
                }
                if ((*data).dwRegPolicySettings & (WTPF_IGNOREREVOKATION as DWORD)) != 0 {
                    policyPara.dwFlags |= (CERT_CHAIN_POLICY_IGNORE_END_REV_UNKNOWN_FLAG
                        | CERT_CHAIN_POLICY_IGNORE_CTL_SIGNER_REV_UNKNOWN_FLAG
                        | CERT_CHAIN_POLICY_IGNORE_CA_REV_UNKNOWN_FLAG
                        | CERT_CHAIN_POLICY_IGNORE_ROOT_REV_UNKNOWN_FLAG) as DWORD;
                }
                CertVerifyCertificateChainPolicy(
                    CERT_CHAIN_POLICY_AUTHENTICODE as usize as LPCSTR, // wincrypt.h: ((LPCSTR) 2)
                    (*(*data).pasSigners.offset(i as isize)).pChainContext,
                    core::ptr::addr_of_mut!(policyPara),
                    core::ptr::addr_of_mut!(policyStatus),
                );
                if policyStatus.dwError != NO_ERROR as DWORD {
                    ret = FALSE as BOOL;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if ret == 0 {
        *((*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_POLICYPROV as isize)) =
            policyStatus.dwError;
    }

    TRACE!(
        "returning %ld (%08lx)\n",
        if ret != 0 { 0 } else { 1 } as HRESULT,
        *((*data).padwTrustStepErrors.offset(TRUSTERROR_STEP_FINAL_POLICYPROV as isize))
    );

    return if ret != 0 {
        S_OK
    } else {
        S_FALSE
    };
}
unsafe extern "system" fn WINTRUST_DefaultPolicy(
    pProvData: *mut CRYPT_PROVIDER_DATA,
    dwStepError: DWORD,
    dwRegPolicySettings: DWORD,
    cSigner: DWORD,
    rgpSigner: PWTD_GENERIC_CHAIN_POLICY_SIGNER_INFO,
    pvPolicyArg: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut i: DWORD = 0 as DWORD;
    let mut policyStatus: CERT_CHAIN_POLICY_STATUS = _CERT_CHAIN_POLICY_STATUS {
        cbSize: ::core::mem::size_of::<CERT_CHAIN_POLICY_STATUS>() as DWORD,
        dwError: 0 as DWORD,
        lChainIndex: 0,
        lElementIndex: 0,
        pvExtraPolicyStatus: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    while policyStatus.dwError == 0 && i < cSigner {
        let mut policyPara: CERT_CHAIN_POLICY_PARA = _CERT_CHAIN_POLICY_PARA {
            cbSize: ::core::mem::size_of::<CERT_CHAIN_POLICY_PARA>() as DWORD,
            dwFlags: 0 as DWORD,
            pvExtraPolicyPara: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
        if dwRegPolicySettings & WTPF_IGNOREEXPIRATION as DWORD != 0 {
            policyPara.dwFlags |= (CERT_CHAIN_POLICY_IGNORE_NOT_TIME_VALID_FLAG
                | CERT_CHAIN_POLICY_IGNORE_CTL_NOT_TIME_VALID_FLAG
                | CERT_CHAIN_POLICY_IGNORE_NOT_TIME_NESTED_FLAG)
                as DWORD;
        }
        if dwRegPolicySettings & WTPF_IGNOREREVOKATION as DWORD != 0 {
            policyPara.dwFlags |= (CERT_CHAIN_POLICY_IGNORE_END_REV_UNKNOWN_FLAG
                | CERT_CHAIN_POLICY_IGNORE_CTL_SIGNER_REV_UNKNOWN_FLAG
                | CERT_CHAIN_POLICY_IGNORE_CA_REV_UNKNOWN_FLAG
                | CERT_CHAIN_POLICY_IGNORE_ROOT_REV_UNKNOWN_FLAG)
                as DWORD;
        }
        CertVerifyCertificateChainPolicy(
            CERT_CHAIN_POLICY_BASE as usize as LPCSTR, // wincrypt.h: ((LPCSTR) 1)
            (*rgpSigner.offset(i as isize)).pChainContext,
            core::ptr::addr_of_mut!(policyPara),
            core::ptr::addr_of_mut!(policyStatus),
        );
        i = i.wrapping_add(1);
    }
    return policyStatus.dwError as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn GenericChainFinalProv(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut err: HRESULT = NO_ERROR as HRESULT; /* not a typo, MS confused the types */
    let mut policyData: *mut WTD_GENERIC_CHAIN_POLICY_DATA =
        (*(*data).pWintrustData).pPolicyCallbackData as *mut WTD_GENERIC_CHAIN_POLICY_DATA;

    if (*(*data).pWintrustData).dwUIChoice != WTD_UI_NONE as DWORD {
        FIXME!(
            "unimplemented for UI choice %ld\n",
            (*(*data).pWintrustData).dwUIChoice
        );
    }
    if (*data).csSigners == 0 {
        err = TRUST_E_NOSIGNATURE as HRESULT;
    } else {
        let mut policyCallback: PFN_WTD_GENERIC_CHAIN_POLICY_CALLBACK = None;
        let mut policyArg: *mut ::core::ffi::c_void =
            ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut signers: *mut WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO =
            ::core::ptr::null_mut::<WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO>();

        if !policyData.is_null() {
            policyCallback = (*policyData).pfnPolicyCallback;
            policyArg = (*policyData).pvPolicyArg;
        } else {
            policyCallback = Some(WINTRUST_DefaultPolicy);
            policyArg = core::ptr::null_mut();
        }
        if (*data).csSigners != 0 {
            let mut i: DWORD = 0;
            signers = (*(*data).psPfns)
                .pfnAlloc
                .unwrap_unchecked()(
                ((*data).csSigners as usize)
                    .wrapping_mul(core::mem::size_of::<WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO>() as usize)
                    as DWORD,
            ) as *mut WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO;
            if !signers.is_null() {
                i = 0 as DWORD;
                while i < (*data).csSigners {
                    (*signers.offset(i as isize)).__bindgen_anon_1.cbSize =
                        core::mem::size_of::<WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO>() as DWORD;
                    (*signers.offset(i as isize)).pChainContext =
                        (*(*data).pasSigners.offset(i as isize)).pChainContext;
                    (*signers.offset(i as isize)).dwSignerType =
                        (*(*data).pasSigners.offset(i as isize)).dwSignerType;
                    (*signers.offset(i as isize)).pMsgSignerInfo =
                        (*(*data).pasSigners.offset(i as isize)).psSigner as PCMSG_SIGNER_INFO;
                    (*signers.offset(i as isize)).dwError =
                        (*(*data).pasSigners.offset(i as isize)).dwError;
                    if (*(*data).pasSigners.offset(i as isize)).csCounterSigners != 0 {
                        FIXME!("unimplemented for counter signers\n");
                    }
                    (*signers.offset(i as isize)).cCounterSigner =
                        0 as DWORD;
                    (*signers.offset(i as isize)).rgpCounterSigner =
                        ::core::ptr::null_mut::<_WTD_GENERIC_CHAIN_POLICY_SIGNER_INFO>();
                    i = i.wrapping_add(1);
                }
            } else {
                err = ERROR_OUTOFMEMORY as HRESULT;
            }
        }
        if err == NO_ERROR as HRESULT {
            err = (policyCallback.unwrap_unchecked())(
                data,
                TRUSTERROR_STEP_FINAL_POLICYPROV as DWORD,
                (*data).dwRegPolicySettings,
                (*data).csSigners,
                signers as PWTD_GENERIC_CHAIN_POLICY_SIGNER_INFO,
                policyArg,
            );
        }
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(signers as *mut ::core::ffi::c_void);
    }
    if err != NO_ERROR as HRESULT {
        *(*data)
            .padwTrustStepErrors
            .offset(TRUSTERROR_STEP_FINAL_POLICYPROV as isize) = err as DWORD;
    }

    return if err == NO_ERROR as HRESULT {
        S_OK
    } else {
        S_FALSE
    };
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubCleanup(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    let mut i: DWORD;
    let mut j: DWORD;
    i = 0;
    while i < (*data).csSigners {
        j = 0;
        while j < (*(*data).pasSigners.offset(i as isize)).csCertChain {
            CertFreeCertificateContext(
                (*(*(*data).pasSigners.offset(i as isize)).pasCertChain.offset(j as isize)).pCert,
            );
            j = j.wrapping_add(1);
        }
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).pasSigners.offset(i as isize)).pasCertChain as *mut ::core::ffi::c_void,
        );
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).pasSigners.offset(i as isize)).psSigner as *mut ::core::ffi::c_void,
        );
        CertFreeCertificateChain((*(*data).pasSigners.offset(i as isize)).pChainContext);
        i = i.wrapping_add(1);
    }
    (*(*data).psPfns)
        .pfnFree
        .unwrap_unchecked()((*data).pasSigners as *mut ::core::ffi::c_void);

    i = 0;
    while i < (*data).chStores {
        CertCloseStore(
            *(*data).pahStores.offset(i as isize),
            0,
        );
        i = i.wrapping_add(1);
    }
    (*(*data).psPfns)
        .pfnFree
        .unwrap_unchecked()((*data).pahStores as *mut ::core::ffi::c_void);

    if !(*data).__bindgen_anon_1.pPDSip.is_null() {
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).__bindgen_anon_1.pPDSip).pSip as *mut ::core::ffi::c_void,
        );
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).__bindgen_anon_1.pPDSip).pCATSip as *mut ::core::ffi::c_void,
        );
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).__bindgen_anon_1.pPDSip).psSipSubjectInfo as *mut ::core::ffi::c_void,
        );
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).__bindgen_anon_1.pPDSip).psSipCATSubjectInfo as *mut ::core::ffi::c_void,
        );
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*(*data).__bindgen_anon_1.pPDSip).psIndirectData as *mut ::core::ffi::c_void,
        );
    }

    // C: WVT_ISINSTRUCT(CRYPT_PROVIDER_DATA, data->cbStruct, pSigState). The translation
    // required sizeof(CRYPT_PROVIDER_DATA) + sizeof(ptr), which no caller passes, so every
    // signature state's crypt messages leaked.
    if WVT_ISINSTRUCT!(CRYPT_PROVIDER_DATA, (*data).cbStruct, pSigState) != 0
        && !(*data).pSigState.is_null()
    {
        CryptMsgClose((*(*data).pSigState).hPrimarySig);
        i = 0;
        while i < (*(*data).pSigState).cSecondarySigs {
            CryptMsgClose(*(*(*data).pSigState).rhSecondarySigs.offset(i as isize));
            i = i.wrapping_add(1);
        }
        (*(*data).psPfns)
            .pfnFree
            .unwrap_unchecked()(
            (*data).pSigState as *mut ::core::ffi::c_void
        );
    }
    CryptMsgClose((*data).hMsg);

    if (*data).fOpenedFile != 0
        && (*(*data).pWintrustData).dwUnionChoice == WTD_CHOICE_FILE
        && !(*(*data).pWintrustData).__bindgen_anon_1.pFile.is_null()
    {
        CloseHandle((*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile);
        (*(*(*data).pWintrustData).__bindgen_anon_1.pFile).hFile = INVALID_HANDLE_VALUE;
        (*data).fOpenedFile = (FALSE as i32);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn HTTPSCertificateTrust(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    // FIXME("(%p)\n", data);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn HTTPSFinalProv(data: *mut CRYPT_PROVIDER_DATA) -> HRESULT {
    // FIXME("(%p)\n", data);
    S_OK
}
