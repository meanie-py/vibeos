use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut HDD_FirstHdd: *mut WINE_HDD = ::core::ptr::null::<WINE_HDD>() as *mut WINE_HDD;

static mut HDD_HandleRef: UINT_PTR = 1 as UINT_PTR;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WINE_HDD {
    pub hdc: HDC,
    pub dxDst: INT,
    pub dyDst: INT,
    pub lpbi: LPBITMAPINFOHEADER,
    pub dxSrc: INT,
    pub dySrc: INT,
    pub hpal: HPALETTE,
    pub begun: BOOL,
    pub lpbiOut: LPBITMAPINFOHEADER,
    pub hic: HIC,
    pub hMemDC: HDC,
    pub hOldDib: HBITMAP,
    pub hDib: HBITMAP,
    pub lpvbits: LPVOID,
    pub hSelf: HDRAWDIB,
    pub next: *mut WINE_HDD,
}

// WINE_DEFAULT_DEBUG_CHANNEL(msvideo): debug channel is provided by the crate's DPRINT/WARN/ERR macros.

unsafe extern "C" fn num_colours(lpbi: *const BITMAPINFOHEADER) -> core::ffi::c_int {
    if (*lpbi).biClrUsed != 0 {
        return (*lpbi).biClrUsed as core::ffi::c_int;
    }
    if (*lpbi).biBitCount as core::ffi::c_int <= 8 {
        return 1 << (*lpbi).biBitCount as core::ffi::c_int;
    }
    return 0;
}

unsafe extern "C" fn MSVIDEO_GetHddPtr(hd: HDRAWDIB) -> *mut WINE_HDD {
    let mut hdd: *mut WINE_HDD = core::ptr::null_mut();
    hdd = HDD_FirstHdd;
    while !hdd.is_null() && (*hdd).hSelf != hd {
        hdd = (*hdd).next;
    }
    return hdd;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibOpen() -> HDRAWDIB {
    let mut whdd: *mut WINE_HDD = core::ptr::null_mut();

    whdd = calloc(1 as usize, core::mem::size_of::<WINE_HDD>() as usize) as *mut WINE_HDD;

    while !MSVIDEO_GetHddPtr(HDD_HandleRef as HDRAWDIB).is_null() {
        HDD_HandleRef = HDD_HandleRef.wrapping_add(1);
    }
    let fresh15 = HDD_HandleRef;
    HDD_HandleRef = HDD_HandleRef.wrapping_add(1);
    (*whdd).hSelf = fresh15 as HDRAWDIB;

    (*whdd).next = HDD_FirstHdd;
    HDD_FirstHdd = whdd;

    return (*whdd).hSelf;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibClose(hdd: HDRAWDIB) -> BOOL {
    let whdd: *mut WINE_HDD = MSVIDEO_GetHddPtr(hdd);
    let mut p: *mut *mut WINE_HDD;

    if whdd.is_null() {
        return (FALSE) as BOOL;
    }

    if (*whdd).begun != 0 {
        DrawDibEnd(hdd);
    }

    p = core::ptr::addr_of_mut!(HDD_FirstHdd);
    while !(*p).is_null() {
        if *p == whdd {
            *p = (*whdd).next;
            break;
        }
        p = core::ptr::addr_of_mut!((**p).next);
    }

    free(whdd as *mut core::ffi::c_void);

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn DrawDibEnd(hdd: HDRAWDIB) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut whdd: *mut WINE_HDD = MSVIDEO_GetHddPtr(hdd);

    if whdd.is_null() {
        return (FALSE) as BOOL;
    }

    (*whdd).hpal = core::ptr::null_mut(); /* Do not free this */
    (*whdd).hdc = core::ptr::null_mut();
    free((*whdd).lpbi as *mut core::ffi::c_void);
    (*whdd).lpbi = core::ptr::null_mut();
    free((*whdd).lpbiOut as *mut core::ffi::c_void);
    (*whdd).lpbiOut = core::ptr::null_mut();

    (*whdd).begun = (FALSE as i32);

    /*if (whdd->lpvbits)
      free(whdd->lpvbuf);*/

    if !(*whdd).hMemDC.is_null() {
        SelectObject((*whdd).hMemDC, (*whdd).hOldDib as HGDIOBJ);
        DeleteDC((*whdd).hMemDC);
        (*whdd).hMemDC = core::ptr::null_mut();
    }

    if !(*whdd).hDib.is_null() {
        DeleteObject((*whdd).hDib as HGDIOBJ);
    }
    (*whdd).hDib = core::ptr::null_mut();

    if !(*whdd).hic.is_null() {
        ICDecompressEnd!((*whdd).hic);
        ICClose((*whdd).hic);
        (*whdd).hic = core::ptr::null_mut();
    }

    (*whdd).lpvbits = core::ptr::null_mut();

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibBegin(
    hdd: HDRAWDIB,
    hdc: HDC,
    dxDst: INT,
    dyDst: INT,
    lpbi: LPBITMAPINFOHEADER,
    dxSrc: INT,
    dySrc: INT,
    wFlags: UINT,
) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut whdd: *mut WINE_HDD;

    if wFlags & !(DDF_BUFFER) != 0 {
        FIXME!("wFlags == 0x%08x not handled\n", wFlags & !(DDF_BUFFER));
    }

    whdd = MSVIDEO_GetHddPtr(hdd);
    if whdd.is_null() {
        return (FALSE) as BOOL;
    }

    if (*whdd).begun != 0 {
        DrawDibEnd(hdd);
    }

    if (*lpbi).biCompression != 0 {
        let mut size: DWORD = 0;

        (*whdd).hic = ICOpen(
            ICTYPE_VIDEO,
            (*lpbi).biCompression,
            ICMODE_DECOMPRESS,
        );
        if (*whdd).hic.is_null() {
            WARN!(
                "Could not open IC. biCompression == 0x%08lx\n",
                (*lpbi).biCompression
            );
            ret = (FALSE) as BOOL;
        }

        if ret != 0 {
            size = ICDecompressGetFormat!((*whdd).hic, lpbi, core::ptr::null_mut::<BITMAPINFO>()) as DWORD;
            if size == ICERR_UNSUPPORTED as DWORD {
                WARN!("Codec doesn't support GetFormat, giving up.\n");
                ret = (FALSE) as BOOL;
            }
        }

        if ret != 0 {
            (*whdd).lpbiOut = malloc(size as usize) as LPBITMAPINFOHEADER;

            if ICDecompressGetFormat!((*whdd).hic, lpbi, (*whdd).lpbiOut)
                != ICERR_OK as LONG
            {
                ret = (FALSE) as BOOL;
            }
        }

        if ret != 0 {
            /* FIXME: Use Ex functions if available? */
            if ICDecompressBegin!((*whdd).hic, lpbi, (*whdd).lpbiOut)
                != ICERR_OK as LRESULT
            {
                ret = (FALSE) as BOOL;
            }
        }
    } else {
        let mut dwSize: DWORD;

        if (*lpbi).biHeight <= 0 {
            /* we don't draw inverted DIBs */
            ret = (FALSE) as BOOL;
        } else {
            dwSize = ((*lpbi).biSize as usize).wrapping_add(
                (num_colours(lpbi as *const BITMAPINFOHEADER) as usize)
                    .wrapping_mul(core::mem::size_of::<RGBQUAD>() as usize),
            ) as DWORD;
            (*whdd).lpbiOut = malloc(dwSize as usize) as LPBITMAPINFOHEADER;
            memcpy(
                (*whdd).lpbiOut as *mut core::ffi::c_void,
                lpbi as *const core::ffi::c_void,
                dwSize as usize,
            );
        }
    }

    if ret != 0 {
        /* whdd->lpvbuf = malloc(whdd->lpbiOut->biSizeImage); */

        (*whdd).hMemDC = CreateCompatibleDC(hdc);
        (*whdd).hDib = CreateDIBSection(
            (*whdd).hMemDC,
            (*whdd).lpbiOut as *mut BITMAPINFO,
            DIB_RGB_COLORS,
            core::ptr::addr_of_mut!((*whdd).lpvbits),
            core::ptr::null_mut(),
            0,
        );
        if !(*whdd).hDib.is_null() {
            /* nothing */
        } else {
            ret = (FALSE) as BOOL;
            /* nothing */
        }
        (*whdd).hOldDib = SelectObject((*whdd).hMemDC, ((*whdd).hDib).cast()) as HBITMAP;
    }

    if ret != 0 {
        (*whdd).hdc = hdc;
        (*whdd).dxDst = dxDst;
        (*whdd).dyDst = dyDst;
        (*whdd).lpbi = malloc((*lpbi).biSize as usize) as LPBITMAPINFOHEADER;
        memcpy(
            (*whdd).lpbi as *mut core::ffi::c_void,
            lpbi as *const core::ffi::c_void,
            (*lpbi).biSize as usize,
        );
        (*whdd).dxSrc = dxSrc;
        (*whdd).dySrc = dySrc;
        (*whdd).begun = (TRUE as i32);
        (*whdd).hpal = core::ptr::null_mut();
    } else {
        if !(*whdd).hic.is_null() {
            ICClose((*whdd).hic);
        }
        free((*whdd).lpbiOut as *mut core::ffi::c_void);
        (*whdd).lpbiOut = core::ptr::null_mut();
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibDraw(
    hdd: HDRAWDIB,
    hdc: HDC,
    xDst: INT,
    yDst: INT,
    mut dxDst: INT,
    mut dyDst: INT,
    lpbi: LPBITMAPINFOHEADER,
    mut lpBits: LPVOID,
    xSrc: INT,
    ySrc: INT,
    mut dxSrc: INT,
    mut dySrc: INT,
    wFlags: UINT,
) -> BOOL {
    let mut whdd: *mut WINE_HDD;
    let mut ret: BOOL;
    let mut reopen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

    whdd = MSVIDEO_GetHddPtr(hdd);
    if whdd.is_null() {
        return FALSE as BOOL;
    }

    if (wFlags & !(DDF_SAME_HDC | DDF_SAME_DRAW | DDF_NOTKEYFRAME | DDF_UPDATE | DDF_DONTDRAW | DDF_BACKGROUNDPAL) as UINT) != 0 {
        FIXME!("wFlags == 0x%08x not handled\n", wFlags);
    }

    if lpBits.is_null() {
        /* Undocumented? */
        lpBits = (lpbi as LPSTR)
            .offset((*lpbi).biSize as WORD as isize)
            .offset(
                ((num_colours(lpbi as *const BITMAPINFOHEADER) as usize)
                    .wrapping_mul(::core::mem::size_of::<RGBQUAD>()))
                    as WORD as isize,
            ) as LPVOID;
    }

    /* Check if anything changed from the parameters passed and our struct.
     * If anything changed we need to run DrawDibBegin again to ensure we
     * can support the changes.
     */
    if (*whdd).begun == 1 as BOOL {
        reopen = 1 as ::core::ffi::c_int;
    } else if (wFlags & (DDF_SAME_HDC as UINT)) == 0 && (*whdd).hdc != hdc {
        reopen = 2 as ::core::ffi::c_int;
    } else if (wFlags & (DDF_SAME_DRAW as UINT)) == 0 {
        if (*whdd).lpbi != lpbi
            && memcmp(
                lpbi as *const ::core::ffi::c_void,
                (*whdd).lpbi as *const ::core::ffi::c_void,
                ::core::mem::size_of::<BITMAPINFOHEADER>() as usize,
            ) != 0
        {
            reopen = 3 as ::core::ffi::c_int;
        } else if (*whdd).dxSrc != dxSrc {
            reopen = 4 as ::core::ffi::c_int;
        } else if (*whdd).dySrc != dySrc {
            reopen = 5 as ::core::ffi::c_int;
        } else if (*whdd).dxDst != dxDst {
            reopen = 6 as ::core::ffi::c_int;
        } else if (*whdd).dyDst != dyDst {
            reopen = 7 as ::core::ffi::c_int;
        }
    }
    if reopen != 0 {
        TRACE!("Something changed (reason %d)!\n", reopen);
        ret = DrawDibBegin(
            hdd,
            hdc,
            dxDst,
            dyDst,
            lpbi,
            dxSrc,
            dySrc,
            0 as UINT,
        );
        if ret == 0 {
            return ret;
        }
    }

    /* If source dimensions are not specified derive them from bitmap header */
    if dxSrc == -1 && dySrc == -1 {
        dxSrc = (*lpbi).biWidth as INT;
        dySrc = (*lpbi).biHeight as INT;
    }
    /* If destination dimensions are not specified derive them from source */
    if dxDst == -1 && dyDst == -1 {
        dxDst = dxSrc;
        dyDst = dySrc;
    }

    if (wFlags & (DDF_UPDATE as UINT)) == 0 {
        if (*lpbi).biCompression != 0 {
            let mut flags: DWORD = 0 as DWORD;

            TRACE!("Compression == 0x%08lx\n", (*lpbi).biCompression);

            if (wFlags & (DDF_NOTKEYFRAME as UINT)) != 0 {
                flags |= ICDECOMPRESS_NOTKEYFRAME as DWORD;
            }

            ICDecompress(
                (*whdd).hic,
                flags,
                lpbi,
                lpBits,
                (*whdd).lpbiOut,
                (*whdd).lpvbits,
            );
        } else {
            /* BI_RGB: lpbi->biSizeImage isn't reliable */
            let mut biSizeImage: DWORD = (((*lpbi).biWidth * (*lpbi).biBitCount as LONG
                + 31 as LONG)
                / 32 as LONG
                * 4 as LONG
                * (*lpbi).biHeight) as DWORD;
            memcpy((*whdd).lpvbits, lpBits, biSizeImage as usize);
        }
    }
    if (wFlags & (DDF_DONTDRAW as UINT)) == 0 && !(*whdd).hpal.is_null() {
        if (wFlags & (DDF_BACKGROUNDPAL as UINT)) != 0 && (wFlags & (DDF_SAME_HDC as UINT)) == 0 {
            SelectPalette(hdc, (*whdd).hpal, TRUE as BOOL);
        } else {
            SelectPalette(hdc, (*whdd).hpal, FALSE as BOOL);
        }
    }

    ret = StretchBlt(
        (*whdd).hdc,
        xDst,
        yDst,
        dxDst,
        dyDst,
        (*whdd).hMemDC,
        xSrc,
        ySrc,
        dxSrc,
        dySrc,
        SRCCOPY as DWORD,
    );

    TRACE!(
        "Painting %dx%d at %d,%d from %dx%d at %d,%d -> %d\n",
        dxDst,
        dyDst,
        xDst,
        yDst,
        dxSrc,
        dySrc,
        xSrc,
        ySrc,
        ret
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibStart(hdd: HDRAWDIB, rate: DWORD) -> BOOL {
    // FIXME("(%p, %ld), stub\n", hdd, rate);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibStop(hdd: HDRAWDIB) -> BOOL {
    // FIXME("(%p), stub\n", hdd);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibChangePalette(
    hdd: HDRAWDIB,
    iStart: i32,
    iLen: i32,
    lppe: LPPALETTEENTRY,
) -> BOOL {
    // FIXME("(%p, 0x%08x, 0x%08x, %p), stub\n", hdd, iStart, iLen, lppe);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibSetPalette(hdd: HDRAWDIB, hpal: HPALETTE) -> BOOL {
    let mut whdd: *mut WINE_HDD = core::ptr::null_mut::<WINE_HDD>();

    whdd = MSVIDEO_GetHddPtr(hdd);
    if whdd.is_null() {
        return (FALSE) as BOOL;
    }

    (*whdd).hpal = hpal;

    if (*whdd).begun != 0 {
        SelectPalette((*whdd).hdc, hpal, 0);
        RealizePalette((*whdd).hdc);
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibGetBuffer(
    hdd: HDRAWDIB,
    lpbi: LPBITMAPINFOHEADER,
    dwSize: DWORD,
    dwFlags: DWORD,
) -> LPVOID {
    // FIXME("(%p, %p, 0x%08lx, 0x%08lx), stub\n", hdd, lpbi, dwSize, dwFlags);
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibGetPalette(hdd: HDRAWDIB) -> HPALETTE {
    let mut whdd: *mut WINE_HDD = core::ptr::null_mut();

    whdd = MSVIDEO_GetHddPtr(hdd);
    if whdd.is_null() {
        return core::ptr::null_mut();
    }

    return (*whdd).hpal;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibRealize(hdd: HDRAWDIB, hdc: HDC, fBackground: BOOL) -> UINT {
    let mut whdd: *mut WINE_HDD = core::ptr::null_mut();
    let mut ret: UINT = 0;

    'out: {
        whdd = MSVIDEO_GetHddPtr(hdd);
        if whdd.is_null() {
            return FALSE;
        }

        if (*whdd).begun == 0 {
            ret = 0;
            break 'out;
        }

        if (*whdd).hpal.is_null() {
            (*whdd).hpal = CreateHalftonePalette(hdc);
        }

        SelectPalette(hdc, (*whdd).hpal, fBackground);
        ret = RealizePalette(hdc);
    }

    TRACE!("=> %u\n", ret);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibTime(hdd: HDRAWDIB, lpddtime: LPDRAWDIBTIME) -> BOOL {
    // FIXME("(%p, %p) stub\n", hdd, lpddtime);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DrawDibProfileDisplay(lpbi: LPBITMAPINFOHEADER) -> DWORD {
    // FIXME("(%p) stub\n", lpbi);
    PD_CAN_DRAW_DIB
}
