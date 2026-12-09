// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::msstyles::MSSTYLES_FindProperty;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyBool;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyColor;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyFont;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyInt;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyIntList;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyMargins;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyPosition;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyRect;
use crate::uxtheme::msstyles::MSSTYLES_GetPropertyString;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GetThemeBool(
    hTheme: HTHEME,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
    iPropId: ::core::ffi::c_int,
    pfVal: *mut BOOL,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(
        pClass,
        iPartId,
        iStateId,
        TMT_BOOL as ::core::ffi::c_int,
        iPropId,
    );
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyBool(tp, pfVal)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeColor(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pColor: *mut COLORREF,
) -> HRESULT {
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    let tp: PTHEME_PROPERTY = MSSTYLES_FindProperty(
        pClass,
        iPartId,
        iStateId,
        (TMT_COLOR) as i32,
        iPropId,
    );
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyColor(tp, pColor)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeEnumValue(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    piVal: *mut core::ffi::c_int,
) -> HRESULT {
    let hr: HRESULT;
    let mut val: [WCHAR; 60] = [0; 60];
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    let tp: PTHEME_PROPERTY = MSSTYLES_FindProperty(
        pClass,
        iPartId,
        iStateId,
        (TMT_ENUM as i32),
        iPropId,
    );
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    hr = MSSTYLES_GetPropertyString(
        tp,
        val.as_mut_ptr() as LPWSTR,
        (core::mem::size_of_val(&val) / core::mem::size_of_val(&val[0]))
            as core::ffi::c_int,
    );
    if hr < 0 {
        return hr;
    }
    if MSSTYLES_LookupEnum(val.as_ptr() as LPCWSTR, iPropId, piVal) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeFilename(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pszThemeFilename: LPWSTR,
    cchMaxBuffChars: core::ffi::c_int,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    tp = MSSTYLES_FindProperty(
        pClass,
        iPartId,
        iStateId,
        TMT_FILENAME as core::ffi::c_int,
        iPropId,
    );
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyString(tp, pszThemeFilename, cchMaxBuffChars)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeFont(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pFont: *mut LOGFONTW,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY;
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FONT) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyFont(tp, hdc, pFont)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeInt(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    piVal: *mut core::ffi::c_int,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_INT) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    return MSSTYLES_GetPropertyInt(tp, piVal);
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeIntList(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pIntList: *mut INTLIST,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_INTLIST) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyIntList(tp, pIntList)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemePosition(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pPoint: *mut POINT,
) -> HRESULT {
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    let tp: PTHEME_PROPERTY = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_POSITION) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyPosition(tp, pPoint)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeRect(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pRect: *mut RECT,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_RECT) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyRect(tp, pRect)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeString(hTheme: HTHEME, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, iPropId: core::ffi::c_int, pszBuff: LPWSTR, cchMaxBuffChars: core::ffi::c_int) -> HRESULT {
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }
    let tp: PTHEME_PROPERTY = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_STRING) as i32, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyString(tp, pszBuff, cchMaxBuffChars)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeMargins(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
    iPropId: ::core::ffi::c_int,
    prc: *mut RECT,
    pMargins: *mut MARGINS,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    memset(
        pMargins as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<MARGINS>() as usize,
    );
    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(
        pClass,
        iPartId,
        iStateId,
        TMT_MARGINS as ::core::ffi::c_int,
        iPropId,
    );
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }
    MSSTYLES_GetPropertyMargins(tp, prc, pMargins)
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeMetric(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
    iPropId: ::core::ffi::c_int,
    piVal: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let mut val: [WCHAR; 60] = [0; 60];
    let mut hr: HRESULT = 0;
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);

    WINE_TRACE!("(%d, %d, %d)\n", iPartId, iStateId, iPropId);

    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, 0, iPropId);
    if tp.is_null() {
        return E_PROP_ID_UNSUPPORTED;
    }

    's_switch: {
        match ((*tp).iPrimitiveType) as u32 {
            TMT_POSITION
            | TMT_MARGINS
            | TMT_INTLIST
            | TMT_SIZE
            | TMT_INT => {
                return MSSTYLES_GetPropertyInt(tp, piVal);
            }
            TMT_BOOL => {
                return MSSTYLES_GetPropertyBool(tp, piVal as *mut BOOL);
            }
            TMT_COLOR => {
                return MSSTYLES_GetPropertyColor(tp, piVal as *mut COLORREF);
            }
            TMT_ENUM => {
                hr = MSSTYLES_GetPropertyString(
                    tp,
                    val.as_mut_ptr() as LPWSTR,
                    (core::mem::size_of::<[WCHAR; 60]>()
                        / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
                );
                if hr < 0 {
                    return hr;
                }
                if MSSTYLES_LookupEnum(val.as_ptr() as LPCWSTR, iPropId, piVal) == 0 {
                    return E_PROP_ID_UNSUPPORTED;
                }
                return S_OK;
            }
            TMT_FILENAME => {
                FIXME!(b"Filename\n\0".as_ptr() as PCHAR);
                break 's_switch;
            }
            _ => {
                break 's_switch;
            }
        }
    }

    E_PROP_ID_UNSUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn GetThemePropertyOrigin(
    hTheme: HTHEME,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    iPropId: core::ffi::c_int,
    pOrigin: *mut PROPERTYORIGIN,
) -> HRESULT {
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    let pClass: PTHEME_CLASS = ValidateHandle(hTheme);
    WINE_TRACE!("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
    if pClass.is_null() {
        return E_HANDLE;
    }
    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, 0, iPropId);
    if tp.is_null() {
        *pOrigin = PO_NOTFOUND;
        return S_OK;
    }
    *pOrigin = (*tp).origin;
    S_OK
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 Theme properties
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
//  *      GetThemeBool                                        (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeBool(HTHEME hTheme, int iPartId, int iStateId,
//                             int iPropId, BOOL *pfVal)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_BOOL, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyBool(tp, pfVal);
// }
//
// /***********************************************************************
//  *      GetThemeColor                                       (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeColor(HTHEME hTheme, int iPartId, int iStateId,
//                              int iPropId, COLORREF *pColor)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_COLOR, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyColor(tp, pColor);
// }
//
// /***********************************************************************
//  *      GetThemeEnumValue                                   (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeEnumValue(HTHEME hTheme, int iPartId, int iStateId,
//                                  int iPropId, int *piVal)
// {
//     HRESULT hr;
//     WCHAR val[60];
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_ENUM, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//
//     hr = MSSTYLES_GetPropertyString(tp, val, sizeof(val)/sizeof(val[0]));
//     if(FAILED(hr))
//         return hr;
//     if(!MSSTYLES_LookupEnum(val, iPropId, piVal))
//         return E_PROP_ID_UNSUPPORTED;
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetThemeFilename                                    (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeFilename(HTHEME hTheme, int iPartId, int iStateId,
//                                 int iPropId, LPWSTR pszThemeFilename,
//                                 int cchMaxBuffChars)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyString(tp, pszThemeFilename, cchMaxBuffChars);
// }
//
// /***********************************************************************
//  *      GetThemeFont                                        (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeFont(HTHEME hTheme, HDC hdc, int iPartId,
//                             int iStateId, int iPropId, LOGFONTW *pFont)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FONT, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyFont(tp, hdc, pFont);
// }
//
// /***********************************************************************
//  *      GetThemeInt                                         (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeInt(HTHEME hTheme, int iPartId, int iStateId,
//                            int iPropId, int *piVal)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_INT, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyInt(tp, piVal);
// }
//
// /***********************************************************************
//  *      GetThemeIntList                                     (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeIntList(HTHEME hTheme, int iPartId, int iStateId,
//                                int iPropId, INTLIST *pIntList)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_INTLIST, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyIntList(tp, pIntList);
// }
//
// /***********************************************************************
//  *      GetThemePosition                                    (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemePosition(HTHEME hTheme, int iPartId, int iStateId,
//                                 int iPropId, POINT *pPoint)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_POSITION, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyPosition(tp, pPoint);
// }
//
// /***********************************************************************
//  *      GetThemeRect                                        (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeRect(HTHEME hTheme, int iPartId, int iStateId,
//                             int iPropId, RECT *pRect)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_RECT, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyRect(tp, pRect);
// }
//
// /***********************************************************************
//  *      GetThemeString                                      (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeString(HTHEME hTheme, int iPartId, int iStateId,
//                               int iPropId, LPWSTR pszBuff, int cchMaxBuffChars)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_STRING, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyString(tp, pszBuff, cchMaxBuffChars);
// }
//
// /***********************************************************************
//  *      GetThemeMargins                                     (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeMargins(HTHEME hTheme, HDC hdc, int iPartId,
//                                int iStateId, int iPropId, RECT *prc,
//                                MARGINS *pMargins)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     memset (pMargins, 0, sizeof (MARGINS));
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_MARGINS, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//     return MSSTYLES_GetPropertyMargins(tp, prc, pMargins);
// }
//
// /***********************************************************************
//  *      GetThemeMetric                                      (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeMetric(HTHEME hTheme, HDC hdc, int iPartId,
//                               int iStateId, int iPropId, int *piVal)
// {
//     PTHEME_PROPERTY tp;
//     WCHAR val[60];
//     HRESULT hr;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, 0, iPropId)))
//         return E_PROP_ID_UNSUPPORTED;
//
//     switch(tp->iPrimitiveType) {
//         case TMT_POSITION: /* Only the X coord is retrieved */
//         case TMT_MARGINS: /* Only the cxLeftWidth member is retrieved */
//         case TMT_INTLIST: /* Only the first int is retrieved */
//         case TMT_SIZE:
//         case TMT_INT:
//             return MSSTYLES_GetPropertyInt(tp, piVal);
//         case TMT_BOOL:
//             return MSSTYLES_GetPropertyBool(tp, piVal);
//         case TMT_COLOR:
//             return MSSTYLES_GetPropertyColor(tp, (COLORREF*)piVal);
//         case TMT_ENUM:
//             hr = MSSTYLES_GetPropertyString(tp, val, sizeof(val)/sizeof(val[0]));
//             if(FAILED(hr))
//                 return hr;
//             if(!MSSTYLES_LookupEnum(val, iPropId, piVal))
//                 return E_PROP_ID_UNSUPPORTED;
//             return S_OK;
//          case TMT_FILENAME:
//              /* Windows does return a value for this, but its value doesn't make sense */
//              FIXME("Filename\n");
//              break;
//     }
//     return E_PROP_ID_UNSUPPORTED;
// }
//
// /***********************************************************************
//  *      GetThemePropertyOrigin                              (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemePropertyOrigin(HTHEME hTheme, int iPartId, int iStateId,
//                                       int iPropId, PROPERTYORIGIN *pOrigin)
// {
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass = ValidateHandle(hTheme);
//
//     TRACE("(%d, %d, %d)\n", iPartId, iStateId, iPropId);
//     if(!pClass)
//         return E_HANDLE;
//
//     if(!(tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, 0, iPropId))) {
//         *pOrigin = PO_NOTFOUND;
//         return S_OK;
//     }
//     *pOrigin = tp->origin;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
