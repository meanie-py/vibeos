use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn TTCharToUnicode(
    hDC: HDC,
    pucCharCodes: *mut UCHAR,
    ulCharCodeSize: ULONG,
    pusShortCodes: *mut USHORT,
    ulShortCodeSize: ULONG,
    ulFlags: ULONG,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTEmbedFontFromFileA(
    hDC: HDC,
    szFontFileName: LPCSTR,
    usTTCIndex: USHORT,
    ulFlags: ULONG,
    ulCharSet: ULONG,
    pulPrivStatus: *mut ULONG,
    pulStatus: *mut ULONG,
    lpfnWriteToStream: WRITEEMBEDPROC,
    lpvWriteStream: LPVOID,
    pusCharCodeSet: *mut USHORT,
    usCharCodeCount: USHORT,
    usLanguage: USHORT,
    pTTEmbedInfo: *mut TTEMBEDINFO,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTEnableEmbeddingForFacename(
    lpszFacename: LPSTR,
    bEnable: BOOL,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTGetEmbeddedFontInfo(
    ulFlags: ULONG,
    pulPrivStatus: *mut ULONG,
    ulPrivs: ULONG,
    pulStatus: *mut ULONG,
    lpfnReadFromStream: READEMBEDPROC,
    lpvReadStream: LPVOID,
    pTTLoadInfo: *mut TTLOADINFO,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTRunValidationTests(
    hDC: HDC,
    pTestParam: *mut TTVALIDATIONTESTPARAMS,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTEmbedFontEx(
    hDC: HDC,
    ulFlags: ULONG,
    ulCharSet: ULONG,
    pulPrivStatus: *mut ULONG,
    pulStatus: *mut ULONG,
    lpfnWriteToStream: WRITEEMBEDPROC,
    lpvWriteStream: LPVOID,
    pulCharCodeSet: *mut ULONG,
    usCharCodeCount: USHORT,
    usLanguage: USHORT,
    pTTEmbedInfo: *mut TTEMBEDINFO,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTRunValidationTestsEx(
    hDC: HDC,
    pTestParam: *mut TTVALIDATIONTESTPARAMSEX,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTGetNewFontName(
    phFontReference: *mut HANDLE,
    szWinFamilyName: LPWSTR,
    cchMaxWinName: i32,
    szMacFamilyName: LPSTR,
    cchMaxMacName: i32,
) -> LONG {
    // UNIMPLEMENTED;
    (E_NONE as i32)
}
