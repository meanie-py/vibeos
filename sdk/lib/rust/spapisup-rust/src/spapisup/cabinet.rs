// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];

use core::ffi::c_void;
use setup_cab::{part, text_end, unpack, Damaged, Packing, Place, BLOCK};

// ---- file-scope preamble (translated) ----
pub const SEEK_BEGIN: i32 = 0;
pub const SEEK_CURRENT: i32 = 1;
pub const SEEK_END: i32 = 2;

#[repr(C)]
pub struct _DOSTIME {
    pub Second: u16,
    pub Minute: u16,
    pub Hour: u16,
}
pub type DOSTIME = _DOSTIME;
pub type PDOSTIME = *mut _DOSTIME;

#[repr(C)]
pub struct _DOSDATE {
    pub Day: u16,
    pub Month: u16,
    pub Year: u16,
}
pub type DOSDATE = _DOSDATE;
pub type PDOSDATE = *mut _DOSDATE;

pub const CAB_SIGNATURE: u32 = 0x4643534D;
pub const CAB_VERSION: u16 = 0x0103;
pub const CAB_BLOCKSIZE: u32 = 32768;
pub const CAB_COMP_MASK: u16 = 0x00FF;
pub const CAB_COMP_NONE: u16 = 0x0000;
pub const CAB_COMP_MSZIP: u16 = 0x0001;
pub const CAB_COMP_QUANTUM: u16 = 0x0002;
pub const CAB_COMP_LZX: u16 = 0x0003;
pub const CAB_FLAG_HASPREV: u16 = 0x0001;
pub const CAB_FLAG_HASNEXT: u16 = 0x0002;
pub const CAB_FLAG_RESERVE: u16 = 0x0004;
pub const CAB_ATTRIB_READONLY: u16 = 0x0001;
pub const CAB_ATTRIB_HIDDEN: u16 = 0x0002;
pub const CAB_ATTRIB_SYSTEM: u16 = 0x0004;
pub const CAB_ATTRIB_VOLUME: u16 = 0x0008;
pub const CAB_ATTRIB_DIRECTORY: u16 = 0x0010;
pub const CAB_ATTRIB_ARCHIVE: u16 = 0x0020;
pub const CAB_ATTRIB_EXECUTE: u16 = 0x0040;
pub const CAB_ATTRIB_UTF_NAME: u16 = 0x0080;
pub const CAB_FILE_MAX_FOLDER: u16 = 0xFFFC;
pub const CAB_FILE_CONTINUED: u16 = 0xFFFD;
pub const CAB_FILE_SPLIT: u16 = 0xFFFE;
pub const CAB_FILE_PREV_NEXT: u16 = 0xFFFF;

pub type CFFOLDER = _CFFOLDER;
pub type CFFILE = _CFFILE;
pub type CFDATA = _CFDATA;
pub const MSZIP_MAGIC: u16 = 0x4B43;

unsafe extern "C" fn MSZipAlloc(_opaque: *mut c_void, items: u32, size: u32) -> *mut c_void {
    let Some(bytes) = items.checked_mul(size) else {
        return core::ptr::null_mut();
    };
    RtlAllocateHeap(ProcessHeap, 0, bytes as SIZE_T)
}

unsafe extern "C" fn MSZipFree(_opaque: *mut c_void, address: *mut c_void) {
    RtlFreeHeap(ProcessHeap, 0, address);
}

/// One deflate stream from `input` into `output`: how many bytes it wrote, if it was whole.
/// `Err` when there is no memory.
fn inflate_block(input: &[u8], output: &mut [u8]) -> Result<Option<usize>, ()> {
    // SAFETY: zlib gets the two slices with their lengths, and a stream that nothing else uses.
    unsafe {
        let mut stream: z_stream_s = core::mem::zeroed();
        stream.zalloc = Some(MSZipAlloc);
        stream.zfree = Some(MSZipFree);
        stream.next_in = input.as_ptr() as *mut u8;
        stream.avail_in = input.len() as u32;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as u32;
        if inflateInit2(&mut stream, -MAX_WBITS) as u32 != Z_OK {
            return Err(());
        }
        let status = inflate(&mut stream, Z_FINISH as i32);
        inflateEnd(&mut stream);
        // Not from total_out, which belongs to the library.
        let wrote = output.len() - stream.avail_out as usize;
        Ok((status as u32 == Z_STREAM_END).then_some(wrote))
    }
}

/// The open cabinet's bytes.
unsafe fn cabinet_bytes<'a>(CabinetContext: PCABINET_CONTEXT) -> &'a [u8] {
    core::slice::from_raw_parts((*CabinetContext).FileBuffer, (*CabinetContext).FileSize as usize)
}

unsafe extern "C" fn ConvertSystemTimeToFileTime(
    lpSystemTime: *const SYSTEMTIME,
    lpFileTime: LPFILETIME,
) -> BOOL {
    let mut TimeFields: TIME_FIELDS = TIME_FIELDS {
        Year: 0,
        Month: 0,
        Day: 0,
        Hour: 0,
        Minute: 0,
        Second: 0,
        Milliseconds: 0,
        Weekday: 0,
    };
    let mut liTime: LARGE_INTEGER = LARGE_INTEGER {
        u: core::mem::zeroed(),
    };

    TimeFields.Year = (*lpSystemTime).wYear as i16;
    TimeFields.Month = (*lpSystemTime).wMonth as i16;
    TimeFields.Day = (*lpSystemTime).wDay as i16;
    TimeFields.Hour = (*lpSystemTime).wHour as i16;
    TimeFields.Minute = (*lpSystemTime).wMinute as i16;
    TimeFields.Second = (*lpSystemTime).wSecond as i16;
    TimeFields.Milliseconds = (*lpSystemTime).wMilliseconds as i16;

    if RtlTimeFieldsToTime(&mut TimeFields, &mut liTime) != 0 {
        (*lpFileTime).dwLowDateTime = liTime.u.LowPart;
        (*lpFileTime).dwHighDateTime = liTime.u.HighPart as u32;
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn ConvertDosDateTimeToFileTime(
    mut wFatDate: WORD,
    mut wFatTime: WORD,
    mut lpFileTime: LPFILETIME,
) -> BOOL {
    let mut pdtime: PDOSTIME = &raw mut wFatTime as PDOSTIME;
    let mut pddate: PDOSDATE = &raw mut wFatDate as PDOSDATE;
    let mut SystemTime: SYSTEMTIME = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    if lpFileTime.is_null() {
        return (FALSE) as BOOL;
    }
    SystemTime.wMilliseconds = 0;
    SystemTime.wSecond = (*pdtime).Second;
    SystemTime.wMinute = (*pdtime).Minute;
    SystemTime.wHour = (*pdtime).Hour;
    SystemTime.wDay = (*pddate).Day;
    SystemTime.wMonth = (*pddate).Month;
    SystemTime.wYear = (1980 + (*pddate).Year as i32) as WORD;
    ConvertSystemTimeToFileTime(&raw mut SystemTime, lpFileTime);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn GetFileName(mut Path: PWCHAR) -> PWCHAR {
    let mut i: ULONG = 0;
    let mut j: ULONG = 0;
    i = 0;
    j = i;
    loop {
        let fresh31 = i;
        i = i.wrapping_add(1);
        if !(*Path.offset(fresh31 as isize) != 0) {
            break;
        }
        if *Path.offset(i.wrapping_sub(1) as isize) as ::core::ffi::c_int
            == 0x005Cu16 as ::core::ffi::c_int
        {
            j = i;
        }
    }
    return Path.offset(j as isize);
}

unsafe extern "C" fn RemoveFileName(mut Path: PWCHAR) {
    let mut FileName: PWCHAR = core::ptr::null_mut();
    let mut i: u32 = 0;
    i = 0;
    FileName = GetFileName(Path.add(i as usize));
    if FileName != Path.add(i as usize)
        && *FileName.sub(1 as usize) == 0x005Cu16
    {
        FileName = FileName.sub(1);
    }
    if FileName == Path.add(i as usize)
        && *FileName.add(0 as usize) == 0x005Cu16
    {
        FileName = FileName.add(1);
    }
    *FileName.add(0 as usize) = 0;
}

unsafe extern "C" fn SetAttributesOnFile(File: PCFFILE, hFile: HANDLE) -> BOOL {
    let mut FileBasic: FILE_BASIC_INFORMATION = core::mem::zeroed();
    let mut IoStatusBlock: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut NtStatus: NTSTATUS;
    let mut Attributes: ULONG = 0;

    if (*File).Attributes & CAB_ATTRIB_READONLY != 0 {
        Attributes |= FILE_ATTRIBUTE_READONLY;
    }
    if (*File).Attributes & CAB_ATTRIB_HIDDEN != 0 {
        Attributes |= FILE_ATTRIBUTE_HIDDEN;
    }
    if (*File).Attributes & CAB_ATTRIB_SYSTEM != 0 {
        Attributes |= FILE_ATTRIBUTE_SYSTEM;
    }
    if (*File).Attributes & CAB_ATTRIB_DIRECTORY != 0 {
        Attributes |= FILE_ATTRIBUTE_DIRECTORY;
    }
    if (*File).Attributes & CAB_ATTRIB_ARCHIVE != 0 {
        Attributes |= FILE_ATTRIBUTE_ARCHIVE;
    }

    NtStatus = NtQueryInformationFile(
        hFile,
        &mut IoStatusBlock,
        &mut FileBasic as *mut _ as PVOID,
        core::mem::size_of::<FILE_BASIC_INFORMATION>() as ULONG,
        FileBasicInformation,
    );
    if ((NT_SUCCESS!(NtStatus)) == 0) {
        DPRINT!(b"NtQueryInformationFile() failed (%x)\n\0".as_ptr() as *const i8, NtStatus);
    } else {
        FileBasic.FileAttributes = Attributes;
        NtStatus = NtSetInformationFile(
            hFile,
            &mut IoStatusBlock,
            &mut FileBasic as *mut _ as PVOID,
            core::mem::size_of::<FILE_BASIC_INFORMATION>() as ULONG,
            FileBasicInformation,
        );
        if ((NT_SUCCESS!(NtStatus)) == 0) {
            DPRINT!(b"NtSetInformationFile() failed (%x)\n\0".as_ptr() as *const i8, NtStatus);
        }
    }

    return NT_SUCCESS!(NtStatus) as BOOL;
}

unsafe extern "C" fn CloseCabinet(mut CabinetContext: PCABINET_CONTEXT) -> ULONG {
    if !(*CabinetContext).FileBuffer.is_null() {
        NtUnmapViewOfSection(NtCurrentProcess(), ((*CabinetContext).FileBuffer).cast());
        NtClose((*CabinetContext).FileSectionHandle);
        NtClose((*CabinetContext).FileHandle);
        (*CabinetContext).FileBuffer = core::ptr::null_mut();
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetInitialize(CabinetContext: PCABINET_CONTEXT) {
    RtlZeroMemory!(CabinetContext as *mut core::ffi::c_void, core::mem::size_of::<CABINET_CONTEXT>());

    (*CabinetContext).FileOpen = (FALSE) as i32;
    wcscpy((*CabinetContext).DestPath.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());

    (*CabinetContext).OverwriteHandler = None;
    (*CabinetContext).ExtractHandler = None;
    (*CabinetContext).DiskChangeHandler = None;

    (*CabinetContext).FolderUncompSize = 0;
    (*CabinetContext).BytesLeftInBlock = 0;
    (*CabinetContext).CabinetReserved = 0;
    (*CabinetContext).FolderReserved = 0;
    (*CabinetContext).DataReserved = 0;
    (*CabinetContext).CabinetReservedArea = core::ptr::null_mut();
    (*CabinetContext).LastFileOffset = 0;
}

#[no_mangle]
pub unsafe extern "C" fn CabinetCleanup(CabinetContext: PCABINET_CONTEXT) {
    CabinetClose(CabinetContext);
}

unsafe extern "C" fn CabinetNormalizePath(Path: *mut u16, Length: u32) -> i32 {
    let mut n: u32;
    let mut Ok_: i32;

    n = (wcslen(Path)) as _;
    Ok_ = ((n + 1) < Length) as i32;

    if n != 0 && *Path.add((n - 1) as usize) != 0x005Cu16 && Ok_ != 0 {
        *Path.add(n as usize) = 0x005Cu16;
        *Path.add((n + 1) as usize) = 0;
    }

    return Ok_;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetGetCabinetName(CabinetContext: PCABINET_CONTEXT) -> PCWSTR {
    return ((*CabinetContext).CabinetName).as_ptr();
}
#[no_mangle]
pub unsafe extern "C" fn CabinetSetCabinetName(CabinetContext: PCABINET_CONTEXT, FileName: PCWSTR) {
    wcscpy((*CabinetContext).CabinetName.as_mut_ptr(), FileName);
}
#[no_mangle]
pub unsafe extern "C" fn CabinetSetDestinationPath(CabinetContext: PCABINET_CONTEXT, DestinationPath: PCWSTR) {
    wcscpy((*CabinetContext).DestPath.as_mut_ptr(), DestinationPath);

    if wcslen((*CabinetContext).DestPath.as_ptr()) > 0 {
        CabinetNormalizePath((*CabinetContext).DestPath.as_mut_ptr(), MAX_PATH);
    }
}
#[no_mangle]
pub unsafe extern "C" fn CabinetGetDestinationPath(
    CabinetContext: *mut CABINET_CONTEXT,
) -> PCWSTR {
    return ((*CabinetContext).DestPath).as_ptr();
}
#[no_mangle]
pub unsafe extern "C" fn CabinetOpen(CabinetContext: PCABINET_CONTEXT) -> ULONG {
    let mut Buffer: *mut u8;
    let mut ustring: _UNICODE_STRING = core::mem::zeroed();
    let mut astring: ANSI_STRING = core::mem::zeroed();
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut IoStatusBlock: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut FileName: _UNICODE_STRING = core::mem::zeroed();
    let mut StringLength: u16;
    let mut NtStatus: i32;

    if (*CabinetContext).FileOpen != 0 {
        return CAB_STATUS_SUCCESS;
    }

    RtlInitUnicodeString(&mut FileName, (*CabinetContext).CabinetName.as_mut_ptr());

    ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
    ObjectAttributes.RootDirectory = core::ptr::null_mut();
    ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
    ObjectAttributes.ObjectName = &mut FileName;
    ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
    ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

    NtStatus = NtOpenFile(
        &mut (*CabinetContext).FileHandle,
        GENERIC_READ | SYNCHRONIZE,
        &mut ObjectAttributes,
        &mut IoStatusBlock,
        FILE_SHARE_READ,
        FILE_SYNCHRONOUS_IO_NONALERT,
    );

    if ((NT_SUCCESS!(NtStatus)) == 0) {
        return CAB_STATUS_CANNOT_OPEN;
    }

    (*CabinetContext).FileOpen = (TRUE) as i32;

    NtStatus = NtCreateSection(
        &mut (*CabinetContext).FileSectionHandle,
        SECTION_ALL_ACCESS,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        PAGE_READONLY,
        SEC_COMMIT,
        (*CabinetContext).FileHandle,
    );

    if ((NT_SUCCESS!(NtStatus)) == 0) {
        return CAB_STATUS_NOMEMORY;
    }

    (*CabinetContext).FileBuffer = core::ptr::null_mut();
    (*CabinetContext).FileSize = 0;

    NtStatus = NtMapViewOfSection(
        (*CabinetContext).FileSectionHandle,
        NtCurrentProcess(),
        &mut (*CabinetContext).FileBuffer as *mut *mut u8 as *mut *mut core::ffi::c_void,
        0,
        0,
        core::ptr::null_mut(),
        &mut (*CabinetContext).FileSize,
        ViewUnmap,
        0,
        PAGE_READONLY,
    );

    if ((NT_SUCCESS!(NtStatus)) == 0) {
        return CAB_STATUS_NOMEMORY;
    }

    (*CabinetContext).PCABHeader = (*CabinetContext).FileBuffer as *mut CFHEADER;

    if (*CabinetContext).FileSize <= core::mem::size_of::<CFHEADER>() as SIZE_T
        || (*(*CabinetContext).PCABHeader).Signature != CAB_SIGNATURE
        || (*(*CabinetContext).PCABHeader).Version != CAB_VERSION
        || (*(*CabinetContext).PCABHeader).FolderCount == 0
        || (*(*CabinetContext).PCABHeader).FileCount == 0
        || (*(*CabinetContext).PCABHeader).FileTableOffset < core::mem::size_of::<CFHEADER>() as u32
    {
        CabinetClose(CabinetContext);
        return CAB_STATUS_INVALID_CAB;
    }

    // C: (PUCHAR)(PCABHeader + 1) -- past the whole CFHEADER. Casting to bytes FIRST
    // stepped one byte, so the folder table was read from inside the header and the first
    // file extracted faulted on a garbage CFDATA pointer (the install smoke's first copy).
    Buffer = (*CabinetContext).PCABHeader.add(1) as *mut u8;

    if (*(*CabinetContext).PCABHeader).Flags & CAB_FLAG_RESERVE != 0 {
        (*CabinetContext).CabinetReserved = *(Buffer as *mut u16) as u32;
        Buffer = Buffer.add(2);
        (*CabinetContext).FolderReserved = *Buffer as u32;
        Buffer = Buffer.add(1);
        (*CabinetContext).DataReserved = *Buffer as u32;
        Buffer = Buffer.add(1);

        if (*CabinetContext).CabinetReserved > 0 {
            (*CabinetContext).CabinetReservedArea = Buffer as *mut core::ffi::c_void;
            Buffer = Buffer.add((*CabinetContext).CabinetReserved as usize);
        }
    }

    if (*(*CabinetContext).PCABHeader).Flags & CAB_FLAG_HASPREV != 0 {
        wcscpy((*CabinetContext).CabinetPrev.as_mut_ptr(), (*CabinetContext).CabinetName.as_mut_ptr());
        RemoveFileName((*CabinetContext).CabinetPrev.as_mut_ptr());
        CabinetNormalizePath((*CabinetContext).CabinetPrev.as_mut_ptr(), (core::mem::size_of::<[WCHAR; 256]>()) as _);
        RtlInitAnsiString(&mut astring, Buffer as *const i8);

        StringLength = (wcslen((*CabinetContext).CabinetPrev.as_mut_ptr()) as u16) * core::mem::size_of::<u16>() as u16;
        ustring.Buffer = (*CabinetContext).CabinetPrev.as_mut_ptr().add(StringLength as usize);
        ustring.MaximumLength = (core::mem::size_of::<[WCHAR; 256]>() - StringLength as usize) as u16;
        ustring.Length = 0;
        RtlAnsiStringToUnicodeString(&mut ustring, &mut astring, (FALSE) as BOOLEAN);
        Buffer = Buffer.add(astring.Length as usize + 1);

        RtlInitAnsiString(&mut astring, Buffer as *const i8);
        ustring.Length = 0;
        ustring.Buffer = (*CabinetContext).DiskPrev.as_mut_ptr();
        ustring.MaximumLength = core::mem::size_of::<[WCHAR; 256]>() as u16;
        RtlAnsiStringToUnicodeString(&mut ustring, &mut astring, (FALSE) as BOOLEAN);
        Buffer = Buffer.add(astring.Length as usize + 1);
    } else {
        wcscpy((*CabinetContext).CabinetPrev.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());
        wcscpy((*CabinetContext).DiskPrev.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());
    }

    if (*(*CabinetContext).PCABHeader).Flags & CAB_FLAG_HASNEXT != 0 {
        wcscpy((*CabinetContext).CabinetNext.as_mut_ptr(), (*CabinetContext).CabinetName.as_mut_ptr());
        RemoveFileName((*CabinetContext).CabinetNext.as_mut_ptr());
        CabinetNormalizePath((*CabinetContext).CabinetNext.as_mut_ptr(), 256);
        RtlInitAnsiString(&mut astring, Buffer as *const i8);

        StringLength = (wcslen((*CabinetContext).CabinetNext.as_mut_ptr()) as u16) * core::mem::size_of::<u16>() as u16;
        ustring.Buffer = (*CabinetContext).CabinetNext.as_mut_ptr().add(StringLength as usize);
        ustring.MaximumLength = (core::mem::size_of::<[WCHAR; 256]>() - StringLength as usize) as u16;
        ustring.Length = 0;
        RtlAnsiStringToUnicodeString(&mut ustring, &mut astring, (FALSE) as BOOLEAN);
        Buffer = Buffer.add(astring.Length as usize + 1);

        RtlInitAnsiString(&mut astring, Buffer as *const i8);
        ustring.Length = 0;
        ustring.Buffer = (*CabinetContext).DiskNext.as_mut_ptr();
        ustring.MaximumLength = core::mem::size_of::<[WCHAR; 256]>() as u16;
        RtlAnsiStringToUnicodeString(&mut ustring, &mut astring, (FALSE) as BOOLEAN);
        Buffer = Buffer.add(astring.Length as usize + 1);
    } else {
        wcscpy((*CabinetContext).CabinetNext.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());
        wcscpy((*CabinetContext).DiskNext.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());
    }

    (*CabinetContext).CabinetFolders = Buffer as *mut CFFOLDER;

    return CAB_STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetClose(CabinetContext: PCABINET_CONTEXT) {
    if (*CabinetContext).FileOpen == 0 {
        return;
    }
    CloseCabinet(CabinetContext);
    (*CabinetContext).FileOpen = (FALSE) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetFindFirst(CabinetContext: PCABINET_CONTEXT, FileName: PCWSTR, Search: PCAB_SEARCH) -> ULONG {
    DPRINT!(
        b"CabinetFindFirst(FileName = %S)\n\0".as_ptr() as *const i8,
        FileName,
    );
    wcsncpy(
        (*Search).Search.as_mut_ptr(),
        FileName,
        (MAX_PATH) as _,
    );
    wcsncpy(
        (*Search).Cabinet.as_mut_ptr(),
        (*CabinetContext).CabinetName.as_mut_ptr(),
        (MAX_PATH) as _,
    );
    (*Search).File = core::ptr::null_mut();
    return CabinetFindNext(CabinetContext, Search);
}
#[no_mangle]
pub unsafe extern "C" fn CabinetFindNext(
    CabinetContext: PCABINET_CONTEXT,
    Search: PCAB_SEARCH,
) -> ULONG {
    let mut Prev: PCFFILE = core::ptr::null_mut();
    let mut AnsiString: ANSI_STRING = ANSI_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut UnicodeString: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut FileName: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if wcscmp(((*Search).Cabinet).as_ptr(), ((*CabinetContext).CabinetName).as_ptr()) != 0 {
        (*Search).File = core::ptr::null_mut();
    }

    if (*Search).File.is_null() {
        (*Search).File = ((*CabinetContext).FileBuffer as *const u8)
            .add((*(*CabinetContext).PCABHeader).FileTableOffset as usize) as PCFFILE;
        (*Search).Index = 0;
        Prev = core::ptr::null_mut();
    } else {
        Prev = (*Search).File;
    }

    loop {
        if (*Search).File.is_null() {
            break;
        }
        // An entry and its name lie inside the cabinet.
        let cabinet = cabinet_bytes(CabinetContext);
        let entry = ((*Search).File as usize).wrapping_sub(cabinet.as_ptr() as usize);
        let name = core::mem::offset_of!(CFFILE, FileName);
        if part(cabinet, entry, name).is_none() || text_end(cabinet, entry + name).is_none() {
            (*Search).File = core::ptr::null_mut();
            return CAB_STATUS_INVALID_CAB;
        }
        if (*(*Search).File).FolderIndex == 0xFFFD
            || (*(*Search).File).FolderIndex == 0xFFFF
        {
            DPRINT!(
                b"Skipping file (%s): FileOffset (0x%X), LastFileOffset (0x%X)\n\0".as_ptr() as *const i8,
                (*(*Search).File).FileName.as_ptr() as *const i8,
                (*(*Search).File).FileOffset,
                (*CabinetContext).LastFileOffset,
            );
        } else {
            if (*Search).File != Prev {
                if Prev.is_null() || (*(*Search).File).FolderIndex != (*Prev).FolderIndex {
                    (*Search).CFData = core::ptr::null_mut();
                    (*Search).Offset = 0;
                }

                if wcscmp(((*Search).Search).as_ptr(), RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) == 0 {
                    break;
                } else {
                    RtlInitAnsiString(&mut AnsiString, (*(*Search).File).FileName.as_mut_ptr());
                    UnicodeString.Buffer = FileName.as_mut_ptr();
                    *UnicodeString.Buffer.add(0) = 0;
                    UnicodeString.Length = 0;
                    UnicodeString.MaximumLength = core::mem::size_of::<[u16; (MAX_PATH) as _]>() as u16;
                    RtlAnsiStringToUnicodeString(&mut UnicodeString, &mut AnsiString, (FALSE) as BOOLEAN);
                    if wcscmp(((*Search).Search).as_ptr(), UnicodeString.Buffer) == 0 {
                        break;
                    }
                }
            }
        }

        (*Search).Index = (*Search).Index.wrapping_add(1);
        if (*Search).Index >= (*(*CabinetContext).PCABHeader).FileCount {
            DPRINT!(b"End of cabinet reached\n\0".as_ptr() as *const i8);
            return CAB_STATUS_NOFILE;
        } else {
            // C: strchr((char *)(Search->File + 1), 0) + 1. CFFILE ends in FileName[1], so
            // the C starts its scan 4 bytes into the name and skips a name of 3 characters
            // or fewer. Scan from the name itself. (The byte cast this replaces scanned from
            // inside FileSize, met its zero high byte, and walked into garbage.)
            (*Search).File = strchr((*(*Search).File).FileName.as_ptr() as *const i8, 0).add(1) as PCFFILE;
        }
    }

    DPRINT!(
        b"Found file %s\n\0".as_ptr() as *const i8,
        (*(*Search).File).FileName.as_ptr(),
    );
    return CAB_STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetFindNextFileSequential(CabinetContext: PCABINET_CONTEXT, FileName: PCWSTR, Search: PCAB_SEARCH) -> ULONG {
    wcsncpy((*Search).Search.as_mut_ptr(), FileName, (MAX_PATH) as _);
    return CabinetFindNext(CabinetContext, Search);
}

#[no_mangle]
pub unsafe extern "C" fn CabinetExtractFile(CabinetContext: PCABINET_CONTEXT, Search: PCAB_SEARCH) -> ULONG {
    let mut DestFile: HANDLE = core::ptr::null_mut();
    let mut DestFileSection: HANDLE = core::ptr::null_mut();
    let mut DestFileBuffer: PVOID = core::ptr::null_mut();
    let mut CurrentDestBuffer: PVOID = core::ptr::null_mut();
    let mut Status: ULONG = 0;
    let mut FileTime: FILETIME = core::mem::zeroed();
    let mut DestName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut NtStatus: NTSTATUS = 0;
    let mut UnicodeString: _UNICODE_STRING = core::mem::zeroed();
    let mut AnsiString: ANSI_STRING = core::mem::zeroed();
    let mut IoStatusBlock: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut FileBasic: FILE_BASIC_INFORMATION = core::mem::zeroed();
    let mut CurrentFolder: PCFFOLDER = core::ptr::null_mut();
    let mut MaxDestFileSize: LARGE_INTEGER = core::mem::zeroed();
    let mut StringLength: SIZE_T = 0;
    let mut cleanup: u8 = 0;

    'main: {
        if wcscmp(
            &raw mut (*Search).Cabinet as *mut WCHAR,
            &raw mut (*CabinetContext).CabinetName as *mut WCHAR,
        ) != 0
        {
            DPRINT!(
                b"File is not in this cabinet (%S != %S)\n\0".as_ptr() as *const i8,
                &raw mut (*Search).Cabinet as *mut WCHAR,
                &raw mut (*CabinetContext).CabinetName as *mut WCHAR,
            );
            return CAB_STATUS_NOFILE;
        }

        if (*(*Search).File).FolderIndex as core::ffi::c_int == 0xFFFD as core::ffi::c_int
            || (*(*Search).File).FolderIndex as core::ffi::c_int == 0xFFFF as core::ffi::c_int
        {
            return CAB_STATUS_NOFILE;
        }
        let cabinet = cabinet_bytes(CabinetContext);
        let folders = (*(*CabinetContext).PCABHeader).FolderCount;
        let index = match (*(*Search).File).FolderIndex {
            CAB_FILE_SPLIT => folders.wrapping_sub(1),
            index => index,
        };
        CurrentFolder = (*CabinetContext).CabinetFolders.wrapping_add(index as usize);
        let entry = (CurrentFolder as usize).wrapping_sub(cabinet.as_ptr() as usize);
        if index >= folders || part(cabinet, entry, core::mem::size_of::<CFFOLDER>()).is_none() {
            return CAB_STATUS_INVALID_CAB;
        }

        let packing = match (*CurrentFolder).CompressionType & CAB_COMP_MASK {
            CAB_COMP_NONE => Packing::Stored,
            CAB_COMP_MSZIP => Packing::MsZip,
            _ => return CAB_STATUS_UNSUPPCOMP,
        };

        DPRINT!(
            b"Extracting file at uncompressed offset (0x%X) Size (%d bytes)\n\0".as_ptr() as *const i8,
            (*(*Search).File).FileOffset as u32,
            (*(*Search).File).FileSize as u32,
        );

        if (*CabinetContext).CreateFileHandler.is_some() {
            CurrentDestBuffer = (*CabinetContext).CreateFileHandler.unwrap_unchecked()(
                CabinetContext as PCABINET_CONTEXT,
                (*(*Search).File).FileSize,
            );
            if CurrentDestBuffer.is_null() {
                DPRINT1!(b"CreateFileHandler() failed\n\0".as_ptr() as *const i8);
                return CAB_STATUS_CANNOT_CREATE;
            }
            // As below for a file on disk: an empty file has no data to look for, and as the
            // cabinet's last file it lies behind the last block.
            if (*(*Search).File).FileSize == 0 {
                return CAB_STATUS_SUCCESS;
            }
        } else {
            RtlInitAnsiString(
                &raw mut AnsiString,
                &raw mut (*(*Search).File).FileName as *mut core::ffi::c_char,
            );
            wcscpy(
                &raw mut DestName as *mut WCHAR,
                &raw mut (*CabinetContext).DestPath as *mut WCHAR,
            );
            StringLength = wcslen(&raw mut DestName as *mut WCHAR) as SIZE_T;
            UnicodeString.MaximumLength = (core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as u16)
                .wrapping_sub((StringLength as u16).wrapping_mul(core::mem::size_of::<WCHAR>() as u16));
            UnicodeString.Buffer = (&raw mut DestName as *mut WCHAR).offset(StringLength as isize) as PWSTR;
            UnicodeString.Length = 0;
            RtlAnsiStringToUnicodeString(
                &raw mut UnicodeString,
                &raw mut AnsiString,
                (FALSE) as BOOLEAN,
            );

            RtlInitUnicodeString(
                &raw mut UnicodeString,
                &raw mut DestName as *mut WCHAR as PCWSTR,
            );

            ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
            ObjectAttributes.RootDirectory = core::ptr::null_mut();
            ObjectAttributes.ObjectName = &raw mut UnicodeString;
            ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
            ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
            ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

            NtStatus = NtCreateFile(
                &raw mut DestFile,
                GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
                &raw mut ObjectAttributes,
                &raw mut IoStatusBlock,
                core::ptr::null_mut::<LARGE_INTEGER>(),
                FILE_ATTRIBUTE_NORMAL,
                0,
                FILE_CREATE,
                FILE_SYNCHRONOUS_IO_NONALERT,
                core::ptr::null_mut::<core::ffi::c_void>(),
                0,
            );

            if ((NT_SUCCESS!(NtStatus)) == 0) {
                DPRINT!(
                    b"NtCreateFile() failed (%S) (%x)\n\0".as_ptr() as *const i8,
                    &raw mut DestName as *mut WCHAR,
                    NtStatus,
                );

                if (*CabinetContext).OverwriteHandler.is_none()
                    || ((*CabinetContext).OverwriteHandler.unwrap_unchecked()(
                        CabinetContext as PCABINET_CONTEXT,
                        (*Search).File,
                        &raw mut DestName as *mut WCHAR as PCWSTR,
                    ) != 0)
                {
                    NtStatus = NtCreateFile(
                        &raw mut DestFile,
                        GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
                        &raw mut ObjectAttributes,
                        &raw mut IoStatusBlock,
                        core::ptr::null_mut::<LARGE_INTEGER>(),
                        FILE_ATTRIBUTE_NORMAL,
                        0,
                        FILE_OVERWRITE,
                        FILE_SYNCHRONOUS_IO_ALERT,
                        core::ptr::null_mut::<core::ffi::c_void>(),
                        0,
                    );

                    if ((NT_SUCCESS!(NtStatus)) == 0) {
                        DPRINT1!(
                            b"NtCreateFile() failed (%S) (%x)\n\0".as_ptr() as *const i8,
                            &raw mut DestName as *mut WCHAR,
                            NtStatus,
                        );
                        return CAB_STATUS_CANNOT_CREATE;
                    }
                } else {
                    DPRINT1!(
                        b"File (%S) exists\n\0".as_ptr() as *const i8,
                        &raw mut DestName as *mut WCHAR,
                    );
                    return CAB_STATUS_FILE_EXISTS;
                }
            }

            if ConvertDosDateTimeToFileTime(
                (*(*Search).File).FileDate as WORD,
                (*(*Search).File).FileTime as WORD,
                &raw mut FileTime,
            ) == 0
            {
                DPRINT1!(b"DosDateTimeToFileTime() failed\n\0".as_ptr() as *const i8);
                Status = CAB_STATUS_CANNOT_WRITE;
                cleanup = 3;
                break 'main;
            }

            NtStatus = NtQueryInformationFile(
                DestFile,
                &raw mut IoStatusBlock,
                &raw mut FileBasic as PVOID,
                core::mem::size_of::<FILE_BASIC_INFORMATION>() as ULONG,
                FileBasicInformation,
            );

            if ((NT_SUCCESS!(NtStatus)) == 0) {
                DPRINT!(
                    b"NtQueryInformationFile() failed (%x)\n\0".as_ptr() as *const i8,
                    NtStatus,
                );
            } else {
                memcpy(
                    &raw mut FileBasic.LastAccessTime as *mut core::ffi::c_void,
                    &raw mut FileTime as *const core::ffi::c_void,
                    core::mem::size_of::<FILETIME>(),
                );

                NtStatus = NtSetInformationFile(
                    DestFile,
                    &raw mut IoStatusBlock,
                    &raw mut FileBasic as PVOID,
                    core::mem::size_of::<FILE_BASIC_INFORMATION>() as ULONG,
                    FileBasicInformation,
                );

                if ((NT_SUCCESS!(NtStatus)) == 0) {
                    DPRINT!(
                        b"NtSetInformationFile() failed (%x)\n\0".as_ptr() as *const i8,
                        NtStatus,
                    );
                }
            }

            SetAttributesOnFile((*Search).File, DestFile);

            if (*(*Search).File).FileSize == 0 {
                Status = CAB_STATUS_SUCCESS;
                cleanup = 3;
                break 'main;
            }

            MaxDestFileSize.QuadPart = (*(*Search).File).FileSize as LONGLONG;

            NtStatus = NtCreateSection(
                &raw mut DestFileSection,
                SECTION_ALL_ACCESS,
                core::ptr::null_mut::<_OBJECT_ATTRIBUTES>(),
                &raw mut MaxDestFileSize,
                PAGE_READWRITE,
                SEC_COMMIT,
                DestFile,
            );

            if ((NT_SUCCESS!(NtStatus)) == 0) {
                DPRINT1!(
                    b"NtCreateSection failed for %ls: %x\n\0".as_ptr() as *const i8,
                    &raw mut DestName as *mut WCHAR,
                    NtStatus,
                );
                Status = CAB_STATUS_NOMEMORY;
                cleanup = 3;
                break 'main;
            }

            DestFileBuffer = core::ptr::null_mut();
            (*CabinetContext).DestFileSize = 0;

            NtStatus = NtMapViewOfSection(
                DestFileSection,
                NtCurrentProcess(),
                &raw mut DestFileBuffer,
                0,
                0,
                core::ptr::null_mut::<_LARGE_INTEGER>(),
                &raw mut (*CabinetContext).DestFileSize,
                ViewUnmap,
                0,
                PAGE_READWRITE,
            );

            if ((NT_SUCCESS!(NtStatus)) == 0) {
                DPRINT1!(
                    b"NtMapViewOfSection failed: %x\n\0".as_ptr() as *const i8,
                    NtStatus,
                );
                Status = CAB_STATUS_NOMEMORY;
                cleanup = 2;
                break 'main;
            }

            CurrentDestBuffer = DestFileBuffer;
        }

        if (*CabinetContext).ExtractHandler.is_some() {
            ((*CabinetContext).ExtractHandler.unwrap_unchecked())(
                CabinetContext as PCABINET_CONTEXT,
                (*Search).File,
                &raw mut DestName as *mut WCHAR as PCWSTR,
            );
        }

        // The block an earlier file of this folder started in, or the folder's first.
        let from = if !(*Search).CFData.is_null() && (*Search).Offset <= (*(*Search).File).FileOffset {
            Place { at: (*Search).CFData as usize - cabinet.as_ptr() as usize, offset: (*Search).Offset }
        } else {
            Place { at: (*CurrentFolder).DataOffset as usize, offset: 0 }
        };
        let spare = RtlAllocateHeap(ProcessHeap, 0, BLOCK as SIZE_T) as *mut [u8; BLOCK];
        if spare.is_null() {
            Status = CAB_STATUS_NOMEMORY;
            cleanup = 1;
            break 'main;
        }
        spare.write_bytes(0, 1);
        let mut memory = true;
        let place = unpack(
            cabinet,
            packing,
            (*CabinetContext).DataReserved as usize,
            from,
            (*(*Search).File).FileOffset,
            core::slice::from_raw_parts_mut(CurrentDestBuffer as *mut u8, (*(*Search).File).FileSize as usize),
            &mut *spare,
            |packed, out| match inflate_block(packed, out) {
                Ok(wrote) => wrote,
                Err(()) => {
                    memory = false;
                    None
                }
            },
        );
        RtlFreeHeap(ProcessHeap, 0, spare as PVOID);
        match place {
            Ok(place) => {
                (*Search).CFData = cabinet.as_ptr().add(place.at) as PCFDATA;
                (*Search).Offset = place.offset;
            }
            Err(Damaged) => {
                Status = if memory { CAB_STATUS_INVALID_CAB } else { CAB_STATUS_NOMEMORY };
                cleanup = 1;
                break 'main;
            }
        }

        Status = CAB_STATUS_SUCCESS;
        cleanup = 1;
    }

    loop {
        match cleanup {
            1 => {
                if !(*CabinetContext).CreateFileHandler.is_some() {
                    NtUnmapViewOfSection(NtCurrentProcess(), DestFileBuffer);
                }
                cleanup = 2;
                continue;
            }
            2 => {
                if !(*CabinetContext).CreateFileHandler.is_some() {
                    NtClose(DestFileSection);
                }
                cleanup = 3;
                continue;
            }
            3 => {
                if !(*CabinetContext).CreateFileHandler.is_some() {
                    NtClose(DestFile);
                }
                break;
            }
            _ => break,
        }
    }

    Status
}
#[no_mangle]
pub unsafe extern "C" fn CabinetSetEventHandlers(CabinetContext: PCABINET_CONTEXT, Overwrite: PCABINET_OVERWRITE, Extract: PCABINET_EXTRACT, DiskChange: PCABINET_DISK_CHANGE, CreateFile: PCABINET_CREATE_FILE) {
    (*CabinetContext).OverwriteHandler = Overwrite;
    (*CabinetContext).ExtractHandler = Extract;
    (*CabinetContext).DiskChangeHandler = DiskChange;
    (*CabinetContext).CreateFileHandler = CreateFile;
}
#[no_mangle]
pub unsafe extern "C" fn CabinetGetCabinetReservedArea(
    CabinetContext: *mut CABINET_CONTEXT,
    Size: *mut u32,
) -> *mut core::ffi::c_void {
    if !(*CabinetContext).CabinetReservedArea.is_null() {
        if !Size.is_null() {
            *Size = (*CabinetContext).CabinetReserved;
        }
        return (*CabinetContext).CabinetReservedArea;
    } else {
        if !Size.is_null() {
            *Size = 0;
        }
        return core::ptr::null_mut();
    }
}
