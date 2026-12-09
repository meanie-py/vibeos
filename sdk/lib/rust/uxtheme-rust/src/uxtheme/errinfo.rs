// rustconv-assembly: whole-tu
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B148DE104246: [u16; 9] = [0x0070u16, 0x0061, 0x0063, 0x006B, 0x0074, 0x0068, 0x0065, 0x006D, 0x0000];
pub static RUSTCONV_WSTR_FC7CAE4C93A6: [u16; 12] = [
    0x0075u16, 0x0078, 0x0074, 0x0068, 0x0065, 0x006D, 0x0065, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_GetParseErrorInfo(bCreate: BOOL) -> PTMERRINFO {
    let mut pErrInfo: PTMERRINFO;

    if gdwErrorInfoTlsIndex == TLS_OUT_OF_INDEXES {
        return core::ptr::null_mut::<tagTMERRINFO>();
    }

    pErrInfo = TlsGetValue(gdwErrorInfoTlsIndex) as PTMERRINFO;
    if !pErrInfo.is_null() {
        return pErrInfo;
    }

    if bCreate != 0 {
        pErrInfo = LocalAlloc(
            LPTR as UINT,
            core::mem::size_of::<tagTMERRINFO>() as SIZE_T,
        ) as PTMERRINFO;
        TlsSetValue(gdwErrorInfoTlsIndex, pErrInfo as PVOID);
    }

    pErrInfo
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_DeleteParseErrorInfo() {
    let pErrInfo: PTMERRINFO = UXTHEME_GetParseErrorInfo((FALSE) as BOOL);
    if pErrInfo.is_null() {
        return;
    }
    TlsSetValue(gdwErrorInfoTlsIndex, core::ptr::null_mut());
    LocalFree(pErrInfo as HLOCAL);
}
// uxthemep.h: static inline UXTHEME_MakeError(LONG error)
#[inline(always)]
unsafe fn UXTHEME_MakeError(error: LONG) -> HRESULT {
    if error < 0 {
        return error as HRESULT;
    }
    HRESULT_FROM_WIN32!(error)
}
// uxthemep.h: static inline UXTHEME_MakeLastError(VOID)
#[inline(always)]
unsafe fn UXTHEME_MakeLastError() -> HRESULT {
    UXTHEME_MakeError(GetLastError() as LONG)
}
unsafe extern "C" fn UXTHEME_FormatLocalMsg(
    hInstance: HINSTANCE,
    uID: UINT,
    pszDest: LPWSTR,
    cchDest: SIZE_T,
    pszDrive: LPCWSTR,
    pErrInfo: PTMERRINFO,
) -> BOOL {
    let mut szFormat: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut args: [LPCWSTR; 2] = [
        core::ptr::addr_of_mut!((*pErrInfo).szParam1) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!((*pErrInfo).szParam2) as *mut WCHAR as LPCWSTR,
    ];

    if LoadStringW(
        hInstance,
        uID,
        szFormat.as_mut_ptr(),
        _countof!(szFormat) as ::core::ffi::c_int,
    ) == 0
        || szFormat[0] == 0
    {
        return (FALSE) as BOOL;
    }

    return (FormatMessageW(
        (FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY) as DWORD,
        szFormat.as_ptr() as LPCVOID,
        0,
        0,
        pszDest,
        cchDest as DWORD,
        args.as_mut_ptr() as *mut va_list,
    ) != 0) as BOOL;
}
unsafe extern "C" fn UXTHEME_FormatParseMessage(
    pErrInfo: PTMERRINFO,
    pszDest: LPWSTR,
    cchDest: SIZE_T,
) -> HRESULT {
    let mut nID: DWORD;
    let mut hMod: HMODULE;
    let mut hUxTheme: HMODULE;
    let mut szFullPath: [WCHAR; (_MAX_PATH) as _] = [0; (_MAX_PATH) as _];
    let mut szDrive: [WCHAR; (_MAX_DRIVE + 1) as _] =
        [0; (_MAX_DRIVE + 1) as _];
    let mut szDir: [WCHAR; (_MAX_DIR) as _] = [0; (_MAX_DIR) as _];
    let mut szFileName: [WCHAR; (_MAX_FNAME) as _] = [0; (_MAX_FNAME) as _];
    let mut szExt: [WCHAR; (_MAX_EXT) as _] = [0; (_MAX_EXT) as _];
    let mut ret: BOOL;
    let mut hr: HRESULT;

    nID = LOWORD!((*pErrInfo).nID) as DWORD;
    if GetModuleFileNameW(
        core::ptr::null_mut(),
        szFullPath.as_mut_ptr(),
        _countof!(szFullPath),
    ) == 0
    {
        return S_OK;
    }

    _wsplitpath(
        szFullPath.as_mut_ptr(),
        szDrive.as_mut_ptr(),
        szDir.as_mut_ptr(),
        szFileName.as_mut_ptr(),
        szExt.as_mut_ptr(),
    );
    if lstrcmpiW(szFileName.as_mut_ptr(), RUSTCONV_WSTR_B148DE104246.as_ptr())
        == 0
    {
        hMod = GetModuleHandleW(core::ptr::null());
        if UXTHEME_FormatLocalMsg(
            hMod as HINSTANCE,
            nID as UINT,
            pszDest,
            cchDest,
            szDrive.as_mut_ptr() as LPCWSTR,
            pErrInfo,
        ) != 0
        {
            return S_OK;
        }
    }

    hUxTheme = LoadLibraryW(RUSTCONV_WSTR_FC7CAE4C93A6.as_ptr()) as HMODULE;
    if hUxTheme.is_null() {
        return E_FAIL;
    }

    ret = UXTHEME_FormatLocalMsg(
        hUxTheme as HINSTANCE,
        nID as UINT,
        pszDest,
        cchDest,
        szDrive.as_mut_ptr() as LPCWSTR,
        pErrInfo,
    );
    hr = if ret != 0 {
        S_OK
    } else {
        UXTHEME_MakeLastError()
    };
    FreeLibrary(hUxTheme);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_MakeParseError(
    nID: UINT,
    pszParam1: LPCWSTR,
    pszParam2: LPCWSTR,
    pszFile: LPCWSTR,
    pszLine: LPCWSTR,
    nLineNo: INT,
) -> HRESULT {
    let pErrInfo: PTMERRINFO = UXTHEME_GetParseErrorInfo((TRUE) as BOOL);
    if !pErrInfo.is_null() {
        (*pErrInfo).nID = nID;
        (*pErrInfo).nLineNo = nLineNo;
        StringCchCopyW(
            core::ptr::addr_of_mut!((*pErrInfo).szParam1) as STRSAFE_LPWSTR,
            (_countof!((*pErrInfo).szParam1)) as _,
            pszParam1 as STRSAFE_LPCWSTR,
        );
        StringCchCopyW(
            core::ptr::addr_of_mut!((*pErrInfo).szParam2) as STRSAFE_LPWSTR,
            (_countof!((*pErrInfo).szParam2)) as _,
            pszParam2 as STRSAFE_LPCWSTR,
        );
        StringCchCopyW(
            core::ptr::addr_of_mut!((*pErrInfo).szFile) as STRSAFE_LPWSTR,
            (_countof!((*pErrInfo).szFile)) as _,
            pszFile as STRSAFE_LPCWSTR,
        );
        StringCchCopyW(
            core::ptr::addr_of_mut!((*pErrInfo).szLine) as STRSAFE_LPWSTR,
            (_countof!((*pErrInfo).szLine)) as _,
            pszLine as STRSAFE_LPCWSTR,
        );
    }
    HRESULT_FROM_WIN32!(ERROR_UNKNOWN_PROPERTY)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeParseErrorInfo(pInfo: PPARSE_ERROR_INFO) -> HRESULT {
    let mut pErrInfo: PTMERRINFO;
    let mut hr: HRESULT;

    if pInfo.is_null() {
        return E_POINTER;
    }

    if (*pInfo).cbSize as usize != core::mem::size_of::<PARSE_ERROR_INFO>() {
        return E_INVALIDARG;
    }

    pErrInfo = UXTHEME_GetParseErrorInfo((TRUE) as BOOL);
    if pErrInfo.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = UXTHEME_FormatParseMessage(
        pErrInfo,
        core::ptr::addr_of_mut!((*pInfo).szDescription) as LPWSTR,
        (_countof!((*pInfo).szDescription)) as SIZE_T,
    );
    if hr < 0 {
        return hr;
    }

    (*pInfo).nID = (*pErrInfo).nID;
    (*pInfo).nLineNo = (*pErrInfo).nLineNo;
    StringCchCopyW(
        core::ptr::addr_of_mut!((*pInfo).szFile) as STRSAFE_LPWSTR,
        (_countof!((*pInfo).szFile)) as _,
        core::ptr::addr_of_mut!((*pErrInfo).szFile) as *mut WCHAR as STRSAFE_LPCWSTR,
    );
    StringCchCopyW(
        core::ptr::addr_of_mut!((*pInfo).szLine) as STRSAFE_LPWSTR,
        (_countof!((*pInfo).szLine)) as _,
        core::ptr::addr_of_mut!((*pErrInfo).szLine) as *mut WCHAR as STRSAFE_LPCWSTR,
    );
    hr
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:     ReactOS uxtheme.dll
//  * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
//  * PURPOSE:     UXTHEME error reporting helpers
//  * COPYRIGHT:   Copyright 2025 Katayama Hirofumi MZ <katayama.hirofumi.mz@gmail.com>
//  */
//
// #include "uxthemep.h"
// #include <stdlib.h>
// #include <strsafe.h>
//
// PTMERRINFO
// UXTHEME_GetParseErrorInfo(     BOOL bCreate)
// {
//     PTMERRINFO pErrInfo;
//
//     if (gdwErrorInfoTlsIndex == TLS_OUT_OF_INDEXES)
//         return NULL;
//
//     pErrInfo = TlsGetValue(gdwErrorInfoTlsIndex);
//     if (pErrInfo)
//         return pErrInfo;
//
//     if (bCreate)
//     {
//         pErrInfo = LocalAlloc(LPTR, sizeof(*pErrInfo));
//         TlsSetValue(gdwErrorInfoTlsIndex, pErrInfo);
//     }
//
//     return pErrInfo;
// }
//
// VOID
// UXTHEME_DeleteParseErrorInfo(VOID)
// {
//     PTMERRINFO pErrInfo = UXTHEME_GetParseErrorInfo(FALSE);
//     if (!pErrInfo)
//         return;
//
//     TlsSetValue(gdwErrorInfoTlsIndex, NULL);
//     LocalFree(pErrInfo);
// }
//
// static BOOL
// UXTHEME_FormatLocalMsg(
//          HINSTANCE hInstance,
//          UINT uID,
//           LPWSTR pszDest,
//          SIZE_T cchDest,
//          LPCWSTR pszDrive,
//          PTMERRINFO pErrInfo)
// {
//     WCHAR szFormat[MAX_PATH];
//     LPCWSTR args[2] = { pErrInfo->szParam1, pErrInfo->szParam2 };
//
//     if (!LoadStringW(hInstance, uID, szFormat, _countof(szFormat)) || !szFormat[0])
//         return FALSE;
//
//     return FormatMessageW(FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY,
//                           szFormat, 0, 0, pszDest, cchDest, (va_list *)args) != 0;
// }
//
// static HRESULT
// UXTHEME_FormatParseMessage(
//          PTMERRINFO pErrInfo,
//           LPWSTR pszDest,
//          SIZE_T cchDest)
// {
//     DWORD nID;
//     HMODULE hMod, hUxTheme;
//     WCHAR szFullPath[_MAX_PATH];
//     WCHAR szDrive[_MAX_DRIVE + 1], szDir[_MAX_DIR], szFileName[_MAX_FNAME], szExt[_MAX_EXT];
//     BOOL ret;
//     HRESULT hr;
//
//     nID = LOWORD(pErrInfo->nID);
//     if (!GetModuleFileNameW(NULL, szFullPath, _countof(szFullPath)))
//         return S_OK;
//
//     _wsplitpath(szFullPath, szDrive, szDir, szFileName, szExt);
//     if (lstrcmpiW(szFileName, L"packthem") == 0)
//     {
//         hMod = GetModuleHandleW(NULL);
//         if (UXTHEME_FormatLocalMsg(hMod, nID, pszDest, cchDest, szDrive, pErrInfo))
//             return S_OK;
//     }
//
//     hUxTheme = LoadLibraryW(L"uxtheme.dll");
//     if (!hUxTheme)
//         return E_FAIL;
//
//     ret = UXTHEME_FormatLocalMsg(hUxTheme, nID, pszDest, cchDest, szDrive, pErrInfo);
//     hr = (ret ? S_OK : UXTHEME_MakeLastError());
//     FreeLibrary(hUxTheme);
//
//     return hr;
// }
//
// // Parser should use this function on failure
// HRESULT
// UXTHEME_MakeParseError(
//          UINT nID,
//          LPCWSTR pszParam1,
//          LPCWSTR pszParam2,
//          LPCWSTR pszFile,
//          LPCWSTR pszLine,
//          INT nLineNo)
// {
//     PTMERRINFO pErrInfo = UXTHEME_GetParseErrorInfo(TRUE);
//     if (pErrInfo)
//     {
//         pErrInfo->nID = nID;
//         pErrInfo->nLineNo = nLineNo;
//         StringCchCopyW(pErrInfo->szParam1, _countof(pErrInfo->szParam1), pszParam1);
//         StringCchCopyW(pErrInfo->szParam2, _countof(pErrInfo->szParam2), pszParam2);
//         StringCchCopyW(pErrInfo->szFile, _countof(pErrInfo->szFile), pszFile);
//         StringCchCopyW(pErrInfo->szLine, _countof(pErrInfo->szLine), pszLine);
//     }
//     return HRESULT_FROM_WIN32(ERROR_UNKNOWN_PROPERTY);
// }
//
// /*************************************************************************
//  *  GetThemeParseErrorInfo (UXTHEME.48)
//  */
// HRESULT WINAPI
// GetThemeParseErrorInfo(        PPARSE_ERROR_INFO pInfo)
// {
//     PTMERRINFO pErrInfo;
//     HRESULT hr;
//
//     if (!pInfo)
//         return E_POINTER;
//
//     if (pInfo->cbSize != sizeof(*pInfo))
//         return E_INVALIDARG;
//
//     pErrInfo = UXTHEME_GetParseErrorInfo(TRUE);
//     if (!pErrInfo)
//         return E_OUTOFMEMORY;
//
//     hr = UXTHEME_FormatParseMessage(pErrInfo, pInfo->szDescription, _countof(pInfo->szDescription));
//     if (FAILED(hr))
//         return hr;
//
//     pInfo->nID = pErrInfo->nID;
//     pInfo->nLineNo = pErrInfo->nLineNo;
//     StringCchCopyW(pInfo->szFile, _countof(pInfo->szFile), pErrInfo->szFile);
//     StringCchCopyW(pInfo->szLine, _countof(pInfo->szLine), pErrInfo->szLine);
//     return hr;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
