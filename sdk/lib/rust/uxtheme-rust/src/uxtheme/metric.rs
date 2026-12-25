// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysBool(hTheme: HTHEME, iBoolID: ::core::ffi::c_int) -> BOOL {
    let mut hr: HRESULT = 0;
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);
    WINE_TRACE!("(%p, %d)\n", hTheme, iBoolID);
    SetLastError(0 as DWORD);
    if !ptc.is_null() {
        tp = MSSTYLES_FindMetric(
            (*ptc).tf as PTHEME_FILE,
            TMT_BOOL as ::core::ffi::c_int,
            iBoolID,
        );
        if !tp.is_null() {
            hr = MSSTYLES_GetPropertyBool(tp, &mut ret);
            if hr >= 0 {
                return ret;
            } else {
                SetLastError(hr as DWORD);
            }
        }
    }
    if iBoolID == TMT_FLATMENUS as ::core::ffi::c_int {
        if SystemParametersInfoW(
            SPI_GETFLATMENU as UINT,
            0 as UINT,
            &mut ret as *mut BOOL as PVOID,
            0 as UINT,
        ) != 0
        {
            return ret;
        }
    } else {
        FIXME!(b"Unknown bool id: %d\n\0".as_ptr() as PCHAR, iBoolID);
        SetLastError(STG_E_INVALIDPARAMETER as DWORD);
    }
    return FALSE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysColor(hTheme: HTHEME, iColorID: core::ffi::c_int) -> COLORREF {
    let mut hr: HRESULT = 0;
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);
    SetLastError(0);
    if !ptc.is_null() {
        tp = MSSTYLES_FindMetric(
            (*ptc).tf as PTHEME_FILE,
            (TMT_COLOR) as i32,
            iColorID + (TMT_FIRSTCOLOR as c_int),
        );
        if !tp.is_null() {
            let mut color: COLORREF = 0;
            hr = MSSTYLES_GetPropertyColor(tp, core::ptr::addr_of_mut!(color));
            if hr >= 0 {
                return color;
            } else {
                SetLastError(hr as DWORD);
            }
        }
    }
    return GetSysColor(iColorID) as COLORREF;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysColorBrush(hTheme: HTHEME, iColorID: core::ffi::c_int) -> HBRUSH {
    return CreateSolidBrush(GetThemeSysColor(hTheme, iColorID));
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysFont(
    hTheme: HTHEME,
    iFontID: core::ffi::c_int,
    plf: *mut LOGFONTW,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);
    TRACE!(b"(%p, %d)\n\0".as_ptr() as PCHAR, hTheme, iFontID);
    if !ptc.is_null() {
        tp = MSSTYLES_FindMetric((*ptc).tf as PTHEME_FILE, (TMT_FONT) as i32, iFontID);
        if !tp.is_null() {
            let hdc: HDC = GetDC(core::ptr::null_mut());
            hr = MSSTYLES_GetPropertyFont(tp, hdc, plf);
            ReleaseDC(core::ptr::null_mut(), hdc);
            if hr >= 0 {
                return S_OK;
            }
        }
    }
    if (iFontID) as u32 == TMT_ICONTITLEFONT {
        if SystemParametersInfoW(
            SPI_GETICONTITLELOGFONT,
            core::mem::size_of::<LOGFONTW>() as UINT,
            plf as PVOID,
            0,
        ) == 0
        {
            return HRESULT_FROM_WIN32!(GetLastError());
        }
    } else {
        let mut ncm: NONCLIENTMETRICSW = core::mem::zeroed();
        let mut font: *mut LOGFONTW = core::ptr::null_mut();
        ncm.cbSize = core::mem::size_of::<NONCLIENTMETRICSW>() as UINT;
        if SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            core::mem::size_of::<NONCLIENTMETRICSW>() as UINT,
            &mut ncm as *mut _ as PVOID,
            0,
        ) == 0
        {
            return HRESULT_FROM_WIN32!(GetLastError());
        }
        match (iFontID) as u32 {
            TMT_CAPTIONFONT => {
                font = core::ptr::addr_of_mut!(ncm.lfCaptionFont);
            }
            TMT_SMALLCAPTIONFONT => {
                font = core::ptr::addr_of_mut!(ncm.lfSmCaptionFont);
            }
            TMT_MENUFONT => {
                font = core::ptr::addr_of_mut!(ncm.lfMenuFont);
            }
            TMT_STATUSFONT => {
                font = core::ptr::addr_of_mut!(ncm.lfStatusFont);
            }
            TMT_MSGBOXFONT => {
                font = core::ptr::addr_of_mut!(ncm.lfMessageFont);
            }
            _ => {
                FIXME!(b"Unknown FontID: %d\n\0".as_ptr() as PCHAR, iFontID);
            }
        }
        if !font.is_null() {
            *plf = *font;
        } else {
            hr = STG_E_INVALIDPARAMETER;
        }
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysInt(hTheme: HTHEME, iIntID: core::ffi::c_int, piValue: *mut core::ffi::c_int) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);
    if ptc.is_null() {
        return E_HANDLE;
    }
    if iIntID < (TMT_FIRSTINT as c_int) || iIntID > (TMT_LASTINT as c_int) {
        WARN!(b"Unknown IntID: %d\n\0".as_ptr() as PCHAR, iIntID);
        return STG_E_INVALIDPARAMETER;
    }
    tp = MSSTYLES_FindMetric((*ptc).tf as PTHEME_FILE, (TMT_INT) as i32, iIntID);
    if !tp.is_null() {
        return MSSTYLES_GetPropertyInt(tp, piValue);
    }
    E_PROP_ID_UNSUPPORTED
}
#[no_mangle]
pub unsafe extern "system" fn GetThemeSysSize(hTheme: HTHEME, iSizeID: c_int) -> c_int {
    let mut tp: PTHEME_PROPERTY;
    let mut i: c_int;
    let mut id: c_int = -(1);
    let mut metricMap: [c_int; 20] = [
        (SM_CXVSCROLL as i32), (TMT_SCROLLBARWIDTH as c_int) as i32,
        (SM_CYHSCROLL as i32), (TMT_SCROLLBARHEIGHT as c_int) as i32,
        (SM_CXSIZE as i32), (TMT_CAPTIONBARWIDTH as c_int) as i32,
        SM_CYSIZE as c_int, TMT_CAPTIONBARHEIGHT as c_int,
        SM_CXFRAME as c_int, TMT_SIZINGBORDERWIDTH as c_int,
        SM_CYFRAME as c_int, TMT_SIZINGBORDERWIDTH as c_int,
        SM_CXSMSIZE as c_int, TMT_SMCAPTIONBARWIDTH as c_int,
        SM_CYSMSIZE as c_int, TMT_SMCAPTIONBARHEIGHT as c_int,
        SM_CXMENUSIZE as c_int, TMT_MENUBARWIDTH as c_int,
        SM_CYMENUSIZE as c_int, TMT_MENUBARHEIGHT as c_int,
    ];
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);

    if !ptc.is_null() {
        let n: usize = core::mem::size_of_val(&metricMap)
            / core::mem::size_of_val(&metricMap[0 as usize]);
        i = 0;
        while (i as usize) < n {
            if metricMap[i as usize] == iSizeID {
                id = metricMap[(i + 1) as usize];
                break;
            }
            i += 2;
        }
        SetLastError(0 as DWORD);
        if id != -(1) {
            tp = MSSTYLES_FindMetric((*ptc).tf as PTHEME_FILE, (TMT_SIZE) as i32, id);
            if !tp.is_null() {
                if MSSTYLES_GetPropertyInt(tp, core::ptr::addr_of_mut!(i)) >= 0 {
                    return i;
                }
            }
        } else {
            SetLastError(STG_E_INVALIDPARAMETER as DWORD);
            return 0;
        }
    }

    // TODO: Check if this is correct
    // In windows for SM_CXFRAME this function returns what seems to be the non client metric iBorderWidth
    if iSizeID == (SM_CXFRAME as c_int) {
        return GetSystemMetrics((SM_CXFRAME as i32)) - GetSystemMetrics((SM_CXDLGFRAME as i32));
    }
    GetSystemMetrics(iSizeID)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeSysString(
    hTheme: HTHEME,
    iStringID: core::ffi::c_int,
    pszStringBuff: LPWSTR,
    cchMaxStringChars: core::ffi::c_int,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let ptc: PTHEME_CLASS = ValidateHandle(hTheme);

    if ptc.is_null() {
        return E_HANDLE;
    }
    if iStringID < (TMT_FIRSTSTRING as c_int) || iStringID > (TMT_LASTSTRING as c_int) {
        WARN!(
            b"Unknown StringID: %d\n\0".as_ptr() as PCHAR,
            iStringID,
        );
        return STG_E_INVALIDPARAMETER;
    }
    tp = MSSTYLES_FindMetric((*ptc).tf as PTHEME_FILE, (TMT_STRING) as i32, iStringID);
    if !tp.is_null() {
        return MSSTYLES_GetPropertyString(tp, pszStringBuff, cchMaxStringChars);
    }
    return E_PROP_ID_UNSUPPORTED;
}
pub unsafe extern "system" fn GetThemeTransitionDuration(
    hTheme: HTHEME,
    iPartId: ::core::ffi::c_int,
    iStateIdFrom: ::core::ffi::c_int,
    iStateIdTo: ::core::ffi::c_int,
    iPropId: ::core::ffi::c_int,
    pdwDuration: *mut DWORD,
) -> HRESULT {
    let mut intlist: INTLIST = _INTLIST {
        iValueCount: 0,
        iValues: [0; 10],
    };
    let mut hr: HRESULT;

    if pdwDuration.is_null()
        || iStateIdFrom < 1
        || iStateIdTo < 1
    {
        return E_INVALIDARG;
    }

    hr = GetThemeIntList(
        hTheme,
        iPartId,
        0,
        iPropId,
        &mut intlist,
    );
    if hr < 0 {
        if hr == E_PROP_ID_UNSUPPORTED {
            *pdwDuration = 0 as DWORD;
        }

        return hr;
    }

    if intlist.iValueCount < 1
        || iStateIdFrom > intlist.iValues[0 as usize]
        || iStateIdTo > intlist.iValues[0 as usize]
        || intlist.iValueCount
            != 1
                + intlist.iValues[0 as usize]
                    * intlist.iValues[0 as usize]
    {
        *pdwDuration = 0 as DWORD;
        return E_INVALIDARG;
    }

    *pdwDuration = intlist.iValues[(1
        + intlist.iValues[0 as usize]
            * (iStateIdFrom - 1)
        + (iStateIdTo - 1)) as usize] as DWORD;
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 Theme metrics
//  *
//  * Copyright (C) 2003 Kevin Koltzau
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
//  *      GetThemeSysBool                                     (UXTHEME.@)
//  */
// BOOL WINAPI GetThemeSysBool(HTHEME hTheme, int iBoolID)
// {
//     HRESULT hr;
//     PTHEME_PROPERTY tp;
//     BOOL ret;
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     TRACE("(%p, %d)\n", hTheme, iBoolID);
//     SetLastError(0);
//     if(ptc) {
//         if((tp = MSSTYLES_FindMetric(ptc->tf, TMT_BOOL, iBoolID))) {
//             hr = MSSTYLES_GetPropertyBool(tp, &ret);
//             if(SUCCEEDED(hr))
//                 return ret;
//             else
//                 SetLastError(hr);
//        }
//     }
//     if(iBoolID == TMT_FLATMENUS) {
//         if(SystemParametersInfoW(SPI_GETFLATMENU, 0, &ret, 0))
//             return ret;
//     }
//     else {
//         FIXME("Unknown bool id: %d\n", iBoolID);
//         SetLastError(STG_E_INVALIDPARAMETER);
//     }
//     return FALSE;
// }
//
// /***********************************************************************
//  *      GetThemeSysColor                                    (UXTHEME.@)
//  */
// COLORREF WINAPI GetThemeSysColor(HTHEME hTheme, int iColorID)
// {
//     HRESULT hr;
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     TRACE("(%p, %d)\n", hTheme, iColorID);
//     SetLastError(0);
//     if(ptc) {
//         if((tp = MSSTYLES_FindMetric(ptc->tf, TMT_COLOR, iColorID + TMT_FIRSTCOLOR))) {
//             COLORREF color;
//             hr = MSSTYLES_GetPropertyColor(tp, &color);
//             if(SUCCEEDED(hr))
//                 return color;
//             else
//                 SetLastError(hr);
//        }
//     }
//     return GetSysColor(iColorID);
// }
//
// /***********************************************************************
//  *      GetThemeSysColorBrush                               (UXTHEME.@)
//  */
// HBRUSH WINAPI GetThemeSysColorBrush(HTHEME hTheme, int iColorID)
// {
//     TRACE("(%p, %d)\n", hTheme, iColorID);
//     return CreateSolidBrush(GetThemeSysColor(hTheme, iColorID));
// }
//
// /***********************************************************************
//  *      GetThemeSysFont                                     (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeSysFont(HTHEME hTheme, int iFontID, LOGFONTW *plf)
// {
//     HRESULT hr = S_OK;
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     TRACE("(%p, %d)\n", hTheme, iFontID);
//     if(ptc) {
//         if((tp = MSSTYLES_FindMetric(ptc->tf, TMT_FONT, iFontID))) {
//             HDC hdc = GetDC(NULL);
//             hr = MSSTYLES_GetPropertyFont(tp, hdc, plf);
//             ReleaseDC(NULL, hdc);
//             if(SUCCEEDED(hr))
//                 return S_OK;
//        }
//     }
//     if(iFontID == TMT_ICONTITLEFONT) {
//         if(!SystemParametersInfoW(SPI_GETICONTITLELOGFONT, sizeof(LOGFONTW), plf, 0))
//             return HRESULT_FROM_WIN32(GetLastError());
//     }
//     else {
//         NONCLIENTMETRICSW ncm;
//         LOGFONTW *font = NULL;
//         ncm.cbSize = sizeof(NONCLIENTMETRICSW);
//         if(!SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(NONCLIENTMETRICSW), &ncm, 0))
//             return HRESULT_FROM_WIN32(GetLastError());
//         switch(iFontID) {
//             case TMT_CAPTIONFONT: font = &ncm.lfCaptionFont; break;
//             case TMT_SMALLCAPTIONFONT: font = &ncm.lfSmCaptionFont; break;
//             case TMT_MENUFONT: font = &ncm.lfMenuFont; break;
//             case TMT_STATUSFONT: font = &ncm.lfStatusFont; break;
//             case TMT_MSGBOXFONT: font = &ncm.lfMessageFont; break;
//             default: FIXME("Unknown FontID: %d\n", iFontID); break;
//         }
//         if(font) *plf = *font;
//         else     hr = STG_E_INVALIDPARAMETER;
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      GetThemeSysInt                                      (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeSysInt(HTHEME hTheme, int iIntID, int *piValue)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     TRACE("(%p, %d)\n", hTheme, iIntID);
//     if(!ptc)
//         return E_HANDLE;
//     if(iIntID < TMT_FIRSTINT || iIntID > TMT_LASTINT) {
//         WARN("Unknown IntID: %d\n", iIntID);
//         return STG_E_INVALIDPARAMETER;
//     }
//     if((tp = MSSTYLES_FindMetric(ptc->tf , TMT_INT, iIntID)))
//         return MSSTYLES_GetPropertyInt(tp, piValue);
//     return E_PROP_ID_UNSUPPORTED;
// }
//
// /***********************************************************************
//  *      GetThemeSysSize                                     (UXTHEME.@)
//  */
// int WINAPI GetThemeSysSize(HTHEME hTheme, int iSizeID)
// {
//     PTHEME_PROPERTY tp;
//     int i, id = -1;
//     int metricMap[] = {
//         SM_CXVSCROLL, TMT_SCROLLBARWIDTH,
//         SM_CYHSCROLL, TMT_SCROLLBARHEIGHT,
//         SM_CXSIZE, TMT_CAPTIONBARWIDTH,
//         SM_CYSIZE, TMT_CAPTIONBARHEIGHT,
//         SM_CXFRAME, TMT_SIZINGBORDERWIDTH,
//         SM_CYFRAME, TMT_SIZINGBORDERWIDTH, /* There is no TMT_SIZINGBORDERHEIGHT, but this works in windows.. */
//         SM_CXSMSIZE, TMT_SMCAPTIONBARWIDTH,
//         SM_CYSMSIZE, TMT_SMCAPTIONBARHEIGHT,
//         SM_CXMENUSIZE, TMT_MENUBARWIDTH,
//         SM_CYMENUSIZE, TMT_MENUBARHEIGHT
//     };
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     if(ptc) {
//         for(i=0; i<sizeof(metricMap)/sizeof(metricMap[0]); i+=2) {
//             if(metricMap[i] == iSizeID) {
//                 id = metricMap[i+1];
//                 break;
//             }
//         }
//         SetLastError(0);
//         if(id != -1) {
//             if((tp = MSSTYLES_FindMetric(ptc->tf, TMT_SIZE, id))) {
//                 if(SUCCEEDED(MSSTYLES_GetPropertyInt(tp, &i))) {
//                     return i;
//                 }
//             }
//             TRACE("Size %d not found in theme, using system metric\n", iSizeID);
//         }
//         else {
//             SetLastError(STG_E_INVALIDPARAMETER);
//             return 0;
//         }
//     }
//
//
//     // TODO: Check if this is correct
//     // In windows for SM_CXFRAME this function returns what seems to be the non client metric iBorderWidth
//     if (iSizeID == SM_CXFRAME)
//         return GetSystemMetrics(SM_CXFRAME) - GetSystemMetrics(SM_CXDLGFRAME);
//     return GetSystemMetrics(iSizeID);
// }
//
// /***********************************************************************
//  *      GetThemeSysString                                   (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeSysString(HTHEME hTheme, int iStringID,
//                                  LPWSTR pszStringBuff, int cchMaxStringChars)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS ptc = ValidateHandle(hTheme);
//
//     TRACE("(%p, %d)\n", hTheme, iStringID);
//     if(!ptc)
//         return E_HANDLE;
//     if(iStringID < TMT_FIRSTSTRING || iStringID > TMT_LASTSTRING) {
//         WARN("Unknown StringID: %d\n", iStringID);
//         return STG_E_INVALIDPARAMETER;
//     }
//     if((tp = MSSTYLES_FindMetric(ptc->tf, TMT_STRING, iStringID)))
//         return MSSTYLES_GetPropertyString(tp, pszStringBuff, cchMaxStringChars);
//     return E_PROP_ID_UNSUPPORTED;
// }
//
// /***********************************************************************
//  *      GetThemeTransitionDuration                          (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeTransitionDuration(HTHEME hTheme, int iPartId, int iStateIdFrom,
//                                           int iStateIdTo, int iPropId, DWORD *pdwDuration)
// {
//     INTLIST intlist;
//     HRESULT hr;
//
//     TRACE("(%p, %d, %d, %d, %d, %p)\n", hTheme, iPartId, iStateIdFrom, iStateIdTo, iPropId,
//           pdwDuration);
//
//     if (!pdwDuration || iStateIdFrom < 1 || iStateIdTo < 1)
//         return E_INVALIDARG;
//
//     hr = GetThemeIntList(hTheme, iPartId, 0, iPropId, &intlist);
//     if (FAILED(hr))
//     {
//         if (hr == E_PROP_ID_UNSUPPORTED)
//             *pdwDuration = 0;
//
//         return hr;
//     }
//
//     if (intlist.iValueCount < 1 || iStateIdFrom > intlist.iValues[0]
//         || iStateIdTo > intlist.iValues[0]
//         || intlist.iValueCount != 1 + intlist.iValues[0] * intlist.iValues[0])
//     {
//         *pdwDuration = 0;
//         return E_INVALIDARG;
//     }
//
//     *pdwDuration = intlist.iValues[1 + intlist.iValues[0] * (iStateIdFrom - 1) + (iStateIdTo - 1)];
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
