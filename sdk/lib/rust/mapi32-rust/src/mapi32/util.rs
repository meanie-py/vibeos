use crate::mapi32::mapi32_main::DllCanUnloadNow;
use crate::mapi32::mapi32_main::DllGetClassObject;
use crate::mapi32::mapi32_main::MAPIAddress;
use crate::mapi32::mapi32_main::MAPIAdminProfiles;
use crate::mapi32::mapi32_main::MAPIDeleteMail;
use crate::mapi32::mapi32_main::MAPIDetails;
use crate::mapi32::mapi32_main::MAPIFindNext;
use crate::mapi32::imalloc::MAPIGetDefaultMalloc;
use crate::mapi32::mapi32_main::MAPIInitialize;
use crate::mapi32::mapi32_main::MAPILogoff;
use crate::mapi32::mapi32_main::MAPILogon;
use crate::mapi32::mapi32_main::MAPILogonEx;
use crate::mapi32::mapi32_main::MAPIOpenLocalFormContainer;
use crate::mapi32::mapi32_main::MAPIReadMail;
use crate::mapi32::mapi32_main::MAPIResolveName;
use crate::mapi32::mapi32_main::MAPISaveMail;
use crate::mapi32::sendmail::MAPISendDocuments;
use crate::mapi32::sendmail::MAPISendMail;
use crate::mapi32::sendmail::MAPISendMailW;
use crate::mapi32::mapi32_main::MAPIUninitialize;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_67DB42DC8E1B: [u16; 11] = [
    0x006Du16, 0x0061, 0x0070, 0x0069, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
pub static RUSTCONV_WSTR_6E8C8D6E7B3B: [u16; 8] = [0x0044u16, 0x004C, 0x004C, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_A00616DE0F37: [u16; 10] = [0x0044u16, 0x004C, 0x004C, 0x0050, 0x0061, 0x0074, 0x0068, 0x0045, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut digitsToHex: [BYTE; 55] = [
    0 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    2 as ::core::ffi::c_int as BYTE,
    3 as ::core::ffi::c_int as BYTE,
    4 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    6 as ::core::ffi::c_int as BYTE,
    7 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    9 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
];

#[no_mangle]
pub static mut mapiFunctions: MAPI_FUNCTIONS = MAPI_FUNCTIONS {
    MAPIAddress: None,
    MAPIDeleteMail: None,
    MAPIDetails: None,
    MAPIFindNext: None,
    MAPIInitialize: None,
    MAPILogoff: None,
    MAPILogon: None,
    MAPILogonEx: None,
    MAPIReadMail: None,
    MAPIResolveName: None,
    MAPISaveMail: None,
    MAPISendMail: None,
    MAPISendMailW: None,
    MAPISendDocuments: None,
    MAPIUninitialize: None,
    DeinitMapiUtil: None,
    DllCanUnloadNow: None,
    DllGetClassObject: None,
    FGetComponentPath: None,
    MAPIAdminProfiles: None,
    MAPIAllocateBuffer: None,
    MAPIAllocateMore: None,
    MAPIFreeBuffer: None,
    MAPIGetDefaultMalloc: None,
    MAPIOpenLocalFormContainer: None,
    HrThisThreadAdviseSink: None,
    HrQueryAllRows: None,
    OpenStreamOnFile: None,
    ScInitMapiUtil: None,
    WrapCompressedRTFStream: None,
};

static mut mapi_provider: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut mapi_ex_provider: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// #define COBJMACROS: object-like macro with no Rust equivalent; nothing emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(mapi): debug channel name for this file.

pub type LPMAPIALLOCBUFFER = *mut LPVOID;
#[no_mangle]
pub unsafe extern "system" fn ScInitMapiUtil(ulReserved: ULONG) -> SCODE {
    if mapiFunctions.ScInitMapiUtil.is_some() {
        return mapiFunctions
            .ScInitMapiUtil
            .unwrap_unchecked()(ulReserved);
    }
    if ulReserved != 0 {
        return MAPI_E_INVALID_PARAMETER;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn DeinitMapiUtil() {
    if let Some(f) = mapiFunctions.DeinitMapiUtil {
        f();
    } else {
        FIXME!("()stub!\n");
    }
}

#[no_mangle]
pub unsafe extern "system" fn MAPIAllocateBuffer(cbSize: ULONG, lppBuffer: *mut LPVOID) -> SCODE {
    TRACE!("(%ld,%p)\n", cbSize, lppBuffer);
    let mut lpBuff: LPMAPIALLOCBUFFER;

    if mapiFunctions.MAPIAllocateBuffer.is_some() {
        return mapiFunctions
            .MAPIAllocateBuffer
            .unwrap_unchecked()(cbSize, lppBuffer);
    }

    if lppBuffer.is_null() {
        return E_INVALIDARG;
    }

    lpBuff = HeapAlloc(GetProcessHeap(), 0, (cbSize as SIZE_T).wrapping_add(::core::mem::size_of::<LPVOID>() as SIZE_T)) as LPMAPIALLOCBUFFER;
    if lpBuff.is_null() {
        return MAPI_E_NOT_ENOUGH_MEMORY;
    }

    *lpBuff = NULL as LPVOID;
    lpBuff = lpBuff.offset(1);
    *lppBuffer = lpBuff as LPVOID;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn MAPIAllocateMore(cbSize: ULONG, lpOrig: LPVOID, lppBuffer: *mut LPVOID) -> SCODE {
    TRACE!("(%ld,%p,%p)\n", cbSize, lpOrig, lppBuffer);
    let mut lpBuff: LPMAPIALLOCBUFFER = lpOrig as LPMAPIALLOCBUFFER;

    if mapiFunctions.MAPIAllocateMore.is_some() {
        return mapiFunctions
            .MAPIAllocateMore
            .unwrap_unchecked()(cbSize, lpOrig, lppBuffer);
    }

    if lppBuffer.is_null() || lpBuff.is_null() || {
        lpBuff = lpBuff.offset(-1);
        lpBuff.is_null()
    } {
        return E_INVALIDARG;
    }

    while !(*lpBuff).is_null() {
        lpBuff = *lpBuff as LPMAPIALLOCBUFFER;
    }

    if (MAPIAllocateBuffer(cbSize, lppBuffer)) >= 0 {
        *lpBuff = ((*lppBuffer as LPMAPIALLOCBUFFER).offset(-(1 as isize))) as LPVOID;
    }

    return if !(*lppBuffer).is_null() {
        S_OK
    } else {
        MAPI_E_NOT_ENOUGH_MEMORY
    };
}

#[no_mangle]
pub unsafe extern "system" fn MAPIFreeBuffer(lpBuffer: LPVOID) -> ULONG {
    TRACE!("(%p)\n", lpBuffer);
    let mut lpBuff: LPMAPIALLOCBUFFER = lpBuffer as LPMAPIALLOCBUFFER;

    if mapiFunctions.MAPIFreeBuffer.is_some() {
        return mapiFunctions.MAPIFreeBuffer.unwrap_unchecked()(lpBuffer);
    }

    if !lpBuff.is_null() && {
        lpBuff = lpBuff.offset(-1);
        !lpBuff.is_null()
    } {
        while !lpBuff.is_null() {
            let lpFree: LPVOID = lpBuff as LPVOID;
            lpBuff = *lpBuff as LPMAPIALLOCBUFFER;
            HeapFree(GetProcessHeap(), 0 as DWORD, lpFree as PVOID);
        }
    }
    return S_OK as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn WrapProgress(
    unk1: PVOID,
    unk2: PVOID,
    unk3: PVOID,
    unk4: PVOID,
    unk5: PVOID,
) -> HRESULT {
    MAPI_E_NO_SUPPORT
}

#[no_mangle]
pub unsafe extern "system" fn HrDispatchNotifications(flags: ULONG) -> HRESULT {
    FIXME!("(%08lx)\n", flags);
    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn HrThisThreadAdviseSink(lpSink: LPMAPIADVISESINK, lppNewSink: *mut LPMAPIADVISESINK) -> HRESULT {
    if let Some(f) = mapiFunctions.HrThisThreadAdviseSink {
        return f(lpSink, lppNewSink);
    }

    if lpSink.is_null() || lppNewSink.is_null() {
        return E_INVALIDARG;
    }

    /* Don't wrap the sink for now, just copy it */
    *lppNewSink = lpSink;
    IMAPIAdviseSink_AddRef(lpSink);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn FBinFromHex(lpszHex: LPWSTR, mut lpOut: LPBYTE) -> BOOL {
    let mut lpStr: LPSTR = lpszHex as LPSTR;

    while *lpStr != 0 {
        if (*lpStr.offset(0) as i32) < '0' as i32
            || (*lpStr.offset(0) as i32) > 'f' as i32
            || digitsToHex[(*lpStr.offset(0) as i32 - '0' as i32) as usize] as i32 == 0xff
            || (*lpStr.offset(1) as i32) < '0' as i32
            || (*lpStr.offset(1) as i32) > 'f' as i32
            || digitsToHex[(*lpStr.offset(1) as i32 - '0' as i32) as usize] as i32 == 0xff
        {
            return (FALSE) as BOOL;
        }

        *lpOut = ((digitsToHex[(*lpStr.offset(0) as i32 - '0' as i32) as usize] as i32)
            << 4
            | digitsToHex[(*lpStr.offset(1) as i32 - '0' as i32) as usize] as i32) as BYTE;
        lpOut = lpOut.offset(1);
        lpStr = lpStr.offset(2);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn HexFromBin(lpHex: LPBYTE, iCount: ::core::ffi::c_int, lpszOut: LPWSTR) {
    static mut hexDigits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789ABCDEF\0")
    };
    let mut lpHex = lpHex;
    let mut iCount = iCount;
    let mut lpStr: LPSTR = lpszOut as LPSTR;
    WINE_TRACE!("(%p,%d,%p)\n", lpHex, iCount, lpszOut);
    loop {
        let fresh17 = iCount;
        iCount = iCount - 1;
        if !(fresh17 > 0) {
            break;
        }
        let fresh18 = lpStr;
        lpStr = lpStr.offset(1);
        *fresh18 =
            hexDigits[(*lpHex as ::core::ffi::c_int >> 4) as usize] as CHAR;
        let fresh19 = lpStr;
        lpStr = lpStr.offset(1);
        *fresh19 =
            hexDigits[(*lpHex as ::core::ffi::c_int & 0xf) as usize] as CHAR;
        lpHex = lpHex.offset(1);
    }
    *lpStr = '\0' as i32 as CHAR;
}

#[no_mangle]
pub unsafe extern "system" fn SwapPlong(lpData: PULONG, ulLen: ULONG) {
    let mut i: ULONG = 0;
    while i < ulLen {
        *lpData.offset(i as isize) = RtlUlongByteSwap(*lpData.offset(i as isize));
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "system" fn SwapPword(lpData: PUSHORT, ulLen: ULONG) {
    let mut i: ULONG = 0;
    while i < ulLen {
        *lpData.offset(i as isize) = RtlUshortByteSwap(*lpData.offset(i as isize));
        i = i.wrapping_add(1);
    }
}

#[no_mangle]
pub unsafe extern "system" fn MNLS_lstrlenW(lpszStr: LPCWSTR) -> ULONG {
    TRACE!("(%s)\n", debugstr_w(lpszStr));
    (lstrlenW(lpszStr)) as u32
}

#[no_mangle]
pub unsafe extern "system" fn MNLS_lstrcmpW(lpszLeft: LPCWSTR, lpszRight: LPCWSTR) -> INT {
    TRACE!("(%s,%s)\n", debugstr_w(lpszLeft), debugstr_w(lpszRight));
    lstrcmpW(lpszLeft, lpszRight)
}
#[no_mangle]
pub unsafe extern "system" fn MNLS_lstrcpyW(lpszDest: LPWSTR, lpszSrc: LPCWSTR) -> ULONG {
    TRACE!("(%p,%s)\n", lpszDest, debugstr_w(lpszSrc));
    let mut len: ULONG;
    len = (lstrlenW(lpszSrc) + 1) as ULONG * core::mem::size_of::<WCHAR>() as ULONG;
    memcpy(lpszDest as *mut core::ffi::c_void, lpszSrc as *const core::ffi::c_void, len as usize);
    return len;
}

#[no_mangle]
pub unsafe extern "system" fn MNLS_CompareStringW(dwCp: DWORD, lpszLeft: LPCWSTR, lpszRight: LPCWSTR) -> INT {
    TRACE!("0x%08lx,%s,%s\n", dwCp, debugstr_w(lpszLeft), debugstr_w(lpszRight));
    let mut ret: INT;
    ret = MNLS_lstrcmpW(lpszLeft, lpszRight);
    return if ret < 0 { (CSTR_LESS_THAN as i32) } else if ret != 0 { (CSTR_GREATER_THAN as i32) } else { (CSTR_EQUAL as i32) };
}
#[no_mangle]
pub unsafe extern "system" fn FEqualNames(lpName1: LPMAPINAMEID, lpName2: LPMAPINAMEID) -> BOOL {
    TRACE!("(%p,%p)\n", lpName1, lpName2);
    if lpName1.is_null()
        || lpName2.is_null()
        || !IsEqualGUID!((*lpName1).lpguid, (*lpName2).lpguid)
        || (*lpName1).ulKind != (*lpName2).ulKind
    {
        return (FALSE) as BOOL;
    }

    if (*lpName1).ulKind == MNID_STRING {
        // C `!lstrcmpW(..)` is a LOGICAL not; Rust `!` on the i32 is bitwise (TRUE for any result).
        return (lstrcmpW((*lpName1).Kind.lpwstrName, (*lpName2).Kind.lpwstrName) == 0) as BOOL;
    }

    ((*lpName1).Kind.lID == (*lpName2).Kind.lID) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn IsBadBoundedStringPtr(lpszStr: LPCSTR, ulLen: ULONG) -> BOOL {
    if lpszStr.is_null()
        || IsBadStringPtrA(lpszStr, -(1 as core::ffi::c_int) as UINT_PTR) != 0
        || strlen(lpszStr as *const core::ffi::c_char) >= ulLen as usize
    {
        return (TRUE) as BOOL;
    }
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn MAPI32_FtAddFt(mut ftLeft: FILETIME, mut ftRight: FILETIME) -> LONGLONG {
    let mut pl: *mut LONGLONG = core::ptr::addr_of_mut!(ftLeft) as *mut LONGLONG;
    let mut pr: *mut LONGLONG = core::ptr::addr_of_mut!(ftRight) as *mut LONGLONG;

    return *pl + *pr;
}

#[no_mangle]
pub unsafe extern "system" fn MAPI32_FtSubFt(mut ftLeft: FILETIME, mut ftRight: FILETIME) -> LONGLONG {
    let mut pl: *mut LONGLONG = core::ptr::addr_of_mut!(ftLeft) as *mut LONGLONG;
    let mut pr: *mut LONGLONG = core::ptr::addr_of_mut!(ftRight) as *mut LONGLONG;

    return *pr - *pl;
}

#[no_mangle]
pub unsafe extern "system" fn MAPI32_FtMulDw(dwLeft: DWORD, ftRight: FILETIME) -> LONGLONG {
    let pr: *mut LONGLONG = core::ptr::addr_of!(ftRight) as *mut LONGLONG;

    (dwLeft as LONGLONG) * (*pr)
}

#[no_mangle]
pub unsafe extern "system" fn MAPI32_FtMulDwDw(dwLeft: DWORD, dwRight: DWORD) -> LONGLONG {
    return (dwLeft as LONGLONG) * (dwRight as LONGLONG);
}

#[no_mangle]
pub unsafe extern "system" fn MAPI32_FtNegFt(mut ft: FILETIME) -> LONGLONG {
    let mut p: *mut LONGLONG = core::ptr::addr_of_mut!(ft) as *mut LONGLONG;

    return -*p;
}
#[no_mangle]
pub unsafe extern "system" fn UlAddRef(lpUnk: *mut ::core::ffi::c_void) -> ULONG {
    TRACE!("(%p)\n", lpUnk);
    if lpUnk.is_null() {
        return 0;
    }
    return IUnknown_AddRef(lpUnk as LPUNKNOWN);
}
#[no_mangle]
pub unsafe extern "system" fn UlRelease(lpUnk: *mut core::ffi::c_void) -> ULONG {
    TRACE!("(%p)\n", lpUnk);
    if lpUnk.is_null() {
        return 0 as ULONG;
    }
    return IUnknown_Release(lpUnk as LPUNKNOWN);
}
#[no_mangle]
pub unsafe extern "system" fn UFromSz(lpszStr: LPCSTR) -> UINT {
    TRACE!("(%s)\n", debugstr_a(lpszStr));
    let mut lpszStr = lpszStr;
    let mut ulRet: ULONG = 0;

    if !lpszStr.is_null() {
        while *lpszStr as ::core::ffi::c_int >= '0' as i32
            && *lpszStr as ::core::ffi::c_int <= '9' as i32
        {
            ulRet = ulRet
                .wrapping_mul(10)
                .wrapping_add((*lpszStr as ::core::ffi::c_int - '0' as i32) as ULONG);
            lpszStr = lpszStr.offset(1);
        }
    }
    return ulRet as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn OpenStreamOnFile(
    lpAlloc: LPALLOCATEBUFFER,
    lpFree: LPFREEBUFFER,
    ulFlags: ULONG,
    lpszPath: LPWSTR,
    lpszPrefix: LPWSTR,
    lppStream: *mut LPSTREAM,
) -> HRESULT {
    let mut szBuff: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut dwMode: DWORD = STGM_READWRITE;
    let mut dwAttributes: DWORD = 0;
    let mut hRet: HRESULT;

    if mapiFunctions.OpenStreamOnFile.is_some() {
        return mapiFunctions.OpenStreamOnFile.unwrap_unchecked()(
            lpAlloc, lpFree, ulFlags, lpszPath, lpszPrefix, lppStream,
        );
    }

    if !lppStream.is_null() {
        *lppStream = core::ptr::null_mut();
    }

    if ulFlags & SOF_UNIQUEFILENAME != 0 {
        return E_INVALIDARG;
    }

    if lpszPath.is_null() || lppStream.is_null() {
        return E_INVALIDARG;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        lpszPath as LPSTR as LPCSTR,
        -1,
        &raw mut szBuff as LPWSTR,
        (MAX_PATH as i32),
    );
    hRet = SHCreateStreamOnFileEx(
        &raw mut szBuff as *mut WCHAR as LPCWSTR,
        dwMode,
        dwAttributes,
        (TRUE) as BOOL,
        core::ptr::null_mut(),
        lppStream as *mut *mut IStream,
    );
    return hRet;
}
#[no_mangle]
pub unsafe extern "system" fn UlFromSzHex(lpszHex: LPCWSTR) -> ULONG {
    let mut lpStr: LPCSTR = lpszHex as LPCSTR;
    let mut ulRet: ULONG = 0 as ULONG;

    WINE_TRACE!("(%s)\n", debugstr_a(lpStr as *const i8));

    while *lpStr != 0 {
        if (*lpStr.offset(0 as isize) as i32) < '0' as i32
            || *lpStr.offset(0 as isize) as i32 > 'f' as i32
            || digitsToHex[(*lpStr.offset(0 as isize) as i32 - '0' as i32) as usize] as i32
                == 0xff as i32
            || (*lpStr.offset(1 as isize) as i32) < '0' as i32
            || *lpStr.offset(1 as isize) as i32 > 'f' as i32
            || digitsToHex[(*lpStr.offset(1 as isize) as i32 - '0' as i32) as usize] as i32
                == 0xff as i32
        {
            break;
        }

        ulRet = ulRet
            .wrapping_mul(16 as ULONG)
            .wrapping_add(
                (((digitsToHex[(*lpStr.offset(0 as isize) as i32 - '0' as i32) as usize] as i32)
                    << (4 as i32))
                    | digitsToHex[(*lpStr.offset(1 as isize) as i32 - '0' as i32) as usize] as i32)
                    as ULONG,
            );
        lpStr = lpStr.offset(2 as isize);
    }
    return ulRet;
}
#[no_mangle]
pub unsafe extern "system" fn FBadEntryList(lpEntryList: LPENTRYLIST) -> BOOL {
    let mut i: ULONG;

    if IsBadReadPtr(lpEntryList as *const core::ffi::c_void, core::mem::size_of::<SBinaryArray>() as UINT_PTR) != 0 ||
        IsBadReadPtr((*lpEntryList).lpbin as *const core::ffi::c_void,
                     ((*lpEntryList).cValues as UINT_PTR).wrapping_mul(core::mem::size_of::<SBinary>() as UINT_PTR)) != 0
    {
        return (TRUE) as BOOL;
    }

    i = 0;
    while i < (*lpEntryList).cValues {
        if IsBadReadPtr((*(*lpEntryList).lpbin.offset(i as isize)).lpb as *const core::ffi::c_void,
                                  (*(*lpEntryList).lpbin.offset(i as isize)).cb as UINT_PTR) != 0
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CbOfEncoded(lpszEnc: LPCSTR) -> ULONG {
    TRACE!("(%s)\n", debugstr_a(lpszEnc));
    let mut ulRet: ULONG = 0;

    if !lpszEnc.is_null() {
        ulRet = ((((strlen(lpszEnc) | 3) >> 2) + 1) * 3) as ULONG;
    }
    return ulRet;
}

#[no_mangle]
pub unsafe extern "system" fn cmc_query_configuration(
    session: CMC_session_id,
    item: CMC_enum,
    reference: CMC_buffer,
    config_extensions: *mut CMC_extension,
) -> CMC_return_code {
    FIXME!("stub\n");
    CMC_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn FGetComponentPath(
    component: LPCSTR,
    mut qualifier: LPCSTR,
    dll_path: LPSTR,
    mut dll_path_length: DWORD,
    install: BOOL,
) -> BOOL {
    TRACE!("%s %s %p %lu %d\n", component, qualifier, dll_path, dll_path_length, install);
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hmsi: HMODULE;

    if mapiFunctions.FGetComponentPath.is_some() {
        return mapiFunctions.FGetComponentPath.unwrap_unchecked()(
            component,
            qualifier,
            dll_path,
            dll_path_length,
            install,
        );
    }

    *dll_path.offset(0 as isize) = 0 as CHAR;

    hmsi = LoadLibraryA(b"msi.dll\0".as_ptr() as LPCSTR) as HMODULE;
    if !hmsi.is_null() {
        let mut pMsiProvideQualifiedComponentA: Option<
            unsafe extern "system" fn(
                LPCSTR,
                LPCSTR,
                DWORD,
                LPSTR,
                LPDWORD,
            ) -> UINT,
        > = None;

        pMsiProvideQualifiedComponentA = ::core::mem::transmute(GetProcAddress(
            hmsi as HINSTANCE,
            b"MsiProvideQualifiedComponentA\0".as_ptr() as LPCSTR,
        ));
        if pMsiProvideQualifiedComponentA.is_some() {
            let fmt: [*const ::core::ffi::c_char; 3] = [
                b"%d\\NT\0".as_ptr() as *const ::core::ffi::c_char,
                b"%d\\95\0".as_ptr() as *const ::core::ffi::c_char,
                b"%d\0".as_ptr() as *const ::core::ffi::c_char,
            ];
            let mut lcid_ver: [::core::ffi::c_char; 20] =
                [0; 20];
            let mut i: UINT;

            // shadow the Option with the unwrapped fn pointer so the call token is a plain callee
            let pMsiProvideQualifiedComponentA =
                pMsiProvideQualifiedComponentA.expect("non-null function pointer");

            i = 0 as UINT;
            while i < ARRAY_SIZE!(fmt) as UINT {
                /* FIXME: what's the correct behaviour here? */
                if qualifier.is_null() || qualifier == lcid_ver.as_ptr() {
                    sprintf(
                        lcid_ver.as_mut_ptr(),
                        fmt[i as usize],
                        GetUserDefaultUILanguage() as core::ffi::c_uint,
                    );
                    qualifier = lcid_ver.as_ptr();
                }

                if pMsiProvideQualifiedComponentA(
                    component,
                    qualifier,
                    (if install != 0 {
                        INSTALLMODE_DEFAULT
                    } else {
                        INSTALLMODE_EXISTING
                    }) as DWORD,
                    dll_path,
                    core::ptr::addr_of_mut!(dll_path_length),
                ) == ERROR_SUCCESS
                {
                    ret = (TRUE) as BOOL;
                    break;
                }

                if qualifier != lcid_ver.as_ptr() {
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
        FreeLibrary(hmsi);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn HrQueryAllRows(
    lpTable: LPMAPITABLE,
    lpPropTags: LPSPropTagArray,
    lpRestriction: LPSRestriction,
    lpSortOrderSet: LPSSortOrderSet,
    crowsMax: LONG,
    lppRows: *mut LPSRowSet,
) -> HRESULT {
    if mapiFunctions.HrQueryAllRows.is_some() {
        return mapiFunctions.HrQueryAllRows.unwrap_unchecked()(
            lpTable,
            lpPropTags,
            lpRestriction,
            lpSortOrderSet,
            crowsMax,
            lppRows,
        );
    }

    *lppRows = core::ptr::null_mut();
    return MAPI_E_CALL_FAILED;
}

#[no_mangle]
pub unsafe extern "system" fn WrapCompressedRTFStream(
    compressed: LPSTREAM,
    flags: ULONG,
    uncompressed: *mut LPSTREAM,
) -> HRESULT {
    if let Some(f) = mapiFunctions.WrapCompressedRTFStream {
        return f(compressed, flags, uncompressed);
    }
    WINE_FIXME!("(%p, 0x%08lx, %p): stub\n", compressed, flags, uncompressed);
    MAPI_E_NO_SUPPORT
}

unsafe extern "C" fn load_mapi_provider(
    hkeyMail: HKEY,
    valueName: LPCWSTR,
    // The C's parameter is `mapi_provider`; Rust forbids a parameter named after the
    // file's `static mut mapi_provider` (E0530), so it is spelled apart here.
    mapi_provider_local: *mut HMODULE,
) {
    let mut dwType: DWORD = 0;
    let mut dwLen: DWORD = 0 as DWORD;
    let mut dllPath: LPWSTR = core::ptr::null_mut();

    /* Check if we have a value set for DLLPath */
    if (RegQueryValueExW(
        hkeyMail,
        valueName,
        core::ptr::null_mut(),
        &mut dwType,
        core::ptr::null_mut(),
        &mut dwLen,
    ) == ERROR_SUCCESS as LSTATUS)
        && ((dwType == REG_SZ as DWORD) || (dwType == REG_EXPAND_SZ as DWORD))
        && (dwLen > 0 as DWORD)
    {
        dllPath = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            dwLen as SIZE_T,
        ) as LPWSTR;

        if !dllPath.is_null() {
            RegQueryValueExW(
                hkeyMail,
                valueName,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                dllPath as LPBYTE,
                &mut dwLen,
            );

            /* Check that this value doesn't refer to mapi32.dll (eg, as Outlook does) */
            if lstrcmpiW(dllPath as LPCWSTR, RUSTCONV_WSTR_67DB42DC8E1B.as_ptr()) != 0 as i32 {
                if dwType == REG_EXPAND_SZ as DWORD {
                    let mut dwExpandLen: DWORD;
                    let mut dllPathExpanded: LPWSTR;

                    /* Expand the path if necessary */
                    dwExpandLen = ExpandEnvironmentStringsW(
                        dllPath as LPCWSTR,
                        core::ptr::null_mut(),
                        0 as DWORD,
                    );
                    dllPathExpanded = HeapAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        (core::mem::size_of::<WCHAR>() * dwExpandLen as usize + 1) as SIZE_T,
                    ) as LPWSTR;

                    if !dllPathExpanded.is_null() {
                        ExpandEnvironmentStringsW(
                            dllPath as LPCWSTR,
                            dllPathExpanded,
                            dwExpandLen + 1 as DWORD,
                        );

                        HeapFree(GetProcessHeap(), 0 as DWORD, dllPath as LPVOID);
                        dllPath = dllPathExpanded;
                    }
                }

                /* Load the DLL */
                *mapi_provider_local = LoadLibraryW(dllPath as LPCWSTR) as HMODULE;
            }

            HeapFree(GetProcessHeap(), 0 as DWORD, dllPath as LPVOID);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn load_mapi_providers() {
    TRACE!("()\n");
    static regkey_mail: [u16; 22] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043,
    0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0073, 0x005C, 0x004D, 0x0061, 0x0069,
    0x006C, 0x0000,
];

    let mut hkeyMail: HKEY = core::ptr::null_mut();
    let mut dwType: DWORD = 0;
    let mut dwLen: DWORD = 0;
    let mut appName: LPWSTR = core::ptr::null_mut();
    let mut appKey: LPWSTR = core::ptr::null_mut();

    /* Open the Mail key */
    if RegOpenKeyExW(HKEY_LOCAL_MACHINE, regkey_mail.as_ptr(), 0, KEY_READ, &mut hkeyMail) != (ERROR_SUCCESS as i32) {
        return;
    }

    /* Check if we have a default value set, and the length of it */
    'cleanUp: {
        if RegQueryValueExW(hkeyMail, core::ptr::null(), core::ptr::null_mut(), &mut dwType, core::ptr::null_mut(), &mut dwLen) != (ERROR_SUCCESS as i32)
            || !((dwType == REG_SZ) || (dwType == REG_EXPAND_SZ))
            || (dwLen == 0)
        {
            break 'cleanUp;
        }

        appName = HeapAlloc(GetProcessHeap(), 0, dwLen as SIZE_T) as LPWSTR;

        if appName.is_null() {
            break 'cleanUp;
        }

        /* Get the value, and get the path to the app key */
        RegQueryValueExW(hkeyMail, core::ptr::null(), core::ptr::null_mut(), core::ptr::null_mut(), appName as LPBYTE, &mut dwLen);

        appKey = HeapAlloc(GetProcessHeap(), 0, (core::mem::size_of::<WCHAR>().wrapping_mul(
            (lstrlenW(regkey_mail.as_ptr()) +
                lstrlenW(RUSTCONV_WSTR_B7FC02907B1F.as_ptr()) + lstrlenW(appName) + 1) as usize,
        )) as SIZE_T) as LPWSTR;

        if appKey.is_null() {
            break 'cleanUp;
        }

        lstrcpyW(appKey, regkey_mail.as_ptr());
        lstrcatW(appKey, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
        lstrcatW(appKey, appName);

        RegCloseKey(hkeyMail);

        /* Open the app's key */
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, appKey, 0, KEY_READ, &mut hkeyMail) != (ERROR_SUCCESS as i32) {
            break 'cleanUp;
        }

        /* Try to load the providers */
        load_mapi_provider(hkeyMail, RUSTCONV_WSTR_6E8C8D6E7B3B.as_ptr(), &raw mut mapi_provider);
        load_mapi_provider(hkeyMail, RUSTCONV_WSTR_A00616DE0F37.as_ptr(), &raw mut mapi_ex_provider);

        /* Now try to load our function pointers */
        core::ptr::write_bytes(&raw mut mapiFunctions, 0, 1);

        /* Simple MAPI functions */
        if !mapi_provider.is_null() {
            mapiFunctions.MAPIAddress = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIAddress\0".as_ptr()).cast()));
            mapiFunctions.MAPIDeleteMail = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIDeleteMail\0".as_ptr()).cast()));
            mapiFunctions.MAPIDetails = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIDetails\0".as_ptr()).cast()));
            mapiFunctions.MAPIFindNext = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIFindNext\0".as_ptr()).cast()));
            mapiFunctions.MAPILogoff = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPILogoff\0".as_ptr()).cast()));
            mapiFunctions.MAPILogon = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPILogon\0".as_ptr()).cast()));
            mapiFunctions.MAPIReadMail = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIReadMail\0".as_ptr()).cast()));
            mapiFunctions.MAPIResolveName = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPIResolveName\0".as_ptr()).cast()));
            mapiFunctions.MAPISaveMail = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPISaveMail\0".as_ptr()).cast()));
            mapiFunctions.MAPISendDocuments = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPISendDocuments\0".as_ptr()).cast()));
            mapiFunctions.MAPISendMail = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPISendMail\0".as_ptr()).cast()));
            mapiFunctions.MAPISendMailW = core::mem::transmute(GetProcAddress(mapi_provider, (b"MAPISendMailW\0".as_ptr()).cast()));
        }

        /* Extended MAPI functions */
        if !mapi_ex_provider.is_null() {
            mapiFunctions.MAPIInitialize = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIInitialize\0".as_ptr()).cast()));
            mapiFunctions.MAPILogonEx = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPILogonEx\0".as_ptr()).cast()));
            mapiFunctions.MAPIUninitialize = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIUninitialize\0".as_ptr()).cast()));

            mapiFunctions.DeinitMapiUtil = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"DeinitMapiUtil@0\0".as_ptr()).cast()));
            mapiFunctions.DllCanUnloadNow = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"DllCanUnloadNow\0".as_ptr()).cast()));
            mapiFunctions.DllGetClassObject = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"DllGetClassObject\0".as_ptr()).cast()));
            mapiFunctions.FGetComponentPath = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"FGetComponentPath\0".as_ptr()).cast()));
            mapiFunctions.HrThisThreadAdviseSink = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"HrThisThreadAdviseSink@8\0".as_ptr()).cast()));
            mapiFunctions.HrQueryAllRows = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"HrQueryAllRows@24\0".as_ptr()).cast()));
            mapiFunctions.MAPIAdminProfiles = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIAdminProfiles\0".as_ptr()).cast()));
            mapiFunctions.MAPIAllocateBuffer = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIAllocateBuffer\0".as_ptr()).cast()));
            mapiFunctions.MAPIAllocateMore = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIAllocateMore\0".as_ptr()).cast()));
            mapiFunctions.MAPIFreeBuffer = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIFreeBuffer\0".as_ptr()).cast()));
            mapiFunctions.MAPIGetDefaultMalloc = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIGetDefaultMalloc@0\0".as_ptr()).cast()));
            mapiFunctions.MAPIOpenLocalFormContainer = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"MAPIOpenLocalFormContainer\0".as_ptr()).cast()));
            mapiFunctions.OpenStreamOnFile = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"OpenStreamOnFile@24\0".as_ptr()).cast()));
            mapiFunctions.ScInitMapiUtil = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"ScInitMapiUtil@4\0".as_ptr()).cast()));
            mapiFunctions.WrapCompressedRTFStream = core::mem::transmute(GetProcAddress(mapi_ex_provider, (b"WrapCompressedRTFStream@12\0".as_ptr()).cast()));
        }
    }

    /* cleanUp: */
    RegCloseKey(hkeyMail);
    HeapFree(GetProcessHeap(), 0, appKey as LPVOID);
    HeapFree(GetProcessHeap(), 0, appName as LPVOID);
}
#[no_mangle]
pub unsafe extern "C" fn unload_mapi_providers() {
    TRACE!("()\n");
    FreeLibrary(mapi_provider);
    FreeLibrary(mapi_ex_provider);
}
