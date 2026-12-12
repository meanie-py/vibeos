use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut szHexString: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789abcdef\0")
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _SAFE_READ {
    pub Root: PBYTE,
    pub Size: DWORD,
    pub Ptr: PBYTE,
}
pub type SAFE_READ = _SAFE_READ;
pub type PSAFE_READ = *mut _SAFE_READ;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _PATCH_HEADER {
    pub Flags: DWORD,

    pub ImageBase: DWORD,
    pub ImageTimeStamp: DWORD,

    pub OutputSize: DWORD,
    pub OutputCrc: DWORD,

    pub OldSize: DWORD,
    pub OldCrc: DWORD,
    pub DataSize: DWORD, // Payload after the patch header
}
pub type PATCH_HEADER = _PATCH_HEADER;

pub const SIGNATURE_MIN_SIZE: usize = 9;

pub const UNKNOWN_FLAGS_COMBINATION: u32 = 0x00c40001;
#[no_mangle]
pub unsafe extern "C" fn ReadByte(pRead: PSAFE_READ) -> BYTE {
    if (*pRead).Ptr.add(core::mem::size_of::<BYTE>()) <= (*pRead).Root.add((*pRead).Size as usize) {
        let Value: BYTE = *(*pRead).Ptr;
        (*pRead).Ptr = (*pRead).Ptr.add(core::mem::size_of::<BYTE>());
        return Value;
    }
    (*pRead).Ptr = (*pRead).Root.add((*pRead).Size as usize);
    return 0 as BYTE;
}
#[no_mangle]
pub unsafe extern "C" fn ReadUShort(mut pRead: PSAFE_READ) -> USHORT {
    if (*pRead).Ptr.add(core::mem::size_of::<USHORT>()) <= (*pRead).Root.add((*pRead).Size as usize) {
        let mut Value: USHORT = *((*pRead).Ptr as PUSHORT);
        (*pRead).Ptr = (*pRead).Ptr.add(core::mem::size_of::<USHORT>());
        return Value;
    }
    (*pRead).Ptr = (*pRead).Root.add((*pRead).Size as usize);
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn ReadDWord(pRead: PSAFE_READ) -> DWORD {
    if (*pRead).Ptr.add(core::mem::size_of::<DWORD>()) <= (*pRead).Root.add((*pRead).Size as usize) {
        let Value: DWORD = *((*pRead).Ptr as PDWORD);
        (*pRead).Ptr = (*pRead).Ptr.add(core::mem::size_of::<DWORD>());
        return Value;
    }
    (*pRead).Ptr = (*pRead).Root.add((*pRead).Size as usize);
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn DecodeDWord(pRead: PSAFE_READ) -> DWORD {
    let mut Result: UINT = 0 as UINT;
    let mut offset: UINT;
    offset = 0 as UINT;
    while offset < 32 as UINT {
        let val: DWORD = (ReadByte(pRead)) as DWORD;
        Result |= ((val & 0x7f as DWORD) << offset) as UINT;
        if val & 0x80 as DWORD != 0 {
            break;
        }
        offset = offset.wrapping_add(7 as UINT);
    }

    return Result as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn DecodeInt(pRead: PSAFE_READ) -> INT {
    let mut Result: INT = 0;
    let mut offset: INT;

    offset = 0;
    while offset < 32 {
        let mut val: INT = ReadByte(pRead) as DWORD as INT;
        Result |= (val & 0x3f) << offset;
        if val & 0x80 != 0 {
            if val & 0x40 != 0 {
                Result *= -(1);
            }
            break;
        }
        offset += 6;
    }

    return Result;
}

unsafe extern "C" fn MapFile(hFile: HANDLE, dwSize: *mut DWORD) -> PBYTE {
    let mut hMap: HANDLE;
    let mut pView: PVOID;

    *dwSize = GetFileSize(hFile, core::ptr::null_mut());
    hMap = CreateFileMappingW(
        hFile,
        core::ptr::null_mut(),
        PAGE_READONLY as DWORD,
        0 as DWORD,
        0 as DWORD,
        core::ptr::null(),
    );
    if hMap != INVALID_HANDLE_VALUE {
        pView = MapViewOfFile(
            hMap,
            FILE_MAP_READ as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as SIZE_T,
        );
        CloseHandle(hMap);
        return pView as PBYTE;
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL);
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ApplyPatchToFileA(patch_file: LPCSTR, old_file: LPCSTR, new_file: LPCSTR, apply_flags: ULONG) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hPatch: HANDLE;
    let mut hOld: HANDLE;
    let mut hNew: HANDLE;

    hPatch = CreateFileA(patch_file, GENERIC_READ, (FILE_SHARE_READ | FILE_SHARE_WRITE), core::ptr::null_mut(),
                         OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hPatch != INVALID_HANDLE_VALUE {
        hOld = CreateFileA(old_file, GENERIC_READ, (FILE_SHARE_READ | FILE_SHARE_WRITE), core::ptr::null_mut(),
                           OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
        if hOld != INVALID_HANDLE_VALUE {
            hNew = CreateFileA(new_file, (GENERIC_READ | GENERIC_WRITE), FILE_SHARE_READ, core::ptr::null_mut(),
                               CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
            if hNew != INVALID_HANDLE_VALUE {
                ret = ApplyPatchToFileByHandles(hPatch, hOld, hNew, apply_flags);
                CloseHandle(hNew);
            }
            CloseHandle(hOld);
        }
        CloseHandle(hPatch);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ParseHeader(Patch: *mut SAFE_READ, Header: *mut PATCH_HEADER) -> DWORD {
    let mut Crc: DWORD = 0;
    let mut Unknown_local: DWORD = 0; // the C local `Unknown` (a constant of that name is in scope)
    let mut Delta: ::core::ffi::c_int = 0;

    ZeroMemory!(
        Header as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PATCH_HEADER>(),
    );

    /* Validate the patch */
    Crc = RtlComputeCrc32(
        0 as ULONG,
        (*Patch).Root as *const UCHAR,
        (*Patch).Size as ULONG,
    ) as DWORD;
    if Crc != !(0 as DWORD) {
        return ERROR_PATCH_CORRUPT as DWORD;
    }

    if ReadDWord(Patch as PSAFE_READ) != 959529296i32 as DWORD {
        return ERROR_PATCH_DECODE_FAILURE as DWORD;
    }

    /* Read the flags, warn about an unknown combination */
    (*Header).Flags = ReadDWord(Patch as PSAFE_READ);
    if ((*Header).Flags ^ (UNKNOWN_FLAGS_COMBINATION as DWORD)) != 0 {
        ERR!(
            "Unknown flags: 0x%x, patch will most likely fail\n",
            (*Header).Flags ^ (UNKNOWN_FLAGS_COMBINATION as DWORD)
        );
    }

    /* 0x5bb3284e, 0x5bb33562, 0x5bb357b1 */
    Unknown_local = ReadDWord(Patch as PSAFE_READ);

    (*Header).OutputSize = DecodeDWord(Patch as PSAFE_READ);
    (*Header).OutputCrc = ReadDWord(Patch as PSAFE_READ);

    Unknown_local = ReadByte(Patch as PSAFE_READ) as DWORD;
    if Unknown_local != (1 as DWORD) {
        ERR!("Field after CRC is not 1 but %u\n", Unknown_local);
    }

    Delta = DecodeInt(Patch as PSAFE_READ) as ::core::ffi::c_int;
    (*Header).OldSize = (*Header).OutputSize.wrapping_add(Delta as DWORD);
    (*Header).OldCrc = ReadDWord(Patch as PSAFE_READ);

    Unknown_local = ReadUShort(Patch as PSAFE_READ) as DWORD;
    if Unknown_local != (0 as DWORD) {
        ERR!("Field1 after OldCrc is not 0 but %u\n", Unknown_local);
    }

    Unknown_local = DecodeDWord(Patch as PSAFE_READ);
    if Unknown_local != (0 as DWORD) {
        ERR!("Field2 after OldCrc is not 0 but %u\n", Unknown_local);
    }

    (*Header).DataSize = DecodeDWord(Patch as PSAFE_READ);
    /* Remaining data, minus the CRC appended */
    if (*Header).DataSize as usize
        != (((*Patch).Size as ::core::ffi::c_longlong
            - (*Patch).Ptr.offset_from((*Patch).Root) as ::core::ffi::c_longlong)
            as usize)
            .wrapping_sub(::core::mem::size_of::<DWORD>() as usize)
    {
        ERR!("Unable to read header, check previous logging!\n");
        return ERROR_PATCH_DECODE_FAILURE as DWORD;
    }
    return STATUS_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn CreateNewFileFromPatch(
    mut Header: *mut PATCH_HEADER,
    mut Patch: *mut SAFE_READ,
    mut new_file: HANDLE,
) -> DWORD {
    let mut NewFile: SAFE_READ = SAFE_READ {
        Root: core::ptr::null_mut::<BYTE>(),
        Size: 0,
        Ptr: core::ptr::null_mut::<BYTE>(),
    };
    let mut hMap: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut BlockSize: USHORT = 0;
    let mut dwStatus: DWORD = 0;
    let mut state: *mut LZXstate = core::ptr::null_mut::<LZXstate>();
    let mut lzxResult: core::ffi::c_int = 0;

    hMap = CreateFileMappingW(
        new_file,
        (core::ptr::null_mut::<core::ffi::c_void>()).cast(),
        PAGE_READWRITE as DWORD,
        0 as DWORD,
        (*Header).OutputSize,
        core::ptr::null::<WCHAR>(),
    );
    if hMap == INVALID_HANDLE_VALUE {
        return ERROR_PATCH_NOT_AVAILABLE as DWORD;
    }

    NewFile.Ptr = MapViewOfFile(
        hMap,
        FILE_MAP_WRITE as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as SIZE_T,
    ) as PBYTE;
    NewFile.Root = NewFile.Ptr;
    CloseHandle(hMap);
    NewFile.Size = (*Header).OutputSize;

    if NewFile.Root.is_null() {
        return ERROR_PATCH_NOT_AVAILABLE as DWORD;
    }

    /* At this point Patch->Ptr should point to the payload */
    BlockSize = ReadUShort(Patch as PSAFE_READ);

    /* This window size does not work on all files (for example, MS SQL Express 2008 setup) */
    state = LZXinit(17 as core::ffi::c_int);
    if !state.is_null() {
        lzxResult = LZXdecompress(
            state,
            (*Patch).Ptr as *mut core::ffi::c_uchar,
            NewFile.Ptr as *mut core::ffi::c_uchar,
            BlockSize as core::ffi::c_int,
            NewFile.Size as core::ffi::c_int,
        );
        LZXteardown(state);

        if lzxResult == DECR_OK as core::ffi::c_int {
            dwStatus = STATUS_SUCCESS as DWORD;
        } else {
            dwStatus = ERROR_PATCH_DECODE_FAILURE as DWORD;
        }
    } else {
        dwStatus = ERROR_INSUFFICIENT_BUFFER as DWORD;
    }

    UnmapViewOfFile(NewFile.Root as LPCVOID);
    return dwStatus;
}

#[no_mangle]
pub unsafe extern "system" fn ApplyPatchToFileByHandles(patch_file: HANDLE, old_file: HANDLE, new_file: HANDLE, apply_flags: ULONG) -> BOOL {
    let mut Patch: SAFE_READ = core::mem::zeroed();
    let mut OldFile: SAFE_READ = core::mem::zeroed();
    let mut dwStatus: DWORD = 0;
    let mut Header: PATCH_HEADER = core::mem::zeroed();

    Patch.Ptr = MapFile(patch_file, core::ptr::addr_of_mut!(Patch.Size));
    Patch.Root = Patch.Ptr;
    if Patch.Root.is_null() {
        SetLastError(ERROR_PATCH_CORRUPT);
        return (FALSE) as BOOL;
    }

    /* Let's decode the header */
    dwStatus = ParseHeader(core::ptr::addr_of_mut!(Patch), core::ptr::addr_of_mut!(Header));
    if dwStatus != (STATUS_SUCCESS) as u32 {
        UnmapViewOfFile((Patch.Root).cast_const().cast());
        SetLastError(dwStatus);
        return (FALSE) as BOOL;
    }

    OldFile.Ptr = MapFile(old_file, core::ptr::addr_of_mut!(OldFile.Size));
    OldFile.Root = OldFile.Ptr;
    if !OldFile.Root.is_null() {
        let mut dwCrc: DWORD = 0;

        /* Verify the input file */
        dwCrc = RtlComputeCrc32(0, OldFile.Root as *const UCHAR, OldFile.Size as ULONG) as DWORD;
        if OldFile.Size == Header.OldSize && dwCrc == Header.OldCrc {
            if (apply_flags & APPLY_OPTION_TEST_ONLY) != 0 {
                dwStatus = (STATUS_SUCCESS) as DWORD;
            } else {
                dwStatus = CreateNewFileFromPatch(core::ptr::addr_of_mut!(Header), core::ptr::addr_of_mut!(Patch), new_file);
            }
        } else {
            dwStatus = ERROR_PATCH_WRONG_FILE;
        }
        UnmapViewOfFile((OldFile.Root).cast_const().cast());
    } else {
        dwStatus = GetLastError();
        if dwStatus == (STATUS_SUCCESS) as u32 {
            dwStatus = ERROR_PATCH_NOT_AVAILABLE;
        }
    }

    UnmapViewOfFile((Patch.Root).cast_const().cast());
    SetLastError(dwStatus);
    return (dwStatus == (STATUS_SUCCESS) as u32) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ApplyPatchToFileW(patch_file: LPCWSTR, old_file: LPCWSTR, new_file: LPCWSTR, apply_flags: ULONG) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hPatch: HANDLE = core::ptr::null_mut();
    let mut hOld: HANDLE = core::ptr::null_mut();
    let mut hNew: HANDLE = core::ptr::null_mut();

    hPatch = CreateFileW(patch_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                         OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hPatch != INVALID_HANDLE_VALUE {
        hOld = CreateFileW(old_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                           OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
        if hOld != INVALID_HANDLE_VALUE {
            hNew = CreateFileW(new_file, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ, core::ptr::null_mut(),
                               CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
            if hNew != INVALID_HANDLE_VALUE {
                ret = ApplyPatchToFileByHandles(hPatch, hOld, hNew, apply_flags);
                CloseHandle(hNew);
            }
            CloseHandle(hOld);
        }
        CloseHandle(hPatch);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetFilePatchSignatureA(filename: LPCSTR, flags: ULONG, data: PVOID, ignore_range_count: ULONG, ignore_range: PPATCH_IGNORE_RANGE, retain_range_count: ULONG, retain_range: PPATCH_RETAIN_RANGE, bufsize: ULONG, buffer: PVOID) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hFile: HANDLE;

    hFile = CreateFileA(filename, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                        OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hFile != INVALID_HANDLE_VALUE {
        ret = GetFilePatchSignatureByHandle(hFile, flags, data, ignore_range_count, ignore_range,
                                            retain_range_count, retain_range, bufsize, buffer);
        CloseHandle(hFile);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetFilePatchSignatureByHandle(
    hFile: HANDLE,
    flags: ULONG,
    data: PVOID,
    ignore_range_count: ULONG,
    ignore_range: PPATCH_IGNORE_RANGE,
    retain_range_count: ULONG,
    retain_range: PPATCH_RETAIN_RANGE,
    bufsize: ULONG,
    buffer: PVOID,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut dwSize: DWORD = 0;
    let mut ulCrc: DWORD = 0;
    let mut pData: PBYTE = core::ptr::null_mut();

    if flags != 0 {
        FIXME!("Unhandled flags 0x%x\n", flags);
    }
    if ignore_range_count != 0 {
        FIXME!("Unhandled ignore_range_count %u\n", ignore_range_count);
    }
    if retain_range_count != 0 {
        FIXME!("Unhandled ignore_range_count %u\n", retain_range_count);
    }

    pData = MapFile(hFile, core::ptr::addr_of_mut!(dwSize));
    if !pData.is_null() {
        if dwSize >= 2 && *(pData as PWORD) as i32 == (IMAGE_DOS_SIGNATURE as i32) {
            FIXME!("Potentially unimplemented case, normalized signature\n");
        }

        ulCrc = RtlComputeCrc32(0, pData as *const UCHAR, dwSize as ULONG) as DWORD;
        if bufsize >= (SIGNATURE_MIN_SIZE as ULONG) {
            let mut pBuffer: *mut i8 = buffer as *mut i8;
            *pBuffer.offset(8 as isize) = b'\0' as i8;
            dwSize = 0;
            while dwSize < 8 {
                *pBuffer.offset((7 as DWORD).wrapping_sub(dwSize) as isize) =
                    szHexString[(ulCrc & 0xf) as usize] as i8;
                ulCrc >>= 4;
                dwSize = dwSize.wrapping_add(1);
            }
            ret = (TRUE) as BOOL;
        }
        UnmapViewOfFile(pData as LPCVOID);

        if bufsize < (SIGNATURE_MIN_SIZE as ULONG) {
            SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetFilePatchSignatureW(
    filename: LPCWSTR,
    flags: ULONG,
    data: PVOID,
    ignore_range_count: ULONG,
    ignore_range: PPATCH_IGNORE_RANGE,
    retain_range_count: ULONG,
    retain_range: PPATCH_RETAIN_RANGE,
    bufsize: ULONG,
    buffer: PVOID,
) -> BOOL {
    let mut LocalBuf: [CHAR; SIGNATURE_MIN_SIZE] = [0; SIGNATURE_MIN_SIZE];
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hFile: HANDLE = core::ptr::null_mut();

    hFile = CreateFileW(
        filename,
        GENERIC_READ as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_FLAG_SEQUENTIAL_SCAN as DWORD,
        core::ptr::null_mut(),
    );
    if hFile != INVALID_HANDLE_VALUE {
        ret = GetFilePatchSignatureByHandle(
            hFile,
            flags,
            data,
            ignore_range_count,
            ignore_range,
            retain_range_count,
            retain_range,
            core::mem::size_of::<[CHAR; SIGNATURE_MIN_SIZE]>() as ULONG,
            core::ptr::addr_of_mut!(LocalBuf) as *mut CHAR as PVOID,
        );
        CloseHandle(hFile);

        if (bufsize as usize) < (SIGNATURE_MIN_SIZE as usize) * core::mem::size_of::<WCHAR>() {
            SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
            return (FALSE) as BOOL;
        }
        if ret != 0 {
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                core::ptr::addr_of_mut!(LocalBuf) as *mut CHAR as LPCSTR,
                -1 as ::core::ffi::c_int,
                buffer as LPWSTR,
                ((bufsize as usize) / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
            );
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn TestApplyPatchToFileA(patch_file: LPCSTR, old_file: LPCSTR, apply_flags: ULONG) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hPatch: HANDLE = core::ptr::null_mut();
    let mut hOld: HANDLE = core::ptr::null_mut();

    hPatch = CreateFileA(patch_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                         OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hPatch != INVALID_HANDLE_VALUE {
        hOld = CreateFileA(old_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                           OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
        if hOld != INVALID_HANDLE_VALUE {
            ret = TestApplyPatchToFileByHandles(hPatch, hOld, apply_flags);
            CloseHandle(hOld);
        }
        CloseHandle(hPatch);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn TestApplyPatchToFileByHandles(patch_file: HANDLE, old_file: HANDLE, apply_flags: ULONG) -> BOOL {
    return ApplyPatchToFileByHandles(patch_file, old_file, INVALID_HANDLE_VALUE, apply_flags | APPLY_OPTION_TEST_ONLY);
}

#[no_mangle]
pub unsafe extern "system" fn TestApplyPatchToFileW(patch_file: LPCWSTR, old_file: LPCWSTR, apply_flags: ULONG) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hPatch: HANDLE;
    let mut hOld: HANDLE;

    hPatch = CreateFileW(patch_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                         OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hPatch != INVALID_HANDLE_VALUE
    {
        hOld = CreateFileW(old_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null_mut(),
                           OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
        if hOld != INVALID_HANDLE_VALUE
        {
            ret = TestApplyPatchToFileByHandles(hPatch, hOld, apply_flags);
            CloseHandle(hOld);
        }
        CloseHandle(hPatch);
    }

    return ret;
}
