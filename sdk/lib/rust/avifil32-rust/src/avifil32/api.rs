use crate::avifil32::tmpfile::AVIFILE_CreateAVITempFile;
use crate::avifil32::getframe::AVIFILE_CreateGetFrame;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_447438009695: [u16; 6] = [0x0025u16, 0x0073, 0x0020, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B892941963C4: [u16; 11] = [
    0x0025u16, 0x006C, 0x0064, 0x0078, 0x0025, 0x006C, 0x0064, 0x0078, 0x0025, 0x0064,
    0x0000,
];
pub static RUSTCONV_WSTR_C2792E340511: [u16; 19] = [
    0x0041u16, 0x0056, 0x0049, 0x0046, 0x0069, 0x006C, 0x0065, 0x005C, 0x0045, 0x0078,
    0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_E077DE4AE18C: [u16; 6] = [0x003Bu16, 0x002A, 0x002E, 0x0025, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub uFlags: UINT,
    pub nStreams: INT,
    pub ppavis: *mut PAVISTREAM,
    pub ppOptions: *mut LPAVICOMPRESSOPTIONS,
    pub nCurrent: INT,
}

static mut SaveOpts: C2RustUnnamed_19 = C2RustUnnamed_19 {
    uFlags: 0,
    nStreams: 0,
    ppavis: ::core::ptr::null::<PAVISTREAM>() as *mut PAVISTREAM,
    ppOptions: ::core::ptr::null::<LPAVICOMPRESSOPTIONS>() as *mut LPAVICOMPRESSOPTIONS,
    nCurrent: 0,
};

// #define COBJMACROS (flag only, no Rust declaration needed)
// WINE_DEFAULT_DEBUG_CHANNEL(avifile); (debug channel macro, handled by the crate's DPRINT macros)

pub const MAX_FILTERS: usize = 30; /* 30 => 7kB */

#[repr(C)]
pub struct AVIFilter {
    pub szClsid: [WCHAR; 40],
    pub szExtensions: [WCHAR; MAX_FILTERS * 7],
}

#[repr(C)]
pub struct _SaveOpts {
    pub uFlags: UINT,
    pub nStreams: INT,
    pub ppavis: *mut PAVISTREAM,
    pub ppOptions: *mut LPAVICOMPRESSOPTIONS,
    pub nCurrent: INT,
}
unsafe extern "C" fn AVIFILE_CLSIDFromString(idstr: LPCSTR, id: LPCLSID) -> HRESULT {
    let mut s: *const BYTE;
    let mut p: *mut BYTE;
    let mut i: INT;
    let mut table: [BYTE; 256] = [0; 256];

    if idstr.is_null() {
        memset(id as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<CLSID>() as usize);
        return S_OK;
    }

    if lstrlenA(idstr) != 38 {
        return CO_E_CLASSSTRING;
    }

    s = idstr as *const BYTE;
    if *s.offset(0 as isize) as INT != '{' as INT
        || *s.offset(9 as isize) as INT != '-' as INT
        || *s.offset(14 as isize) as INT != '-' as INT
        || *s.offset(19 as isize) as INT != '-' as INT
        || *s.offset(24 as isize) as INT != '-' as INT
        || *s.offset(37 as isize) as INT != '}' as INT
    {
        return CO_E_CLASSSTRING;
    }

    i = 1;
    while i < 37 {
        if i == 9 || i == 14 || i == 19 || i == 24 {
            i += 1;
            continue;
        }
        if !((*s.offset(i as isize) as INT >= '0' as INT && *s.offset(i as isize) as INT <= '9' as INT)
            || (*s.offset(i as isize) as INT >= 'a' as INT && *s.offset(i as isize) as INT <= 'f' as INT)
            || (*s.offset(i as isize) as INT >= 'A' as INT && *s.offset(i as isize) as INT <= 'F' as INT))
        {
            return CO_E_CLASSSTRING;
        }
        i += 1;
    }

    memset(table.as_mut_ptr() as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, 256 as usize);

    i = 0;
    while i < 10 {
        table[('0' as INT + i) as usize] = i as BYTE;
        i += 1;
    }

    i = 0;
    while i < 6 {
        table[('A' as INT + i) as usize] = (i + 10) as BYTE;
        table[('a' as INT + i) as usize] = (i + 10) as BYTE;
        i += 1;
    }

    p = id as *mut BYTE;

    s = s.offset(1);
    i = 0;
    while i < 4 {
        *p.offset((3 - i) as isize) = ((table[*s as usize] as INT) << 4
            | table[*s.offset(1 as isize) as usize] as INT) as BYTE;
        s = s.offset(2 as isize);
        i += 1;
    }
    p = p.offset(4 as isize);
    s = s.offset(1);

    i = 0;
    while i < 2 {
        *p.offset((1 - i) as isize) = ((table[*s as usize] as INT) << 4
            | table[*s.offset(1 as isize) as usize] as INT) as BYTE;
        s = s.offset(2 as isize);
        i += 1;
    }
    p = p.offset(2 as isize);
    s = s.offset(1);

    i = 0;
    while i < 2 {
        *p.offset((1 - i) as isize) = ((table[*s as usize] as INT) << 4
            | table[*s.offset(1 as isize) as usize] as INT) as BYTE;
        s = s.offset(2 as isize);
        i += 1;
    }
    p = p.offset(2 as isize);
    s = s.offset(1);

    i = 0;
    while i < 2 {
        *p = ((table[*s as usize] as INT) << 4
            | table[*s.offset(1 as isize) as usize] as INT) as BYTE;
        p = p.offset(1);
        s = s.offset(2 as isize);
        i += 1;
    }
    s = s.offset(1);

    i = 0;
    while i < 6 {
        *p = ((table[*s as usize] as INT) << 4
            | table[*s.offset(1 as isize) as usize] as INT) as BYTE;
        p = p.offset(1);
        s = s.offset(2 as isize);
        i += 1;
    }

    return S_OK;
}
unsafe extern "C" fn AVIFILE_GetFileHandlerByExtension(szFile: LPCWSTR, lpclsid: LPCLSID) -> BOOL {
    let mut szRegKey: [CHAR; 25] = [0; 25];
    let mut szValue: [CHAR; 100] = [0; 100];
    let mut szExt: LPWSTR = wcsrchr(szFile, '.' as u16) as LPWSTR;
    let mut len: LONG = ARRAY_SIZE!(szValue) as LONG;

    if szExt.is_null() {
        return (FALSE) as BOOL;
    }

    szExt = szExt.offset(1);

    wsprintfA(
        szRegKey.as_mut_ptr() as LPSTR,
        b"AVIFile\\Extensions\\%.3ls\0".as_ptr() as LPCSTR,
        szExt,
    );
    if RegQueryValueA(
        HKEY_CLASSES_ROOT,
        szRegKey.as_ptr() as LPCSTR,
        szValue.as_mut_ptr() as LPSTR,
        &mut len,
    ) != (ERROR_SUCCESS as i32)
    {
        return (FALSE) as BOOL;
    }

    (AVIFILE_CLSIDFromString(szValue.as_ptr() as LPCSTR, lpclsid) == S_OK) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileInit() {
    OleInitialize(core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileExit() {
    // FIXME("(): stub!\n");
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileOpenA(
    ppfile: *mut PAVIFILE,
    szFile: LPCSTR,
    uMode: UINT,
    lpHandler: LPCLSID,
) -> HRESULT {
    let mut wszFile: LPWSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut len: core::ffi::c_int = 0;

    if ppfile.is_null() || szFile.is_null() {
        return AVIERR_BADPARAM;
    }

    len = MultiByteToWideChar(CP_ACP, 0, szFile, -1, core::ptr::null_mut(), 0);
    if len <= 0 {
        return AVIERR_BADPARAM;
    }

    wszFile = malloc((len as usize * core::mem::size_of::<WCHAR>()) as size_t) as LPWSTR;
    if wszFile.is_null() {
        return AVIERR_MEMORY;
    }

    MultiByteToWideChar(CP_ACP, 0, szFile, -1, wszFile, len);

    hr = AVIFileOpenW(ppfile, wszFile as LPCWSTR, uMode, lpHandler);

    free(wszFile as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileOpenW(
    ppfile: *mut PAVIFILE,
    szFile: LPCWSTR,
    uMode: UINT,
    lpHandler: LPCLSID,
) -> HRESULT {
    let mut ppersist: *mut IPersistFile = core::ptr::null_mut();
    let mut clsidHandler: CLSID = CLSID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT;

    WINE_TRACE!("(%p,%s,0x%X,%s)\n", ppfile, debugstr_w(szFile), uMode, debugstr_guid(lpHandler as *const _GUID));

    if ppfile.is_null() || szFile.is_null() {
        return AVIERR_BADPARAM;
    }

    *ppfile = core::ptr::null_mut();

    if lpHandler.is_null() {
        if AVIFILE_GetFileHandlerByExtension(szFile, &raw mut clsidHandler) == 0 {
            clsidHandler = CLSID_AVIFile;
        }
    } else {
        clsidHandler = *lpHandler;
    }

    hr = CoCreateInstance(
        &raw mut clsidHandler,
        core::ptr::null_mut(),
        CLSCTX_INPROC as DWORD,
        &raw const IID_IAVIFile,
        ppfile as *mut LPVOID,
    );
    if hr < 0 || (*ppfile).is_null() {
        return hr;
    }

    hr = IAVIFile_QueryInterface(
        *ppfile,
        &raw const IID_IPersistFile,
        &raw mut ppersist as *mut LPVOID,
    );
    if hr < 0 || ppersist.is_null() {
        IAVIFile_Release(*ppfile);
        *ppfile = core::ptr::null_mut();
        return hr;
    }

    hr = IPersistFile_Load(ppersist, szFile, uMode);
    IPersistFile_Release(ppersist);
    if hr < 0 {
        IAVIFile_Release(*ppfile);
        *ppfile = core::ptr::null_mut();
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileAddRef(pfile: PAVIFILE) -> ULONG {
    if pfile.is_null() {
        return 0;
    }

    IAVIFile_AddRef(pfile)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileRelease(pfile: PAVIFILE) -> ULONG {
    if pfile.is_null() {
        return 0;
    }

    IAVIFile_Release(pfile)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileInfoA(pfile: PAVIFILE, afi: LPAVIFILEINFOA, size: LONG) -> HRESULT {
    let mut afiw: AVIFILEINFOW = core::mem::zeroed();
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }
    if (size as DWORD as usize) < core::mem::size_of::<AVIFILEINFOA>() {
        return AVIERR_BADSIZE;
    }
    let hres: HRESULT = IAVIFile_Info(
        pfile as *mut IAVIFile,
        core::ptr::addr_of_mut!(afiw),
        core::mem::size_of::<AVIFILEINFOW>() as LONG,
    );
    memcpy(
        afi as *mut ::core::ffi::c_void,
        core::ptr::addr_of!(afiw) as *const ::core::ffi::c_void,
        core::mem::size_of::<AVIFILEINFOA>() - core::mem::size_of::<[CHAR; 64]>(),
    );
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of!(afiw.szFileType) as *const WCHAR as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*afi).szFileType) as LPSTR,
        core::mem::size_of::<[CHAR; 64]>() as ::core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    (*afi).szFileType[core::mem::size_of::<[CHAR; 64]>().wrapping_sub(1 as usize)] =
        0 as CHAR;
    hres
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileInfoW(pfile: PAVIFILE, afiw: LPAVIFILEINFOW, size: LONG) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }
    IAVIFile_Info(pfile, afiw, size)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileGetStream(
    pfile: PAVIFILE,
    avis: *mut PAVISTREAM,
    fccType: DWORD,
    lParam: LONG,
) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }

    IAVIFile_GetStream(pfile, avis, fccType, lParam)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileCreateStreamA(pfile: PAVIFILE, ppavi: *mut PAVISTREAM, psi: LPAVISTREAMINFOA) -> HRESULT {
    let mut psiw: AVISTREAMINFOW = core::mem::zeroed();

    if pfile.is_null() {
        return AVIERR_BADHANDLE as HRESULT;
    }

    memcpy(
        core::ptr::addr_of_mut!(psiw) as *mut core::ffi::c_void,
        psi as *const core::ffi::c_void,
        (core::mem::size_of::<_AVISTREAMINFOA>() as usize)
            .wrapping_mul(0)
            .wrapping_add(core::mem::size_of::<_AVISTREAMINFOA>())
            .wrapping_sub(core::mem::size_of::<[CHAR; 64]>()) as usize,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!((*psi).szName) as *mut CHAR as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!(psiw.szName) as *mut WCHAR as LPWSTR,
        ARRAY_SIZE!(psiw.szName) as core::ffi::c_int,
    );

    IAVIFile_CreateStream(pfile, ppavi, core::ptr::addr_of_mut!(psiw))
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileCreateStreamW(pfile: PAVIFILE, avis: *mut PAVISTREAM, asi: LPAVISTREAMINFOW) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }

    return IAVIFile_CreateStream(pfile, avis, asi);
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileWriteData(pfile: PAVIFILE, fcc: DWORD, lp: LPVOID, size: LONG) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }
    IAVIFile_WriteData(pfile, fcc, lp, size)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileReadData(pfile: PAVIFILE, fcc: DWORD, lp: LPVOID, size: LPLONG) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }
    IAVIFile_ReadData(pfile, fcc, lp, size)
}

#[no_mangle]
pub unsafe extern "system" fn AVIFileEndRecord(pfile: PAVIFILE) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }
    return IAVIFile_EndRecord(pfile);
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamAddRef(pstream: PAVISTREAM) -> ULONG {
    if pstream.is_null() {
        return 0 as ULONG;
    }

    IAVIStream_AddRef(pstream)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamRelease(pstream: PAVISTREAM) -> ULONG {
    if pstream.is_null() {
        return 0;
    }

    IAVIStream_Release(pstream)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamCreate(
    ppavi: *mut PAVISTREAM,
    lParam1: LONG,
    lParam2: LONG,
    pclsidHandler: LPCLSID,
) -> HRESULT {
    let mut hr: HRESULT;

    if ppavi.is_null() {
        return AVIERR_BADPARAM as HRESULT;
    }

    *ppavi = core::ptr::null_mut();
    if pclsidHandler.is_null() {
        return AVIERR_UNSUPPORTED as HRESULT;
    }

    hr = CoCreateInstance(
        pclsidHandler as *const CLSID,
        core::ptr::null_mut(),
        (CLSCTX_INPROC) as DWORD,
        &IID_IAVIStream,
        ppavi as *mut LPVOID,
    );
    if hr < (0) as HRESULT || (*ppavi).is_null() {
        return hr;
    }

    hr = IAVIStream_Create(*ppavi, lParam1, lParam2);
    if hr < (0) as HRESULT {
        IAVIStream_Release(*ppavi);
        *ppavi = core::ptr::null_mut();
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamInfoA(
    pstream: PAVISTREAM,
    asi: LPAVISTREAMINFOA,
    size: LONG,
) -> HRESULT {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();
    let mut hres: HRESULT;
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if (size as DWORD) < core::mem::size_of::<AVISTREAMINFOA>() as DWORD {
        return AVIERR_BADSIZE;
    }
    hres = IAVIStream_Info(
        pstream,
        &mut asiw,
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    );
    memcpy(
        asi as *mut core::ffi::c_void,
        &asiw as *const AVISTREAMINFOW as *const core::ffi::c_void,
        core::mem::size_of::<AVISTREAMINFOW>()
            .wrapping_sub(core::mem::size_of::<[WCHAR; 64]>()),
    );
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(asiw.szName) as *mut WCHAR as LPCWSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!((*asi).szName) as LPSTR,
        core::mem::size_of::<[CHAR; 64]>() as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    (*asi).szName[core::mem::size_of::<[CHAR; 64]>() - 1 as usize] =
        0 as CHAR;
    hres
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamInfoW(pstream: PAVISTREAM, asi: LPAVISTREAMINFOW, size: LONG) -> HRESULT {
    if pstream == core::ptr::null_mut() {
        return AVIERR_BADHANDLE;
    }

    return IAVIStream_Info(pstream, asi, size);
}
#[no_mangle]
pub unsafe extern "system" fn AVIStreamFindSample(pstream: PAVISTREAM, pos: LONG, flags: LONG) -> LONG {
    if pstream == core::ptr::null_mut() {
        return -1;
    }

    IAVIStream_FindSample(pstream, pos, flags)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamReadFormat(
    pstream: PAVISTREAM,
    pos: LONG,
    format: LPVOID,
    formatsize: LPLONG,
) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    IAVIStream_ReadFormat(pstream, pos, format, formatsize)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamSetFormat(
    pstream: PAVISTREAM,
    pos: LONG,
    format: LPVOID,
    formatsize: LONG,
) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    IAVIStream_SetFormat(pstream, pos, format, formatsize)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamRead(
    pstream: PAVISTREAM,
    start: LONG,
    samples: LONG,
    buffer: LPVOID,
    buffersize: LONG,
    bytesread: LPLONG,
    samplesread: LPLONG,
) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    return IAVIStream_Read(
        pstream,
        start,
        samples,
        buffer,
        buffersize,
        bytesread,
        samplesread,
    );
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamWrite(
    pstream: PAVISTREAM,
    start: LONG,
    samples: LONG,
    buffer: LPVOID,
    buffersize: LONG,
    flags: DWORD,
    sampwritten: LPLONG,
    byteswritten: LPLONG,
) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    IAVIStream_Write(
        pstream,
        start,
        samples,
        buffer,
        buffersize,
        flags,
        sampwritten,
        byteswritten,
    )
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamReadData(pstream: PAVISTREAM, fcc: DWORD, lp: LPVOID, lpread: LPLONG) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }
    IAVIStream_ReadData(pstream, fcc, lp, lpread)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamWriteData(pstream: PAVISTREAM, fcc: DWORD, lp: LPVOID, size: LONG) -> HRESULT {
    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    IAVIStream_WriteData(pstream, fcc, lp, size)
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamGetFrameOpen(
    pstream: PAVISTREAM,
    lpbiWanted: LPBITMAPINFOHEADER,
) -> PGETFRAME {
    let mut pg: PGETFRAME = core::ptr::null_mut();

    if (IAVIStream_QueryInterface(pstream, &raw const IID_IGetFrame, &raw mut pg as *mut LPVOID) < 0) || pg.is_null() {
        pg = AVIFILE_CreateGetFrame(pstream);
        if pg.is_null() {
            return core::ptr::null_mut();
        }
    }

    if IGetFrame_SetFormat(pg, lpbiWanted, core::ptr::null_mut(), 0, 0, -1, -1) < 0 {
        IGetFrame_Release(pg);
        return core::ptr::null_mut();
    }

    pg
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamGetFrame(pg: PGETFRAME, pos: LONG) -> LPVOID {
    if pg == core::ptr::null_mut() {
        return core::ptr::null_mut();
    }

    return IGetFrame_GetFrame(pg, pos);
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamGetFrameClose(pg: PGETFRAME) -> HRESULT {
    if !pg.is_null() {
        return IGetFrame_Release(pg);
    }
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn AVIMakeCompressedStream(
    ppsCompressed: *mut PAVISTREAM,
    psSource: PAVISTREAM,
    aco: LPAVICOMPRESSOPTIONS,
    pclsidHandler: LPCLSID,
) -> HRESULT {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();
    let mut szRegKey: [CHAR; 25] = [0; 25];
    let mut szValue: [CHAR; 100] = [0; 100];
    let mut clsidHandler: CLSID = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut size: LONG = core::mem::size_of::<[CHAR; 100]>() as LONG;

    if ppsCompressed.is_null() {
        return AVIERR_BADPARAM;
    }
    if psSource.is_null() {
        return AVIERR_BADHANDLE;
    }

    *ppsCompressed = core::ptr::null_mut();

    if pclsidHandler.is_null() {
        hr = IAVIStream_Info(psSource, &raw mut asiw, core::mem::size_of::<AVISTREAMINFOW>() as LONG);
        if hr < 0 {
            return hr;
        }

        wsprintfA(
            &raw mut szRegKey as LPSTR,
            b"AVIFile\\Compressors\\%4.4s\0".as_ptr() as LPCSTR,
            &raw mut asiw.fccType as *mut CHAR,
        );
        if RegQueryValueA(
            HKEY_CLASSES_ROOT,
            &raw mut szRegKey as *mut CHAR as LPCSTR,
            &raw mut szValue as LPSTR,
            &raw mut size,
        ) != (ERROR_SUCCESS as i32)
        {
            return AVIERR_UNSUPPORTED;
        }
        if AVIFILE_CLSIDFromString(
            &raw mut szValue as *mut CHAR as LPCSTR,
            &raw mut clsidHandler,
        ) != S_OK
        {
            return AVIERR_UNSUPPORTED;
        }
    } else {
        clsidHandler = *pclsidHandler;
    }

    hr = CoCreateInstance(
        &raw mut clsidHandler,
        core::ptr::null_mut(),
        CLSCTX_INPROC as DWORD,
        &raw const IID_IAVIStream,
        ppsCompressed as *mut LPVOID,
    );
    if hr < 0 || (*ppsCompressed).is_null() {
        return hr;
    }

    hr = IAVIStream_Create(*ppsCompressed, psSource as LPARAM, aco as LPARAM);
    if hr < 0 {
        IAVIStream_Release(*ppsCompressed);
        *ppsCompressed = core::ptr::null_mut();
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn AVIMakeFileFromStreams(
    ppfile: *mut PAVIFILE,
    nStreams: ::core::ffi::c_int,
    ppStreams: *mut PAVISTREAM,
) -> HRESULT {
    if nStreams < 0 || ppfile.is_null() || ppStreams.is_null() {
        return AVIERR_BADPARAM;
    }
    *ppfile = AVIFILE_CreateAVITempFile(nStreams, ppStreams);
    if (*ppfile).is_null() {
        return AVIERR_MEMORY;
    }
    return AVIERR_OK as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamOpenFromFileA(
    ppavi: *mut PAVISTREAM,
    szFile: LPCSTR,
    fccType: DWORD,
    lParam: LONG,
    mode: UINT,
    pclsidHandler: LPCLSID,
) -> HRESULT {
    let mut pfile: PAVIFILE = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ppavi.is_null() || szFile.is_null() {
        return AVIERR_BADPARAM;
    }

    *ppavi = core::ptr::null_mut();

    hr = AVIFileOpenA(core::ptr::addr_of_mut!(pfile), szFile, mode, pclsidHandler);
    if hr < 0 || pfile.is_null() {
        return hr;
    }

    hr = IAVIFile_GetStream(pfile, ppavi, fccType, lParam);
    IAVIFile_Release(pfile);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamOpenFromFileW(
    ppavi: *mut PAVISTREAM,
    szFile: LPCWSTR,
    fccType: DWORD,
    lParam: LONG,
    mode: UINT,
    pclsidHandler: LPCLSID,
) -> HRESULT {
    let mut pfile: PAVIFILE = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("(%p,%s,'%4.4s',%ld,0x%X,%s)\n", ppavi, debugstr_w(szFile as *const WCHAR), &mut fccType as *mut DWORD as *mut ::core::ffi::c_char, lParam, mode, debugstr_guid(pclsidHandler as *const _GUID));

    if ppavi.is_null() || szFile.is_null() {
        return AVIERR_BADPARAM;
    }

    *ppavi = core::ptr::null_mut();

    hr = AVIFileOpenW(&mut pfile, szFile, mode, pclsidHandler);
    if hr < 0 || pfile.is_null() {
        return hr;
    }

    hr = IAVIFile_GetStream(pfile, ppavi, fccType, lParam);
    IAVIFile_Release(pfile);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamBeginStreaming(pavi: PAVISTREAM, lStart: LONG, lEnd: LONG, lRate: LONG) -> LONG {
    let mut pstream: *mut IAVIStreaming = core::ptr::null_mut();
    let mut hr: HRESULT;

    if pavi.is_null() {
        return AVIERR_BADHANDLE;
    }

    hr = IAVIStream_QueryInterface(pavi, &raw const IID_IAVIStreaming, &raw mut pstream as *mut LPVOID);
    if hr >= 0 && !pstream.is_null() {
        hr = IAVIStreaming_Begin(pstream, lStart, lEnd, lRate);
        IAVIStreaming_Release(pstream);
    } else {
        hr = (AVIERR_OK) as HRESULT;
    }

    hr as LONG
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamEndStreaming(pavi: PAVISTREAM) -> LONG {
    let mut pstream: *mut IAVIStreaming = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IAVIStream_QueryInterface(
        pavi,
        &IID_IAVIStreaming,
        core::ptr::addr_of_mut!(pstream) as *mut LPVOID,
    );
    if (hr >= 0) && !pstream.is_null() {
        IAVIStreaming_End(pstream);
        IAVIStreaming_Release(pstream);
    }

    return (AVIERR_OK) as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamStart(pstream: PAVISTREAM) -> LONG {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();

    if pstream.is_null() {
        return 0;
    }

    if IAVIStream_Info(pstream, &raw mut asiw, core::mem::size_of::<AVISTREAMINFOW>() as LONG) < 0 {
        return 0;
    }

    asiw.dwStart as LONG
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamLength(pstream: PAVISTREAM) -> LONG {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();

    if pstream.is_null() {
        return 0;
    }

    if IAVIStream_Info(pstream, &mut asiw, core::mem::size_of::<AVISTREAMINFOW>() as LONG) < 0 {
        return 0;
    }

    asiw.dwLength as LONG
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamSampleToTime(pstream: PAVISTREAM, mut lSample: LONG) -> LONG {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();
    let mut time: LONG;

    if pstream.is_null() {
        return -(1) as LONG;
    }

    if (IAVIStream_Info(pstream, &mut asiw, core::mem::size_of::<AVISTREAMINFOW>() as LONG))
        < (0) as HRESULT
    {
        return -(1) as LONG;
    }
    if asiw.dwRate == (0) as DWORD {
        return -(1) as LONG;
    }

    if (lSample as DWORD) < asiw.dwStart {
        lSample = asiw.dwStart as LONG;
    }
    if (lSample as DWORD) > asiw.dwStart.wrapping_add(asiw.dwLength) {
        lSample = asiw.dwStart.wrapping_add(asiw.dwLength) as LONG;
    }

    if asiw.dwRate / asiw.dwScale < (1000) as DWORD {
        time = (((lSample as f32) * (asiw.dwScale as f32) * ((1000) as f32))
            / (asiw.dwRate as f32)) as LONG;
    } else {
        time = ((((lSample as f32) * (asiw.dwScale as f32) * ((1000) as f32))
            + (asiw.dwRate.wrapping_sub((1) as DWORD) as f32))
            / (asiw.dwRate as f32)) as LONG;
    }

    return time;
}

#[no_mangle]
pub unsafe extern "system" fn AVIStreamTimeToSample(pstream: PAVISTREAM, lTime: LONG) -> LONG {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();
    let mut sample: ULONG;

    if pstream.is_null() || lTime < 0 {
        return -1;
    }

    if IAVIStream_Info(
        pstream,
        &mut asiw,
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    ) < 0
    {
        return -1;
    }
    if asiw.dwScale == 0 {
        return -1;
    }

    if asiw.dwRate.wrapping_div(asiw.dwScale) < 1000 {
        sample = (((asiw.dwRate as f32) * (lTime as f32))
            / (asiw.dwScale.wrapping_mul(1000) as f32)) as LONG as ULONG;
    } else {
        sample = (((asiw.dwRate as f32) * (lTime as f32)
            + (asiw
                .dwScale
                .wrapping_mul(1000)
                .wrapping_sub(1) as f32))
            / (asiw.dwScale.wrapping_mul(1000) as f32)) as LONG as ULONG;
    }

    /* limit to stream bounds */
    if sample < asiw.dwStart {
        sample = asiw.dwStart;
    }
    if sample > asiw.dwStart.wrapping_add(asiw.dwLength) {
        sample = asiw.dwStart.wrapping_add(asiw.dwLength);
    }

    return sample as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn AVIBuildFilterA(szFilter: LPSTR, cbFilter: LONG, fSaving: BOOL) -> HRESULT {
    let mut wszFilter: LPWSTR;
    let mut hr: HRESULT;

    if szFilter.is_null() {
        return AVIERR_BADPARAM;
    }
    if cbFilter < 2 as LONG {
        return AVIERR_BADSIZE;
    }

    *szFilter.offset(0 as isize) = 0 as CHAR;
    *szFilter.offset(1 as isize) = 0 as CHAR;

    wszFilter = malloc((cbFilter as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    if wszFilter.is_null() {
        return AVIERR_MEMORY;
    }

    hr = AVIBuildFilterW(wszFilter, cbFilter, fSaving);
    if hr >= 0 as HRESULT {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            wszFilter as LPCWSTR,
            cbFilter as core::ffi::c_int,
            szFilter,
            cbFilter as core::ffi::c_int,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    free(wszFilter as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn AVIBuildFilterW(mut szFilter: LPWSTR, mut cbFilter: LONG, fSaving: BOOL) -> HRESULT {
    static all_files: [u16; 5] = [0x002Au16, 0x002E, 0x002A, 0x0000, 0x0000];

    let mut lp: *mut AVIFilter = core::ptr::null_mut();
    let mut szAllFiles: [WCHAR; 40] = [0; 40];
    let mut szFileExt: [WCHAR; 10] = [0; 10];
    let mut szValue: [WCHAR; 128] = [0; 128];
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut n: DWORD = 0;
    let mut i: DWORD = 0;
    let mut size: LONG = 0;
    let mut count: DWORD = 0;

    if szFilter.is_null() {
        return AVIERR_BADPARAM;
    }
    if cbFilter < 2 {
        return AVIERR_BADSIZE;
    }

    lp = calloc((MAX_FILTERS as size_t) as _, (core::mem::size_of::<AVIFilter>() as size_t) as _) as *mut AVIFilter;
    if lp.is_null() {
        return AVIERR_MEMORY;
    }

    if RegOpenKeyW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_C2792E340511.as_ptr(), &mut hKey) != (ERROR_SUCCESS as LSTATUS) {
        free(lp as *mut core::ffi::c_void);
        return AVIERR_ERROR;
    }
    n = 0;
    while RegEnumKeyW(hKey, n, szFileExt.as_mut_ptr(), ARRAY_SIZE!(szFileExt) as DWORD) == (ERROR_SUCCESS as LSTATUS) {
        let mut clsidW: [WCHAR; 40] = [0; 40];

        size = core::mem::size_of_val(&clsidW) as LONG;
        if RegQueryValueW(hKey, szFileExt.as_ptr(), clsidW.as_mut_ptr(), &mut size) != (ERROR_SUCCESS as LSTATUS) {
            break;
        }

        i = 1;
        while i <= count {
            if lstrcmpW((*lp.offset(i as isize)).szClsid.as_ptr(), clsidW.as_ptr()) == 0 {
                break;
            }
            i += 1;
        }

        if i == count + 1 {
            if count >= (MAX_FILTERS as DWORD) {
                ERR!(b": More than %d filters found! Adjust MAX_FILTERS in dlls/avifil32/api.c\n\0".as_ptr() as *const core::ffi::c_char, MAX_FILTERS);
                break;
            }

            lstrcpyW((*lp.offset(i as isize)).szClsid.as_mut_ptr(), clsidW.as_ptr());

            count += 1;
        }

        wsprintfW(szValue.as_mut_ptr(), RUSTCONV_WSTR_E077DE4AE18C.as_ptr(), szFileExt.as_mut_ptr());
        if (*lp.offset(i as isize)).szExtensions[0 as usize] == 0 {
            lstrcatW((*lp.offset(i as isize)).szExtensions.as_mut_ptr(), szValue.as_ptr().add(1 as usize));
        } else {
            lstrcatW((*lp.offset(i as isize)).szExtensions.as_mut_ptr(), szValue.as_ptr());
        }

        if (*lp.offset(0 as isize)).szExtensions[0 as usize] == 0 {
            lstrcatW((*lp.offset(0 as isize)).szExtensions.as_mut_ptr(), szValue.as_ptr().add(1 as usize));
        } else {
            lstrcatW((*lp.offset(0 as isize)).szExtensions.as_mut_ptr(), szValue.as_ptr());
        }

        n += 1;
    }
    RegCloseKey(hKey);

    if RegOpenKeyW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_AFF3436D7481.as_ptr(), &mut hKey) != (ERROR_SUCCESS as LSTATUS) {
        free(lp as *mut core::ffi::c_void);
        return AVIERR_ERROR;
    }
    n = 0;
    while n <= count {
        if n != 0 {
            size = core::mem::size_of_val(&szValue) as LONG;
            if RegQueryValueW(hKey, (*lp.offset(n as isize)).szClsid.as_ptr(), szValue.as_mut_ptr(), &mut size) == (ERROR_SUCCESS as LSTATUS) {
                size = lstrlenW(szValue.as_ptr()) as LONG;
                lstrcpynW(szFilter, szValue.as_ptr(), cbFilter as core::ffi::c_int);
            }
        } else {
            size = LoadStringW(AVIFILE_hModule as HINSTANCE, IDS_ALLMULTIMEDIA as UINT, szFilter, cbFilter as core::ffi::c_int) as LONG;
        }

        size += 1;
        if cbFilter < size + (lstrlenW((*lp.offset(n as isize)).szExtensions.as_ptr()) as LONG) + (2 as LONG) {
            *szFilter.offset(0 as isize) = 0 as WCHAR;
            *szFilter.offset(1 as isize) = 0 as WCHAR;
            free(lp as *mut core::ffi::c_void);
            RegCloseKey(hKey);
            return AVIERR_BUFFERTOOSMALL;
        }
        cbFilter -= size;
        szFilter = szFilter.offset(size as isize);

        lstrcpynW(szFilter, (*lp.offset(n as isize)).szExtensions.as_ptr(), cbFilter as core::ffi::c_int);
        size = (lstrlenW((*lp.offset(n as isize)).szExtensions.as_ptr()) + (1 as core::ffi::c_int)) as LONG;
        cbFilter -= size;
        szFilter = szFilter.offset(size as isize);
        n += 1;
    }

    RegCloseKey(hKey);
    free(lp as *mut core::ffi::c_void);

    size = (LoadStringW(AVIFILE_hModule as HINSTANCE, IDS_ALLFILES as UINT, szAllFiles.as_mut_ptr(),
        (ARRAY_SIZE!(szAllFiles) - ARRAY_SIZE!(all_files)) as core::ffi::c_int) + (1 as core::ffi::c_int)) as LONG;
    memcpy(
        szAllFiles.as_mut_ptr().offset(size as isize) as *mut core::ffi::c_void,
        all_files.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of_val(&all_files) as size_t,
    );
    size += ARRAY_SIZE!(all_files) as LONG;

    if cbFilter > size {
        memcpy(
            szFilter as *mut core::ffi::c_void,
            szAllFiles.as_ptr() as *const core::ffi::c_void,
            (size as size_t) * (core::mem::size_of_val(&szAllFiles[0 as usize]) as size_t),
        );
        return AVIERR_OK;
    } else {
        *szFilter.offset(0 as isize) = 0 as WCHAR;
        return AVIERR_BUFFERTOOSMALL;
    }
}
unsafe extern "C" fn AVISaveOptionsFmtChoose(hWnd: HWND) -> BOOL {
    let pOptions: LPAVICOMPRESSOPTIONS = *SaveOpts.ppOptions.offset(SaveOpts.nCurrent as isize);
    let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();

    if pOptions.is_null() || (*SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize)).is_null() {
        ERR!(b": bad state!\n\0".as_ptr() as PCHAR);
        return FALSE as BOOL;
    }

    if (AVIStreamInfoW(
        *SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize),
        &raw mut sInfo,
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    )) < (0 as HRESULT)
    {
        ERR!(b": AVIStreamInfoW failed!\n\0".as_ptr() as PCHAR);
        return FALSE as BOOL;
    }

    if sInfo.fccType == streamtypeVIDEO {
        let mut cv: COMPVARS = core::mem::zeroed();
        let mut ret: BOOL = 0;

        memset(
            &raw mut cv as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<COMPVARS>() as size_t,
        );

        if ((*pOptions).dwFlags & (AVICOMPRESSF_VALID as DWORD)) == (0 as DWORD) {
            memset(
                pOptions as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<AVICOMPRESSOPTIONS>() as size_t,
            );
            (*pOptions).fccType = streamtypeVIDEO;
            (*pOptions).fccHandler = comptypeDIB;
            (*pOptions).dwQuality = ICQUALITY_DEFAULT as DWORD;
        }

        cv.cbSize = core::mem::size_of::<COMPVARS>() as LONG;
        cv.dwFlags = ICMF_COMPVARS_VALID as DWORD;
        cv.fccHandler = (*pOptions).fccHandler;
        cv.lQ = (*pOptions).dwQuality as LONG;
        cv.lpState = (*pOptions).lpParms;
        cv.cbState = (*pOptions).cbParms as LONG;
        if (*pOptions).dwFlags & (AVICOMPRESSF_KEYFRAMES as DWORD) != 0 {
            cv.lKey = (*pOptions).dwKeyFrameEvery as LONG;
        } else {
            cv.lKey = 0 as LONG;
        }
        if (*pOptions).dwFlags & (AVICOMPRESSF_DATARATE as DWORD) != 0 {
            cv.lDataRate = ((*pOptions).dwBytesPerSecond / (1024 as DWORD)) as LONG;
        } else {
            cv.lDataRate = 0 as LONG;
        }

        ret = ICCompressorChoose(
            hWnd,
            SaveOpts.uFlags,
            core::ptr::null_mut(),
            *SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize) as LPVOID,
            &raw mut cv,
            core::ptr::null_mut(),
        );

        if ret != 0 {
            (*pOptions).fccHandler = cv.fccHandler;
            (*pOptions).lpParms = cv.lpState;
            (*pOptions).cbParms = cv.cbState as DWORD;
            (*pOptions).dwQuality = cv.lQ as DWORD;
            if cv.lKey != (0 as LONG) {
                (*pOptions).dwKeyFrameEvery = cv.lKey as DWORD;
                (*pOptions).dwFlags |= AVICOMPRESSF_KEYFRAMES as DWORD;
            } else {
                (*pOptions).dwFlags &= !(AVICOMPRESSF_KEYFRAMES as DWORD);
            }
            if cv.lDataRate != (0 as LONG) {
                (*pOptions).dwBytesPerSecond = (cv.lDataRate * (1024 as LONG)) as DWORD;
                (*pOptions).dwFlags |= AVICOMPRESSF_DATARATE as DWORD;
            } else {
                (*pOptions).dwFlags &= !(AVICOMPRESSF_DATARATE as DWORD);
            }
            (*pOptions).dwFlags |= AVICOMPRESSF_VALID as DWORD;
        }
        ICCompressorFree(&raw mut cv);

        return ret;
    } else if sInfo.fccType == streamtypeAUDIO {
        let mut afmtc: ACMFORMATCHOOSEW = core::mem::zeroed();
        let mut ret_0: MMRESULT = 0;
        let mut size: LONG = 0;

        memset(
            &raw mut afmtc as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<ACMFORMATCHOOSEW>() as size_t,
        );
        afmtc.cbStruct = core::mem::size_of::<ACMFORMATCHOOSEW>() as DWORD;
        afmtc.fdwStyle = 0 as DWORD;
        afmtc.hwndOwner = hWnd;

        acmMetrics(
            core::ptr::null_mut(),
            ACM_METRIC_MAX_SIZE_FORMAT as UINT,
            &raw mut size as LPVOID,
        );
        if ((*pOptions).cbFormat == (0 as DWORD) || (*pOptions).lpFormat.is_null())
            && size != (0 as LONG)
        {
            (*pOptions).lpFormat = malloc(size as size_t) as LPVOID;
            if (*pOptions).lpFormat.is_null() {
                return FALSE as BOOL;
            }
            (*pOptions).cbFormat = size as DWORD;
        } else if (*pOptions).cbFormat < (size as DWORD) {
            let new_buffer: *mut core::ffi::c_void = realloc(
                (*pOptions).lpFormat as *mut core::ffi::c_void,
                size as size_t,
            );
            if new_buffer.is_null() {
                return FALSE as BOOL;
            }
            (*pOptions).lpFormat = new_buffer as LPVOID;
            (*pOptions).cbFormat = size as DWORD;
        }
        afmtc.pwfx = (*pOptions).lpFormat as PWAVEFORMATEX;
        afmtc.cbwfx = (*pOptions).cbFormat;

        size = 0 as LONG;
        AVIStreamFormatSize(
            *SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize),
            sInfo.dwStart as LONG,
            &raw mut size,
        );
        if size < (core::mem::size_of::<PCMWAVEFORMAT>() as LONG) {
            size = core::mem::size_of::<PCMWAVEFORMAT>() as LONG;
        }
        afmtc.pwfxEnum = malloc(size as size_t) as LPWAVEFORMATEX;
        if !afmtc.pwfxEnum.is_null() {
            AVIStreamReadFormat(
                *SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize),
                sInfo.dwStart as LONG,
                afmtc.pwfxEnum as LPVOID,
                &raw mut size,
            );
            afmtc.fdwEnum = ACM_FORMATENUMF_CONVERT as DWORD;
        }

        ret_0 = acmFormatChooseW(&raw mut afmtc);
        if (ret_0 as core::ffi::c_ulong) == (S_OK as core::ffi::c_ulong) {
            (*pOptions).dwFlags |= AVICOMPRESSF_VALID as DWORD;
        }

        free(afmtc.pwfxEnum as *mut core::ffi::c_void);
        return ((ret_0 as core::ffi::c_ulong) == (S_OK as core::ffi::c_ulong))
            as core::ffi::c_int;
    } else {
        ERR!(b": unknown streamtype 0x%08lX\n\0".as_ptr() as PCHAR, sInfo.fccType);
        return FALSE as BOOL;
    }
}
unsafe extern "C" fn AVISaveOptionsUpdate(hWnd: HWND) {
    let mut szFormat: [WCHAR; 128] = [0; 128];
    let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();
    let mut lpFormat: LPVOID;
    let mut size: LONG;

    SaveOpts.nCurrent = SendDlgItemMessageW(hWnd, (IDC_STREAM as i32), CB_GETCURSEL, 0, 0) as INT;
    if SaveOpts.nCurrent < 0 {
        return;
    }

    if AVIStreamInfoW(*SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize), &raw mut sInfo, core::mem::size_of::<AVISTREAMINFOW>() as LONG) < 0 {
        return;
    }

    size = 0;
    AVIStreamFormatSize(*SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize), sInfo.dwStart, &raw mut size);
    if size > 0 {
        szFormat[0] = 0;

        /* read format to build format description string */
        lpFormat = malloc(size as size_t) as LPVOID;
        if !lpFormat.is_null() {
            if AVIStreamReadFormat(*SaveOpts.ppavis.offset(SaveOpts.nCurrent as isize), sInfo.dwStart as LONG, lpFormat, &raw mut size) >= 0 {
                if sInfo.fccType == streamtypeVIDEO {
                    let lpbi: LPBITMAPINFOHEADER = lpFormat as LPBITMAPINFOHEADER;
                    let mut icinfo: ICINFO = core::mem::zeroed();

                    wsprintfW(&raw mut szFormat as LPWSTR, RUSTCONV_WSTR_B892941963C4.as_ptr(), (*lpbi).biWidth,
                        (*lpbi).biHeight, (*lpbi).biBitCount as core::ffi::c_int);

                    if (*lpbi).biCompression != BI_RGB {
                        let mut hic: HIC = core::ptr::null_mut();

                        hic = ICLocate(ICTYPE_VIDEO, sInfo.fccHandler, (lpFormat).cast(), core::ptr::null_mut(), (ICMODE_DECOMPRESS) as WORD);
                        if !hic.is_null() {
                            if ICGetInfo(hic, &raw mut icinfo, core::mem::size_of::<ICINFO>() as DWORD) == S_OK {
                                lstrcatW(&raw mut szFormat as LPWSTR, &raw mut icinfo.szDescription as *mut WCHAR as LPCWSTR);
                            }
                            ICClose(hic);
                        }
                    } else {
                        LoadStringW(AVIFILE_hModule as HINSTANCE, IDS_UNCOMPRESSED,
                            &raw mut icinfo.szDescription as LPWSTR,
                            ARRAY_SIZE!(icinfo.szDescription) as core::ffi::c_int);
                        lstrcatW(&raw mut szFormat as LPWSTR, &raw mut icinfo.szDescription as *mut WCHAR as LPCWSTR);
                    }
                } else if sInfo.fccType == streamtypeAUDIO {
                    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();
                    let mut afd: ACMFORMATDETAILSW = core::mem::zeroed();

                    memset(&raw mut aftd as *mut core::ffi::c_void, 0, core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t);
                    memset(&raw mut afd as *mut core::ffi::c_void, 0, core::mem::size_of::<ACMFORMATDETAILSW>() as size_t);

                    aftd.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
                    afd.dwFormatTag = (*(lpFormat as PWAVEFORMATEX)).wFormatTag as DWORD;
                    aftd.dwFormatTag = afd.dwFormatTag;
                    afd.cbwfx = size as DWORD;
                    aftd.cbFormatSize = afd.cbwfx;

                    afd.cbStruct = core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
                    afd.pwfx = lpFormat as PWAVEFORMATEX;

                    if acmFormatTagDetailsW(core::ptr::null_mut(), &raw mut aftd, ACM_FORMATTAGDETAILSF_FORMATTAG) == S_OK {
                        if acmFormatDetailsW(core::ptr::null_mut(), &raw mut afd, ACM_FORMATDETAILSF_FORMAT) == S_OK {
                            wsprintfW(&raw mut szFormat as LPWSTR, RUSTCONV_WSTR_447438009695.as_ptr(), &raw mut afd.szFormat as *mut WCHAR, &raw mut aftd.szFormatTag as *mut WCHAR);
                        }
                    }
                }
            }
            free(lpFormat);
        }

        /* set text for format description */
        SetDlgItemTextW(hWnd, (IDC_FORMATTEXT as i32), &raw mut szFormat as *mut WCHAR as LPCWSTR);

        /* Disable option button for unsupported streamtypes */
        if sInfo.fccType == streamtypeVIDEO || sInfo.fccType == streamtypeAUDIO {
            EnableWindow(GetDlgItem(hWnd, (IDC_OPTIONS as i32)), (TRUE) as BOOL);
        } else {
            EnableWindow(GetDlgItem(hWnd, (IDC_OPTIONS as i32)), (FALSE) as BOOL);
        }
    }
}

unsafe extern "system" fn AVISaveOptionsDlgProc(hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut dwInterleave: DWORD = 0;
    let mut bIsInterleaved: BOOL = 0;
    let mut n: INT = 0;
    match uMsg {
        WM_INITDIALOG => {
            SaveOpts.nCurrent = 0 as INT;
            if SaveOpts.nStreams == 1 as INT {
                EndDialog(hWnd, AVISaveOptionsFmtChoose(hWnd) as INT_PTR);
                return TRUE as INT_PTR;
            }

            n = 0 as INT;
            while n < SaveOpts.nStreams {
                let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();
                AVIStreamInfoW(
                    *SaveOpts.ppavis.offset(n as isize),
                    &raw mut sInfo,
                    core::mem::size_of::<AVISTREAMINFOW>() as LONG,
                );
                SendDlgItemMessageW(
                    hWnd,
                    IDC_STREAM as INT,
                    CB_ADDSTRING as UINT,
                    0 as WPARAM,
                    sInfo.szName.as_mut_ptr() as LPARAM,
                );
                n += 1;
            }

            SendDlgItemMessageW(
                hWnd,
                IDC_STREAM as INT,
                CB_SETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            );
            SendMessageW(
                hWnd,
                WM_COMMAND as UINT,
                MAKELONG!(IDC_STREAM, CBN_SELCHANGE) as WPARAM,
                hWnd as LPARAM,
            );

            if !(*SaveOpts.ppOptions.offset(0 as isize)).is_null()
                && ((**SaveOpts.ppOptions.offset(0 as isize)).dwFlags
                    & (AVICOMPRESSF_VALID as DWORD))
                    != 0
            {
                bIsInterleaved = ((**SaveOpts.ppOptions.offset(0 as isize)).dwFlags
                    & (AVICOMPRESSF_INTERLEAVE as DWORD)) as BOOL;
                dwInterleave = (**SaveOpts.ppOptions.offset(0 as isize))
                    .dwInterleaveEvery;
            } else {
                bIsInterleaved = TRUE as BOOL;
                dwInterleave = 0 as DWORD;
            }
            CheckDlgButton(hWnd, IDC_INTERLEAVE as INT, bIsInterleaved as UINT);
            SetDlgItemInt(
                hWnd,
                IDC_INTERLEAVEEVERY as INT,
                dwInterleave as UINT,
                FALSE as BOOL,
            );
            EnableWindow(
                GetDlgItem(hWnd, IDC_INTERLEAVEEVERY as INT),
                bIsInterleaved,
            );
        }
        WM_COMMAND => {
            match (LOWORD!(wParam) as INT) as u32 {
                IDOK => {
                    dwInterleave = GetDlgItemInt(
                        hWnd,
                        IDC_INTERLEAVEEVERY as INT,
                        core::ptr::null_mut::<BOOL>(),
                        0 as BOOL,
                    ) as DWORD;
                    bIsInterleaved = IsDlgButtonChecked(hWnd, IDC_INTERLEAVE as INT) as BOOL;
                    n = 0 as INT;
                    while n < SaveOpts.nStreams {
                        if !(*SaveOpts.ppOptions.offset(n as isize)).is_null() {
                            if bIsInterleaved != 0 {
                                (**SaveOpts.ppOptions.offset(n as isize)).dwFlags |=
                                    AVICOMPRESSF_INTERLEAVE as DWORD;
                                (**SaveOpts.ppOptions.offset(n as isize)).dwInterleaveEvery =
                                    dwInterleave;
                            } else {
                                (**SaveOpts.ppOptions.offset(n as isize)).dwFlags &=
                                    !(AVICOMPRESSF_INTERLEAVE as DWORD);
                            }
                        }
                        n += 1;
                    }
                    EndDialog(
                        hWnd,
                        ((LOWORD!(wParam) as INT) == IDOK as INT) as INT_PTR,
                    );
                }
                IDCANCEL => {
                    EndDialog(
                        hWnd,
                        ((LOWORD!(wParam) as INT) == IDOK as INT) as INT_PTR,
                    );
                }
                IDC_INTERLEAVE => {
                    EnableWindow(
                        GetDlgItem(hWnd, IDC_INTERLEAVEEVERY as INT),
                        IsDlgButtonChecked(hWnd, IDC_INTERLEAVE as INT) as BOOL,
                    );
                }
                IDC_STREAM => {
                    if (HIWORD!(wParam) as INT) == CBN_SELCHANGE as INT {
                        AVISaveOptionsUpdate(hWnd);
                    }
                }
                IDC_OPTIONS => {
                    AVISaveOptionsFmtChoose(hWnd);
                }
                _ => {}
            }
            return TRUE as INT_PTR;
        }
        _ => {}
    }

    return FALSE as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn AVISaveOptions(
    hWnd: HWND,
    uFlags: UINT,
    nStreams: INT,
    ppavi: *mut PAVISTREAM,
    ppOptions: *mut LPAVICOMPRESSOPTIONS,
) -> BOOL {
    let mut pSavedOptions: LPAVICOMPRESSOPTIONS = core::ptr::null_mut();
    let mut ret: INT = 0;
    let mut n: INT = 0;

    if nStreams <= 0 || ppavi.is_null() || ppOptions.is_null() {
        return AVIERR_BADPARAM as BOOL;
    }

    if nStreams > 1 {
        pSavedOptions = malloc(
            (nStreams as size_t).wrapping_mul(core::mem::size_of::<AVICOMPRESSOPTIONS>() as size_t),
        ) as LPAVICOMPRESSOPTIONS;
        if pSavedOptions.is_null() {
            return FALSE as BOOL;
        }

        n = 0 as INT;
        while n < nStreams {
            if !(*ppOptions.offset(n as isize)).is_null() {
                memcpy(
                    pSavedOptions.offset(n as isize) as *mut core::ffi::c_void,
                    *ppOptions.offset(n as isize) as *const core::ffi::c_void,
                    core::mem::size_of::<AVICOMPRESSOPTIONS>() as size_t,
                );
            }
            n += 1;
        }
    }

    SaveOpts.uFlags = uFlags;
    SaveOpts.nStreams = nStreams;
    SaveOpts.ppavis = ppavi;
    SaveOpts.ppOptions = ppOptions;

    ret = DialogBoxW(
        AVIFILE_hModule,
        MAKEINTRESOURCEW!(IDD_SAVEOPTIONS),
        hWnd,
        AVISaveOptionsDlgProc,
    ) as INT;

    if ret == -1 {
        ret = FALSE as INT;
    }

    if !pSavedOptions.is_null() {
        if ret == FALSE as INT {
            n = 0 as INT;
            while n < nStreams {
                if !(*ppOptions.offset(n as isize)).is_null() {
                    memcpy(
                        *ppOptions.offset(n as isize) as *mut core::ffi::c_void,
                        pSavedOptions.offset(n as isize) as *const core::ffi::c_void,
                        core::mem::size_of::<AVICOMPRESSOPTIONS>() as size_t,
                    );
                }
                n += 1;
            }
        }
        free(pSavedOptions as *mut core::ffi::c_void);
    }

    ret as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn AVISaveOptionsFree(
    mut nStreams: INT,
    mut ppOptions: *mut LPAVICOMPRESSOPTIONS,
) -> HRESULT {
    if nStreams < 0 || ppOptions.is_null() {
        return AVIERR_BADPARAM;
    }
    nStreams -= 1;
    while nStreams >= 0 {
        if !(*ppOptions.offset(nStreams as isize)).is_null() {
            (**ppOptions.offset(nStreams as isize)).dwFlags &= !AVICOMPRESSF_VALID as DWORD;
            if !(**ppOptions.offset(nStreams as isize)).lpParms.is_null() {
                free(
                    (**ppOptions.offset(nStreams as isize)).lpParms as *mut core::ffi::c_void,
                );
                (**ppOptions.offset(nStreams as isize)).lpParms = core::ptr::null_mut();
                (**ppOptions.offset(nStreams as isize)).cbParms = 0 as DWORD;
            }
            if !(**ppOptions.offset(nStreams as isize)).lpFormat.is_null() {
                free(
                    (**ppOptions.offset(nStreams as isize)).lpFormat as *mut core::ffi::c_void,
                );
                (**ppOptions.offset(nStreams as isize)).lpFormat = core::ptr::null_mut();
                (**ppOptions.offset(nStreams as isize)).cbFormat = 0 as DWORD;
            }
        }
        nStreams -= 1;
    }
    return AVIERR_OK;
}

// Hand-ported from dll/win32/avifil32/api.c AVISaveVW (the body --skip-fn left out).
// vfw.h macros AVIStreamEnd / AVIStreamIsKeyFrame / AVIStreamSampleToSample are expanded here.
#[inline]
unsafe fn AVIStreamEnd(p: PAVISTREAM) -> LONG {
    AVIStreamStart(p) + AVIStreamLength(p)
}

#[inline]
unsafe fn AVIStreamIsKeyFrame(p: PAVISTREAM, pos: LONG) -> BOOL {
    (AVIStreamFindSample(p, pos, (FIND_PREV | FIND_KEY) as LONG) == pos) as BOOL
}

#[inline]
pub unsafe fn AVIStreamSampleToSample(p1: PAVISTREAM, p2: PAVISTREAM, samp2: LONG) -> LONG {
    AVIStreamTimeToSample(p1, AVIStreamSampleToTime(p2, samp2))
}

#[no_mangle]
pub unsafe extern "system" fn AVISaveVW(
    szFile: LPCWSTR,
    pclsidHandler: *mut CLSID,
    mut lpfnCallback: AVISAVECALLBACK,
    mut nStreams: ::core::ffi::c_int,
    ppavi: *mut PAVISTREAM,
    plpOptions: *mut LPAVICOMPRESSOPTIONS,
) -> HRESULT {
    let mut lStart: [LONG; MAX_AVISTREAMS as usize] = [0; MAX_AVISTREAMS as usize];
    let mut pOutStreams: [PAVISTREAM; MAX_AVISTREAMS as usize] =
        [core::ptr::null_mut(); MAX_AVISTREAMS as usize];
    let mut pInStreams: [PAVISTREAM; MAX_AVISTREAMS as usize] =
        [core::ptr::null_mut(); MAX_AVISTREAMS as usize];
    let mut fInfo: AVIFILEINFOW = core::mem::zeroed();
    let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();

    let mut pfile: PAVIFILE = core::ptr::null_mut();
    let mut lFirstVideo: LONG = -1;
    let mut curStream: ::core::ffi::c_int;

    let mut dwInterleave: DWORD = 0;
    let mut dwFileInitialFrames: DWORD;
    let mut lFileLength: LONG;
    let mut lSampleInc: LONG;

    let mut lpBuffer: LPVOID = core::ptr::null_mut();
    let mut cbBuffer: LONG;
    let mut lBufferSize: LONG;
    let mut lReadBytes: LONG = 0;
    let mut lReadSamples: LONG = 0;
    let mut hres: HRESULT = 0;

    if szFile.is_null() || ppavi.is_null() || plpOptions.is_null() {
        return AVIERR_BADPARAM;
    }
    if nStreams >= MAX_AVISTREAMS as ::core::ffi::c_int {
        WARN!(
            "Can't write AVI with %d streams only supports %d -- change MAX_AVISTREAMS!\n",
            nStreams,
            MAX_AVISTREAMS
        );
        return AVIERR_INTERNAL;
    }

    if lpfnCallback.is_none() {
        lpfnCallback = Some(AVIFILE_AVISaveDefaultCallback);
    }
    let callback = lpfnCallback.unwrap_or(AVIFILE_AVISaveDefaultCallback);

    // clear local variable(s)
    curStream = 0;
    while curStream < nStreams {
        pInStreams[curStream as usize] = core::ptr::null_mut();
        pOutStreams[curStream as usize] = core::ptr::null_mut();
        curStream += 1;
    }

    // open output AVI file (create it if it doesn't exist)
    hres = AVIFileOpenW(
        &raw mut pfile,
        szFile,
        OF_CREATE | OF_SHARE_EXCLUSIVE | OF_WRITE,
        pclsidHandler,
    );
    if hres < 0 {
        return hres;
    }
    AVIFileInfoW(pfile, &raw mut fInfo, ::core::mem::size_of::<AVIFILEINFOW>() as LONG); // for dwCaps

    'error: {
        // initialize our data structures part 1
        curStream = 0;
        while curStream < nStreams {
            let mut pCurStream: PAVISTREAM = *ppavi.add(curStream as usize);

            hres = AVIStreamInfoW(pCurStream, &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
            if hres < 0 {
                break 'error;
            }

            // search first video stream and check for interleaving
            if sInfo.fccType == streamtypeVIDEO {
                // remember first video stream -- needed for interleaving
                if lFirstVideo < 0 {
                    lFirstVideo = curStream as LONG;
                }
            } else if dwInterleave == 0 {
                // check if any non-video stream wants to be interleaved
                let opt = *plpOptions.add(curStream as usize);
                // C dereferenced the options here before its NULL check; read them only when present
                if !opt.is_null() {
                    WARN!(
                        "options.flags=0x%lX options.dwInterleave=%lu\n",
                        (*opt).dwFlags,
                        (*opt).dwInterleaveEvery
                    );
                    if ((*opt).dwFlags & AVICOMPRESSF_INTERLEAVE) != 0 {
                        dwInterleave = (*opt).dwInterleaveEvery;
                    }
                }
            }

            // create de-/compressed stream interface if needed
            pInStreams[curStream as usize] = core::ptr::null_mut();
            let opt = *plpOptions.add(curStream as usize);
            if !opt.is_null() && ((*opt).fccHandler != 0 || !(*opt).lpFormat.is_null()) {
                let dwKeySave: DWORD = (*opt).dwKeyFrameEvery;

                if (fInfo.dwCaps & AVIFILECAPS_ALLKEYFRAMES) != 0 {
                    (*opt).dwKeyFrameEvery = 1;
                }

                hres = AVIMakeCompressedStream(
                    &raw mut pInStreams[curStream as usize],
                    pCurStream,
                    opt,
                    core::ptr::null_mut(),
                );
                (*opt).dwKeyFrameEvery = dwKeySave;
                if hres < 0 || pInStreams[curStream as usize].is_null() {
                    pInStreams[curStream as usize] = core::ptr::null_mut();
                    break 'error;
                }

                // test stream interface and update stream-info
                hres = AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
                if hres < 0 {
                    break 'error;
                }
            }

            // now handle streams which will only be copied
            if pInStreams[curStream as usize].is_null() {
                pCurStream = *ppavi.add(curStream as usize);
                pInStreams[curStream as usize] = pCurStream;
                AVIStreamAddRef(pCurStream);
            } else {
                pCurStream = pInStreams[curStream as usize];
            }
            let _ = pCurStream;

            lStart[curStream as usize] = sInfo.dwStart as LONG;
            curStream += 1;
        } // for all streams

        // check that first video stream is the first stream
        if lFirstVideo > 0 {
            let pTmp: PAVISTREAM = pInStreams[lFirstVideo as usize];
            let lTmp: LONG = lStart[lFirstVideo as usize];

            pInStreams[lFirstVideo as usize] = pInStreams[0];
            pInStreams[0] = pTmp;
            lStart[lFirstVideo as usize] = lStart[0];
            lStart[0] = lTmp;
            lFirstVideo = 0;
        }

        // allocate buffer for formats, data, etc. of an initial size of 64 kBytes
        cbBuffer = 0x0001_0000;
        lpBuffer = malloc(cbBuffer as usize);
        if lpBuffer.is_null() {
            hres = AVIERR_MEMORY;
            break 'error;
        }

        AVIStreamInfoW(pInStreams[0], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
        lFileLength = sInfo.dwLength as LONG;
        dwFileInitialFrames = 0;
        if lFirstVideo >= 0 {
            // check for correct version of the format -- need at least BITMAPINFOHEADER or newer
            lSampleInc = 1;
            lBufferSize = cbBuffer;
            hres = AVIStreamReadFormat(
                pInStreams[lFirstVideo as usize],
                AVIStreamStart(pInStreams[lFirstVideo as usize]),
                lpBuffer,
                &raw mut lBufferSize,
            );
            if lBufferSize < ::core::mem::size_of::<BITMAPINFOHEADER>() as LONG {
                hres = AVIERR_INTERNAL;
            }
            if hres < 0 {
                break 'error;
            }
        } else {
            // use one second blocks for interleaving if no video present
            lSampleInc = AVIStreamTimeToSample(pInStreams[0], 1_000_000);
        }

        // create output streams
        curStream = 0;
        while curStream < nStreams {
            AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);

            sInfo.dwInitialFrames = 0;
            if dwInterleave != 0 && curStream > 0 && sInfo.fccType != streamtypeVIDEO {
                // 750 ms initial frames for non-video streams
                sInfo.dwInitialFrames = AVIStreamTimeToSample(pInStreams[0], 750) as DWORD;
            }

            hres = AVIFileCreateStreamW(pfile, &raw mut pOutStreams[curStream as usize], &raw mut sInfo);
            if !pOutStreams[curStream as usize].is_null() && hres >= 0 {
                // copy initial format for this stream
                lBufferSize = cbBuffer;
                hres = AVIStreamReadFormat(
                    pInStreams[curStream as usize],
                    sInfo.dwStart as LONG,
                    lpBuffer,
                    &raw mut lBufferSize,
                );
                if hres < 0 {
                    break 'error;
                }
                hres = AVIStreamSetFormat(pOutStreams[curStream as usize], 0, lpBuffer, lBufferSize);
                if hres < 0 {
                    break 'error;
                }

                // try to copy stream handler data
                lBufferSize = cbBuffer;
                hres = AVIStreamReadData(
                    pInStreams[curStream as usize],
                    ckidSTREAMHANDLERDATA,
                    lpBuffer,
                    &raw mut lBufferSize,
                );
                if hres >= 0 && lBufferSize > 0 {
                    hres = AVIStreamWriteData(
                        pOutStreams[curStream as usize],
                        ckidSTREAMHANDLERDATA,
                        lpBuffer,
                        lBufferSize,
                    );
                    if hres < 0 {
                        break 'error;
                    }
                }

                if dwFileInitialFrames < sInfo.dwInitialFrames {
                    dwFileInitialFrames = sInfo.dwInitialFrames;
                }
                lReadBytes = AVIStreamSampleToSample(
                    pOutStreams[0],
                    pInStreams[curStream as usize],
                    sInfo.dwLength as LONG,
                );
                if lFileLength < lReadBytes {
                    lFileLength = lReadBytes;
                }
            } else {
                // creation of de-/compression stream interface failed
                WARN!("creation of (de-)compression stream failed for stream %d\n", curStream);
                AVIStreamRelease(pInStreams[curStream as usize]);
                // C: `if (curStream + 1 >= nStreams)` with a do/while that never terminates for
                // n <= 0 (it hangs on the last stream). The intent is to drop this stream and move
                // the later ones up one slot, which is what this does.
                if curStream + 1 < nStreams {
                    let mut k = curStream as usize;
                    while k + 1 < nStreams as usize {
                        pInStreams[k] = pInStreams[k + 1];
                        k += 1;
                    }
                }
                nStreams -= 1;
                curStream -= 1;
            }
            curStream += 1;
        } // create output streams for all input streams

        // have we still something to write, or lost everything?
        if nStreams <= 0 {
            break 'error;
        }

        if dwInterleave != 0 {
            let mut lCurFrame: LONG = (dwFileInitialFrames as LONG).wrapping_neg();

            // interleaved file
            if dwInterleave == 1 {
                AVIFileEndRecord(pfile);
            }

            while lCurFrame < lFileLength {
                curStream = 0;
                while curStream < nStreams {
                    'next_stream: {
                        let mut lLastSample: LONG;

                        hres = AVIStreamInfoW(pOutStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
                        if hres < 0 {
                            break 'error;
                        }

                        // initial frames phase at the end for this stream?
                        if -(sInfo.dwInitialFrames as LONG) > lCurFrame {
                            break 'next_stream;
                        }

                        if (lFileLength - lSampleInc) <= lCurFrame {
                            lLastSample = AVIStreamLength(pInStreams[curStream as usize]);
                            lFirstVideo = lLastSample + AVIStreamStart(pInStreams[curStream as usize]);
                        } else {
                            if curStream != 0 {
                                let step: LONG = if sInfo.fccType == streamtypeVIDEO {
                                    dwInterleave as LONG
                                } else {
                                    lSampleInc
                                };
                                lFirstVideo = AVIStreamSampleToSample(
                                    pInStreams[curStream as usize],
                                    pInStreams[0],
                                    step
                                        .wrapping_add(sInfo.dwInitialFrames as LONG)
                                        .wrapping_add(lCurFrame),
                                );
                            } else {
                                lFirstVideo = lSampleInc
                                    .wrapping_add(sInfo.dwInitialFrames as LONG)
                                    .wrapping_add(lCurFrame);
                            }

                            lLastSample = AVIStreamEnd(pInStreams[curStream as usize]);
                            if lLastSample <= lFirstVideo {
                                lFirstVideo = lLastSample;
                            }
                        }

                        // copy needed samples now
                        WARN!(
                            "copy from stream %d samples %ld to %ld...\n",
                            curStream,
                            lStart[curStream as usize],
                            lFirstVideo
                        );
                        while lFirstVideo > lStart[curStream as usize] {
                            let mut flags: DWORD = 0;

                            // copy format in case it can change
                            lBufferSize = cbBuffer;
                            hres = AVIStreamReadFormat(
                                pInStreams[curStream as usize],
                                lStart[curStream as usize],
                                lpBuffer,
                                &raw mut lBufferSize,
                            );
                            if hres < 0 {
                                break 'error;
                            }
                            AVIStreamSetFormat(
                                pOutStreams[curStream as usize],
                                lStart[curStream as usize],
                                lpBuffer,
                                lBufferSize,
                            );

                            // try to read data until we got it, or error
                            loop {
                                hres = AVIStreamRead(
                                    pInStreams[curStream as usize],
                                    lStart[curStream as usize],
                                    lFirstVideo - lStart[curStream as usize],
                                    lpBuffer,
                                    cbBuffer,
                                    &raw mut lReadBytes,
                                    &raw mut lReadSamples,
                                );
                                if hres != AVIERR_BUFFERTOOSMALL {
                                    break;
                                }
                                // C: lpBuffer = realloc(...) then NULL-check, leaking the old block.
                                let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                                if grown.is_null() {
                                    hres = AVIERR_MEMORY;
                                    break;
                                }
                                cbBuffer *= 2;
                                lpBuffer = grown;
                            }
                            if FAILED(hres) {
                                break 'error;
                            }

                            if AVIStreamIsKeyFrame(pInStreams[curStream as usize], sInfo.dwStart as LONG) != 0 {
                                flags = AVIIF_KEYFRAME;
                            }
                            hres = AVIStreamWrite(
                                pOutStreams[curStream as usize],
                                -1,
                                lReadSamples,
                                lpBuffer,
                                lReadBytes,
                                flags,
                                core::ptr::null_mut(),
                                core::ptr::null_mut(),
                            );
                            if hres < 0 {
                                break 'error;
                            }

                            lStart[curStream as usize] += lReadSamples;
                        }
                        lStart[curStream as usize] = lFirstVideo;
                    } // stream by stream

                    curStream += 1;
                }

                // need to close this block?
                if dwInterleave == 1 {
                    hres = AVIFileEndRecord(pfile);
                    if hres < 0 {
                        break;
                    }
                }

                // show progress
                let progress = MulDiv(
                    (dwFileInitialFrames as LONG + lCurFrame) as i32,
                    100,
                    (dwFileInitialFrames as LONG + lFileLength) as i32,
                );
                if callback(progress) != 0 {
                    hres = AVIERR_USERABORT;
                    break;
                }
                lCurFrame += lSampleInc;
            } // copy frame by frame
        } else {
            // non-interleaved file
            curStream = 0;
            while curStream < nStreams {
                // show progress
                if callback(MulDiv(curStream, 100, nStreams)) != 0 {
                    hres = AVIERR_USERABORT;
                    break 'error;
                }

                AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);

                if sInfo.dwSampleSize != 0 {
                    // sample-based data like audio
                    while sInfo.dwStart < sInfo.dwLength {
                        let mut lSamples: LONG = (cbBuffer as DWORD / sInfo.dwSampleSize) as LONG;

                        // copy format in case it can change
                        lBufferSize = cbBuffer;
                        hres = AVIStreamReadFormat(
                            pInStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            &raw mut lBufferSize,
                        );
                        if hres < 0 {
                            break 'error;
                        }
                        AVIStreamSetFormat(
                            pOutStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            lBufferSize,
                        );

                        // limit to stream boundaries
                        if lSamples != (sInfo.dwLength - sInfo.dwStart) as LONG {
                            lSamples = (sInfo.dwLength - sInfo.dwStart) as LONG;
                        }

                        // now try to read until we get it, or an error occurs
                        loop {
                            lReadBytes = cbBuffer;
                            lReadSamples = 0;
                            hres = AVIStreamRead(
                                pInStreams[curStream as usize],
                                sInfo.dwStart as LONG,
                                lSamples,
                                lpBuffer,
                                cbBuffer,
                                &raw mut lReadBytes,
                                &raw mut lReadSamples,
                            );
                            if hres != AVIERR_BUFFERTOOSMALL {
                                break;
                            }
                            let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                            if grown.is_null() {
                                hres = AVIERR_MEMORY;
                                break;
                            }
                            cbBuffer *= 2;
                            lpBuffer = grown;
                        }
                        if FAILED(hres) {
                            break 'error;
                        }
                        if lReadSamples != 0 {
                            sInfo.dwStart += lReadSamples as DWORD;
                            hres = AVIStreamWrite(
                                pOutStreams[curStream as usize],
                                -1,
                                lReadSamples,
                                lpBuffer,
                                lReadBytes,
                                0,
                                core::ptr::null_mut(),
                                core::ptr::null_mut(),
                            );
                            if hres < 0 {
                                break 'error;
                            }

                            // show progress
                            if callback(
                                MulDiv(sInfo.dwStart as i32, 100, (nStreams as DWORD * sInfo.dwLength) as i32)
                                    + MulDiv(curStream, 100, nStreams),
                            ) != 0
                            {
                                hres = AVIERR_USERABORT;
                                break 'error;
                            }
                        } else if (sInfo.dwLength - sInfo.dwStart) != 1 {
                            hres = AVIERR_FILEREAD;
                            break 'error;
                        }
                    }
                } else {
                    // block-based data like video
                    while sInfo.dwStart < sInfo.dwLength {
                        let mut flags: DWORD = 0;

                        // copy format in case it can change
                        lBufferSize = cbBuffer;
                        hres = AVIStreamReadFormat(
                            pInStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            &raw mut lBufferSize,
                        );
                        if hres < 0 {
                            break 'error;
                        }
                        AVIStreamSetFormat(
                            pOutStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            lBufferSize,
                        );

                        // try to read block and resize buffer if necessary
                        loop {
                            lReadSamples = 0;
                            lReadBytes = cbBuffer;
                            hres = AVIStreamRead(
                                pInStreams[curStream as usize],
                                sInfo.dwStart as LONG,
                                1,
                                lpBuffer,
                                cbBuffer,
                                &raw mut lReadBytes,
                                &raw mut lReadSamples,
                            );
                            if hres != AVIERR_BUFFERTOOSMALL {
                                break;
                            }
                            let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                            if grown.is_null() {
                                hres = AVIERR_MEMORY;
                                break;
                            }
                            cbBuffer *= 2;
                            lpBuffer = grown;
                        }
                        if FAILED(hres) {
                            break 'error;
                        }
                        if lReadSamples != 1 {
                            hres = AVIERR_FILEREAD;
                            break 'error;
                        }

                        if AVIStreamIsKeyFrame(pInStreams[curStream as usize], sInfo.dwStart as LONG) != 0 {
                            flags = AVIIF_KEYFRAME;
                        }
                        hres = AVIStreamWrite(
                            pOutStreams[curStream as usize],
                            -1,
                            lReadSamples,
                            lpBuffer,
                            lReadBytes,
                            flags,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        );
                        if hres < 0 {
                            break 'error;
                        }

                        // show progress
                        if callback(
                            MulDiv(sInfo.dwStart as i32, 100, (nStreams as DWORD * sInfo.dwLength) as i32)
                                + MulDiv(curStream, 100, nStreams),
                        ) != 0
                        {
                            hres = AVIERR_USERABORT;
                            break 'error;
                        }
                        sInfo.dwStart += 1;
                    } // copy all blocks
                }
                curStream += 1;
            } // copy data stream by stream
        }
    } // 'error

    // error:
    free(lpBuffer);
    if !pfile.is_null() {
        for curStream in 0..nStreams {
            if !pOutStreams[curStream as usize].is_null() {
                AVIStreamRelease(pOutStreams[curStream as usize]);
            }
            if !pInStreams[curStream as usize].is_null() {
                AVIStreamRelease(pInStreams[curStream as usize]);
            }
        }
        AVIFileRelease(pfile);
    }

    hres
}

#[no_mangle]
pub unsafe extern "system" fn AVISaveVA(
    szFile: LPCSTR,
    pclsidHandler: *mut CLSID,
    lpfnCallback: AVISAVECALLBACK,
    nStream: ::core::ffi::c_int,
    ppavi: *mut PAVISTREAM,
    plpOptions: *mut LPAVICOMPRESSOPTIONS,
) -> HRESULT {
    let mut wszFile: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%s,%p,%p,%d,%p,%p)\n", debugstr_a(szFile as *const ::core::ffi::c_char), pclsidHandler, lpfnCallback, nStream, ppavi, plpOptions);
    if szFile.is_null() || ppavi.is_null() || plpOptions.is_null() {
        return AVIERR_BADPARAM;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szFile,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    if len <= 0 as ::core::ffi::c_int {
        return AVIERR_BADPARAM;
    }
    wszFile = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if wszFile.is_null() {
        return AVIERR_MEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        szFile,
        -(1 as ::core::ffi::c_int),
        wszFile,
        len,
    );
    hr = AVISaveVW(
        wszFile as LPCWSTR,
        pclsidHandler,
        lpfnCallback,
        nStream,
        ppavi,
        plpOptions,
    );
    free(wszFile as *mut ::core::ffi::c_void);
    return hr;
}
unsafe extern "system" fn AVIFILE_AVISaveDefaultCallback(progress: INT) -> BOOL {
    // TRACE("(%d)\n", progress);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamClone(pStream: PAVISTREAM, ppResult: *mut PAVISTREAM) -> HRESULT {
    let mut pEdit: PAVIEDITSTREAM = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    if pStream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if ppResult.is_null() {
        return AVIERR_BADPARAM;
    }
    *ppResult = core::ptr::null_mut();
    hr = IAVIStream_QueryInterface(
        pStream,
        &IID_IAVIEditStream,
        &raw mut pEdit as *mut LPVOID,
    );
    if hr >= 0 && !pEdit.is_null() {
        hr = IAVIEditStream_Clone(pEdit, ppResult);
        IAVIEditStream_Release(pEdit);
    } else {
        hr = AVIERR_UNSUPPORTED;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamCopy(
    pStream: PAVISTREAM,
    plStart: *mut LONG,
    plLength: *mut LONG,
    ppResult: *mut PAVISTREAM,
) -> HRESULT {
    let mut pEdit: PAVIEDITSTREAM = core::ptr::null_mut();
    let mut hr: HRESULT;

    if pStream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if plStart.is_null() || plLength.is_null() || ppResult.is_null() {
        return AVIERR_BADPARAM;
    }

    *ppResult = core::ptr::null_mut();

    hr = IAVIStream_QueryInterface(
        pStream,
        &IID_IAVIEditStream,
        &mut pEdit as *mut PAVIEDITSTREAM as *mut LPVOID,
    );
    if hr >= 0 && !pEdit.is_null() {
        hr = IAVIEditStream_Copy(pEdit, plStart, plLength, ppResult);

        IAVIEditStream_Release(pEdit);
    } else {
        hr = AVIERR_UNSUPPORTED;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamCut(
    pStream: PAVISTREAM,
    plStart: *mut LONG,
    plLength: *mut LONG,
    ppResult: *mut PAVISTREAM,
) -> HRESULT {
    let mut pEdit: PAVIEDITSTREAM = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !ppResult.is_null() {
        *ppResult = core::ptr::null_mut();
    }
    if pStream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if plStart.is_null() || plLength.is_null() {
        return AVIERR_BADPARAM;
    }

    hr = IAVIStream_QueryInterface(
        pStream,
        &IID_IAVIEditStream,
        &mut pEdit as *mut PAVIEDITSTREAM as *mut LPVOID,
    );
    if hr >= 0 && !pEdit.is_null() {
        hr = IAVIEditStream_Cut(pEdit, plStart, plLength, ppResult);

        IAVIEditStream_Release(pEdit);
    } else {
        hr = AVIERR_UNSUPPORTED;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamPaste(
    pDest: PAVISTREAM,
    plStart: *mut LONG,
    plLength: *mut LONG,
    pSource: PAVISTREAM,
    lStart: LONG,
    lEnd: LONG,
) -> HRESULT {
    let mut pEdit: PAVIEDITSTREAM = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("(%p,%p,%p,%p,%ld,%ld)\n", pDest, plStart, plLength, pSource, lStart, lEnd);
    if pDest.is_null() || pSource.is_null() {
        return AVIERR_BADHANDLE;
    }
    if plStart.is_null() || plLength.is_null() || lStart < 0 {
        return AVIERR_BADPARAM;
    }
    hr = (*(*pDest).lpVtbl)
        .QueryInterface
        .unwrap_unchecked()(
        pDest as *mut IAVIStream,
        core::ptr::addr_of!(IID_IAVIEditStream),
        core::ptr::addr_of_mut!(pEdit) as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 && !pEdit.is_null() {
        hr = (*(*pEdit).lpVtbl).Paste.unwrap_unchecked()(
            pEdit as *mut IAVIEditStream,
            plStart,
            plLength,
            pSource,
            lStart,
            lEnd,
        );
        (*(*pEdit).lpVtbl)
            .Release
            .unwrap_unchecked()(pEdit as *mut IAVIEditStream);
    } else {
        hr = AVIERR_UNSUPPORTED;
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamSetInfoA(
    pstream: PAVISTREAM,
    asi: LPAVISTREAMINFOA,
    size: LONG,
) -> HRESULT {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();

    if size >= 0 as LONG
        && (size as usize) < core::mem::size_of::<AVISTREAMINFOA>()
    {
        return AVIERR_BADSIZE;
    }

    memcpy(
        core::ptr::addr_of_mut!(asiw) as *mut core::ffi::c_void,
        asi as *const core::ffi::c_void,
        core::mem::size_of::<AVISTREAMINFOW>()
            .wrapping_sub(core::mem::size_of::<[WCHAR; 64]>()) as size_t,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!((*asi).szName) as *mut CHAR as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!(asiw.szName) as LPWSTR,
        ARRAY_SIZE!(asiw.szName) as core::ffi::c_int,
    );

    EditStreamSetInfoW(
        pstream,
        core::ptr::addr_of_mut!(asiw),
        core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    )
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamSetInfoW(
    pstream: PAVISTREAM,
    asi: LPAVISTREAMINFOW,
    size: LONG,
) -> HRESULT {
    let mut pEdit: PAVIEDITSTREAM = core::ptr::null_mut();
    let mut hr: HRESULT;

    if size >= 0 && size < core::mem::size_of::<AVISTREAMINFOA>() as LONG {
        return AVIERR_BADSIZE;
    }

    hr = IAVIStream_QueryInterface(
        pstream,
        &IID_IAVIEditStream,
        &mut pEdit as *mut PAVIEDITSTREAM as LPVOID,
    );
    if (hr >= 0) && !pEdit.is_null() {
        hr = IAVIEditStream_SetInfo(pEdit, asi, size);

        IAVIEditStream_Release(pEdit);
    } else {
        hr = AVIERR_UNSUPPORTED;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamSetNameA(pstream: PAVISTREAM, szName: LPCSTR) -> HRESULT {
    let mut asia: AVISTREAMINFOA = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if szName.is_null() {
        return AVIERR_BADPARAM;
    }

    hres = AVIStreamInfoA(
        pstream,
        &mut asia,
        core::mem::size_of::<AVISTREAMINFOA>() as LONG,
    );
    if hres < 0 {
        return hres;
    }

    memset(
        asia.szName.as_mut_ptr() as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of_val(&asia.szName) as _,
    );
    lstrcpynA(
        asia.szName.as_mut_ptr() as LPSTR,
        szName,
        ARRAY_SIZE!(asia.szName) as core::ffi::c_int,
    );

    return EditStreamSetInfoA(
        pstream,
        &mut asia,
        core::mem::size_of::<AVISTREAMINFOA>() as LONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn EditStreamSetNameW(pstream: PAVISTREAM, szName: LPCWSTR) -> HRESULT {
    let mut asiw: AVISTREAMINFOW = core::mem::zeroed();
    let mut hres: HRESULT;

    WINE_TRACE!("(%p,%s)\n", pstream, debugstr_w(szName as *const WCHAR));

    if pstream.is_null() {
        return AVIERR_BADHANDLE;
    }
    if szName.is_null() {
        return AVIERR_BADPARAM;
    }

    hres = IAVIStream_Info(
        pstream as *mut IAVIStream,
        &raw mut asiw,
        ::core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    );
    if hres < 0 {
        return hres;
    }

    memset(
        &raw mut asiw.szName as *mut WCHAR as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[WCHAR; 64]>() as size_t,
    );
    lstrcpynW(
        &raw mut asiw.szName as LPWSTR,
        szName,
        ARRAY_SIZE!(asiw.szName) as ::core::ffi::c_int,
    );

    return EditStreamSetInfoW(
        pstream,
        &raw mut asiw,
        ::core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn AVIClearClipboard() -> HRESULT {
    // TRACE("()\n");
    AVIERR_UNSUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn AVIGetFromClipboard(ppfile: *mut PAVIFILE) -> HRESULT {
    *ppfile = core::ptr::null_mut();

    AVIERR_UNSUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn AVIMakeStreamFromClipboard(
    cfFormat: UINT,
    hGlobal: HANDLE,
    ppstream: *mut PAVISTREAM,
) -> HRESULT {
    let _ = (cfFormat, hGlobal);

    if ppstream.is_null() {
        return AVIERR_BADHANDLE;
    }

    return AVIERR_UNSUPPORTED;
}

#[no_mangle]
pub unsafe extern "system" fn AVIPutFileOnClipboard(pfile: PAVIFILE) -> HRESULT {
    if pfile.is_null() {
        return AVIERR_BADHANDLE;
    }

    AVIERR_UNSUPPORTED
}

#[no_mangle]
pub unsafe extern "C" fn AVISaveA_v(
    szFile: LPCSTR,
    pclsidHandler: *mut CLSID,
    lpfnCallback: AVISAVECALLBACK,
    nStreams: ::core::ffi::c_int,
    pavi: PAVISTREAM,
    lpOptions: LPAVICOMPRESSOPTIONS,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut vl: va_list = *(ap_list as *mut va_list);
    let mut i: ::core::ffi::c_int;
    let mut ret: HRESULT;
    let mut streams: *mut PAVISTREAM;
    let mut options: *mut LPAVICOMPRESSOPTIONS;

    if nStreams <= 0 {
        return AVIERR_BADPARAM;
    }

    streams = malloc((nStreams as usize).wrapping_mul(::core::mem::size_of::<IAVIStream>())) as *mut PAVISTREAM;
    options = malloc((nStreams as usize).wrapping_mul(::core::mem::size_of::<AVICOMPRESSOPTIONS>())) as *mut LPAVICOMPRESSOPTIONS;

    'error: {
        if streams.is_null() || options.is_null() {
            ret = AVIERR_MEMORY;
            break 'error;
        }

        *streams.offset(0 as isize) = pavi;
        *options.offset(0 as isize) = lpOptions;


        i = 1;
        while i < nStreams {
            *streams.offset(i as isize) = va_arg(vl, core::mem::size_of::<PAVISTREAM>());
            *options.offset(i as isize) = va_arg(vl, core::mem::size_of::<PAVICOMPRESSOPTIONS>());
            i += 1;
        }


        i = 0;
        while i < nStreams {
            TRACE!(
                b"Pair[%d] - Stream = %p, Options = %p\n\0".as_ptr() as PCHAR,
                i,
                *streams.offset(i as isize),
                *options.offset(i as isize),
            );
            i += 1;
        }

        ret = AVISaveVA(szFile, pclsidHandler, lpfnCallback, nStreams, streams, options);
    }

    free(streams as *mut ::core::ffi::c_void);
    free(options as *mut ::core::ffi::c_void);
    return ret;
}



#[no_mangle]
pub unsafe extern "C" fn AVISaveW_v(
    szFile: LPCWSTR,
    pclsidHandler: *mut CLSID,
    lpfnCallback: AVISAVECALLBACK,
    nStreams: core::ffi::c_int,
    pavi: PAVISTREAM,
    lpOptions: LPAVICOMPRESSOPTIONS,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut vl: va_list = *(ap_list as *mut va_list);
    let mut i: core::ffi::c_int;
    let mut ret: HRESULT = 0;
    let mut streams: *mut PAVISTREAM;
    let mut options: *mut LPAVICOMPRESSOPTIONS;

    if nStreams <= 0 {
        return AVIERR_BADPARAM;
    }

    streams = malloc((nStreams as usize) * core::mem::size_of::<IAVIStream>()) as *mut PAVISTREAM;
    options = malloc((nStreams as usize) * core::mem::size_of::<AVICOMPRESSOPTIONS>()) as *mut LPAVICOMPRESSOPTIONS;

    'body: {
        if streams.is_null() || options.is_null() {
            ret = AVIERR_MEMORY;
            break 'body;
        }

        *streams.offset(0 as isize) = pavi;
        *options.offset(0 as isize) = lpOptions;


        i = 1;
        while i < nStreams {
            *streams.offset(i as isize) = va_arg(vl, core::mem::size_of::<PAVISTREAM>());
            *options.offset(i as isize) = va_arg(vl, core::mem::size_of::<PAVICOMPRESSOPTIONS>());
            i += 1;
        }


        i = 0;
        while i < nStreams {
            TRACE!(
                b"Pair[%d] - Stream = %p, Options = %p\n\0".as_ptr() as *const core::ffi::c_char,
                i,
                *streams.offset(i as isize),
                *options.offset(i as isize),
            );
            i += 1;
        }

        ret = AVISaveVW(szFile, pclsidHandler, lpfnCallback, nStreams, streams, options);
    }

    free(streams as *mut core::ffi::c_void);
    free(options as *mut core::ffi::c_void);
    return ret;
}
