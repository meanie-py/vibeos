// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut szTextFileResource: [WCHAR; 9] = [
    'T' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];


#[no_mangle]
pub unsafe extern "C" fn UXINI_LoadINI(hTheme: HMODULE, lpName: LPCWSTR) -> PUXINI_FILE {
    let mut hrsc: HRSRC = core::ptr::null_mut();
    let mut lpThemesIni: LPCWSTR = core::ptr::null();
    let mut uf: PUXINI_FILE = core::ptr::null_mut();
    let mut dwIniSize: DWORD = 0;

    hrsc = FindResourceW(hTheme, lpName, &raw const szTextFileResource as LPCWSTR);
    if !hrsc.is_null() {
        lpThemesIni = LoadResource(hTheme as HINSTANCE, hrsc) as LPCWSTR;
        if lpThemesIni.is_null() {
            return core::ptr::null_mut();
        }
    }

    dwIniSize = (SizeofResource(hTheme as HINSTANCE, hrsc) as usize)
        .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
    uf = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<UXINI_FILE>() as SIZE_T,
    ) as PUXINI_FILE;
    (*uf).lpIni = lpThemesIni;
    (*uf).lpCurLoc = lpThemesIni;
    (*uf).lpEnd = lpThemesIni.offset(dwIniSize as isize);
    uf
}
#[no_mangle]
pub unsafe extern "C" fn UXINI_CloseINI(uf: PUXINI_FILE) {
    HeapFree(GetProcessHeap(), 0 as DWORD, uf as PVOID);
}
unsafe extern "C" fn UXINI_eof(uf: PUXINI_FILE) -> BOOL {
    return ((*uf).lpCurLoc >= (*uf).lpEnd) as BOOL;
}
unsafe extern "C" fn UXINI_isspace(c: WCHAR) -> BOOL {
    if isspace(c as core::ffi::c_int) != 0 {
        return (TRUE) as BOOL;
    }
    if c == '\r' as WCHAR {
        return (TRUE) as BOOL;
    }
    (FALSE as i32)
}
unsafe extern "C" fn UXINI_GetNextLine(uf: PUXINI_FILE, dwLen: *mut DWORD) -> LPCWSTR {
    let mut lpLineEnd: LPCWSTR = core::ptr::null_mut();
    let mut lpLineStart: LPCWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    loop {
        if UXINI_eof(uf) != 0 {
            return core::ptr::null_mut();
        }
        while UXINI_eof(uf) == 0
            && (UXINI_isspace(*(*uf).lpCurLoc) != 0 || *(*uf).lpCurLoc == '\n' as WCHAR)
        {
            (*uf).lpCurLoc = (*uf).lpCurLoc.offset(1);
        }
        lpLineStart = (*uf).lpCurLoc;
        lpLineEnd = (*uf).lpCurLoc;
        while UXINI_eof(uf) == 0
            && *(*uf).lpCurLoc != '\n' as WCHAR
            && *(*uf).lpCurLoc != ';' as WCHAR
        {
            (*uf).lpCurLoc = (*uf).lpCurLoc.offset(1);
            lpLineEnd = (*uf).lpCurLoc;
        }
        if *(*uf).lpCurLoc == ';' as WCHAR {
            while UXINI_eof(uf) == 0 && *(*uf).lpCurLoc != '\n' as WCHAR {
                (*uf).lpCurLoc = (*uf).lpCurLoc.offset(1);
            }
        }
        len = lpLineEnd.offset_from(lpLineStart) as DWORD;
        if *lpLineStart != ';' as WCHAR && len == 0 {
            return core::ptr::null_mut();
        }
        if !(*lpLineStart == ';' as WCHAR) {
            break;
        }
    }
    while UXINI_isspace(*lpLineStart.offset(len.wrapping_sub(1) as isize)) != 0 {
        len = len.wrapping_sub(1);
    }
    *dwLen = len;
    lpLineStart
}
unsafe extern "C" fn UXINI_UnGetToLine(uf: PUXINI_FILE, lpLine: LPCWSTR) {
    (*uf).lpCurLoc = lpLine;
}
#[no_mangle]
pub unsafe extern "C" fn UXINI_GetNextSection(uf: PUXINI_FILE, dwLen: *mut DWORD) -> LPCWSTR {
    let mut lpLine: LPCWSTR = core::ptr::null();
    loop {
        lpLine = UXINI_GetNextLine(uf, dwLen);
        if lpLine.is_null() {
            break;
        }
        if *lpLine.offset(0 as isize) == '[' as WCHAR {
            lpLine = lpLine.offset(1);
            *dwLen = (*dwLen).wrapping_sub(2 as DWORD);
            break;
        }
    }
    lpLine
}
#[no_mangle]
pub unsafe extern "C" fn UXINI_FindSection(mut uf: PUXINI_FILE, mut lpName: LPCWSTR) -> BOOL {
    let mut lpSection: LPCWSTR = core::ptr::null_mut();
    let mut dwLen: DWORD = 0;
    loop {
        lpSection = UXINI_GetNextSection(uf, core::ptr::addr_of_mut!(dwLen));
        if lpSection.is_null() {
            break;
        }
        if CompareStringW(
            LOCALE_SYSTEM_DEFAULT,
            NORM_IGNORECASE as DWORD,
            lpSection,
            dwLen as ::core::ffi::c_int,
            lpName,
            -(1 as ::core::ffi::c_int),
        ) == (CSTR_EQUAL as i32)
        {
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn UXINI_GetNextValue(uf: PUXINI_FILE, dwNameLen: *mut DWORD, lpValue: *mut LPCWSTR, dwValueLen: *mut DWORD) -> LPCWSTR {
    let mut lpLine: LPCWSTR = core::ptr::null_mut();
    let mut lpLineEnd: LPCWSTR = core::ptr::null_mut();
    let mut name: LPCWSTR = core::ptr::null_mut();
    let mut value: LPCWSTR = core::ptr::null_mut();
    let mut vallen: DWORD = 0;
    let mut namelen: DWORD = 0;
    let mut dwLen: DWORD = 0;
    lpLine = UXINI_GetNextLine(uf, &raw mut dwLen);
    if lpLine.is_null() {
        return core::ptr::null_mut();
    }
    if *lpLine.offset(0 as isize) == '[' as WCHAR {
        UXINI_UnGetToLine(uf, lpLine);
        return core::ptr::null_mut();
    }
    lpLineEnd = lpLine.offset(dwLen as isize);

    name = lpLine;
    while namelen < dwLen && *lpLine != '=' as WCHAR {
        lpLine = lpLine.offset(1);
        namelen = namelen.wrapping_add(1);
    }
    if *lpLine != '=' as WCHAR {
        return core::ptr::null_mut();
    }
    lpLine = lpLine.offset(1);

    while UXINI_isspace(*name.offset(namelen.wrapping_sub(1 as DWORD) as isize)) != 0 {
        namelen = namelen.wrapping_sub(1);
    }
    while UXINI_isspace(*lpLine) != 0 && lpLine < lpLineEnd {
        lpLine = lpLine.offset(1);
    }
    value = lpLine;
    vallen = (dwLen as isize - value.offset_from(name)) as DWORD;

    *dwNameLen = namelen;
    *dwValueLen = vallen;
    *lpValue = value;

    name
}
#[no_mangle]
pub unsafe extern "C" fn UXINI_FindValue(uf: PUXINI_FILE, lpName: LPCWSTR, lpValue: *mut LPCWSTR, dwValueLen: *mut DWORD) -> BOOL {
    let mut name: LPCWSTR;
    let mut namelen: DWORD = 0;
    loop {
        name = UXINI_GetNextValue(uf, &mut namelen, lpValue, dwValueLen);
        if name.is_null() {
            break;
        }
        if CompareStringW(LOCALE_SYSTEM_DEFAULT, NORM_IGNORECASE, name, namelen as core::ffi::c_int, lpName, -1) == (CSTR_EQUAL as i32) {
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 uxtheme ini file processing
//  *
//  * Copyright (C) 2004 Kevin Koltzau
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "uxthemep.h"
//
// /***********************************************************************
//  * Defines and global variables
//  */
//
// static const WCHAR szTextFileResource[] = {
//     'T','E','X','T','F','I','L','E','\0'
// };
//
// typedef struct _UXINI_FILE {
//     LPCWSTR lpIni;
//     LPCWSTR lpCurLoc;
//     LPCWSTR lpEnd;
// } UXINI_FILE, *PUXINI_FILE;
//
// /***********************************************************************/
//
// /**********************************************************************
//  *      UXINI_LoadINI
//  *
//  * Load a theme INI file out of resources from the specified
//  * theme
//  *
//  * PARAMS
//  *     tf                  Theme to load INI file out of resources
//  *     lpName              Resource name of the INI file
//  *
//  * RETURNS
//  *     INI file, or NULL if not found
//  */
// PUXINI_FILE UXINI_LoadINI(HMODULE hTheme, LPCWSTR lpName) {
//     HRSRC hrsc;
//     LPCWSTR lpThemesIni = NULL;
//     PUXINI_FILE uf;
//     DWORD dwIniSize;
//
//     TRACE("Loading resource INI %s\n", debugstr_w(lpName));
//
//     if((hrsc = FindResourceW(hTheme, lpName, szTextFileResource))) {
//         if(!(lpThemesIni = LoadResource(hTheme, hrsc))) {
//             TRACE("%s resource not found\n", debugstr_w(lpName));
//             return NULL;
//         }
//     }
//
//     dwIniSize = SizeofResource(hTheme, hrsc) / sizeof(WCHAR);
//     uf = HeapAlloc(GetProcessHeap(), 0, sizeof(UXINI_FILE));
//     uf->lpIni = lpThemesIni;
//     uf->lpCurLoc = lpThemesIni;
//     uf->lpEnd = lpThemesIni + dwIniSize;
//     return uf;
// }
//
// /**********************************************************************
//  *      UXINI_CloseINI
//  *
//  * Close an open theme INI file
//  *
//  * PARAMS
//  *     uf                  Theme INI file to close
//  */
// void UXINI_CloseINI(PUXINI_FILE uf)
// {
//     HeapFree(GetProcessHeap(), 0, uf);
// }
//
// /**********************************************************************
//  *      UXINI_eof
//  *
//  * Determines if we are at the end of the INI file
//  *
//  * PARAMS
//  *     uf                  Theme INI file to test
//  */
// static inline BOOL UXINI_eof(PUXINI_FILE uf)
// {
//     return uf->lpCurLoc >= uf->lpEnd;
// }
//
// /**********************************************************************
//  *      UXINI_isspace
//  *
//  * Check if a character is a space character
//  *
//  * PARAMS
//  *     c                   Character to test
//  */
// static inline BOOL UXINI_isspace(WCHAR c)
// {
//     if (isspace(c)) return TRUE;
//     if (c=='\r') return TRUE;
//     return FALSE;
// }
//
// /**********************************************************************
//  *      UXINI_GetNextLine
//  *
//  * Get the next line in the INI file, non NULL terminated
//  * removes whitespace at beginning and end of line, and removes comments
//  *
//  * PARAMS
//  *     uf                  INI file to retrieve next line
//  *     dwLen               Location to store pointer to line length
//  *
//  * RETURNS
//  *     The section name, non NULL terminated
//  */
// static LPCWSTR UXINI_GetNextLine(PUXINI_FILE uf, DWORD *dwLen)
// {
//     LPCWSTR lpLineEnd;
//     LPCWSTR lpLineStart;
//     DWORD len;
//     do {
//         if(UXINI_eof(uf)) return NULL;
//         /* Skip whitespace and empty lines */
//         while(!UXINI_eof(uf) && (UXINI_isspace(*uf->lpCurLoc) || *uf->lpCurLoc == '\n')) uf->lpCurLoc++;
//         lpLineStart = uf->lpCurLoc;
//         lpLineEnd = uf->lpCurLoc;
//         while(!UXINI_eof(uf) && *uf->lpCurLoc != '\n' && *uf->lpCurLoc != ';') lpLineEnd = ++uf->lpCurLoc;
//         /* If comment was found, skip the rest of the line */
//         if(*uf->lpCurLoc == ';')
//             while(!UXINI_eof(uf) && *uf->lpCurLoc != '\n') uf->lpCurLoc++;
//         len = (lpLineEnd - lpLineStart);
//         if(*lpLineStart != ';' && len == 0)
//             return NULL;
//     } while(*lpLineStart == ';');
//     /* Remove whitespace from end of line */
//     while(UXINI_isspace(lpLineStart[len-1])) len--;
//     *dwLen = len;
//
//     return lpLineStart;
// }
//
// static inline void UXINI_UnGetToLine(PUXINI_FILE uf, LPCWSTR lpLine)
// {
//     uf->lpCurLoc = lpLine;
// }
//
// /**********************************************************************
//  *      UXINI_GetNextSection
//  *
//  * Locate the next section in the ini file, and return pointer to
//  * section name, non NULL terminated. Use dwLen to determine length
//  *
//  * PARAMS
//  *     uf                  INI file to search, search starts at current location
//  *     dwLen               Location to store pointer to section name length
//  *
//  * RETURNS
//  *     The section name, non NULL terminated
//  */
// LPCWSTR UXINI_GetNextSection(PUXINI_FILE uf, DWORD *dwLen)
// {
//     LPCWSTR lpLine;
//     while((lpLine = UXINI_GetNextLine(uf, dwLen))) {
//         /* Assuming a ']' ending to the section name */
//         if(lpLine[0] == '[') {
//             lpLine++;
//             *dwLen -= 2;
//             break;
//         }
//     }
//     return lpLine;
// }
//
// /**********************************************************************
//  *      UXINI_FindSection
//  *
//  * Locate a section with the specified name, search starts
//  * at current location in ini file
//  *
//  * PARAMS
//  *     uf                  INI file to search, search starts at current location
//  *     lpName              Name of the section to locate
//  *
//  * RETURNS
//  *     TRUE if section was found, FALSE otherwise
//  */
// BOOL UXINI_FindSection(PUXINI_FILE uf, LPCWSTR lpName)
// {
//     LPCWSTR lpSection;
//     DWORD dwLen;
//     while((lpSection = UXINI_GetNextSection(uf, &dwLen))) {
//         if(CompareStringW(LOCALE_SYSTEM_DEFAULT, NORM_IGNORECASE, lpSection, dwLen, lpName, -1) == CSTR_EQUAL) {
//             return TRUE;
//         }
//     }
//     return FALSE;
// }
//
// /**********************************************************************
//  *      UXINI_GetNextValue
//  *
//  * Locate the next value in the current section
//  *
//  * PARAMS
//  *     uf                  INI file to search, search starts at current location
//  *     dwNameLen            Location to store pointer to value name length
//  *     lpValue              Location to store pointer to the value
//  *     dwValueLen           Location to store pointer to value length
//  *
//  * RETURNS
//  *     The value name, non NULL terminated
//  */
// LPCWSTR UXINI_GetNextValue(PUXINI_FILE uf, DWORD *dwNameLen, LPCWSTR *lpValue, DWORD *dwValueLen)
// {
//     LPCWSTR lpLine;
//     LPCWSTR lpLineEnd;
//     LPCWSTR name = NULL;
//     LPCWSTR value = NULL;
//     DWORD vallen = 0;
//     DWORD namelen = 0;
//     DWORD dwLen;
//     lpLine = UXINI_GetNextLine(uf, &dwLen);
//     if(!lpLine)
//         return NULL;
//     if(lpLine[0] == '[') {
//         UXINI_UnGetToLine(uf, lpLine);
//         return NULL;
//     }
//     lpLineEnd = lpLine + dwLen;
//
//     name = lpLine;
//     while(namelen < dwLen && *lpLine != '=') {
//         lpLine++;
//         namelen++;
//     }
//     if(*lpLine != '=') return NULL;
//     lpLine++;
//
//     /* Remove whitespace from end of name */
//     while(UXINI_isspace(name[namelen-1])) namelen--;
//     /* Remove whitespace from beginning of value */
//     while(UXINI_isspace(*lpLine) && lpLine < lpLineEnd) lpLine++;
//     value = lpLine;
//     vallen = dwLen-(value-name);
//
//     *dwNameLen = namelen;
//     *dwValueLen = vallen;
//     *lpValue = value;
//
//     return name;
// }
//
// /**********************************************************************
//  *      UXINI_FindValue
//  *
//  * Locate a value by name
//  *
//  * PARAMS
//  *     uf                   INI file to search, search starts at current location
//  *     lpName               Value name to locate
//  *     lpValue              Location to store pointer to the value
//  *     dwValueLen           Location to store pointer to value length
//  *
//  * RETURNS
//  *     The value name, non NULL terminated
//  */
// BOOL UXINI_FindValue(PUXINI_FILE uf, LPCWSTR lpName, LPCWSTR *lpValue, DWORD *dwValueLen)
// {
//     LPCWSTR name;
//     DWORD namelen;
//
//     while((name = UXINI_GetNextValue(uf, &namelen, lpValue, dwValueLen))) {
//         if(CompareStringW(LOCALE_SYSTEM_DEFAULT, NORM_IGNORECASE, name, namelen, lpName, -1) == CSTR_EQUAL) {
//             return TRUE;
//         }
//     }
//     return FALSE;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
