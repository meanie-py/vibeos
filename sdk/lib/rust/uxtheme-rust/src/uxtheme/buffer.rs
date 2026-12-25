// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct paintbuffer {
    pub targetdc: HDC,
    pub memorydc: HDC,
    pub bitmap: HBITMAP,
    pub rect: RECT,
    pub bits: *mut core::ffi::c_void,
}
unsafe extern "C" fn free_paintbuffer(buffer: *mut paintbuffer) {
    DeleteObject((*buffer).bitmap as _);
    DeleteDC((*buffer).memorydc);
    heap_free(buffer as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn get_buffer_obj(handle: HPAINTBUFFER) -> *mut paintbuffer {
    return handle as *mut paintbuffer;
}

// buffer.c: char bmibuf[FIELD_OFFSET(BITMAPINFO, bmiColors[256])] (msvc: offset + 256 RGBQUADs).
#[cfg(target_env = "msvc")]
const BMIBUF_LEN: usize = FIELD_OFFSET!(BITMAPINFO, bmiColors) as usize + 256 * ::core::mem::size_of::<RGBQUAD>();
#[cfg(not(target_env = "msvc"))]
const BMIBUF_LEN: usize = FIELD_OFFSET!(BITMAPINFO, bmiColors[256]) as usize;

pub unsafe extern "system" fn BufferedPaintInit() -> HRESULT {
    FIXME!(b"Stub ()\n\0".as_ptr() as PCHAR);
    S_OK
}

pub unsafe extern "system" fn BufferedPaintUnInit() -> HRESULT {
    FIXME!(b"Stub ()\n\0".as_ptr() as PCHAR);
    S_OK
}
pub unsafe extern "system" fn BeginBufferedPaint(
    targetdc: HDC,
    rect: *const RECT,
    format: BP_BUFFERFORMAT,
    params: *mut BP_PAINTPARAMS,
    retdc: *mut HDC,
) -> HPAINTBUFFER {
    let bmibuf_len: usize = BMIBUF_LEN;
    // u32 words keep the byte buffer 4-aligned for the BITMAPINFO cast (no alloc in no_std).
    let mut bmibuf_words = [0u32; (BMIBUF_LEN + 3) / 4];
    let bmibuf: *mut ::core::ffi::c_char = bmibuf_words.as_mut_ptr() as *mut ::core::ffi::c_char;
    let bmi: *mut BITMAPINFO = bmibuf as *mut BITMAPINFO;
    let mut buffer: *mut paintbuffer = core::ptr::null_mut();

    if !retdc.is_null() {
        *retdc = core::ptr::null_mut();
    }

    if targetdc.is_null() || IsRectEmpty(rect as LPCRECT) != 0 {
        return core::ptr::null_mut();
    }

    if !params.is_null() {
        FIXME!(b"painting parameters are ignored\n\0".as_ptr() as PCHAR);
    }

    buffer = heap_alloc((core::mem::size_of::<paintbuffer>() as SIZE_T) as _) as *mut paintbuffer;
    (*buffer).targetdc = targetdc;
    (*buffer).rect = *rect;
    (*buffer).memorydc = CreateCompatibleDC(targetdc);

    match format {
        BPBF_COMPATIBLEBITMAP => {
            (*buffer).bitmap = CreateCompatibleBitmap(
                targetdc,
                (*rect).right - (*rect).left,
                (*rect).bottom - (*rect).top,
            );
            (*buffer).bits = core::ptr::null_mut();
        }
        BPBF_DIB | BPBF_TOPDOWNDIB | BPBF_TOPDOWNMONODIB => {
            memset(
                bmi as *mut ::core::ffi::c_void,
                0,
                bmibuf_len as size_t,
            );
            (*bmi).bmiHeader.biSize = ::core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
            (*bmi).bmiHeader.biHeight = if format == BPBF_DIB {
                (*rect).bottom - (*rect).top
            } else {
                -((*rect).bottom - (*rect).top)
            };
            (*bmi).bmiHeader.biWidth = (*rect).right - (*rect).left;
            (*bmi).bmiHeader.biBitCount = (if format == BPBF_TOPDOWNMONODIB {
                1
            } else {
                32
            }) as WORD;
            (*bmi).bmiHeader.biPlanes = 1 as WORD;
            (*bmi).bmiHeader.biCompression = BI_RGB as DWORD;
            (*buffer).bitmap = CreateDIBSection(
                (*buffer).memorydc,
                bmi,
                DIB_RGB_COLORS as UINT,
                core::ptr::addr_of_mut!((*buffer).bits),
                core::ptr::null_mut(),
                0 as DWORD,
            );
        }
        _ => {
            WARN!(
                b"Unknown buffer format %d\n\0".as_ptr() as PCHAR,
                format as ::core::ffi::c_int,
            );
            (*buffer).bitmap = core::ptr::null_mut();
            free_paintbuffer(buffer);
            return core::ptr::null_mut();
        }
    }

    if (*buffer).bitmap.is_null() {
        WARN!(b"Failed to create buffer bitmap\n\0".as_ptr() as PCHAR);
        free_paintbuffer(buffer);
        return core::ptr::null_mut();
    }

    SetWindowOrgEx(
        (*buffer).memorydc,
        (*rect).left,
        (*rect).top,
        core::ptr::null_mut(),
    );
    IntersectClipRect(
        (*buffer).memorydc,
        (*rect).left,
        (*rect).top,
        (*rect).right,
        (*rect).bottom,
    );
    DeleteObject(SelectObject(
        (*buffer).memorydc,
        (*buffer).bitmap as HGDIOBJ,
    ));

    *retdc = (*buffer).memorydc;

    buffer as HPAINTBUFFER
}
pub unsafe extern "system" fn EndBufferedPaint(bufferhandle: HPAINTBUFFER, update: BOOL) -> HRESULT {
    let buffer: *mut paintbuffer = get_buffer_obj(bufferhandle);

    if buffer.is_null() {
        return E_INVALIDARG;
    }

    if update != 0 {
        if BitBlt(
            (*buffer).targetdc,
            (*buffer).rect.left as INT,
            (*buffer).rect.top as INT,
            (*buffer).rect.right as INT - (*buffer).rect.left as INT,
            (*buffer).rect.bottom as INT - (*buffer).rect.top as INT,
            (*buffer).memorydc,
            (*buffer).rect.left as INT,
            (*buffer).rect.top as INT,
            SRCCOPY as DWORD,
        ) == 0
        {
            WARN!(b"BitBlt() failed\n\0".as_ptr() as PCHAR);
        }
    }

    free_paintbuffer(buffer);
    return S_OK;
}

pub unsafe extern "system" fn BufferedPaintClear(
    hBufferedPaint: HPAINTBUFFER,
    prc: *const RECT,
) -> HRESULT {
    FIXME!(b"Stub (%p %p)\n\0".as_ptr() as PCHAR, hBufferedPaint, prc);
    E_NOTIMPL
}

pub unsafe extern "system" fn BufferedPaintSetAlpha(
    hBufferedPaint: HPAINTBUFFER,
    prc: *const RECT,
    alpha: BYTE,
) -> HRESULT {
    FIXME!(b"Stub (%p %p %u)\n\0".as_ptr() as PCHAR, hBufferedPaint, prc, alpha as ::core::ffi::c_uint);
    E_NOTIMPL
}
pub unsafe extern "system" fn GetBufferedPaintBits(bufferhandle: HPAINTBUFFER, bits: *mut *mut RGBQUAD, width: *mut core::ffi::c_int) -> HRESULT {
    let buffer: *mut paintbuffer = get_buffer_obj(bufferhandle);
    if bits.is_null() || width.is_null() {
        return E_POINTER;
    }
    if buffer.is_null() || (*buffer).bits.is_null() {
        return E_FAIL;
    }
    *bits = (*buffer).bits as *mut RGBQUAD;
    *width = ((*buffer).rect.right - (*buffer).rect.left) as core::ffi::c_int;
    return S_OK;
}
pub unsafe extern "system" fn GetBufferedPaintDC(bufferhandle: HPAINTBUFFER) -> HDC {
    let buffer: *mut paintbuffer = get_buffer_obj(bufferhandle);

    if !buffer.is_null() {
        (*buffer).memorydc
    } else {
        core::ptr::null_mut()
    }
}
pub unsafe extern "system" fn GetBufferedPaintTargetDC(bufferhandle: HPAINTBUFFER) -> HDC {
    let buffer: *mut paintbuffer = get_buffer_obj(bufferhandle);

    if !buffer.is_null() {
        (*buffer).targetdc
    } else {
        core::ptr::null_mut()
    }
}
pub unsafe extern "system" fn GetBufferedPaintTargetRect(bufferhandle: HPAINTBUFFER, rect: *mut RECT) -> HRESULT {
    let buffer: *mut paintbuffer = get_buffer_obj(bufferhandle);

    if rect.is_null() {
        return E_POINTER;
    }

    if buffer.is_null() {
        return E_FAIL;
    }

    *rect = (*buffer).rect;
    return S_OK;
}

pub unsafe extern "system" fn BeginBufferedAnimation(
    hwnd: HWND,
    hdcTarget: HDC,
    rcTarget: *const RECT,
    dwFormat: BP_BUFFERFORMAT,
    pPaintParams: *mut BP_PAINTPARAMS,
    pAnimationParams: *mut BP_ANIMATIONPARAMS,
    phdcFrom: *mut HDC,
    phdcTo: *mut HDC,
) -> HANIMATIONBUFFER {
    FIXME!(b"Stub (%p %p %p %u %p %p %p %p)\n\0".as_ptr() as PCHAR, hwnd, hdcTarget, rcTarget, dwFormat as ::core::ffi::c_uint, pPaintParams, pAnimationParams, phdcFrom, phdcTo);
    NULL
}

pub unsafe extern "system" fn BufferedPaintRenderAnimation(hwnd: HWND, hdcTarget: HDC) -> BOOL {
    FIXME!(b"Stub (%p %p)\n\0".as_ptr() as PCHAR, hwnd, hdcTarget);
    (FALSE as i32)
}

pub unsafe extern "system" fn BufferedPaintStopAllAnimations(hwnd: HWND) -> HRESULT {
    FIXME!(b"Stub (%p)\n\0".as_ptr() as PCHAR, hwnd);
    E_NOTIMPL
}

pub unsafe extern "system" fn EndBufferedAnimation(
    hbpAnimation: HANIMATIONBUFFER,
    fUpdateTarget: BOOL,
) -> HRESULT {
    FIXME!(b"Stub (%p %u)\n\0".as_ptr() as PCHAR, hbpAnimation, fUpdateTarget as ::core::ffi::c_uint);
    E_NOTIMPL
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * uxtheme Double-buffered Drawing API
//  *
//  * Copyright (C) 2008 Reece H. Dunn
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
// #include <wine/heap.h>
//
// struct paintbuffer
// {
//     HDC targetdc;
//     HDC memorydc;
//     HBITMAP bitmap;
//     RECT rect;
//     void *bits;
// };
//
// static void free_paintbuffer(struct paintbuffer *buffer)
// {
//     DeleteObject(buffer->bitmap);
//     DeleteDC(buffer->memorydc);
//     heap_free(buffer);
// }
//
// static struct paintbuffer *get_buffer_obj(HPAINTBUFFER handle)
// {
//     return handle;
// }
//
// /***********************************************************************
//  *      BufferedPaintInit                                  (UXTHEME.@)
//  */
// HRESULT WINAPI BufferedPaintInit(VOID)
// {
//     FIXME("Stub ()\n");
//     return S_OK;
// }
//
// /***********************************************************************
//  *      BufferedPaintUnInit                                (UXTHEME.@)
//  */
// HRESULT WINAPI BufferedPaintUnInit(VOID)
// {
//     FIXME("Stub ()\n");
//     return S_OK;
// }
//
// /***********************************************************************
//  *      BeginBufferedPaint                                 (UXTHEME.@)
//  */
// HPAINTBUFFER WINAPI BeginBufferedPaint(HDC targetdc, const RECT *rect,
//         BP_BUFFERFORMAT format, BP_PAINTPARAMS *params, HDC *retdc)
// {
// #if (defined(_MSC_VER))
//     char bmibuf[FIELD_OFFSET(BITMAPINFO, bmiColors) + 256 * sizeof(RGBQUAD)];
// #else
//     char bmibuf[FIELD_OFFSET(BITMAPINFO, bmiColors[256])];
// #endif
//     BITMAPINFO *bmi = (BITMAPINFO *)bmibuf;
//     struct paintbuffer *buffer;
//
//     TRACE("(%p %s %d %p %p)\n", targetdc, wine_dbgstr_rect(rect), format,
//           params, retdc);
//
//     if (retdc)
//         *retdc = NULL;
//
//     if (!targetdc || IsRectEmpty(rect))
//         return NULL;
//
//     if (params)
//         FIXME("painting parameters are ignored\n");
//
//     buffer = heap_alloc(sizeof(*buffer));
//     buffer->targetdc = targetdc;
//     buffer->rect = *rect;
//     buffer->memorydc = CreateCompatibleDC(targetdc);
//
//     switch (format)
//     {
//     case BPBF_COMPATIBLEBITMAP:
//         buffer->bitmap = CreateCompatibleBitmap(targetdc, rect->right - rect->left, rect->bottom - rect->top);
//         buffer->bits = NULL;
//         break;
//     case BPBF_DIB:
//     case BPBF_TOPDOWNDIB:
//     case BPBF_TOPDOWNMONODIB:
//         /* create DIB section */
//         memset(bmi, 0, sizeof(bmibuf));
//         bmi->bmiHeader.biSize = sizeof(bmi->bmiHeader);
//         bmi->bmiHeader.biHeight = format == BPBF_DIB ? rect->bottom - rect->top :
//                 -(rect->bottom - rect->top);
//         bmi->bmiHeader.biWidth = rect->right - rect->left;
//         bmi->bmiHeader.biBitCount = format == BPBF_TOPDOWNMONODIB ? 1 : 32;
//         bmi->bmiHeader.biPlanes = 1;
//         bmi->bmiHeader.biCompression = BI_RGB;
//         buffer->bitmap = CreateDIBSection(buffer->memorydc, bmi, DIB_RGB_COLORS, &buffer->bits, NULL, 0);
//         break;
//     default:
//         WARN("Unknown buffer format %d\n", format);
//         buffer->bitmap = NULL;
//         free_paintbuffer(buffer);
//         return NULL;
//     }
//
//     if (!buffer->bitmap)
//     {
//         WARN("Failed to create buffer bitmap\n");
//         free_paintbuffer(buffer);
//         return NULL;
//     }
//
//     SetWindowOrgEx(buffer->memorydc, rect->left, rect->top, NULL);
//     IntersectClipRect(buffer->memorydc, rect->left, rect->top, rect->right, rect->bottom);
//     DeleteObject(SelectObject(buffer->memorydc, buffer->bitmap));
//
//     *retdc = buffer->memorydc;
//
//     return (HPAINTBUFFER)buffer;
// }
//
//
// /***********************************************************************
//  *      EndBufferedPaint                                   (UXTHEME.@)
//  */
// HRESULT WINAPI EndBufferedPaint(HPAINTBUFFER bufferhandle, BOOL update)
// {
//     struct paintbuffer *buffer = get_buffer_obj(bufferhandle);
//
//     TRACE("(%p %d)\n", bufferhandle, update);
//
//     if (!buffer)
//         return E_INVALIDARG;
//
//     if (update)
//     {
//         if (!BitBlt(buffer->targetdc, buffer->rect.left, buffer->rect.top,
//                 buffer->rect.right - buffer->rect.left, buffer->rect.bottom - buffer->rect.top,
//                 buffer->memorydc, buffer->rect.left, buffer->rect.top, SRCCOPY))
//         {
//             WARN("BitBlt() failed\n");
//         }
//     }
//
//     free_paintbuffer(buffer);
//     return S_OK;
// }
//
// /***********************************************************************
//  *      BufferedPaintClear                                 (UXTHEME.@)
//  */
// HRESULT WINAPI BufferedPaintClear(HPAINTBUFFER hBufferedPaint, const RECT *prc)
// {
//     FIXME("Stub (%p %p)\n", hBufferedPaint, prc);
//     return E_NOTIMPL;
// }
//
// /***********************************************************************
//  *      BufferedPaintSetAlpha                              (UXTHEME.@)
//  */
// HRESULT WINAPI BufferedPaintSetAlpha(HPAINTBUFFER hBufferedPaint, const RECT *prc, BYTE alpha)
// {
//     FIXME("Stub (%p %p %u)\n", hBufferedPaint, prc, alpha);
//     return E_NOTIMPL;
// }
//
// /***********************************************************************
//  *      GetBufferedPaintBits                               (UXTHEME.@)
//  */
// HRESULT WINAPI GetBufferedPaintBits(HPAINTBUFFER bufferhandle, RGBQUAD **bits, int *width)
// {
//     struct paintbuffer *buffer = get_buffer_obj(bufferhandle);
//
//     TRACE("(%p %p %p)\n", buffer, bits, width);
//
//     if (!bits || !width)
//         return E_POINTER;
//
//     if (!buffer || !buffer->bits)
//         return E_FAIL;
//
//     *bits = buffer->bits;
//     *width = buffer->rect.right - buffer->rect.left;
//
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetBufferedPaintDC                                 (UXTHEME.@)
//  */
// HDC WINAPI GetBufferedPaintDC(HPAINTBUFFER bufferhandle)
// {
//     struct paintbuffer *buffer = get_buffer_obj(bufferhandle);
//
//     TRACE("(%p)\n", buffer);
//
//     return buffer ? buffer->memorydc : NULL;
// }
//
// /***********************************************************************
//  *      GetBufferedPaintTargetDC                           (UXTHEME.@)
//  */
// HDC WINAPI GetBufferedPaintTargetDC(HPAINTBUFFER bufferhandle)
// {
//     struct paintbuffer *buffer = get_buffer_obj(bufferhandle);
//
//     TRACE("(%p)\n", buffer);
//
//     return buffer ? buffer->targetdc : NULL;
// }
//
// /***********************************************************************
//  *      GetBufferedPaintTargetRect                         (UXTHEME.@)
//  */
// HRESULT WINAPI GetBufferedPaintTargetRect(HPAINTBUFFER bufferhandle, RECT *rect)
// {
//     struct paintbuffer *buffer = get_buffer_obj(bufferhandle);
//
//     TRACE("(%p %p)\n", buffer, rect);
//
//     if (!rect)
//         return E_POINTER;
//
//     if (!buffer)
//         return E_FAIL;
//
//     *rect = buffer->rect;
//     return S_OK;
// }
//
// /***********************************************************************
//  *      BeginBufferedAnimation                             (UXTHEME.@)
//  */
// HANIMATIONBUFFER WINAPI BeginBufferedAnimation(HWND hwnd, HDC hdcTarget, const RECT *rcTarget,
//                                                BP_BUFFERFORMAT dwFormat, BP_PAINTPARAMS *pPaintParams,
//                                                BP_ANIMATIONPARAMS *pAnimationParams, HDC *phdcFrom,
//                                                HDC *phdcTo)
// {
//     FIXME("Stub (%p %p %p %u %p %p %p %p)\n", hwnd, hdcTarget, rcTarget, dwFormat,
//           pPaintParams, pAnimationParams, phdcFrom, phdcTo);
//
//     return NULL;
// }
//
// /***********************************************************************
//  *      BufferedPaintRenderAnimation                       (UXTHEME.@)
//  */
// BOOL WINAPI BufferedPaintRenderAnimation(HWND hwnd, HDC hdcTarget)
// {
//     FIXME("Stub (%p %p)\n", hwnd, hdcTarget);
//
//     return FALSE;
// }
//
// /***********************************************************************
//  *      BufferedPaintStopAllAnimations                     (UXTHEME.@)
//  */
// HRESULT WINAPI BufferedPaintStopAllAnimations(HWND hwnd)
// {
//     FIXME("Stub (%p)\n", hwnd);
//
//     return E_NOTIMPL;
// }
//
// /***********************************************************************
//  *      EndBufferedAnimation                               (UXTHEME.@)
//  */
// HRESULT WINAPI EndBufferedAnimation(HANIMATIONBUFFER hbpAnimation, BOOL fUpdateTarget)
// {
//     FIXME("Stub (%p %u)\n", hbpAnimation, fUpdateTarget);
//
//     return E_NOTIMPL;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
